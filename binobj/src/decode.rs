// [port] decode.rs - the typed decode driver. Its api.rs
// dependencies live in api.rs now: `Decoder` with its rollback list,
// `Alloc_Record`/`record_alloc`/`record_list_alloc`,
// `clear_rollback`/`release_rollback`, `decoder_init`, and the dynamic
// `read_value` family (`decode_map` reads its pairs through `read_value`).
//
// The memory contract is the one store.rs and encode.rs state: the
// destination is raw memory laid out exactly as the mirrored `runtime`
// records describe, and the decode walks it with the same byte-level writes
// The original does. The reflection-driven -> descriptor-driven mapping is in
// encode.rs's note; decode_value walks the (wire description, destination
// record) pair in step.

use std::alloc::{alloc, Layout};
use std::rc::Rc;

use crate::alias::{
    set_union_variant_raw_tag, type_info_base, Raw_Dynamic_Array, Raw_Slice, Type_Info,
    Type_Info_Struct, Type_Info_Variant,
};
use crate::api::{read_value, record_alloc, Decoder};
use crate::store::{
    allocate_pointee, as_dynamic_array, as_pointer, destination_byte_order, element_alignment,
    mismatch, slice_storage, store_bool, store_bytes, store_integer, store_scalar, store_string,
};
use crate::varint::{
    clone_bytes_block, read_bool, read_count, read_raw, read_svarint, read_uvarint,
    DEFAULT_ALIGNMENT,
};
use crate::wire::{get, type_kind_name};
use crate::{Error, Reader, Wire_Kind, Wire_Type};

// ---------------------------------------------------------------------------
// From decode.rs (the port proper)
// ---------------------------------------------------------------------------

