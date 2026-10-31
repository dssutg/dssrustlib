// [port] store.rs — the typed destination layer: the runtime-header
// accessors, the zero/zero-check helpers, and the stores a decoded value is
// written through. The original writes through a `rawptr` plus a runtime type and
// relies on `transmute`-casts; the Rust port does the same walk over the
// mirrored records from alias.rs, so (unlike the managed `Value` layer) the
// destination is raw memory laid out exactly as those mirrors say —
// `{data, len}` string headers, two-word slice headers, four-word dynamic
// array headers, one-word `cstring`s. The accessors below only cast (the original's
// transmutes are unchecked); dereferences stay at their call sites in unsafe
// blocks. Allocations go to the process allocator and are booked on the
// rollback list with their (size, align), which `release_rollback` frees on
// decode failure; on success the caller owns each block and frees it with the
// same layout.

use std::rc::Rc;

use crate::alias::{
    backing_type_kind, type_info_base, Platform_Endianness, Raw_Dynamic_Array, Raw_Map, Raw_Slice,
    Type_Info, Type_Info_Variant, Type_Kind,
};
use crate::encode::store_bits;
use crate::varint::{alloc_bytes_block, clone_string_block, DEFAULT_ALIGNMENT};
use crate::wire::type_kind_name;
use crate::{Error, Wire_Kind};

// A decoded value is written through a raw pointer, and this compiler will not
// parse a dereference of a cast pointer (`transmute(^T)(ptr)^`). These typed
// accessors are the supported way in, and naming them also documents what the
// destination is expected to be at each site.
pub(crate) fn as_bool(data: *mut u8) -> *mut u8 {
    // [port] the original's `transmute(^u8)(data)`; the byte cast is the identity.
    data
}

// as_string casts a destination to a `string`, which is a `{data, len}` pair.
pub(crate) fn as_string(data: *mut u8) -> *mut String_Header {
    data as *mut String_Header
}

// as_cstring casts a destination to a `cstring`. A `cstring` is *not* a `string`
// in this compiler: it is a bare pointer to a NUL terminated block, so it has to
// be read and written as a pointer rather than through a `string` header.
pub(crate) fn as_cstring(data: *mut u8) -> *mut *mut u8 {
    data as *mut *mut u8
}

// as_bytes casts a destination to a slice header.
pub(crate) fn as_bytes(data: *mut u8) -> *mut Raw_Slice {
    data as *mut Raw_Slice
}

// as_pointer casts a destination to a pointer slot.
pub(crate) fn as_pointer(data: *mut u8) -> *mut *mut u8 {
    data as *mut *mut u8
}

// as_map casts a destination to a map header.
pub(crate) fn as_map(data: *mut u8) -> *mut Raw_Map {
    data as *mut Raw_Map
}

// copy_bytes copies a byte run. `copy_slice` is polymorphic and will not take a
// `[^]u8` destination, which is all a raw pointer can be cast to here, so the
// copy is written out.
// [port] the original takes a byte-slice destination; the Rust form takes the raw
// destination the block allocation produced, which is all this side has.
pub(crate) fn copy_bytes(dst: *mut u8, src: &[u8]) {
    for index in 0..src.len() {
        unsafe { dst.add(index).write(src[index]) };
    }
}

// first_element is the address of a run's first element, or nil for an empty
// run. An empty allocation has no element to take the address of, and a nil
// pointer with a zero length is a valid empty slice, so this is what an empty
// decode stores.
// [port] the original's is generic over any slice; every caller passes the decoded byte
// run, so the port takes its two-word header directly. `&run[0]` is `run.data`
// when `run.len > 0`, and nil stores an empty run exactly.
pub(crate) fn first_element(run: Raw_Slice) -> *mut u8 {
    if run.len == 0 {
        return std::ptr::null_mut();
    }
    run.data
}

// element_alignment is the alignment a run's elements are allocated with. A
// stripped runtime type can report zero, which the runtime's allocators reject
// as not a power of two, so a degenerate answer falls back to the weakest one.
pub(crate) fn element_alignment(info: Option<&Type_Info>) -> isize {
    match info {
        None => 1,
        Some(info) if info.align <= 0 => 1,
        Some(info) => info.align,
    }
}

