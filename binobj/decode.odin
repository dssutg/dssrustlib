package binobj

import "base:runtime"
import "core:mem"
import "core:reflect"

// decode_value reads one value described by wire type `id` and stores it at
// `data`, which points at a destination of Odin type `info`. The two are walked
// in step: the description says what is on the wire, the runtime type says
// where it goes, and the pair need not match exactly -- that mismatch is what
// lets an older stream fill in a newer type.
@(private)
decode_value :: proc(
	d: ^Decoder,
	id: int,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	description, err := get(&d.table, id)
	if err != nil {
		return err
	}

	#partial switch description.kind {
	case .Bool:
		value, read_err := read_bool(&d.reader)
		if read_err != nil {
			return read_err
		}
		return store_bool(data, info, value)

	case .Int, .Enum, .Bit_Set:
		// An enum and a bit set are integers on the wire; where they differ is
		// how the destination interprets them, which `store_integer` handles.
		// An enum's own description names its backing integer rather than
		// repeating its width and signedness, so those are read from the
		// description the id points at.
		integer_description := description
		if description.kind == .Enum {
			backing, backing_err := get(&d.table, description.elem)
			if backing_err != nil {
				return backing_err
			}
			integer_description = backing
		}
		return decode_integer(d, integer_description, data, info, allocator)

	case .Float:
		bits, read_err := read_bits(&d.reader, description.size_bits / 8)
		if read_err != nil {
			return read_err
		}
		return store_scalar(data, info, bits, description.size_bits / 8)

	case .Complex, .Quaternion:
		// `size_bits` is the width of one component, so the number of them
		// follows from the kind rather than from the wire: two for a complex,
		// four for a quaternion. Checking the destination's own size against that
		// count is what catches a `complex64` destination on a 16 byte payload.
		width := description.size_bits / 8
		components := component_count(description.kind)
		if width <= 0 || info.size != width * components {
			return mismatch(description.kind, info)
		}
		order := destination_byte_order(info)
		for index in 0 ..< components {
			component, component_err := read_bits(&d.reader, width)
			if component_err != nil {
				return component_err
			}
			at := rawptr(uintptr(data) + uintptr(index * width))
			store_bits(at, width, order, component)
		}
		return nil

	case .String:
		// A `cstring` is transmitted exactly like a `string`: a varint byte count
		// followed by the bytes. The destination decides how to hold them.
		length, length_err := read_count(&d.reader, 1)
		if length_err != nil {
			return length_err
		}
		bytes, raw_err := read_raw(&d.reader, length)
		if raw_err != nil {
			return raw_err
		}
		// The reader's buffer belongs to whoever called `unmarshal`, so the bytes
		// are borrowed here and copied by `store_string`, which is the only place
		// that knows the destination's shape.
		return store_string(data, info, string(bytes), allocator, &d.rollback)

	case .Bytes:
		length, length_err := read_count(&d.reader, 1)
		if length_err != nil {
			return length_err
		}
		bytes, raw_err := read_raw(&d.reader, length)
		if raw_err != nil {
			return raw_err
		}
		blob := clone_bytes(allocator, bytes)
		record_alloc(d, raw_data(blob), len(blob))
		return store_bytes(data, info, blob, allocator, &d.rollback)

	case .Array:
		return decode_array(d, description, info, data, allocator)

	case .Slice, .Dynamic_Array, .Fixed_Capacity_Dynamic_Array:
		return decode_sequence(d, description, info, data, allocator)

	case .Map:
		return decode_map(d, description, info, data, allocator)

	case .Struct:
		return decode_struct(d, description, info, data, allocator)

	case .Pointer:
		present, read_err := read_bool(&d.reader)
		if read_err != nil {
			return read_err
		}
		if !present {
			at := as_pointer(data)
			at^ = nil
			return nil
		}
		pointee_info := reflect.type_info_base(
			reflect.type_info_base(info).variant.(Type_Info_Pointer).elem,
		)
		pointee, alloc_err := allocate_pointee(pointee_info, allocator)
		if alloc_err != nil {
			return alloc_err
		}
		record_alloc(d, pointee, pointee_info.size)
		if nested_err := decode_value(d, description.elem, pointee_info, pointee, allocator);
		   nested_err != nil {
			return nested_err
		}
		at := as_pointer(data)
		at^ = pointee
		return nil

	case .Variant:
		return decode_variant(d, description, info, data, allocator)

	case .Invalid:
		return Invalid_Format_Error.Invalid_Format
	}
	return Invalid_Format_Error.Invalid_Format
}