// decode_value reads one value described by wire type `id` and stores it at
// `data`, which points at a destination of the original type `info`. The two are walked
// in step: the description says what is on the wire, the runtime type says
// where it goes, and the pair need not match exactly -- that mismatch is what
// lets an older stream fill in a newer type.
//
// [port] the walk keeps the original's shape: the descriptor-driven switch picks the
// wire shape while the mirrored runtime record places it in destination memory.
// The original threads a live `^Wire_Type` from the table; the port clones the
// description at entry -- the table is not grown while a value decodes, so the
// copy is behaviorally the pointer. The original's allocator parameter is gone, per the
// Decoder note.
pub(crate) fn decode_value(
    d: &mut Decoder,
    id: isize,
    info: &Rc<Type_Info>,
    data: *mut u8,
) -> Result<(), Error> {
    let description = get(&mut d.table, id)?.clone();
    match description.kind {
        Wire_Kind::Bool => {
            let value = read_bool(&mut d.reader)?;
            store_bool(data, info, value)
        }

        Wire_Kind::Int | Wire_Kind::Enum | Wire_Kind::Bit_Set => {
            // An enum and a bit set are integers on the wire; where they differ is
            // how the destination interprets them, which `store_integer` handles.
            // An enum's own description names its backing integer rather than
            // repeating its width and signedness, so those are read from the
            // description the id points at.
            let integer_description = if description.kind == Wire_Kind::Enum {
                get(&mut d.table, description.elem)?.clone()
            } else {
                description.clone()
            };
            decode_integer(d, &integer_description, data, info)
        }

        Wire_Kind::Float => {
            let bits = read_bits(&mut d.reader, description.size_bits / 8)?;
            store_scalar(data, info, bits, description.size_bits / 8)
        }

        Wire_Kind::Complex | Wire_Kind::Quaternion => {
            // `size_bits` is the width of one component, so the number of them
            // follows from the kind rather than from the wire: two for a complex,
            // four for a quaternion. Checking the destination's own size against that
            // count is what catches a `complex64` destination on a 16 byte payload.
            let width = description.size_bits / 8;
            let components = component_count(description.kind);
            if width <= 0 || info.size != width * components {
                return Err(mismatch(description.kind, info));
            }
            let order = destination_byte_order(info);
            for index in 0..components {
                let component = read_bits(&mut d.reader, width)?;
                let at = data.wrapping_add((index * width) as usize);
                crate::encode::store_bits(at, width, order, component);
            }
            Ok(())
        }

        Wire_Kind::String => {
            // A `cstring` is transmitted exactly like a `string`: a varint byte count
            // followed by the bytes. The destination decides how to hold them.
            let length = read_count(&mut d.reader, 1)?;
            let bytes = read_raw(&mut d.reader, length)?;
            // The reader's buffer belongs to whoever called `unmarshal`, so the bytes
            // are borrowed here and copied by `store_string`, which is the only place
            // that knows the destination's shape.
            store_string(data, info, bytes, &mut d.rollback)
        }

        Wire_Kind::Bytes => {
            let length = read_count(&mut d.reader, 1)?;
            let bytes = read_raw(&mut d.reader, length)?;
            // [port] the original's `clone_bytes` produces the raw block the destination
            // header adopts (`raw_data(blob)` is what gets booked); the `Vec`
            // form in varint.rs serves the managed `Value` layer, so this is the
            // raw-block form. The two-word header passes through `store_bytes`
            // verbatim, nil and all.
            let blob = clone_bytes_block(bytes);
            record_alloc(d, blob, bytes.len(), DEFAULT_ALIGNMENT);
            store_bytes(
                data,
                info,
                Raw_Slice {
                    data: blob,
                    len: length,
                },
                &mut d.rollback,
            )
        }

        Wire_Kind::Array => decode_array(d, &description, info, data),

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            decode_sequence(d, &description, info, data)
        }

        Wire_Kind::Map => decode_map(d, &description),

        Wire_Kind::Struct => decode_struct(d, &description, info, data),

        Wire_Kind::Pointer => {
            let present = read_bool(&mut d.reader)?;
            if !present {
                unsafe { as_pointer(data).write(std::ptr::null_mut()) };
                return Ok(());
            }
            let pointer_meta = match &type_info_base(info).variant {
                Type_Info_Variant::Pointer(meta) => meta,
                _ => unreachable!("the original's type assertion would panic here"),
            };
            let pointee_info = type_info_base(
                pointer_meta
                    .elem
                    .as_ref()
                    .expect("the original nil-derefs a pointer's nil elem here"),
            )
            .clone();
            let pointee = allocate_pointee(&pointee_info);
            record_alloc(
                d,
                pointee,
                pointee_info.size as usize,
                pointee_info.align as usize,
            );
            decode_value(d, description.elem, &pointee_info, pointee)?;
            unsafe { as_pointer(data).write(pointee) };
            Ok(())
        }

        Wire_Kind::Variant => decode_variant(d, &description, info, data),

        Wire_Kind::Invalid => Err(Error::Invalid_Format_Error),
    }
    // The original's trailing `return Invalid_Format_Error` after the a partial switch
    // is the unreachable arm; the Rust match is exhaustive.
}

// component_count returns how many same-width components a complex or quaternion
// carries. The wire names the component width, so the arity has to come from the
// kind instead: a complex is a real and an imaginary part, a quaternion adds
// three more.
pub(crate) fn component_count(kind: Wire_Kind) -> isize {
    if kind == Wire_Kind::Quaternion {
        return 4;
    }
    2
}

// read_bits reads n little-endian bytes as an unsigned integer.
pub(crate) fn read_bits(r: &mut Reader, n: isize) -> Result<u128, Error> {
    let bytes = read_raw(r, n)?;
    let mut bits: u128 = 0;
    for index in 0..n {
        bits |= (bytes[index as usize] as u128) << (8 * index as u32);
    }
    Ok(bits)
}

