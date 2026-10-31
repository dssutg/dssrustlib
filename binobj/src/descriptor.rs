// [port] descriptor.rs — the exact wire field order for type
// descriptors. All of its procs are `@(private)` in the original (package scope), so
// they are `pub(crate)` here; `write_table`/`read_table` are the api layer's
// entry points.

use crate::varint::{
    put_bool, put_raw, put_uvarint, read_bool, read_count, read_string, read_uvarint,
};
use crate::wire::count;
use crate::{
    Error, Options, Reader, Type_Table, Wire_Field, Wire_Kind, Wire_Type, Writer, MAX_COUNT,
    WIRE_KIND_MAX,
};

// write_table appends the descriptors in [from, count) to w. Only the
// descriptors a stream has not sent yet are written, which is what makes a
// multi-message stream pay the descriptor cost once per type it repeats.
pub(crate) fn write_table(w: &mut Writer, t: &Type_Table, from: isize) {
    put_uvarint(w, (count(t) - from) as u64);
    for description in &t.types[from as usize..] {
        write_description(w, description);
    }
}

// write_description appends one type description. The field order is the
// order documented in SPEC.md and must not be reordered without a FORMAT_VERSION
// bump.
pub(crate) fn write_description(w: &mut Writer, description: &Wire_Type) {
    put_uvarint(w, description.kind as u64);
    // [port] a partial switch over the kind enum is exhaustive over this
    // enum, so the Rust match covers every variant.
    match description.kind {
        Wire_Kind::Bool | Wire_Kind::Bytes => {
            // No payload.
        }

        Wire_Kind::Int | Wire_Kind::Float | Wire_Kind::Complex | Wire_Kind::Quaternion => {
            put_uvarint(w, description.size_bits as u64);
            put_bool(w, description.signed);
            put_bool(w, description.big_endian);
        }

        Wire_Kind::String => {
            put_bool(w, description.is_cstring);
        }

        Wire_Kind::Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            put_uvarint(w, description.count as u64);
            put_uvarint(w, description.elem as u64);
        }

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Pointer => {
            put_uvarint(w, description.elem as u64);
        }

        Wire_Kind::Bit_Set => {
            // A bit set is an integer on the wire, so it carries the width the
            // integer cases carry: a bit set whose enumerators reach bit 9 is two
            // bytes wide, and that is not derivable from the element enum alone.
            put_uvarint(w, description.size_bits as u64);
            put_uvarint(w, description.elem as u64);
        }

        Wire_Kind::Map => {
            put_uvarint(w, description.key as u64);
            put_uvarint(w, description.val as u64);
        }

        Wire_Kind::Struct => {
            put_uvarint(w, description.fields.len() as u64);
            for field in &description.fields {
                put_uvarint(w, field.name.len() as u64);
                put_raw(w, field.name.as_bytes());
                put_uvarint(w, field.r#type as u64);
            }
        }

        Wire_Kind::Variant => {
            put_uvarint(w, description.count as u64);
            put_bool(w, description.no_nil);
            for variant in &description.variants {
                put_uvarint(w, *variant as u64);
            }
        }

        Wire_Kind::Enum => {
            // The backing integer is transmitted in full, so the enum's own id is
            // redundant: it is `elem`, and a decoder that needs the shape reads the
            // description it points at.
            put_uvarint(w, description.elem as u64);
        }

        Wire_Kind::Invalid => {
            // An `Invalid` kind never reaches the wire; a stream that contains one
            // was produced by a broken encoder.
            put_uvarint(w, 0);
        }
    }
}

// read_table reads `count` descriptors, the first of which is the message's
// first new type. It returns the index at which the new descriptors start, so
// a later message can extend the same table.
pub(crate) fn read_table(
    r: &mut Reader,
    t: &mut Type_Table,
    options: Options,
) -> Result<isize, Error> {
    let new_count = read_count(r, 1)?;
    let offset = count(t);
    for _ in 0..new_count {
        let description = read_description(r, options)?;
        t.types.push(description);
        // [port] the original appends a nil runtime record for decode-side rows; the
        // `Option` stands in for that nil.
        t.infos.push(None);
    }
    Ok(offset)
}

