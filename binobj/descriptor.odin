package binobj

import "core:mem"

// write_table appends the descriptors in [from, count) to w. Only the
// descriptors a stream has not sent yet are written, which is what makes a
// multi-message stream pay the descriptor cost once per type it repeats.
@(private)
write_table :: proc(w: ^Writer, t: ^Type_Table, from: int) {
	put_uvarint(w, u64(count(t) - from))
	for description in t.types[from:] {
		write_description(w, description)
	}
}

// write_description appends one type description. The field order is the
// order documented in SPEC.md and must not be reordered without a FORMAT_VERSION
// bump.
@(private)
write_description :: proc(w: ^Writer, description: Wire_Type) {
	put_uvarint(w, u64(description.kind))
	#partial switch description.kind {
	case .Bool, .Bytes:
	// No payload.

	case .Int, .Float, .Complex, .Quaternion:
		put_uvarint(w, u64(description.size_bits))
		put_bool(w, description.signed)
		put_bool(w, description.big_endian)

	case .String:
		put_bool(w, description.is_cstring)

	case .Array, .Fixed_Capacity_Dynamic_Array:
		put_uvarint(w, u64(description.count))
		put_uvarint(w, u64(description.elem))

	case .Slice, .Dynamic_Array, .Pointer:
		put_uvarint(w, u64(description.elem))

	case .Bit_Set:
		// A bit set is an integer on the wire, so it carries the width the
		// integer cases carry: a bit set whose enumerators reach bit 9 is two
		// bytes wide, and that is not derivable from the element enum alone.
		put_uvarint(w, u64(description.size_bits))
		put_uvarint(w, u64(description.elem))

	case .Map:
		put_uvarint(w, u64(description.key))
		put_uvarint(w, u64(description.val))

	case .Struct:
		put_uvarint(w, u64(len(description.fields)))
		for field in description.fields {
			put_uvarint(w, u64(len(field.name)))
			put_raw(w, transmute([]u8)field.name)
			put_uvarint(w, u64(field.type))
		}

	case .Variant:
		put_uvarint(w, u64(description.count))
		put_bool(w, description.no_nil)
		for variant in description.variants {
			put_uvarint(w, u64(variant))
		}

	case .Enum:
		// The backing integer is transmitted in full, so the enum's own id is
		// redundant: it is `elem`, and a decoder that needs the shape reads the
		// description it points at.
		put_uvarint(w, u64(description.elem))

	case .Invalid:
		// An `Invalid` kind never reaches the wire; a stream that contains one
		// was produced by a broken encoder.
		put_uvarint(w, 0)
	}
}

// read_table reads `count` descriptors, the first of which is the message's
// first new type. It returns the index at which the new descriptors start, so
// a later message can extend the same table.
@(private)
read_table :: proc(r: ^Reader, t: ^Type_Table, options: Options) -> (offset: int, err: Error) {
	new_count, count_err := read_count(r, 1)
	if count_err != nil {
		return 0, count_err
	}
	offset = count(t)
	for _ in 0 ..< new_count {
		description, desc_err := read_description(r, t, options)
		if desc_err != nil {
			return 0, desc_err
		}
		append(&t.types, description)
		append(&t.infos, nil)
	}
	return offset, nil
}