// as_dynamic_array casts a destination to a dynamic array's inline header. A
// slice and a dynamic array are not interchangeable: a slice is two words and
// its capacity and allocator live in a prefix inside the allocation, while a
// dynamic array carries all four words inline. `delete` on either reads the
// layout it expects, so a decode must build the shape it is writing.
pub(crate) fn as_dynamic_array(header: *mut u8) -> *mut Raw_Dynamic_Array {
    header as *mut Raw_Dynamic_Array
}

// slice_storage is the element storage a slice header points at. The header
// itself is opaque, so it is read through the runtime's own shape.
pub(crate) fn slice_storage(header: *mut u8) -> *mut u8 {
    let raw = unsafe { as_bytes(header).read() };
    raw.data
}

// cstring_length reports what the builtin `len(cstring)` reads: the scan to the
// NUL terminator. [port] the original's `string(cstring)` conversion reads the same
// bytes; nothing in the Rust port can call the builtin, so the scan is spelled.
pub(crate) fn cstring_length(ptr: *const u8) -> isize {
    let mut length: isize = 0;
    unsafe {
        while *ptr.wrapping_add(length as usize) != 0 {
            length += 1;
        }
    }
    length
}

// String_Header mirrors a `string`'s own representation, which is what makes a
// cast to it exact. This compiler rejects `[]u8(s)` outright, and `transmute`
// needs both sides to be the same size, so a `string` (two words) cannot be cast
// straight to a `[]u8` (four).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct String_Header {
    pub data: *mut u8,
    pub len: isize,
}

// slice_from_parts builds a slice over memory this package allocated. A slice
// compound literal is not available here -- `[]u8{...}` is parsed as an array
// literal -- so the slice is taken by indexing a many-pointer instead.
// [port] the lifetime is the caller's borrow window, and a zero-length view is
// the empty slice (the original's nil many-pointer with length 0); a caller must keep
// `data` valid for the borrow, the obligation the original's unchecked cast carries.
pub(crate) fn slice_from_parts<'a>(data: *const u8, length: isize) -> &'a [u8] {
    if length <= 0 {
        return &[];
    }
    unsafe { std::slice::from_raw_parts(data, length as usize) }
}

// as_raw_bytes is a *borrowed* view of a string's bytes, valid exactly as long
// as the string. It exists for the writer, which copies what it is given; do not
// `delete` the result.
// [port] the original mirrors the string's own `{data, len}` header to get the view;
// `as_bytes` is that borrow.
pub(crate) fn as_raw_bytes(value: &str) -> &[u8] {
    value.as_bytes()
}

// bytes_of exposes a `Bytes_Value`'s backing slice. `[]u8(value)` is not accepted
// by this compiler, but a `distinct` type and its base type are the same size and
// layout, so a `transmute` is exact.
// [port] a decoded `Bytes_Value` is a `Vec<u8>`, whose slice form *is* its
// backing storage, so the transmute is a no-op here as well.
pub(crate) fn bytes_of(value: &[u8]) -> &[u8] {
    value
}

// allocate_pointee allocates zeroed storage for one pointee and returns it as a
// raw destination, so a pointer can be decoded without the destination type ever
// being named. The memory is zeroed rather than left uninitialized so a nested
// decode that fails partway cannot expose garbage through the destination.
// [port] the original returns `(data, err)` with the allocator's error; Rust allocation
// aborts on failure, and `alloc_zeroed` is the original body's explicit zero loop.
// A zero-size pointee type has no block for `&bytes[0]` here either (the original would
// bounds-panic indexing the empty block), so the port answers nil. The rollback
// list frees the block through its recorded layout on decode failure; on
// success the caller owns it.
pub(crate) fn allocate_pointee(info: &Rc<Type_Info>) -> *mut u8 {
    let base = type_info_base(info);
    let layout = std::alloc::Layout::from_size_align(base.size as usize, base.align as usize)
        .expect("pointee layout");
    if layout.size() == 0 {
        return std::ptr::null_mut();
    }
    unsafe { std::alloc::alloc_zeroed(layout) }
}

// mismatch is the error reported when a transmitted value has no representation
// at the destination, naming both sides so the mismatch is obvious from a log
// line.
pub(crate) fn mismatch(wire: Wire_Kind, info: &Rc<Type_Info>) -> Error {
    Error::Type_Mismatch_Error {
        wire,
        dest: type_kind_name(info),
    }
}