// decode_integer reads a varint and stores it at the destination, sign extending
// and range checking against the destination's width.
// [port] the original takes the live `^Wire_Type`; this is the cloned description.
pub(crate) fn decode_integer(
    d: &mut Decoder,
    description: &Wire_Type,
    data: *mut u8,
    info: &Rc<Type_Info>,
) -> Result<(), Error> {
    let n = (description.size_bits + 7) / 8;
    if n > 8 {
        let high = read_uvarint(&mut d.reader)?;
        let low = read_uvarint(&mut d.reader)?;
        return store_scalar(data, info, (high as u128) << 64 | low as u128, n);
    }
    if description.signed {
        let signed = read_svarint(&mut d.reader)?;
        // Re-mask to the transmitted width: a stream may legitimately carry a
        // value that a wider destination would hold, but a narrower one must
        // not silently gain bits.
        return store_integer(data, info, signed as u64, true);
    }
    let unsigned = read_uvarint(&mut d.reader)?;
    store_integer(data, info, unsigned, false)
}

// decode_array reads a fixed length run, requiring the destination to hold
// exactly as many elements: a fixed length is part of the type, not the value.
// A matrix counts here too, because the wire form is a flat row-major run and
// the destination is the only thing that knows the row shape.
pub(crate) fn decode_array(
    d: &mut Decoder,
    description: &Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
) -> Result<(), Error> {
    let (element, element_size, element_count) = crate::encode::array_shape(info);
    if element.is_none() || element_count != description.count {
        return Err(Error::Type_Mismatch_Error {
            wire: Wire_Kind::Array,
            dest: type_kind_name(info),
        });
    }
    let element = element.unwrap();
    for index in 0..description.count {
        let nested = data.wrapping_add((index * element_size) as usize);
        decode_value(d, description.elem, &element, nested)?;
    }
    Ok(())
}

// decode_sequence reads a length-prefixed run into a slice or a dynamic array.
//
// The run is decoded straight into storage the destination owns, allocated
// through the runtime's own header writers so that a `delete` on the destination
// frees exactly the block this wrote. There is no scratch buffer to hand over.
// If the message fails later, the rollback list frees this block along with
// every element it contains, so the destination's run header dangles and the
// caller must treat the whole destination as garbage.
//
// [port] the original allocates through the decode allocator with
// `runtime._make_aligned_type_erased` / `_make_dynamic_array_len_cap`; the
// mirrored writers below use the process allocator at the same (size, align),
// and the header words land where the original writes them (see their notes -- the
// dynamic array's allocator word is not consulted). On failure
// `release_rollback` frees the block; on success the caller owns the block and
// frees it with the recorded layout.
pub(crate) fn decode_sequence(
    d: &mut Decoder,
    description: &Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
) -> Result<(), Error> {
    let count = read_count(&mut d.reader, 1)?;
    let (element, size) = crate::encode::sequence_element(info);
    if size <= 0 {
        return Err(mismatch(description.kind, info));
    }

    // `read_count` has already bounded `count` against the bytes left in the
    // stream. The second bound is the one that matters: a corrupt length would
    // otherwise ask for an enormous allocation before the decode could fail.
    let total = count * size;
    if total / size != count {
        return Err(Error::Invalid_Format_Error);
    }
    let alignment = element_alignment(element.as_deref());

    // a partial switch is the only union switch in this compiler that tolerates
    // an unhandled variant, which is what is wanted here: `sequence_element` has
    // already rejected anything that is not slice-shaped.
    // [port] the bare `case:` default runs for every non-slice container kind,
    // so the Rust `_` arm is the same catch-all.
    match &type_info_base(info).variant {
        Type_Info_Variant::Slice(_) => {
            make_aligned_type_erased(data, size, count, alignment)?;
            record_alloc(d, slice_storage(data), total as usize, alignment as usize);
            decode_run(d, description, element, size, count, slice_storage(data))
        }
        _ => {
            let array = as_dynamic_array(data);
            make_dynamic_array_len_cap(array, size, alignment, count, count)?;
            let array = unsafe { array.read() };
            record_alloc(d, array.data, total as usize, alignment as usize);
            decode_run(d, description, element, size, count, array.data)
        }
    }
}

