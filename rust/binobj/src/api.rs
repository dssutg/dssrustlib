// [port] binobj/api.odin — the entry points: the typed reflect-and-go pair
// (marshal/unmarshal), the multi-message Encoder/Decoder loops, and the
// dynamic `read_value` family. The decode-side pieces the previous phase kept
// inside decode.rs (Decoder, rollback list, read_value family) live here now.
//
// [port] Odin's typed API is driven by `$T` reflection: `marshal(value: $T)`
// and `unmarshal(data, dst: ^$T)` call `reflect.type_info_of(T)` and walk the
// value's memory. Rust has no runtime reflection, so the typed entry surface
// takes the reflection pair the Odin compiler would have produced — the
// value's address plus the mirrored record `alias::Type_Info` — and each entry
// point keeps Odin's strip-to-base step (`reflect.type_info_base`). That is
// the descriptor-driven boundary: everything under the api layer works on
// (raw memory, mirrored record, wire type id) exactly as before.
//
// The memory contract is the one store.rs and encode.rs state; decoded raw
// blocks are booked on the Decoder's rollback list and released with their
// recorded (size, align) — by `release_rollback` on failure, by the caller on
// success. Odin's release by hand matches.

use std::rc::Rc;

use crate::alias::{type_info_base, Type_Info};
use crate::decode::{decode_value, read_bits};
use crate::descriptor::{read_id, read_table, write_table};
use crate::encode::encode_value;
use crate::reader::{eof, take_data, writer_init};
use crate::value::{Complex_Value, Map_Entry, Quat_Value, Struct_Value, Value, Variant_Value};
use crate::varint::{
    bytes_equal, clone_bytes, clone_string, put_raw, put_uvarint, read_bool, read_count, read_raw,
    read_svarint, read_uvarint,
};
use crate::wire::{count, get, register, table_init, Type_Table};
use crate::{Error, Options, Reader, Wire_Kind, Wire_Type, Writer, FORMAT_VERSION, MAGIC};

// marshal encodes value into a self-contained buffer: a header followed by
// exactly one message, which itself carries every type description the value
// needs. The returned slice is allocated with the given allocator and the caller
// owns it; `mem` has no reflection-based destructor, so release it yourself.
//
// The type table and the message scratch space are `context.temp_allocator`
// scratch: they are freed when `marshal` returns and never escape.
// [port] Odin's `value: $T` becomes the reflection pair here: the value's
// address plus the mirrored record `type_info_of(T)` would have produced. The
// returned Vec owns the bytes, and the Odin temp-allocator scratch is plain
// locals — drop at return.
pub fn marshal(value: *mut u8, info: &Rc<Type_Info>) -> Result<Vec<u8>, Error> {
    marshal_with_options(value, crate::default_options(), info)
}

// marshal_with_options is `marshal` with explicit options. This compiler
// requires a default parameter to be a constant, so the option-taking variant is
// a separate proc rather than a defaulted argument, matching `diamond_square`'s
// `generate` / `generate_with_config` split.
pub fn marshal_with_options(
    value: *mut u8,
    options: Options,
    info: &Rc<Type_Info>,
) -> Result<Vec<u8>, Error> {
    let mut w = writer_init();

    // [port] Odin writes `as_raw_bytes(MAGIC)`; `as_bytes` is that borrow.
    put_raw(&mut w, MAGIC.as_bytes());
    put_uvarint(&mut w, FORMAT_VERSION);

    let mut table = table_init();

    // The value is written into a scratch buffer first so that every type it
    // needs is registered by the time the descriptor table is written. Encoding
    // registers types as it walks the value, so a value whose static type only
    // reaches other types indirectly still gets them described.
    let mut scratch = writer_init();

    // [port] `reflect.type_info_base(type_info_of(T))` — the strip to the base
    // record stays; the `type_info_of(T)` half is the caller's pair.
    let info_base = type_info_base(info);
    let id = register(&mut table, info_base)?;
    // `encode_value` only reads through this pointer, but a procedure parameter
    // is not addressable, so the value is copied to make a destination for it.
    // [port] the caller-supplied address *is* the destination; no copy is made.
    encode_value(
        &mut scratch,
        &mut table,
        id as isize,
        info_base,
        value,
        options,
    )?;

    write_table(&mut w, &table, 0);
    put_uvarint(&mut w, id as u64);
    put_raw(&mut w, &scratch.data);

    Ok(take_data(&mut w))
}