// destination_is reports whether the destination's runtime type is one of the
// given kinds, ignoring any `Named` layer. It is how a decoder checks that a
// wire kind has a legal home before writing through a raw pointer.
// [port] the original's `..reflect.Type_Kind` variadic is a slice here; the `info == nil`
// guard carries over as the `Option`.
pub(crate) fn destination_is(info: Option<&Rc<Type_Info>>, kinds: &[Type_Kind]) -> bool {
    let info = match info {
        None => return false,
        Some(info) => info,
    };
    let kind = backing_type_kind(info);
    for candidate in kinds {
        if kind == *candidate {
            return true;
        }
    }
    false
}

// destination_byte_order reports whether a destination integer or float type
// stores its bytes most significant first. Values arrive from the wire already
// in host order, so they are re-encoded in the destination's order, which is
// what makes a round trip into a `_be` type byte-exact.
pub(crate) fn destination_byte_order(info: &Rc<Type_Info>) -> bool {
    match &type_info_base(info).variant {
        Type_Info_Variant::Integer(meta) => meta.endianness == Platform_Endianness::Big,
        Type_Info_Variant::Float(meta) => meta.endianness == Platform_Endianness::Big,
        _ => false,
    }
}

// store_bool writes a decoded boolean at the destination.
pub(crate) fn store_bool(data: *mut u8, info: &Rc<Type_Info>, value: bool) -> Result<(), Error> {
    if !destination_is(Some(info), &[Type_Kind::Boolean]) {
        return Err(mismatch(Wire_Kind::Bool, info));
    }
    let at = as_bool(data);
    unsafe { at.write(if value { 1 } else { 0 }) };
    Ok(())
}

// store_integer writes a decoded integer at the destination, narrowing it to the
// destination's width first. This is the only place a narrow the original type is
// protected from a wider value on the wire.
pub(crate) fn store_integer(
    data: *mut u8,
    info: &Rc<Type_Info>,
    value: u64,
    signed: bool,
) -> Result<(), Error> {
    // A `rawptr` travels as the address it holds: the builder describes it as a
    // 64 bit integer, because the compiler describes nothing about its target.
    // Accepting it here rather than in the wire switch keeps the pairing of
    // "one description, one destination shape" in the place that knows both.
    if let Type_Info_Variant::Pointer(raw) = &info.variant {
        if raw.elem.is_none() {
            if signed {
                return Err(Error::Out_Of_Range_Error {
                    message: format!("signed value {} cannot be an address", value),
                });
            }
            let at = as_pointer(data);
            unsafe { at.write(value as usize as *mut u8) };
            return Ok(());
        }
    }
    if !destination_is(
        Some(info),
        &[
            Type_Kind::Integer,
            Type_Kind::Rune,
            Type_Kind::Enum,
            Type_Kind::Bit_Set,
        ],
    ) {
        return Err(mismatch(Wire_Kind::Int, info));
    }
    let target = type_info_base(info);
    let bits = crate::wire::width_bits(target);

    // The destination may be narrower than the value, so the value is
    // interpreted with the destination's signedness and then reduced to its
    // width. Reducing silently is deliberate for a sign extension and an error
    // for a truncated magnitude: one is what the caller meant, the other is a
    // value that cannot be represented.
    if signed {
        let narrow = value as i64;
        if bits < 64 {
            // A round trip through the destination's width detects a value that
            // did not fit, and confirms one that did.
            // [port] the original's shifts wrap; `wrapping_shl` keeps that exact.
            let shift = (64 - bits) as u32;
            if (narrow.wrapping_shl(shift) >> shift) != narrow {
                return Err(Error::Out_Of_Range_Error {
                    message: format!("value {} does not fit in {} signed bits", value, bits),
                });
            }
        }
        store_bits(
            data,
            target.size,
            destination_byte_order(target),
            narrow as u128,
        );
        return Ok(());
    }

    if bits < 64 && (value >> bits as u64) != 0 {
        return Err(Error::Out_Of_Range_Error {
            message: format!("value {} does not fit in {} unsigned bits", value, bits),
        });
    }
    store_bits(
        data,
        target.size,
        destination_byte_order(target),
        value as u128,
    );
    Ok(())
}

