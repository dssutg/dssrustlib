// [port] encode.rs — the encode driver. The original's `encode_value` walks a
// live value through raw memory guided by its runtime type info; the Rust port
// walks the same raw memory guided by the mirrored records (alias.rs), with the
// *descriptor* (`Wire_Type` from the table) still deciding the wire shape. That
// is "reflection-driven walking → descriptor-driven walking": the original's walk reads
// compiler-produced records and struct offsets the compiler filled in, the Rust
// walk reads the caller-supplied mirrors of the same records, and both switch
// on description.kind.
//
// The memory contract is the one store.rs states: sources are raw memory laid
// out as the mirrored `runtime` records describe. unsafe appears at the
// dereference sites exactly where the original's unchecked casts sit. One deliberate
// exception to read-only access: put_float reverses a `_be` float's bytes in
// place, which the original does too (its own callers pass a local copy).
//
// The raw map walk uses the `dynamic_map_internal`
// internals mirrored at the bottom of this file; the original's cell infos come from
// compiler intrinsics over the original typeids, so a Rust caller supplies the
// `Map_Info` cells its emulated map was built with.

use std::rc::Rc;

use crate::alias::{
    get_union_variant_raw_tag, type_info_base, Map_Cell_Info, Map_Hash, Map_Info, Raw_Map,
    Type_Info, Type_Info_Variant,
};
use crate::store::{
    as_bool, as_bytes, as_cstring, as_map, as_pointer, as_string, cstring_length, mismatch,
    slice_from_parts, slice_storage,
};
use crate::varint::{put_bool, put_raw, put_svarint, put_uvarint};
use crate::wire::get;
use crate::{Error, Options, Wire_Kind, Writer};

// MAX_ZERO_DEPTH bounds the recursion of `is_zero`. A value that deep is
// pathological, and reporting it as non-zero is the safe answer: the field is
// then transmitted rather than skipped.
pub(crate) const MAX_ZERO_DEPTH: isize = 64;