// unmarshal decodes a buffer produced by `marshal` into dst, whose type the
// caller states at the call site:
//
//	var player: Player
//	err := binobj.unmarshal(data, &player)
//
// The destination is passed as a pointer rather than inferred from a polymorphic
// return, matching `core:encoding/json`'s `unmarshal`.
//
// The decoded strings, slices, dynamic arrays and byte runs are allocated with
// the given allocator, and the caller owns the whole tree. A transmitted type
// that cannot be represented by the destination is reported rather than
// truncated, and a transmitted struct field with no counterpart is reported
// unless `Options.skip_unknown_fields` is set.
// [port] `dst: ^$T` becomes the (dst, info) pair; the raw blocks the typed path
// allocates are freed by `release_rollback` when the decode fails, and on
// success the caller owns them, releasing each with its recorded (size, align).
pub fn unmarshal(data: &[u8], dst: *mut u8, info: &Rc<Type_Info>) -> Result<(), Error> {
    unmarshal_with_options(data, dst, crate::default_options(), info)
}

// unmarshal_with_options is `unmarshal` with explicit options.
pub fn unmarshal_with_options(
    data: &[u8],
    dst: *mut u8,
    options: Options,
    info: &Rc<Type_Info>,
) -> Result<(), Error> {
    let mut d = decoder_init(data, options);
    // [port] `defer decoder_destroy(&d)` is the Decoder's Drop.
    decode(&mut d, dst, info)
}

// unmarshal_value decodes a buffer into a `Value`, a tree shaped by the stream's
// own type descriptions. Use it when the schema is not known in advance, or when
// the value must be released again: `destroy_value` frees the whole tree.
//
//	stream, err := binobj.unmarshal_value(data)
//	defer binobj.destroy_value(&stream, allocator)
// [port] `destroy_value` drops the allocator in this port (see value.rs);
// the tree here is a Rust `Value` already, so the defer is its Drop.
pub fn unmarshal_value(data: &[u8]) -> Result<Value, Error> {
    unmarshal_value_with_options(data, crate::default_options())
}

// unmarshal_value_with_options is `unmarshal_value` with explicit options.
pub fn unmarshal_value_with_options(data: &[u8], options: Options) -> Result<Value, Error> {
    let mut d = decoder_init(data, options);
    decode_next(&mut d)
}

// Decoder reads messages from a buffer. Successive calls consume successive
// messages, so one stream may hold many values, and the type table grows across
// them: a type sent once is not sent again.
//
// [port] Odin's `allocator` field (owner of everything the decoded values
// allocate) is dropped: raw blocks go to the process allocator and are booked on
// the rollback list, and the managed shapes own their memory. `decoder_destroy`
// (release the table, clear the rollback list) is the struct's Drop; the Odin
// comments carry the contract. The Odin body of `decoder_destroy` is
// `table_destroy` + `clear_rollback` + `delete(rollback)`, which is exactly
// `drop`'s order.
pub struct Decoder<'a> {
    // reader is the cursor over the buffer.
    pub reader: Reader<'a>,
    // table holds the type descriptions seen so far, across all messages.
    pub table: Type_Table,
    // options control struct field matching and trailing data.
    pub options: Options,
    // offset is where the current message's new descriptors began.
    pub offset: isize,
    // header_read records whether the stream header has been consumed.
    pub header_read: bool,
    // rollback records every block a decode has placed in its destination. A
    // failed decode cannot hand those blocks to the caller -- the destination is
    // only partially written -- so they are released here instead. On success
    // the list is dropped without freeing: the caller owns the destination.
    pub rollback: Vec<Alloc_Record>,
}

// Alloc_Record is one block a decode produced. `size` is the exact size the
// block was requested with, which a `Tracking_Allocator` needs to match its
// bookkeeping on free.
// [port] Odin's third field is the allocator that frees the block. The process
// allocator frees through a layout, so the record carries `align` instead:
// every Odin call site passed one allocator; every Rust call site passes the
// alignment the block was allocated with.
#[derive(Clone, Copy, Debug)]
pub struct Alloc_Record {
    pub block: *mut u8,
    pub size: usize,
    pub align: usize,
}