// store_scalar writes a value of a known bit width straight into the
// destination's bytes. It is used for floats, for 128 bit integers, and for the
// components of a complex number or quaternion.
// [port] the original also guards `info == nil`; a Rust reference type cannot be nil at
// the call sites that reach here.
pub(crate) fn store_scalar(
    data: *mut u8,
    info: &Rc<Type_Info>,
    value: u128,
    n: isize,
) -> Result<(), Error> {
    if info.size != n {
        return Err(mismatch(Wire_Kind::Float, info));
    }
    store_bits(data, n, destination_byte_order(info), value);
    Ok(())
}

// store_string writes a decoded string at the destination, which may be a
// `string` or a `cstring`. Both layouts are a pointer and a length, but a
// `cstring` also has to be NUL terminated, so its bytes are copied into a buffer
// one byte longer than the transmitted length. The caller owns either buffer, and
// the test suite releases it with the same `delete` that releases a `string`.
//
// [port] the allocator parameter is gone: the non-`cstring` block is
// `clone_string_block` with `alloc_bytes`' default alignment, the `cstring`
// block is aligned to 1 exactly as the original requests, and both are booked on the
// rollback list with their (size, align). The value is the raw transmitted
// bytes, so the copy stays byte-exact even for non-UTF-8 text (the original
// parameter type `string` is the same byte sequence).
pub(crate) fn store_string(
    data: *mut u8,
    info: &Rc<Type_Info>,
    value: &[u8],
    rollback: &mut Vec<crate::api::Alloc_Record>,
) -> Result<(), Error> {
    let base = type_info_base(info);
    let meta = match &base.variant {
        Type_Info_Variant::String(meta) => meta,
        _ => return Err(mismatch(Wire_Kind::String, info)),
    };
    if !meta.is_cstring {
        // [port] the original's `clone_string` + `record_list_alloc(string_data(own), ..)`;
        // the two-word header the destination receives is what `text^ = own` writes.
        let own = clone_string_block(value);
        crate::api::record_list_alloc(rollback, own, value.len(), DEFAULT_ALIGNMENT);
        let text = as_string(data);
        unsafe {
            text.write(String_Header {
                data: own,
                len: value.len() as isize,
            })
        };
        return Ok(());
    }
    let block = alloc_bytes_block(value.len() + 1, 1);
    crate::api::record_list_alloc(rollback, block, value.len() + 1, 1);
    copy_bytes(block, value);
    unsafe { block.wrapping_add(value.len()).write(0) };
    let at = as_cstring(data);
    unsafe { at.write(block) };
    Ok(())
}

// store_bytes writes a decoded byte run at the destination, which must be a
// slice or dynamic array of byte-sized elements.
// [port] the original's `value: []u8` is the two-word header the decoder's clone
// produced, so the port passes the same two words as a `Raw_Slice` and
// `at^ = value` is a verbatim header copy — a nil-data empty blob stays nil.
// The rollback parameter is carried for signature parity but unused here,
// exactly as in the original body.
pub(crate) fn store_bytes(
    data: *mut u8,
    info: &Rc<Type_Info>,
    value: Raw_Slice,
    _rollback: &mut Vec<crate::api::Alloc_Record>,
) -> Result<(), Error> {
    let base = type_info_base(info);
    match &base.variant {
        Type_Info_Variant::Slice(meta) => {
            if meta.elem_size != 1 {
                return Err(mismatch(Wire_Kind::Bytes, info));
            }
            let at = as_bytes(data);
            unsafe { at.write(value) };
            return Ok(());
        }
        Type_Info_Variant::Dynamic_Array(meta) => {
            if meta.elem_size != 1 {
                return Err(mismatch(Wire_Kind::Bytes, info));
            }
            // The bytes are handed to the destination rather than copied: the block is
            // already the right size, and the header records the allocator that
            // produced it, so a `delete` on the destination frees exactly this memory.
            // [port] the allocator word is written zero (see `Raw_Dynamic_Array`);
            // the rollback record, not a header word, is what frees the block, and
            // the caller frees it with the recorded layout on success.
            let array = as_dynamic_array(data);
            unsafe {
                array.write(Raw_Dynamic_Array {
                    data: first_element(value),
                    len: value.len,
                    cap: value.len,
                    allocator: 0,
                })
            };
            return Ok(());
        }
        _ => {}
    }
    Err(mismatch(Wire_Kind::Bytes, info))
}