// encode_value appends the encoding of one value to w. `id` is the value's wire
// type id, which is also how nested references resolve, and `info` is the
// value's own runtime type, which is needed where a description cannot carry
// the answer: a union's tag comes from the union type, not from a list of
// variants, and a struct's field offsets come from the struct type.
// [port] the original threads a live `^Wire_Type` from the table; the port clones the
// description at entry. The table cannot grow while a value encodes -- the
// register cascades (build_struct/build_union and friends) have already run by
// the time encode_value sees the id -- so the copy is behaviorally the pointer.
pub(crate) fn encode_value(
    w: &mut Writer,
    t: &mut crate::wire::Type_Table,
    id: isize,
    info: &Rc<Type_Info>,
    data: *mut u8,
    options: Options,
) -> Result<(), Error> {
    let description = get(t, id)?.clone();
    match description.kind {
        Wire_Kind::Bool => {
            put_bool(w, unsafe { as_bool(data).read() } != 0);
            Ok(())
        }

        Wire_Kind::Int => {
            put_integer(
                w,
                data,
                (description.size_bits + 7) / 8,
                description.signed,
                description.big_endian,
            );
            Ok(())
        }

        Wire_Kind::Enum => {
            // The value occupies exactly the backing integer's width.
            put_integer(
                w,
                data,
                (description.size_bits + 7) / 8,
                description.signed,
                description.big_endian,
            );
            Ok(())
        }

        Wire_Kind::Bit_Set => {
            put_uvarint(
                w,
                load_bits(data, (description.size_bits + 7) / 8, false) as u64,
            );
            Ok(())
        }

        Wire_Kind::Float => {
            put_float(w, data, description.size_bits / 8, description.big_endian);
            Ok(())
        }

        Wire_Kind::Complex | Wire_Kind::Quaternion => {
            // The components are consecutive and all `size_bits` wide, real part
            // first, so the run is copied one component at a time.
            let width = description.size_bits / 8;
            for index in 0..crate::decode::component_count(description.kind) {
                let at = data.wrapping_add((index * width) as usize);
                put_float(w, at, width, description.big_endian);
            }
            Ok(())
        }

        Wire_Kind::String => {
            // The two destination shapes are read differently: a `string` through its
            // header, a `cstring` through the block its pointer addresses. Both
            // describe the same bytes, and borrowing either one copies nothing.
            // [port] the original's `string(cstring)` conversion is the scan to the NUL
            // terminator (`cstring_length`); `as_raw_bytes` on the result is the
            // borrowed view of the same bytes.
            if description.is_cstring {
                let text = unsafe { as_cstring(data).read() };
                let length = cstring_length(text);
                put_uvarint(w, length as u64);
                put_raw(w, slice_from_parts(text, length));
                return Ok(());
            }
            let header = unsafe { as_string(data).read() };
            put_uvarint(w, header.len as u64);
            put_raw(w, slice_from_parts(header.data, header.len));
            Ok(())
        }

        Wire_Kind::Bytes => {
            let blob = unsafe { as_bytes(data).read() };
            put_uvarint(w, blob.len as u64);
            put_raw(w, slice_from_parts(blob.data, blob.len));
            Ok(())
        }

        Wire_Kind::Array => {
            // A fixed array, a matrix and a SIMD vector all arrive here as `.Array`,
            // because they share a run of `count` elements with no padding. Which of
            // the three the destination is only matters for the element size and
            // count, so both come from one helper rather than from a variant
            // assertion that a matrix would fail.
            let (element, element_size, _element_count) = array_shape(info);
            let element = match element {
                None => return Err(mismatch(Wire_Kind::Array, info)),
                Some(element) => element,
            };
            for index in 0..description.count {
                let nested = data.wrapping_add((index * element_size) as usize);
                encode_value(w, t, description.elem, &element, nested, options)?;
            }
            Ok(())
        }

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            // All three have the same memory layout: a header followed by `length`
            // elements. A fixed capacity array's capacity is part of its type
            // rather than its value, so it is not transmitted.
            let count = unsafe { as_bytes(data).read() }.len;
            put_uvarint(w, count as u64);
            if count == 0 {
                return Ok(());
            }
            let (nested_info, nested_size) = sequence_element(info);
            // The elements are not at `data`: that is the header, which holds the
            // pointer the elements are actually behind.
            let storage = slice_storage(data);
            for index in 0..count {
                let at = storage.wrapping_add((index * nested_size) as usize);
                let nested_info = nested_info
                    .as_ref()
                    .expect("the original nil-derefs an unmatched sequence element type here");
                encode_value(w, t, description.elem, nested_info, at, options)?;
            }
            Ok(())
        }

        Wire_Kind::Map => encode_map(w, t, &description, info, data, options),

        Wire_Kind::Struct => encode_struct(w, t, &description, info, data, options),

        Wire_Kind::Pointer => {
            let pointee = unsafe { as_pointer(data).read() };
            if pointee.is_null() {
                put_bool(w, false);
                return Ok(());
            }
            put_bool(w, true);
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
            encode_value(w, t, description.elem, &pointee_info, pointee, options)
        }

        Wire_Kind::Variant => encode_variant(w, t, &description, info, data, options),

        Wire_Kind::Invalid => Err(Error::Invalid_Format_Error),
    }
    // A trailing `Invalid_Format_Error` return would sit after the partial
    // switch; the Rust match is exhaustive over the kind, so the unreachable
    // arm is gone.
}

// sequence_element returns the element type and element size of a slice-shaped
// runtime type. Dynamic arrays have a different record than slices but the same
// memory layout, so both go through here.
// array_shape reports the element type, element size and element count of a
// destination that holds a flat run of elements. A matrix is row-major with no
// padding, so it reports `row_count * column_count` elements; that is the same
// run of values a fixed array of that length would hold.
// [port] the original returns borrowed a type-info pointers; the mirror hands back `Rc`s of
// the same records, which cheaply preserve the identity the table keys on.
pub(crate) fn array_shape(container: &Rc<Type_Info>) -> (Option<Rc<Type_Info>>, isize, isize) {
    match &type_info_base(container).variant {
        Type_Info_Variant::Array(record) => (
            Some(type_info_base(&record.elem).clone()),
            record.elem_size,
            record.count,
        ),
        Type_Info_Variant::Matrix(record) => (
            Some(type_info_base(&record.elem).clone()),
            record.elem_size,
            record.row_count * record.column_count,
        ),
        Type_Info_Variant::Simd_Vector(record) => (
            Some(type_info_base(&record.elem).clone()),
            record.elem_size,
            record.count,
        ),
        _ => (None, 0, 0),
    }
}