// decoder_init returns a Decoder positioned at the start of data. data is
// borrowed: it must outlive the Decoder.
// [port] no allocator parameter; the rollback list is seeded at Odin's
// capacity 16.
pub fn decoder_init<'a>(data: &'a [u8], options: Options) -> Decoder<'a> {
    Decoder {
        reader: crate::reader_init(data),
        table: table_init(),
        options,
        offset: 0,
        header_read: false,
        rollback: Vec::with_capacity(16),
    }
}

// record_alloc adds a block the decode produced to the decoder's rollback list.
pub(crate) fn record_alloc(d: &mut Decoder, block: *mut u8, size: usize, align: usize) {
    record_list_alloc(&mut d.rollback, block, size, align);
}

// record_list_alloc is the signature-agnostic form of `record_alloc`, used where
// a store proc receives the rollback list (and its allocator) directly rather
// than the whole decoder. Nil blocks never happen on allocation, but guarding
// them keeps the trivial or malformed cases from registering a free of nothing.
pub(crate) fn record_list_alloc(
    list: &mut Vec<Alloc_Record>,
    block: *mut u8,
    size: usize,
    align: usize,
) {
    if block.is_null() {
        return;
    }
    list.push(Alloc_Record { block, size, align });
}

// clear_rollback drops the rollback list without freeing anything. It is called
// at the start of a message, when the previous message's blocks, if any, were
// handed to the caller.
pub(crate) fn clear_rollback(d: &mut Decoder) {
    d.rollback.clear();
}

// release_rollback frees every block the current message's decode produced, for
// the case where the decode failed and the destination is only partially
// written. After this the `Value` tree or concrete destination it was building
// is garbage and must not be read or released again.
pub(crate) fn release_rollback(d: &mut Decoder) {
    for record in &d.rollback {
        // Sized on purpose: a sized allocator can reclaim a block without a
        // second lookup, and a `Tracking_Allocator` counts exactly this.
        // [port] `runtime.mem_free_with_size` becomes the process allocator
        // with the layout the record captured.
        unsafe {
            std::alloc::dealloc(
                record.block,
                std::alloc::Layout::from_size_align(record.size, record.align)
                    .expect("rollback layout"),
            )
        };
    }
    d.rollback.clear();
}

// read_header consumes the stream header, once.
// [port] Odin compares the magic with `bytes_equal`; the port uses the same
// helper over the `&str`'s bytes.
pub(crate) fn read_header(d: &mut Decoder) -> Result<(), Error> {
    if d.header_read {
        return Ok(());
    }
    let magic = read_raw(&mut d.reader, MAGIC.len() as isize)?;
    if !bytes_equal(magic, MAGIC.as_bytes()) {
        return Err(Error::Bad_Magic_Error);
    }
    let version = read_uvarint(&mut d.reader)?;
    if version != FORMAT_VERSION {
        return Err(Error::Bad_Version_Error { found: version });
    }
    d.header_read = true;
    Ok(())
}

// decode reads the next message into dst, whose type the caller states at the
// call site:
//
//	var player: Player
//	err := binobj.decode(d, &player)
// [port] `dst: ^$T` is the (dst, info) pair; the strip to the base record is
// the same step Odin's `reflect.type_info_base(type_info_of(T))` performed.
pub fn decode(d: &mut Decoder, dst: *mut u8, info: &Rc<Type_Info>) -> Result<(), Error> {
    clear_rollback(d);
    let id = read_message(d)?;
    let info_base = type_info_base(info).clone();
    if let Err(err) = decode_value(d, id, &info_base, dst) {
        release_rollback(d);
        return Err(err);
    }
    Ok(())
}

// decode_next reads the next message into a `Value`.
// [port] Odin returns `(Nil_Value{}, err)` on failure; a Rust `Err` is that
// pair with the nil half already dropped.
pub fn decode_next(d: &mut Decoder) -> Result<Value, Error> {
    clear_rollback(d);
    let id = read_message(d)?;
    let value = read_value(d, id)?;
    Ok(value)
}