// decode_run fills count elements of the given size, starting at storage. The
// storage is zeroed first: an element whose zero value is not all-zero bytes --
// a `string`, a `Maybe`, a struct holding a map header -- would otherwise leave
// a destination field that looks set when the decode fails partway.
pub(crate) fn decode_run(
    d: &mut Decoder,
    description: &Wire_Type,
    element: Option<Rc<Type_Info>>,
    size: isize,
    count: isize,
    storage: *mut u8,
) -> Result<(), Error> {
    // [port] the original passes a nil element through here when the destination is not
    // actually a container and crashes on the nested decode's first type read;
    // the port panics at the same point instead of dereferencing Rust-nil.
    let element = element.expect("the original nil-derefs a non-container run element here");
    // [port] the original zero-fills with an explicit byte loop over `count * size`.
    unsafe { std::ptr::write_bytes(storage, 0, (count * size) as usize) };
    for index in 0..count {
        let at = storage.wrapping_add((index * size) as usize);
        decode_value(d, description.elem, &element, at)?;
    }
    Ok(())
}

// decode_map reads a map entry count and its key/value pairs.
//
// This compiler's runtime exposes no way to build a map from a raw
// pointer -- there is no counterpart to `__dynamic_array_make` -- so a map can
// only be decoded into a `Value`, not into a concrete destination. The count and
// the entries are still consumed, so the rest of the stream stays in step, and
// the entries are read into a temporary `Value` tree so that a caller who wants
// them can have them.
//
// [port] the original leaves each read pair on the rollback list, promising
// `release_rollback` frees them when this proc reports its error; the Rust
// pairs are owned locals that drop as the loop turns, which is that cleanup
// without a list. The original's unused `info`/`data` parameters are dropped here.
pub(crate) fn decode_map(d: &mut Decoder, description: &Wire_Type) -> Result<(), Error> {
    let entries = read_count(&mut d.reader, 1)?;
    for _ in 0..entries {
        let key = read_value(d, description.key)?;
        let entry = read_value(d, description.val)?;
        // The pair cannot be stored, because a map cannot be built here. Its
        // blocks stay on the rollback list, which promises to free them on the
        // error this proc always returns: freeing them now would double-free
        // with the release that follows.
        let _ = key;
        let _ = entry;
    }
    Err(Error::Unsupported_Type_Error {
        name: "Map".to_string(),
    })
}