pub(crate) fn sequence_element(container: &Rc<Type_Info>) -> (Option<Rc<Type_Info>>, isize) {
    match &type_info_base(container).variant {
        Type_Info_Variant::Slice(record) => {
            (Some(type_info_base(&record.elem).clone()), record.elem_size)
        }
        Type_Info_Variant::Dynamic_Array(record) => {
            (Some(type_info_base(&record.elem).clone()), record.elem_size)
        }
        Type_Info_Variant::Fixed_Capacity_Dynamic_Array(record) => {
            (Some(type_info_base(&record.elem).clone()), record.elem_size)
        }
        _ => (None, 1),
    }
}

// encode_map appends a map as an entry count followed by key/value pairs. The
// order is whatever the map's internal layout happens to be, so a decoded map
// is equal to the original but not necessarily laid out identically.
// [port] the original walks the raw map with `runtime.map_*` internals and asserts
// `record.map_info` off the type; the mirrored helpers are below, and the
// Rust caller supplies the cells its emulated map was built with.
pub(crate) fn encode_map(
    w: &mut Writer,
    t: &mut crate::wire::Type_Table,
    description: &crate::Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
    options: Options,
) -> Result<(), Error> {
    let record = match &type_info_base(info).variant {
        Type_Info_Variant::Map(record) => record,
        _ => unreachable!("the original's type assertion would panic here"),
    };
    let cells = record
        .map_info
        .as_ref()
        .expect("the original reads map_info directly off the live type");
    let raw = unsafe { as_map(data).read() };
    let entries = map_len(raw);
    put_uvarint(w, entries as u64);

    // An empty map has no key or value storage to walk, and its runtime record
    // is the only thing there is to report.
    if entries == 0 {
        return Ok(());
    }

    let key_info = type_info_base(&record.key).clone();
    let value_info = type_info_base(&record.value).clone();
    let (keys, values, hashes, _sk, _sv) = map_kvh_data_dynamic(raw, cells);
    let capacity = map_cap(raw);
    for slot in 0..capacity as usize {
        if !map_hash_is_valid(unsafe { *hashes.wrapping_add(slot) }) {
            continue;
        }
        let key_at = map_cell_index_dynamic(keys, &cells.ks, slot);
        let value_at = map_cell_index_dynamic(values, &cells.vs, slot);
        encode_value(w, t, description.key, &key_info, key_at as *mut u8, options)?;
        encode_value(
            w,
            t,
            description.val,
            &value_info,
            value_at as *mut u8,
            options,
        )?;
    }
    Ok(())
}

// encode_struct appends a struct as a field count followed by
// (field index delta, value) pairs. Fields holding the zero value of their type
// are omitted unless `Options.skip_zero_fields` is off, which is what lets a
// reader written against an older struct still find every field it knows about.
// [port] `reflect.type_info_base(info).variant.(Type_Info_Struct)` is an
// asserted cast (a mismatch panics); the Rust match is `unreachable!` at the
// same point. This is where the original reflects field offsets out of the compiler's
// records; the mirrored record carries them the same way.
pub(crate) fn encode_struct(
    w: &mut Writer,
    t: &mut crate::wire::Type_Table,
    description: &crate::Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
    options: Options,
) -> Result<(), Error> {
    let record = match &type_info_base(info).variant {
        Type_Info_Variant::Struct(record) => record,
        _ => unreachable!("the original's type assertion would panic here"),
    };
    let total = record.field_count as isize;

    // Two passes so the field count can precede the body: the first counts the
    // fields that will be transmitted, the second writes them. Counting is the
    // only way to avoid a scratch buffer, and it is cheap next to encoding.
    let mut transmitted: isize = 0;
    if options.skip_zero_fields {
        for field_index in 0..total {
            let at = data.wrapping_add(record.offsets[field_index as usize]);
            if !is_zero(at, &record.types[field_index as usize], 0) {
                transmitted += 1;
            }
        }
    } else {
        transmitted = total;
    }
    put_uvarint(w, transmitted as u64);

    let mut previous: isize = -1;
    for field_index in 0..total {
        if options.skip_zero_fields {
            let at = data.wrapping_add(record.offsets[field_index as usize]);
            if is_zero(at, &record.types[field_index as usize], 0) {
                continue;
            }
        }
        // Deltas, not absolute indexes: a field that was skipped costs nothing,
        // and the first delta is at least 1 so a zero delta is a corrupt stream.
        put_uvarint(w, (field_index - previous) as u64);
        previous = field_index;
        let at = data.wrapping_add(record.offsets[field_index as usize]);
        encode_value(
            w,
            t,
            description.fields[field_index as usize].r#type,
            &record.types[field_index as usize],
            at,
            options,
        )?;
    }
    return Ok(());
}