// read_description reads one type description. The table pointer is passed in
// even though descriptions do not register anything: a well-formed stream never
// needs it, and an `Invalid` kind is rejected here rather than becoming an
// index into a table that is still being built.
@(private)
read_description :: proc(
	r: ^Reader,
	t: ^Type_Table,
	options: Options,
) -> (
	description: Wire_Type,
	err: Error,
) {
	raw_kind, kind_err := read_uvarint(r)
	if kind_err != nil {
		return Wire_Type{}, kind_err
	}
	if raw_kind > u64(WIRE_KIND_MAX) {
		return Wire_Type{}, Invalid_Format_Error.Invalid_Format
	}
	kind := Wire_Kind(raw_kind)
	description.kind = kind

	#partial switch kind {
	case .Bool, .Bytes:
	// No payload.

	case .Int, .Float, .Complex, .Quaternion:
		// A width is a scalar, not a count, so it must not be validated against
		// the bytes left in the stream: `read_count` would reject a legal 64-bit
		// width in a stream with fewer than 64 bytes still to read.
		raw_width, bits_err := read_uvarint(r)
		if bits_err != nil {
			return Wire_Type{}, bits_err
		}
		size_bits := int(raw_width)
		if !valid_width(kind, size_bits) {
			return Wire_Type{}, Invalid_Format_Error.Invalid_Format
		}
		description.size_bits = size_bits
		description.signed, err = read_bool(r)
		if err != nil {
			return Wire_Type{}, err
		}
		big_endian, endian_err := read_bool(r)
		if endian_err != nil {
			return Wire_Type{}, endian_err
		}
		description.big_endian = big_endian

	case .String:
		is_cstring, cstring_err := read_bool(r)
		if cstring_err != nil {
			return Wire_Type{}, cstring_err
		}
		description.is_cstring = is_cstring

	case .Array, .Fixed_Capacity_Dynamic_Array:
		description.count, err = read_count(r, 1)
		if err != nil {
			return Wire_Type{}, err
		}
		description.elem, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}

	case .Slice, .Dynamic_Array, .Pointer:
		description.elem, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}

	case .Bit_Set:
		raw_bits, bits_err := read_uvarint(r)
		if bits_err != nil {
			return Wire_Type{}, bits_err
		}
		if !valid_width(.Bit_Set, int(raw_bits)) {
			return Wire_Type{}, Invalid_Format_Error.Invalid_Format
		}
		description.size_bits = int(raw_bits)
		description.elem, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}

	case .Map:
		description.key, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}
		description.val, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}

	case .Struct:
		field_count, field_err := read_count(r, 1)
		if field_err != nil {
			return Wire_Type{}, field_err
		}
		fields := make([dynamic]Wire_Field, 0, field_count, t.allocator)
		for _ in 0 ..< field_count {
			name, name_err := read_string(r, r.allocator)
			if name_err != nil {
				release_fields(fields, t.allocator)
				return Wire_Type{}, name_err
			}
			field_type, type_err := read_id(r)
			if type_err != nil {
				delete(name)
				release_fields(fields, t.allocator)
				return Wire_Type{}, type_err
			}
			append(&fields, Wire_Field{name = name, type = field_type})
		}
		description.fields = fields[:]

	case .Variant:
		description.count, err = read_count(r, 1)
		if err != nil {
			return Wire_Type{}, err
		}
		description.no_nil, err = read_bool(r)
		if err != nil {
			return Wire_Type{}, err
		}
		variants := make([dynamic]int, 0, description.count, t.allocator)
		for _ in 0 ..< description.count {
			variant, variant_err := read_id(r)
			if variant_err != nil {
				delete(variants)
				return Wire_Type{}, variant_err
			}
			append(&variants, variant)
		}
		description.variants = variants[:]

	case .Enum:
		description.elem, err = read_id(r)
		if err != nil {
			return Wire_Type{}, err
		}
	// The backing description may already be in the table, but it may also
	// be a later id, so the shape is resolved when the value is decoded.

	case .Invalid:
		return Wire_Type{}, Invalid_Format_Error.Invalid_Format
	}
	return description, nil
}

// read_id reads a type id, checking only that it is a non-negative varint.
// Whether the id exists is answered by `Type_Table.get`, at the point of use,
// because a forward reference is legal during a message.
@(private)
read_id :: proc(r: ^Reader) -> (id: int, err: Error) {
	raw, raw_err := read_uvarint(r)
	if err != nil {
		return 0, err
	}
	if raw > u64(MAX_COUNT) {
		return 0, Invalid_Format_Error.Invalid_Format
	}
	return int(raw), nil
}

// valid_width rejects a component width no Odin type could have produced, so a
// corrupt descriptor cannot provoke an absurd allocation later.
@(private)
valid_width :: proc(kind: Wire_Kind, bits: int) -> bool {
	#partial switch kind {
	case .Int, .Bit_Set:
		return bits > 0 && bits <= 128
	case .Float:
		return bits == 16 || bits == 32 || bits == 64
	case .Complex, .Quaternion:
		return bits == 16 || bits == 32 || bits == 64
	}
	return true
}