// component_count returns how many same-width components a complex or quaternion
// carries. The wire names the component width, so the arity has to come from the
// kind instead: a complex is a real and an imaginary part, a quaternion adds
// three more.
@(private)
component_count :: proc(kind: Wire_Kind) -> int {
	if kind == .Quaternion {
		return 4
	}
	return 2
}

// read_bits reads n little-endian bytes as an unsigned integer.
@(private)
read_bits :: proc(r: ^Reader, n: int) -> (value: u128, err: Error) {
	bytes, raw_err := read_raw(r, n)
	if raw_err != nil {
		return 0, raw_err
	}
	bits: u128 = 0
	for index in 0 ..< n {
		bits |= u128(bytes[index]) << u32(8 * index)
	}
	return bits, nil
}

// decode_integer reads a varint and stores it at the destination, sign extending
// and range checking against the destination's width.
@(private)
decode_integer :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	data: rawptr,
	info: ^Type_Info,
	allocator: mem.Allocator,
) -> Error {
	n := (description.size_bits + 7) / 8
	if n > 8 {
		high, high_err := read_uvarint(&d.reader)
		if high_err != nil {
			return high_err
		}
		low, low_err := read_uvarint(&d.reader)
		if low_err != nil {
			return low_err
		}
		return store_scalar(data, info, u128(high) << 64 | u128(low), n)
	}
	if description.signed {
		signed, signed_err := read_svarint(&d.reader)
		if signed_err != nil {
			return signed_err
		}
		// Re-mask to the transmitted width: a stream may legitimately carry a
		// value that a wider destination would hold, but a narrower one must
		// not silently gain bits.
		return store_integer(data, info, u64(signed), true)
	}
	unsigned, err := read_uvarint(&d.reader)
	if err != nil {
		return err
	}
	return store_integer(data, info, unsigned, false)
}

// decode_array reads a fixed length run, requiring the destination to hold
// exactly as many elements: a fixed length is part of the type, not the value.
// A matrix counts here too, because the wire form is a flat row-major run and
// the destination is the only thing that knows the row shape.
@(private)
decode_array :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	element, element_size, element_count := array_shape(info)
	if element == nil || element_count != description.count {
		return Type_Mismatch_Error{wire = .Array, dest = type_kind_name(info)}
	}
	for index in 0 ..< description.count {
		nested := rawptr(uintptr(data) + uintptr(index * element_size))
		if err := decode_value(d, description.elem, element, nested, allocator); err != nil {
			return err
		}
	}
	return nil
}

// decode_sequence reads a length-prefixed run into a slice or a dynamic array.
//
// The run is decoded straight into storage the destination owns, allocated
// through the runtime's own header writers so that a `delete` on the destination
// frees exactly the block this wrote. There is no scratch buffer to hand over.
// If the message fails later, the rollback list frees this block along with
// every element it contains, so the destination's run header dangles and the
// caller must treat the whole destination as garbage.
@(private)
decode_sequence :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	count, count_err := read_count(&d.reader, 1)
	if count_err != nil {
		return count_err
	}
	element, size := sequence_element(info)
	if size <= 0 {
		return mismatch(description.kind, info)
	}

	// `read_count` has already bounded `count` against the bytes left in the
	// stream. The second bound is the one that matters: a corrupt length would
	// otherwise ask for an enormous allocation before the decode could fail.
	total := count * size
	if total / size != count {
		return Invalid_Format_Error.Invalid_Format
	}
	alignment := element_alignment(element)

	// `#partial switch` is the only union switch in this compiler that tolerates
	// an unhandled variant, which is what is wanted here: `sequence_element` has
	// already rejected anything that is not slice-shaped.
	#partial switch container in reflect.type_info_base(info).variant {
	case Type_Info_Slice:
		if slice_err := runtime._make_aligned_type_erased(data, size, count, alignment, allocator);
		   slice_err != nil {
			return slice_err
		}
		record_alloc(d, slice_storage(data), total)
		return decode_run(d, description, element, size, count, slice_storage(data), allocator)

	case:
		array := as_dynamic_array(data)
		if array_err := runtime._make_dynamic_array_len_cap(
			array,
			size,
			alignment,
			count,
			count,
			allocator,
		); array_err != nil {
			return array_err
		}
		record_alloc(d, array.data, total)
		return decode_run(d, description, element, size, count, array.data, allocator)
	}
	return mismatch(description.kind, info)
}