// decode_struct reads a field count and its (delta, value) pairs, matching each
// delta against a destination field *by name*. A transmitted field the
// destination does not have is skipped so that the cursor stays correct; whether
// that is an error is `Options.skip_unknown_fields`.
pub(crate) fn decode_struct(
    d: &mut Decoder,
    description: &Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
) -> Result<(), Error> {
    let transmitted = read_count(&mut d.reader, 1)?;
    let record = match &type_info_base(info).variant {
        Type_Info_Variant::Struct(record) => record,
        _ => unreachable!("the original's type assertion would panic here"),
    };
    let total = record.field_count as isize;

    // Remember which destination fields have been written, so a field the
    // stream omitted is left at its zero value and can be reported.
    // [port] `make([dynamic]bool, total)` + `defer delete(filled)` is a
    // `Vec<bool>` whose drop is the cleanup.
    let mut filled = vec![false; total as usize];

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
        let field = &description.fields[previous as usize];

        // Find the destination field by name. Positions are deliberately not
        // used: the whole point of transmitting names is that a field may move.
        // [port] the original names the local `match`, a Rust keyword; the port spells
        // it `matched`.
        let mut matched: isize = -1;
        for candidate in 0..total {
            if record.names[candidate as usize] == field.name {
                matched = candidate;
                break;
            }
        }

        if matched < 0 {
            if !d.options.skip_unknown_fields {
                return Err(Error::Unknown_Field_Error);
            }
            skip_value(d, field.r#type)?;
            continue;
        }

        let at = data.wrapping_add(record.offsets[matched as usize]);
        decode_value(d, field.r#type, &record.types[matched as usize], at)?;
        filled[matched as usize] = true;
    }

    for field_index in 0..total {
        if !filled[field_index as usize] && !is_zero_at_field(record, field_index, data) {
            // The destination held something and the stream said nothing about
            // it. Leaving the old value in place would be a silent merge, so it
            // is reported instead.
            return Err(Error::Missing_Field_Error {
                name: record.names[field_index as usize].clone(),
            });
        }
    }
    Ok(())
}

// is_zero_at_field reports whether a destination struct field is currently zero,
// which distinguishes "the stream did not mention it" from "the stream wanted it
// to change".
pub(crate) fn is_zero_at_field(
    record: &Type_Info_Struct,
    field_index: isize,
    data: *mut u8,
) -> bool {
    let at = data.wrapping_add(record.offsets[field_index as usize]);
    crate::encode::is_zero(at, &record.types[field_index as usize], 0)
}

// decode_variant reads a nil byte, a variant index, and that variant's value,
// and places the result in the destination union.
pub(crate) fn decode_variant(
    d: &mut Decoder,
    description: &Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
) -> Result<(), Error> {
    let is_nil = read_bool(&mut d.reader)?;
    if is_nil {
        // Tag zero is the nil variant, which every union in this compiler has.
        set_union_variant_raw_tag(data, info, 0);
        return Ok(());
    }
    let index = read_count(&mut d.reader, 1)?;
    if index >= description.count {
        return Err(Error::Invalid_Format_Error);
    }
    let union_meta = match &type_info_base(info).variant {
        Type_Info_Variant::Union(meta) => meta,
        _ => unreachable!("the original's type assertion would panic here"),
    };
    if index as usize >= union_meta.variants.len() {
        return Err(Error::Type_Mismatch_Error {
            wire: Wire_Kind::Variant,
            dest: type_kind_name(info),
        });
    }

    // The variant's value is written over the union's own storage, so the
    // destination is the union itself and only the tag has to be set first.
    let variant_info = type_info_base(&union_meta.variants[index as usize]).clone();
    decode_value(d, description.variants[index as usize], &variant_info, data)?;
    let tag = index as i64 + if description.no_nil { 0 } else { 1 };
    set_union_variant_raw_tag(data, info, tag);
    Ok(())
}

// skip_value consumes a value without storing it, which is how an unknown
// transmitted field is stepped over without losing the rest of the stream.
// [port] the original's skips read counts, not fixed-width payloads: a wide integer is
// stepped over through its varints, which also means a negative or
// over-`MAX_COUNT` integer value fails the skip exactly as it does in the
// original (a signed integer re-read as an unsigned count). An unknown struct
// field is skipped as `description.elem` values -- a struct's element id is 0,
// which is what the original consumes here as well.
pub(crate) fn skip_value(d: &mut Decoder, id: isize) -> Result<(), Error> {
    let description = get(&mut d.table, id)?.clone();
    match description.kind {
        Wire_Kind::Bool | Wire_Kind::Int | Wire_Kind::Enum | Wire_Kind::Bit_Set => {
            read_count(&mut d.reader, 1)?;
            if (description.size_bits + 7) / 8 > 8 {
                read_count(&mut d.reader, 1)?;
            }
            Ok(())
        }

        Wire_Kind::Float => {
            read_raw(&mut d.reader, description.size_bits / 8)?;
            Ok(())
        }

        Wire_Kind::Complex | Wire_Kind::Quaternion => {
            let width = description.size_bits / 8;
            read_raw(&mut d.reader, width * component_count(description.kind))?;
            Ok(())
        }

        Wire_Kind::String => {
            let length = read_count(&mut d.reader, 1)?;
            read_raw(&mut d.reader, length)?;
            Ok(())
        }

        Wire_Kind::Bytes => {
            let length = read_count(&mut d.reader, 1)?;
            read_raw(&mut d.reader, length)?;
            Ok(())
        }

        Wire_Kind::Array => {
            for _ in 0..description.count {
                skip_value(d, description.elem)?;
            }
            Ok(())
        }

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            let count = read_count(&mut d.reader, 1)?;
            for _ in 0..count {
                skip_value(d, description.elem)?;
            }
            Ok(())
        }

        Wire_Kind::Map => {
            let entries = read_count(&mut d.reader, 1)?;
            for _ in 0..entries {
                skip_value(d, description.key)?;
                skip_value(d, description.val)?;
            }
            Ok(())
        }

        Wire_Kind::Struct => {
            let fields = read_count(&mut d.reader, 1)?;
            for _ in 0..fields {
                skip_value(d, description.elem)?;
            }
            Ok(())
        }

        Wire_Kind::Pointer => {
            let present = read_bool(&mut d.reader)?;
            if !present {
                return Ok(());
            }
            skip_value(d, description.elem)
        }

        Wire_Kind::Variant => {
            let is_nil = read_bool(&mut d.reader)?;
            if is_nil {
                return Ok(());
            }
            let index = read_count(&mut d.reader, 1)?;
            if index >= description.count {
                return Err(Error::Invalid_Format_Error);
            }
            skip_value(d, description.variants[index as usize])
        }

        Wire_Kind::Invalid => Err(Error::Invalid_Format_Error),
    }
    // The original's trailing `return Invalid_Format_Error` after the switch is the
    // unreachable arm; the Rust match is exhaustive.
}