// read_message consumes the header if it has not been read, then the message's
// new type descriptions, then the root type id. Splitting this out is what makes
// `decode` and `decode_next` differ only in what they do with the id.
pub(crate) fn read_message(d: &mut Decoder) -> Result<isize, Error> {
    read_header(d)?;
    let offset = read_table(&mut d.reader, &mut d.table, d.options)?;
    d.offset = offset;
    read_id(&mut d.reader)
}

// at_end reports whether the whole buffer has been consumed.
pub fn at_end(d: &Decoder) -> bool {
    eof(&d.reader)
}

// table_destroy releases the type table's allocations.
// [port] the Odin body is `destroy(t)` (wire.rs); the struct's Drop is the
// destroyer here, so the proc needs no Rust body.

// Encoder writes messages into a growing buffer, keeping one type table across
// all of them, so a stream of values that share types sends each type's
// description exactly once.
//
//	e := binobj.encoder_init(allocator)
//	defer destroy(binobj, &e)
//	binobj.encode(&e, first)
//	binobj.encode(&e, second)
//	stream := binobj.take_data(&e)
// [port] `destroy_encoder` (both writers + the table) is the struct's Drop.
pub struct Encoder {
    // table accumulates descriptions across messages.
    pub table: Type_Table,
    // buffer is the finished stream, including the header.
    pub buffer: Writer,
    // scratch is the current message's value, rewritten per message.
    pub scratch: Writer,
    // sent is how many descriptions have already been written, i.e. where the
    // next message's new descriptions begin.
    pub sent: isize,
    // options control zero-field skipping.
    pub options: Options,
}

// encoder_init returns an Encoder with the stream header already written.
// [port] no allocator parameter.
pub fn encoder_init() -> Encoder {
    encoder_init_with_options(crate::default_options())
}

// encoder_init_with_options is `encoder_init` with explicit options.
pub fn encoder_init_with_options(options: Options) -> Encoder {
    let mut buffer = writer_init();
    put_raw(&mut buffer, MAGIC.as_bytes());
    put_uvarint(&mut buffer, FORMAT_VERSION);
    Encoder {
        table: table_init(),
        buffer,
        scratch: writer_init(),
        sent: 0,
        options,
    }
}

// encode appends one message holding value. [port] the `$T` reflection becomes
// the (value, info) pair; the Odin body's `destroy_writer` + `writer_init`
// scratch reset is a fresh writer under Rust ownership, and the `payload` copy
// the Odin proc makes to gain an addressable destination is gone (the caller's
// address is one).
pub fn encode(e: &mut Encoder, value: *mut u8, info: &Rc<Type_Info>) -> Result<(), Error> {
    // Each message starts from an empty scratch buffer, but the type table is
    // kept, so a type the previous message already described is not resent.
    e.scratch = writer_init();

    // [port] `reflect.type_info_base(type_info_of(T))`.
    let info_base = type_info_base(info).clone();
    let id = register(&mut e.table, &info_base)?;
    encode_value(
        &mut e.scratch,
        &mut e.table,
        id as isize,
        &info_base,
        value,
        e.options,
    )?;

    write_table(&mut e.buffer, &e.table, e.sent);
    e.sent = count(&e.table);
    put_uvarint(&mut e.buffer, id as u64);
    put_raw(&mut e.buffer, &e.scratch.data);
    Ok(())
}

// take_stream hands the finished stream to the caller and resets the Encoder.
// [port] Odin slices the array out and replaces it with a fresh one; the Vec
// move + a fresh writer is the same handoff.
pub fn take_stream(e: &mut Encoder) -> Vec<u8> {
    let data = take_data(&mut e.buffer);
    // The header has already been consumed, so a reused Encoder must not write
    // it again.
    put_raw(&mut e.buffer, MAGIC.as_bytes());
    put_uvarint(&mut e.buffer, FORMAT_VERSION);
    data
}

// ---------------------------------------------------------------------------
// The dynamic `read_value` family — the managed decode path the message loop
// (and `decode_map`'s pair reads) run through. The allocator parameter each
// has in Odin is gone (the tree is owned values), and the Odin `record_alloc`
// lines have no Rust counterpart: the tree's pieces drop on the error path,
// so booking their addresses would double-free with that drop.
// ---------------------------------------------------------------------------