// encode_variant appends a nil byte and, when the union is not nil, the variant
// index and that variant's value. A union is never treated as zero-skippable:
// the tag is the value.
pub(crate) fn encode_variant(
    w: &mut Writer,
    t: &mut crate::wire::Type_Table,
    description: &crate::Wire_Type,
    info: &Rc<Type_Info>,
    data: *mut u8,
    options: Options,
) -> Result<(), Error> {
    // `info` is the union's own runtime type, so `id` names the right typeid and
    // the tag is read the same way the JSON decoder reads it.
    let raw_tag = get_union_variant_raw_tag(data, info);
    if raw_tag == 0 {
        put_bool(w, true);
        return Ok(());
    }
    put_bool(w, false);
    // A union that can hold nil has its real variants shifted by one.
    let index = raw_tag - if description.no_nil { 0 } else { 1 };
    if index < 0 || index as usize >= description.count as usize {
        return Err(Error::Invalid_Format_Error);
    }
    put_uvarint(w, index as u64);
    let union_meta = match &type_info_base(info).variant {
        Type_Info_Variant::Union(meta) => meta,
        _ => unreachable!("the original's type assertion would panic here"),
    };
    let variant_info = type_info_base(&union_meta.variants[index as usize]).clone();
    encode_value(
        w,
        t,
        description.variants[index as usize],
        &variant_info,
        data,
        options,
    )
}

// load_bits reads n bytes from data as a little-endian (or, when the source type
// was `_be`, big-endian) unsigned integer. Reading byte by byte rather than
// transmuting keeps the read inside the object's bounds for every width, from a
// single byte to a 128 bit integer.
pub(crate) fn load_bits(data: *mut u8, n: isize, big_endian: bool) -> u128 {
    let bytes = data;
    let mut value: u128 = 0;
    if big_endian {
        for index in 0..n {
            value |= (unsafe { *bytes.wrapping_add(index as usize) } as u128)
                << (8 * (n - 1 - index) as u32);
        }
    } else {
        for index in 0..n {
            value |= (unsafe { *bytes.wrapping_add(index as usize) } as u128) << (8 * index as u32);
        }
    }
    value
}

// store_bits is the inverse of `load_bits`, writing value into n bytes at data.
pub(crate) fn store_bits(data: *mut u8, n: isize, big_endian: bool, value: u128) {
    if big_endian {
        for index in 0..n {
            unsafe {
                data.wrapping_add(index as usize)
                    .write((value >> (8 * (n - 1 - index) as u32)) as u8)
            };
        }
    } else {
        for index in 0..n {
            unsafe {
                data.wrapping_add(index as usize)
                    .write((value >> (8 * index as u32)) as u8)
            };
        }
    }
}

// put_integer appends an integer as a varint, sign-extending first when the
// source type is signed. Widths above 64 bits are written as a high then a low
// varint, both unsigned, because a zig-zag 128 bit value is not representable
// as a single 64 bit quantity.
pub(crate) fn put_integer(w: &mut Writer, data: *mut u8, n: isize, signed: bool, big_endian: bool) {
    let value = load_bits(data, n, big_endian);
    if n > 8 {
        put_uvarint(w, (value >> 64) as u64);
        put_uvarint(w, value as u64);
        return;
    }
    if signed && n < 8 {
        // Extend from n bytes, so a negative `i8` does not read as a large
        // positive value.
        let shift = (64 - n * 8) as u32;
        put_svarint(w, ((value << shift) as u64 as i64) >> shift);
        return;
    }
    if signed {
        put_svarint(w, value as u64 as i64);
        return;
    }
    put_uvarint(w, value as u64);
}