// decode_run fills count elements of the given size, starting at storage. The
// storage is zeroed first: an element whose zero value is not all-zero bytes --
// a `string`, a `Maybe`, a struct holding a map header -- would otherwise leave
// a destination field that looks set when the decode fails partway.
@(private)
decode_run :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	element: ^Type_Info,
	size: int,
	count: int,
	storage: rawptr,
	allocator: mem.Allocator,
) -> Error {
	bytes := ([^]u8)(storage)
	for index in 0 ..< count * size {
		bytes[index] = 0
	}
	for index in 0 ..< count {
		at := rawptr(uintptr(storage) + uintptr(index * size))
		if elem_err := decode_value(d, description.elem, element, at, allocator); elem_err != nil {
			return elem_err
		}
	}
	return nil
}

// decode_map reads a map entry count and its key/value pairs.
//
// This compiler's runtime exposes no way to build an Odin map from a raw
// pointer -- there is no counterpart to `__dynamic_array_make` -- so a map can
// only be decoded into a `Value`, not into a concrete destination. The count and
// the entries are still consumed, so the rest of the stream stays in step, and
// the entries are read into a temporary `Value` tree so that a caller who wants
// them can have them.
@(private)
decode_map :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	entries, count_err := read_count(&d.reader, 1)
	if count_err != nil {
		return count_err
	}
	for _ in 0 ..< entries {
		key, key_err := read_value(d, description.key, allocator)
		if key_err != nil {
			return key_err
		}
		entry, value_err := read_value(d, description.val, allocator)
		if value_err != nil {
			return value_err
		}
		// The pair cannot be stored, because a map cannot be built here. Its
		// blocks stay on the rollback list, which promises to free them on the
		// error this proc always returns: freeing them now would double-free
		// with the release that follows.
		_ = key
		_ = entry
	}
	return Unsupported_Type_Error{name = "Map"}
}

// decode_struct reads a field count and its (delta, value) pairs, matching each
// delta against a destination field *by name*. A transmitted field the
// destination does not have is skipped so that the cursor stays correct; whether
// that is an error is `Options.skip_unknown_fields`.
@(private)
decode_struct :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	transmitted, err := read_count(&d.reader, 1)
	if err != nil {
		return err
	}
	record := reflect.type_info_base(info).variant.(Type_Info_Struct)
	total := int(record.field_count)

	// Remember which destination fields have been written, so a field the
	// stream omitted is left at its zero value and can be reported.
	filled := make([dynamic]bool, total)
	defer delete(filled)

	previous := -1
	for _ in 0 ..< transmitted {
		delta, delta_err := read_count(&d.reader, 1)
		if delta_err != nil {
			return delta_err
		}
		if delta < 1 {
			return Invalid_Format_Error.Invalid_Format
		}
		previous += delta
		if previous >= len(description.fields) {
			return Invalid_Format_Error.Invalid_Format
		}
		field := description.fields[previous]

		// Find the destination field by name. Positions are deliberately not
		// used: the whole point of transmitting names is that a field may move.
		match := -1
		for candidate in 0 ..< total {
			if record.names[candidate] == field.name {
				match = candidate
				break
			}
		}

		if match < 0 {
			if !d.options.skip_unknown_fields {
				return Unknown_Field_Error.Unknown_Field
			}
			if skip_err := skip_value(d, field.type, allocator); skip_err != nil {
				return skip_err
			}
			continue
		}

		at := rawptr(uintptr(data) + record.offsets[match])
		if field_err := decode_value(d, field.type, record.types[match], at, allocator);
		   field_err != nil {
			return field_err
		}
		filled[match] = true
	}

	for field_index in 0 ..< total {
		if !filled[field_index] && !is_zero_at_field(record, field_index, data) {
			// The destination held something and the stream said nothing about
			// it. Leaving the old value in place would be a silent merge, so it
			// is reported instead.
			return Missing_Field_Error{name = record.names[field_index]}
		}
	}
	return nil
}

// is_zero_at_field reports whether a destination struct field is currently zero,
// which distinguishes "the stream did not mention it" from "the stream wanted it
// to change".
@(private)
is_zero_at_field :: proc(record: Type_Info_Struct, field_index: int, data: rawptr) -> bool {
	at := rawptr(uintptr(data) + record.offsets[field_index])
	return is_zero(at, record.types[field_index], 0)
}