// ---------------------------------------------------------------------------
// [port] the the runtime header writers `decode_sequence` allocates through,
// mirrored from runtime._make_aligned_type_erased and
// runtime._make_dynamic_array_len_cap onto the process allocator. The original's
// versions return the allocator's error ("data == nil && elem_size != 0");
// Rust allocation aborts, which is the only failure that arm could see, so the
// Result stays for call-site shape. A zero-size run keeps the header's data
// pointer nil, which is what `raw_data` yields for an empty block.
// ---------------------------------------------------------------------------

// [port of runtime._make_aligned_type_erased] — points the destination slice
// header at a fresh `len*elem_size` block and stores `len`.
pub(crate) fn make_aligned_type_erased(
    slice: *mut u8,
    elem_size: isize,
    len: isize,
    alignment: isize,
) -> Result<(), Error> {
    let layout = Layout::from_size_align((elem_size * len) as usize, alignment as usize)
        .expect("run layout");
    let data = if layout.size() == 0 {
        std::ptr::null_mut()
    } else {
        unsafe { alloc(layout) }
    };
    unsafe { (slice as *mut Raw_Slice).write(Raw_Slice { data, len }) };
    Ok(())
}

// [port of runtime._make_dynamic_array_len_cap] — writes the dynamic array's
// inline header over `array`: allocator word first (zero in this port), then
// the data block, then len and cap, zeroed on the empty case exactly as the original's
// `use_zero` does.
pub(crate) fn make_dynamic_array_len_cap(
    array: *mut Raw_Dynamic_Array,
    size_of_elem: isize,
    align_of_elem: isize,
    len: isize,
    cap: isize,
) -> Result<(), Error> {
    let layout = Layout::from_size_align((size_of_elem * cap) as usize, align_of_elem as usize)
        .expect("run layout");
    let data = if layout.size() == 0 {
        std::ptr::null_mut()
    } else {
        unsafe { alloc(layout) }
    };
    let use_zero = data.is_null() && size_of_elem != 0;
    unsafe {
        array.write(Raw_Dynamic_Array {
            data,
            len: if use_zero { 0 } else { len },
            cap: if use_zero { 0 } else { cap },
            allocator: 0,
        })
    };
    Ok(())
}