// read_description reads one type description. The table pointer is passed in
// even though descriptions do not register anything: a well-formed stream never
// needs it, and an `Invalid` kind is rejected here rather than becoming an
// index into a table that is still being built.
//
// [port] the original uses the table parameter only to reach `t.allocator` for
// struct-field names; a Rust `String` owns the copy, so the parameter is gone.
pub(crate) fn read_description(r: &mut Reader, _options: Options) -> Result<Wire_Type, Error> {
    let raw_kind = read_uvarint(r)?;
    if raw_kind > u64::from(WIRE_KIND_MAX) {
        return Err(Error::Invalid_Format_Error);
    }
    // [port] the original casts the already-bounded raw value (`Wire_Kind(raw_kind)`);
    // `from_code` is that cast spelled out for safe Rust.
    let kind = Wire_Kind::from_code(raw_kind as u8);
    let mut description = Wire_Type {
        kind,
        ..Default::default()
    };

    match kind {
        Wire_Kind::Bool | Wire_Kind::Bytes => {
            // No payload.
        }

        Wire_Kind::Int | Wire_Kind::Float | Wire_Kind::Complex | Wire_Kind::Quaternion => {
            // A width is a scalar, not a count, so it must not be validated against
            // the bytes left in the stream: `read_count` would reject a legal 64-bit
            // width in a stream with fewer than 64 bytes still to read.
            let raw_width = read_uvarint(r)?;
            let size_bits = raw_width as isize;
            if !valid_width(kind, size_bits) {
                return Err(Error::Invalid_Format_Error);
            }
            description.size_bits = size_bits;
            description.signed = read_bool(r)?;
            description.big_endian = read_bool(r)?;
        }

        Wire_Kind::String => {
            description.is_cstring = read_bool(r)?;
        }

        Wire_Kind::Array | Wire_Kind::Fixed_Capacity_Dynamic_Array => {
            description.count = read_count(r, 1)?;
            description.elem = read_id(r)?;
        }

        Wire_Kind::Slice | Wire_Kind::Dynamic_Array | Wire_Kind::Pointer => {
            description.elem = read_id(r)?;
        }

        Wire_Kind::Bit_Set => {
            let raw_bits = read_uvarint(r)?;
            if !valid_width(kind, raw_bits as isize) {
                return Err(Error::Invalid_Format_Error);
            }
            description.size_bits = raw_bits as isize;
            description.elem = read_id(r)?;
        }

        Wire_Kind::Map => {
            description.key = read_id(r)?;
            description.val = read_id(r)?;
        }

        Wire_Kind::Struct => {
            let field_count = read_count(r, 1)?;
            // [port] the original reads the name with the reader's own allocator
            // (`read_string(r, r.allocator)`); the `String` owns an equivalent
            // copy. The original's explicit error-path releases — `release_fields`
            // for the list and `delete(name)` for the in-flight name — are the
            // local's drop on `?` here.
            let mut fields: Vec<Wire_Field> = Vec::with_capacity(field_count as usize);
            for _ in 0..field_count {
                let name = read_string(r)?;
                let field_type = read_id(r)?;
                fields.push(Wire_Field {
                    name,
                    r#type: field_type,
                });
            }
            description.fields = fields;
        }

        Wire_Kind::Variant => {
            description.count = read_count(r, 1)?;
            description.no_nil = read_bool(r)?;
            // [port] the original deletes the list on a variant error; the local `Vec`
            // drops on `?` here.
            let mut variants: Vec<isize> = Vec::with_capacity(description.count as usize);
            for _ in 0..description.count {
                variants.push(read_id(r)?);
            }
            description.variants = variants;
        }

        Wire_Kind::Enum => {
            description.elem = read_id(r)?;
            // The backing description may already be in the table, but it may also
            // be a later id, so the shape is resolved when the value is decoded.
        }

        Wire_Kind::Invalid => {
            return Err(Error::Invalid_Format_Error);
        }
    }
    Ok(description)
}

// read_id reads a type id, checking only that it is a non-negative varint.
// Whether the id exists is answered by `Type_Table.get`, at the point of use,
// because a forward reference is legal during a message.
//
// [port] the original body checks the *named result* `err` instead of the
// `read_uvarint` error `raw_err`, so an error there is swallowed and the id
// reads as 0 (`if err != nil` tests the always-nil named return — evidently a
// typo for `raw_err`). This port checks the actual error: a truncated stream
// fails here rather than yielding a bogus id 0. Flagged in case the next phase
// depends on the swallowed error.
pub(crate) fn read_id(r: &mut Reader) -> Result<isize, Error> {
    let raw = read_uvarint(r)?;
    if raw > MAX_COUNT as u64 {
        return Err(Error::Invalid_Format_Error);
    }
    Ok(raw as isize)
}

// valid_width rejects a component width no the original type could have produced, so a
// corrupt descriptor cannot provoke an absurd allocation later.
pub(crate) fn valid_width(kind: Wire_Kind, bits: isize) -> bool {
    match kind {
        Wire_Kind::Int | Wire_Kind::Bit_Set => return bits > 0 && bits <= 128,
        Wire_Kind::Float => return bits == 16 || bits == 32 || bits == 64,
        Wire_Kind::Complex | Wire_Kind::Quaternion => {
            return bits == 16 || bits == 32 || bits == 64
        }
        _ => {}
    }
    true
}