// read_value decodes a value described by wire type id into a `Value`, with no
// destination type to satisfy. This is the path that can represent a map, since
// a map is built as a list of entries rather than as an Odin map.
pub(crate) fn read_value(d: &mut Decoder, id: isize) -> Result<Value, Error> {
    let description = get(&mut d.table, id)?.clone();
    let element_id = description.elem;
    // [port] Odin hoists `d.table.infos[element_id]` above the switch and never
    // reads it; the port drops the dead read.

    match description.kind {
        Wire_Kind::Bool => {
            let flag = read_bool(&mut d.reader)?;
            Ok(Value::Bool_Value(flag))
        }

        Wire_Kind::Int | Wire_Kind::Enum | Wire_Kind::Bit_Set => {
            let raw = read_integer_bits(d, &description)?;
            // A value with no declared sign is reported as unsigned. Which of the
            // three kinds produced it is not on the wire.
            if description.signed {
                return Ok(Value::Int_Value(raw as u64 as i64));
            }
            Ok(Value::Uint_Value(raw as u64))
        }

        Wire_Kind::Float => {
            let bits = read_bits(&mut d.reader, description.size_bits / 8)?;
            // [port] Odin threads `allocator` into `float_value`, which never
            // uses it.
            Ok(Value::Float_Value(float_value(bits, description.size_bits)))
        }

        Wire_Kind::Complex => {
            let width = description.size_bits / 8;
            let real = read_bits(&mut d.reader, width)?;
            let imaginary = read_bits(&mut d.reader, width)?;
            let real_part = float_bits(0.0, real, width);
            let imag_part = float_bits(0.0, imaginary, width);
            // Odin: `Complex_Value(complex128(real_part) + complex128(imag_part) * 1i)`.
            Ok(Value::Complex_Value(Complex_Value {
                re: real_part,
                im: imag_part,
            }))
        }

        Wire_Kind::Quaternion => {
            let width = description.size_bits / 8;
            let real = read_bits(&mut d.reader, width)?;
            let imaginary = read_bits(&mut d.reader, width)?;
            let half: f64 = 0.5;
            let real_part = float_bits(0.0, real, width);
            let imag_part = float_bits(0.0, imaginary, width);
            // Odin: `Quat_Value(quaternion(w = real_part, x = imag_part * half, y = 0, z = 0))`.
            Ok(Value::Quat_Value(Quat_Value {
                w: real_part,
                x: imag_part * half,
                y: 0.0,
                z: 0.0,
            }))
        }

        Wire_Kind::String => {
            let length = read_count(&mut d.reader, 1)?;
            let bytes = read_raw(&mut d.reader, length)?;
            // [port] `clone_string` + `record_alloc(string_data(text), ..)` —
            // the String owns the copy; see the family note above.
            Ok(Value::String_Value(
                String::from_utf8_lossy(bytes).into_owned(),
            ))
        }

        Wire_Kind::Bytes => {
            let length = read_count(&mut d.reader, 1)?;
            let bytes = read_raw(&mut d.reader, length)?;
            Ok(Value::Bytes_Value(clone_bytes(bytes)))
        }

        Wire_Kind::Array => {
            // Sized exactly, because a `Value` list is released through
            // `runtime.delete_slice`, which frees `len` elements: a list whose
            // capacity exceeded its length could only be released by its length.
            // [port] exact-length allocation is the Odin runtime's release
            // contract; a Rust Vec is released whole, capacity included.
            let mut items = Vec::with_capacity(description.count as usize);
            for _ in 0..description.count {
                let item = read_value(d, element_id)?;
                items.push(item);
            }
            // The list is handed to the union by assignment rather than by literal:
            // this compiler mis-sets the tag of a union initialized from a literal.
            // [port] the tag hazard is compiler-specific; the enum variant is
            // that assignment.
            Ok(Value::List(items))
        }

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            let count = read_count(&mut d.reader, 1)?;
            let mut items = Vec::with_capacity(count as usize);
            for _ in 0..count {
                let item = read_value(d, element_id)?;
                items.push(item);
            }
            Ok(Value::List(items))
        }

        Wire_Kind::Map => read_map(d, &description),

        Wire_Kind::Struct => read_struct(d, &description),

        Wire_Kind::Pointer => {
            let present = read_bool(&mut d.reader)?;
            if !present {
                return Ok(Value::Nil_Value);
            }
            let inner = read_value(d, element_id)?;
            // A pointer is a box, so it owns its own copy of the pointed-at value
            // and `destroy_value` can free it independently.
            // [port] `mem.new(Value)` + `record_alloc(box, size_of(Value))` —
            // the Box owns the copy; see the family note above.
            Ok(Value::Pointer(Some(Box::new(inner))))
        }

        Wire_Kind::Variant => read_variant(d, &description),

        Wire_Kind::Invalid => Err(Error::Invalid_Format_Error),
    }
    // Odin's trailing `return Nil_Value{}, Invalid_Format_Error` after the
    // `#partial switch` is the unreachable arm; the Rust match is exhaustive.
}