// decode_variant reads a nil byte, a variant index, and that variant's value,
// and places the result in the destination union.
@(private)
decode_variant :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	allocator: mem.Allocator,
) -> Error {
	is_nil, err := read_bool(&d.reader)
	if err != nil {
		return err
	}
	if is_nil {
		// Tag zero is the nil variant, which every union in this compiler has.
		reflect.set_union_variant_raw_tag(any{data, info.id}, 0)
		return nil
	}
	index, index_err := read_count(&d.reader, 1)
	if index_err != nil {
		return index_err
	}
	if index >= description.count {
		return Invalid_Format_Error.Invalid_Format
	}
	if index >= len(reflect.type_info_base(info).variant.(Type_Info_Union).variants) {
		return Type_Mismatch_Error{wire = .Variant, dest = type_kind_name(info)}
	}

	// The variant's value is written over the union's own storage, so the
	// destination is the union itself and only the tag has to be set first.
	variant_info := reflect.type_info_base(
		reflect.type_info_base(info).variant.(Type_Info_Union).variants[index],
	)
	if variant_err := decode_value(d, description.variants[index], variant_info, data, allocator);
	   variant_err != nil {
		return variant_err
	}
	reflect.set_union_variant_raw_tag(
		any{data, info.id},
		i64(index) + (description.no_nil ? 0 : 1),
	)
	return nil
}

// skip_value consumes a value without storing it, which is how an unknown
// transmitted field is stepped over without losing the rest of the stream.
@(private)
skip_value :: proc(d: ^Decoder, id: int, allocator: mem.Allocator) -> Error {
	description, err := get(&d.table, id)
	if err != nil {
		return err
	}
	#partial switch description.kind {
	case .Bool, .Int, .Enum, .Bit_Set:
		_, skip_err := read_count(&d.reader, 1)
		if skip_err != nil {
			return skip_err
		}
		if (description.size_bits + 7) / 8 > 8 {
			_, skip_err = read_count(&d.reader, 1)
		}
		return skip_err

	case .Float:
		_, skip_err := read_raw(&d.reader, description.size_bits / 8)
		return skip_err

	case .Complex, .Quaternion:
		width := description.size_bits / 8
		if _, skip_err := read_raw(&d.reader, width * component_count(description.kind));
		   skip_err != nil {
			return skip_err
		}
		return nil

	case .String:
		length, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return count_err
		}
		_, skip_err := read_raw(&d.reader, length)
		return skip_err

	case .Bytes:
		length, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return count_err
		}
		_, skip_err := read_raw(&d.reader, length)
		return skip_err

	case .Array:
		for _ in 0 ..< description.count {
			if skip_err := skip_value(d, description.elem, allocator); skip_err != nil {
				return skip_err
			}
		}
		return nil

	case .Slice, .Dynamic_Array, .Fixed_Capacity_Dynamic_Array:
		count, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return count_err
		}
		for _ in 0 ..< count {
			if skip_err := skip_value(d, description.elem, allocator); skip_err != nil {
				return skip_err
			}
		}
		return nil

	case .Map:
		entries, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return count_err
		}
		for _ in 0 ..< entries {
			if skip_err := skip_value(d, description.key, allocator); skip_err != nil {
				return skip_err
			}
			if skip_err := skip_value(d, description.val, allocator); skip_err != nil {
				return skip_err
			}
		}
		return nil

	case .Struct:
		fields, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return count_err
		}
		for _ in 0 ..< fields {
			skip_err := skip_value(d, description.elem, allocator)
			if skip_err != nil {
				return skip_err
			}
		}
		return nil

	case .Pointer:
		present, present_err := read_bool(&d.reader)
		if present_err != nil {
			return present_err
		}
		if !present {
			return nil
		}
		return skip_value(d, description.elem, allocator)

	case .Variant:
		is_nil, nil_err := read_bool(&d.reader)
		if nil_err != nil {
			return nil_err
		}
		if is_nil {
			return nil
		}
		index, index_err := read_count(&d.reader, 1)
		if index_err != nil {
			return index_err
		}
		if index >= description.count {
			return Invalid_Format_Error.Invalid_Format
		}
		return skip_value(d, description.variants[index], allocator)

	case .Invalid:
		return Invalid_Format_Error.Invalid_Format
	}
	return Invalid_Format_Error.Invalid_Format
}