// put_float appends the raw bits of a float, normalized to little-endian.
// [port] the original borrows `data[:n]` and reverses in place -- the caller's memory
// changes, which its own callers absorb by passing a local copy
// (`payload := value`); the port performs the same in-place flip.
pub(crate) fn put_float(w: &mut Writer, data: *mut u8, n: isize, big_endian: bool) {
    let bytes = unsafe { std::slice::from_raw_parts_mut(data, n as usize) };
    if !big_endian {
        put_raw(w, bytes);
        return;
    }
    // Reverse the byte order in place, one byte at a time, rather than trying to
    // transmute a differently sized integer.
    for low in 0..n / 2 {
        let flipped = bytes[low as usize];
        bytes[low as usize] = bytes[(n - 1 - low) as usize];
        bytes[(n - 1 - low) as usize] = flipped;
    }
    if n % 2 == 1 {
        let middle = (n / 2) as usize;
        let byte = bytes[middle];
        let mut flipped: u8 = 0;
        for bit in 0..8u32 {
            flipped |= ((byte >> bit) & 1) << (7 - bit);
        }
        bytes[middle] = flipped;
    }
    put_raw(w, bytes);
}

// is_pod reports whether a type's value is entirely described by its bytes, so
// that "is it zero" reduces to "are all the bytes zero" and no recursion is
// needed. Types holding a pointer, a length, or a tag are not POD.
pub(crate) fn is_pod(info: &Rc<Type_Info>, depth: isize) -> bool {
    if depth > MAX_ZERO_DEPTH {
        return false;
    }
    let base = type_info_base(info);
    match &base.variant {
        Type_Info_Variant::Boolean(_)
        | Type_Info_Variant::Integer(_)
        | Type_Info_Variant::Rune(_)
        | Type_Info_Variant::Float(_)
        | Type_Info_Variant::Complex(_)
        | Type_Info_Variant::Quaternion(_)
        | Type_Info_Variant::Bit_Set(_) => true,
        Type_Info_Variant::Enum(meta) => is_pod(&meta.base, depth + 1),
        Type_Info_Variant::Array(meta) => is_pod(&meta.elem, depth + 1),
        Type_Info_Variant::Struct(record) => {
            for field_index in 0..record.field_count as isize {
                if !is_pod(&record.types[field_index as usize], depth + 1) {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

// is_zero reports whether a value equals the zero value of its type, which is
// the condition for a struct field to be omitted from the stream.
pub(crate) fn is_zero(data: *mut u8, info: &Rc<Type_Info>, depth: isize) -> bool {
    if depth > MAX_ZERO_DEPTH {
        return false;
    }
    let base = type_info_base(info);

    // The common case, and the only one that needs no type knowledge at all.
    if is_pod(base, depth) {
        let bytes = data as *const u8;
        for index in 0..base.size as usize {
            if unsafe { *bytes.wrapping_add(index) } != 0 {
                return false;
            }
        }
        return true;
    }

    match &base.variant {
        Type_Info_Variant::String(meta) => {
            if meta.is_cstring {
                cstring_length(unsafe { as_cstring(data).read() }) == 0
            } else {
                unsafe { as_string(data).read() }.len == 0
            }
        }
        Type_Info_Variant::Slice(_)
        | Type_Info_Variant::Dynamic_Array(_)
        | Type_Info_Variant::Fixed_Capacity_Dynamic_Array(_) => {
            unsafe { as_bytes(data).read() }.len == 0
        }
        Type_Info_Variant::Map(_) => map_len(unsafe { as_map(data).read() }) == 0,
        Type_Info_Variant::Pointer(_) => unsafe { as_pointer(data).read() }.is_null(),
        Type_Info_Variant::Enum(meta) => is_zero(data, &meta.base, depth + 1),
        Type_Info_Variant::Array(meta) => {
            for index in 0..meta.count {
                let at = data.wrapping_add((index * meta.elem_size) as usize);
                if !is_zero(at, &meta.elem, depth + 1) {
                    return false;
                }
            }
            true
        }
        Type_Info_Variant::Struct(record) => {
            for field_index in 0..record.field_count as isize {
                let at = data.wrapping_add(record.offsets[field_index as usize]);
                if !is_zero(at, &record.types[field_index as usize], depth + 1) {
                    return false;
                }
            }
            true
        }
        Type_Info_Variant::Union(_) => {
            // A union is a value even at "zero": the tag is the value.
            false
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// [port] the the dynamic-map internals `encode_map`
// walks a raw map with, mirrored 1:1 in arithmetic. `map_cell_index_dynamic`'s
// ceil(2^64/n) reciprocal multiplication computes `index / elements_per_cell`;
// Rust spells the same division. A zero-capacity map answers 0 for `map_cap`
// (the data word is nil) exactly as the runtime does.
// ---------------------------------------------------------------------------

// len() for map
pub(crate) fn map_len(m: Raw_Map) -> isize {
    m.len as isize
}

pub(crate) fn map_log2_cap(m: Raw_Map) -> u32 {
    (m.data & (64 - 1)) as u32
}

// cap() for map
// The data uintptr stores the capacity in the lower six bits which gives the
// a maximum value of 2^6-1, or 63. We store the integer log2 of capacity
// since our capacity is always a power of two. We only need 63 bits as the original
// represents length and capacity as a signed integer.
pub(crate) fn map_cap(m: Raw_Map) -> isize {
    if m.data == 0 {
        0
    } else {
        (1usize << map_log2_cap(m)) as isize
    }
}

// Canonicalize the data by removing the tagged capacity stored in the lower six
// bits of the data uintptr.
pub(crate) fn map_data(m: Raw_Map) -> usize {
    m.data & !(64 - 1)
}

pub(crate) fn map_hash_is_valid(hash: Map_Hash) -> bool {
    // The MSB indicates a tombstone
    let tombstone_mask = 1usize << (usize::BITS - 1);
    // The original: `(hash != 0) & (hash & TOMBSTONE_MASK == 0)`
    (hash != 0) & (hash & tombstone_mask == 0)
}

pub(crate) fn map_cell_index_dynamic(base: usize, info: &Map_Cell_Info, index: usize) -> usize {
    // cell_index*size_of_cell + data_index*size_of_type == index*size_of_type + cell_index*padding
    let n = info.elements_per_cell;
    let stride = if n == 1 {
        info.size_of_cell
    } else {
        info.size_of_type
    };
    let padding = info.size_of_cell - n * stride;
    let mut offset = index * stride;
    if padding != 0 {
        let cell_index = index / n;
        offset += cell_index * padding;
    }
    base + offset
}

pub(crate) fn map_kvh_data_dynamic(
    m: Raw_Map,
    info: &Map_Info,
) -> (usize, usize, *const Map_Hash, usize, usize) {
    // [port] `INFO_HS := intrinsics.type_map_cell_info(Map_Hash)` — the hash
    // cell on this host: cache-line sized (64), as many 8-byte words as fit.
    let info_hs = Map_Cell_Info {
        size_of_type: std::mem::size_of::<Map_Hash>(),
        align_of_type: std::mem::align_of::<Map_Hash>(),
        size_of_cell: 64,
        elements_per_cell: 64 / std::mem::size_of::<Map_Hash>(),
    };
    let capacity = 1usize << map_log2_cap(m);
    let ks = map_data(m);
    let vs = map_cell_index_dynamic(ks, &info.ks, capacity); // Skip past ks to get start of vs
    let hs = map_cell_index_dynamic(vs, &info.vs, capacity); // Skip past vs to get start of hs
    let sk = map_cell_index_dynamic(hs, &info_hs, capacity); // Skip past hs to get start of sk
                                                             // Need to skip past two elements in the scratch key space to get to the start
                                                             // of the scratch value space, of which there's only two elements as well.
    let sv = map_cell_index_dynamic(sk, &info.ks, 2);
    let _ = sv;
    (ks, vs, hs as *const Map_Hash, sk, sv)
}