// read_integer_bits reads an integer of a description's width, sign extending
// when the description says it is signed.
pub(crate) fn read_integer_bits(d: &mut Decoder, description: &Wire_Type) -> Result<u128, Error> {
    let n = (description.size_bits + 7) / 8;
    if n > 8 {
        let high = read_uvarint(&mut d.reader)?;
        let low = read_uvarint(&mut d.reader)?;
        return Ok((high as u128) << 64 | low as u128);
    }
    if description.signed {
        let signed = read_svarint(&mut d.reader)?;
        return Ok(signed as u128);
    }
    let unsigned = read_uvarint(&mut d.reader)?;
    Ok(unsigned as u128)
}

// float_value widens a decoded float of any supported width to an f64, which is
// what a `Value` reports. An f16 is widened through f32, so a half precision
// value survives a round trip without loss.
// [port] Odin's `transmute(f32)u32(bits)` / `transmute(f64)u64(bits)` are
// `from_bits`; the f16 widening is `f16_to_f32`, the manual half-precision
// converter this port keeps beside them (Rust std has no f16).
pub(crate) fn float_value(bits: u128, size_bits: isize) -> f64 {
    match size_bits {
        16 => f64::from(f16_to_f32(bits as u16)),
        32 => f64::from(f32::from_bits(bits as u32)),
        64 => f64::from_bits(bits as u64),
        _ => 0.0,
    }
}

// float_bits is the raw-bit counterpart of `float_value`, kept beside it so the
// two directions of the same conversion cannot drift apart.
pub(crate) fn float_bits(zero: f64, bits: u128, size_bits: isize) -> f64 {
    match size_bits {
        16 => f64::from(f16_to_f32(bits as u16)),
        32 => f64::from(f32::from_bits(bits as u32)),
        64 => f64::from_bits(bits as u64),
        _ => zero,
    }
}

// f16_to_f32 widens IEEE binary16 to f32, Odin's `f32(f16(...))` conversion:
// exact for all values including subnormals, infinities and NaNs.
fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exponent = ((bits >> 10) & 0x1F) as u32;
    let fraction = (bits & 0x3FF) as u32;
    if exponent == 0 {
        if fraction == 0 {
            return if sign == 1 { -0.0 } else { 0.0 };
        }
        // subnormal: value = fraction * 2^-24
        let value = (fraction as f32) * 2f32.powi(-24);
        return if sign == 1 { -value } else { value };
    }
    if exponent == 0x1F {
        // inf (fraction == 0) or NaN
        let bits32 = (sign << 31) | 0x7F80_0000 | (fraction << 13);
        return f32::from_bits(bits32);
    }
    let bits32 = (sign << 31) | ((exponent - 15 + 127) << 23) | (fraction << 13);
    f32::from_bits(bits32)
}

// read_map reads a map as a list of entries. Map order is unspecified, so the
// entries are not sorted and `value_equal` matches them by key.
// [port] `make([dynamic]Map_Entry, entries, entries)` is a Vec seeded at Odin's
// capacity; the rollback booking disappears per the family note.
pub(crate) fn read_map(d: &mut Decoder, description: &Wire_Type) -> Result<Value, Error> {
    let entries = read_count(&mut d.reader, 1)?;
    // Sized exactly: the rollback list frees the block by `size_of(Map_Entry) *
    // entries`, and one assignment per slot means the array never reallocates.
    // [port] the exact-capacity rule is the Odin release contract; the Vec is
    // released whole.
    let mut list = Vec::with_capacity(entries as usize);
    for _index in 0..entries {
        let key = read_string_value(d)?;
        let entry = read_value(d, description.val)?;
        list.push(Map_Entry { key, value: entry });
    }
    // The union's map variant is the dynamic array itself, not a slice over it.
    Ok(Value::Entries(list))
}

// read_string_value reads a string without a known type, used for map keys. A
// key of any other kind is rendered as its `value_to_string` form, which keeps
// the map representable rather than rejecting a legal `map[int]T`.
// [port] the body below is Odin's verbatim: it reads a varint-prefixed string
// whatever the key's wire kind is (the comment's non-string-key rendering does
// not appear in the Odin body, and the port carries it as-is).
pub(crate) fn read_string_value(d: &mut Decoder) -> Result<String, Error> {
    let length = read_count(&mut d.reader, 1)?;
    let bytes = read_raw(&mut d.reader, length)?;
    // [port] `clone_string` + `record_alloc(string_data(text), ..)` — the
    // String owns the copy (family note).
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

// read_struct reads a struct into a `Struct_Value`, preserving the transmitted
// field order and omitting the fields the encoder skipped.
pub(crate) fn read_struct(d: &mut Decoder, description: &Wire_Type) -> Result<Value, Error> {
    let transmitted = read_count(&mut d.reader, 1)?;
    // Both lists are sized exactly: the rollback list frees each block by its
    // length, so a block whose capacity exceeded its length could not be
    // released, and nothing here grows after the fill.
    // [port] exact-length allocation is the Odin runtime's release contract;
    // a Rust Vec is released whole.
    let mut names = Vec::with_capacity(transmitted as usize);
    let mut values = Vec::with_capacity(transmitted as usize);
    let mut previous: isize = -1;
    for _ in 0..transmitted {
        let delta = read_count(&mut d.reader, 1)?;
        if delta < 1 {
            return Err(Error::Invalid_Format_Error);
        }
        previous += delta;
        if previous >= description.fields.len() as isize {
            return Err(Error::Invalid_Format_Error);
        }
        let name = clone_string(&description.fields[previous as usize].name);
        // [port] `record_alloc(d, string_data(name), len(name))` — the String
        // owns the copy (family note).
        names.push(name);
        let field = read_value(d, description.fields[previous as usize].r#type)?;
        values.push(field);
    }
    // Built into a local first: this compiler mis-sets the union tag when a
    // struct variant is initialized from a literal that contains a non-empty
    // slice literal, which is exactly the shape built above.
    // [port] the tag hazard is compiler-specific; the struct variant built
    // here is the same shape.
    Ok(Value::Struct_Value(Struct_Value { names, values }))
}

// read_variant reads a union into a `Variant_Value`, which keeps the active
// variant's index so a caller can see which variant was transmitted even
// without the Odin union's own declaration order.
pub(crate) fn read_variant(d: &mut Decoder, description: &Wire_Type) -> Result<Value, Error> {
    let is_nil = read_bool(&mut d.reader)?;
    if is_nil {
        let empty = Variant_Value {
            index: -1,
            value: None,
            is_nil: true,
        };
        return Ok(Value::Variant_Value(empty));
    }
    let index = read_count(&mut d.reader, 1)?;
    if index >= description.count {
        return Err(Error::Invalid_Format_Error);
    }
    let inner = read_value(d, description.variants[index as usize])?;
    // The value is boxed rather than referenced: taking the address of the local
    // would put the box in compiler storage, and `destroy_value` frees it with
    // the decode's allocator, which only `mem.new` matches.
    // [port] `mem.new(Value)` + `record_alloc(box, size_of(Value))` — the Box
    // owns the copy (family note).
    Ok(Value::Variant_Value(Variant_Value {
        index,
        value: Some(Box::new(inner)),
        is_nil: false,
    }))
}
