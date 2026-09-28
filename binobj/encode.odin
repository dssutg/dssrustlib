package binobj

import "base:runtime"
import "core:reflect"

// MAX_ZERO_DEPTH bounds the recursion of `is_zero`. A value that deep is
// pathological, and reporting it as non-zero is the safe answer: the field is
// then transmitted rather than skipped.
@(private)
MAX_ZERO_DEPTH :: 64

// encode_value appends the encoding of one value to w. `id` is the value's wire
// type id, which is also how nested references resolve, and `info` is the
// value's own runtime type, which is needed where a description cannot carry
// the answer: a union's tag comes from the union type, not from a list of
// variants, and a struct's field offsets come from the struct type.
@(private)
encode_value :: proc(
	w: ^Writer,
	t: ^Type_Table,
	id: int,
	info: ^Type_Info,
	data: rawptr,
	options: Options,
) -> Error {
	description, err := get(t, id)
	if err != nil {
		return err
	}
	#partial switch description.kind {
	case .Bool:
		put_bool(w, as_bool(data)^ != 0)
		return nil

	case .Int:
		put_integer(
			w,
			data,
			(description.size_bits + 7) / 8,
			description.signed,
			description.big_endian,
		)
		return nil

	case .Enum:
		// The value occupies exactly the backing integer's width.
		put_integer(
			w,
			data,
			(description.size_bits + 7) / 8,
			description.signed,
			description.big_endian,
		)
		return nil

	case .Bit_Set:
		put_uvarint(w, u64(load_bits(data, (description.size_bits + 7) / 8, false)))
		return nil

	case .Float:
		put_float(w, data, description.size_bits / 8, description.big_endian)
		return nil

	case .Complex, .Quaternion:
		// The components are consecutive and all `size_bits` wide, real part
		// first, so the run is copied one component at a time.
		width := description.size_bits / 8
		for index in 0 ..< component_count(description.kind) {
			at := rawptr(uintptr(data) + uintptr(index * width))
			put_float(w, at, width, description.big_endian)
		}
		return nil

	case .String:
		// The two destination shapes are read differently: a `string` through its
		// header, a `cstring` through the block its pointer addresses. Both
		// describe the same bytes, and borrowing either one copies nothing.
		text := string(as_cstring(data)^) if description.is_cstring else as_string(data)^
		put_uvarint(w, u64(len(text)))
		put_raw(w, as_raw_bytes(text))
		return nil

	case .Bytes:
		blob := as_bytes(data)^
		put_uvarint(w, u64(len(blob)))
		put_raw(w, blob)
		return nil

	case .Array:
		// A fixed array, a matrix and a SIMD vector all arrive here as `.Array`,
		// because they share a run of `count` elements with no padding. Which of
		// the three the destination is only matters for the element size and
		// count, so both come from one helper rather than from a variant
		// assertion that a matrix would fail.
		element, element_size, element_count := array_shape(info)
		if element == nil {
			return mismatch(.Array, info)
		}
		for index in 0 ..< description.count {
			nested := rawptr(uintptr(data) + uintptr(index * element_size))
			if nested_err := encode_value(w, t, description.elem, element, nested, options);
			   nested_err != nil {
				return nested_err
			}
		}
		_ = element_count
		return nil

	case .Slice, .Dynamic_Array, .Fixed_Capacity_Dynamic_Array:
		// All three have the same memory layout: a header followed by `length`
		// elements. A fixed capacity array's capacity is part of its type
		// rather than its value, so it is not transmitted.
		count := len(as_bytes(data)^)
		put_uvarint(w, u64(count))
		if count == 0 {
			return nil
		}
		nested_info, nested_size := sequence_element(info)
		// The elements are not at `data`: that is the header, which holds the
		// pointer the elements are actually behind.
		storage := slice_storage(data)
		for index in 0 ..< count {
			at := rawptr(uintptr(storage) + uintptr(index * nested_size))
			if nested_err := encode_value(w, t, description.elem, nested_info, at, options);
			   nested_err != nil {
				return nested_err
			}
		}
		return nil

	case .Map:
		return encode_map(w, t, description, info, data, options)

	case .Struct:
		return encode_struct(w, t, description, info, data, options)

	case .Pointer:
		pointee := as_pointer(data)^
		if pointee == nil {
			put_bool(w, false)
			return nil
		}
		put_bool(w, true)
		pointee_info := reflect.type_info_base(
			reflect.type_info_base(info).variant.(Type_Info_Pointer).elem,
		)
		return encode_value(w, t, description.elem, pointee_info, pointee, options)

	case .Variant:
		return encode_variant(w, t, description, info, data, options)

	case .Invalid:
		return Invalid_Format_Error.Invalid_Format
	}
	return Invalid_Format_Error.Invalid_Format
}

// sequence_element returns the element type and element size of a slice-shaped
// runtime type. Dynamic arrays have a different record than slices but the same
// memory layout, so both go through here.
// array_shape reports the element type, element size and element count of a
// destination that holds a flat run of elements. A matrix is row-major with no
// padding, so it reports `row_count * column_count` elements; that is the same
// run of values a fixed array of that length would hold.
@(private)
array_shape :: proc(container: ^Type_Info) -> (info: ^Type_Info, size: int, count: int) {
	#partial switch record in reflect.type_info_base(container).variant {
	case Type_Info_Array:
		return reflect.type_info_base(record.elem), record.elem_size, record.count
	case Type_Info_Matrix:
		return reflect.type_info_base(record.elem),
			record.elem_size,
			record.row_count * record.column_count
	case Type_Info_Simd_Vector:
		return reflect.type_info_base(record.elem), record.elem_size, record.count
	}
	return nil, 0, 0
}

sequence_element :: proc(container: ^Type_Info) -> (info: ^Type_Info, size: int) {
	#partial switch record in reflect.type_info_base(container).variant {
	case Type_Info_Slice:
		return reflect.type_info_base(record.elem), record.elem_size
	case Type_Info_Dynamic_Array:
		return reflect.type_info_base(record.elem), record.elem_size
	case Type_Info_Fixed_Capacity_Dynamic_Array:
		return reflect.type_info_base(record.elem), record.elem_size
	}
	return nil, 1
}

// encode_map appends a map as an entry count followed by key/value pairs. The
// order is whatever the map's internal layout happens to be, so a decoded map
// is equal to the original but not necessarily laid out identically.
@(private)
encode_map :: proc(
	w: ^Writer,
	t: ^Type_Table,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	options: Options,
) -> Error {
	record := reflect.type_info_base(info).variant.(Type_Info_Map)
	cells := record.map_info
	raw := as_map(data)^
	entries := runtime.map_len(raw)
	put_uvarint(w, u64(entries))

	// An empty map has no key or value storage to walk, and its runtime record
	// is the only thing there is to report.
	if entries == 0 {
		return nil
	}

	key_info := reflect.type_info_base(record.key)
	value_info := reflect.type_info_base(record.value)
	keys, values, hashes, _, _ := runtime.map_kvh_data_dynamic(raw, cells)
	capacity := runtime.map_cap(raw)
	for slot in 0 ..< int(capacity) {
		if !runtime.map_hash_is_valid(hashes[slot]) {
			continue
		}
		key_at := runtime.map_cell_index_dynamic(keys, cells.ks, uintptr(slot))
		value_at := runtime.map_cell_index_dynamic(values, cells.vs, uintptr(slot))
		if key_err := encode_value(w, t, description.key, key_info, rawptr(key_at), options);
		   key_err != nil {
			return key_err
		}
		if value_err := encode_value(w, t, description.val, value_info, rawptr(value_at), options);
		   value_err != nil {
			return value_err
		}
	}
	return nil
}

// encode_struct appends a struct as a field count followed by
// (field index delta, value) pairs. Fields holding the zero value of their type
// are omitted unless `Options.skip_zero_fields` is off, which is what lets a
// reader written against an older struct still find every field it knows about.
@(private)
encode_struct :: proc(
	w: ^Writer,
	t: ^Type_Table,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	options: Options,
) -> Error {
	record := reflect.type_info_base(info).variant.(Type_Info_Struct)
	total := int(record.field_count)

	// Two passes so the field count can precede the body: the first counts the
	// fields that will be transmitted, the second writes them. Counting is the
	// only way to avoid a scratch buffer, and it is cheap next to encoding.
	transmitted := 0
	if options.skip_zero_fields {
		for field_index in 0 ..< total {
			at := rawptr(uintptr(data) + record.offsets[field_index])
			if !is_zero(at, record.types[field_index], 0) {
				transmitted += 1
			}
		}
	} else {
		transmitted = total
	}
	put_uvarint(w, u64(transmitted))

	previous := -1
	for field_index in 0 ..< total {
		if options.skip_zero_fields {
			at := rawptr(uintptr(data) + record.offsets[field_index])
			if is_zero(at, record.types[field_index], 0) {
				continue
			}
		}
		// Deltas, not absolute indexes: a field that was skipped costs nothing,
		// and the first delta is at least 1 so a zero delta is a corrupt stream.
		put_uvarint(w, u64(field_index - previous))
		previous = field_index
		at := rawptr(uintptr(data) + record.offsets[field_index])
		if field_err := encode_value(
			w,
			t,
			description.fields[field_index].type,
			record.types[field_index],
			at,
			options,
		); field_err != nil {
			return field_err
		}
	}
	return nil
}

// encode_variant appends a nil byte and, when the union is not nil, the variant
// index and that variant's value. A union is never treated as zero-skippable:
// the tag is the value.
@(private)
encode_variant :: proc(
	w: ^Writer,
	t: ^Type_Table,
	description: ^Wire_Type,
	info: ^Type_Info,
	data: rawptr,
	options: Options,
) -> Error {
	// `info` is the union's own runtime type, so `id` names the right typeid and
	// the tag is read the same way the JSON decoder reads it.
	raw_tag := reflect.get_union_variant_raw_tag(any{data, info.id})
	if raw_tag == 0 {
		put_bool(w, true)
		return nil
	}
	put_bool(w, false)
	// A union that can hold nil has its real variants shifted by one.
	index := int(raw_tag) - (description.no_nil ? 0 : 1)
	if index < 0 || index >= description.count {
		return Invalid_Format_Error.Invalid_Format
	}
	put_uvarint(w, u64(index))
	variant_info := reflect.type_info_base(
		reflect.type_info_base(info).variant.(Type_Info_Union).variants[index],
	)
	return encode_value(w, t, description.variants[index], variant_info, data, options)
}

// load_bits reads n bytes from data as a little-endian (or, when the source type
// was `_be`, big-endian) unsigned integer. Reading byte by byte rather than
// transmuting keeps the read inside the object's bounds for every width, from a
// single byte to a 128 bit integer.
@(private)
load_bits :: proc(data: rawptr, n: int, big_endian: bool) -> u128 {
	bytes := ([^]u8)(data)
	value: u128 = 0
	if big_endian {
		for index in 0 ..< n {
			value |= u128(bytes[index]) << u32(8 * (n - 1 - index))
		}
	} else {
		for index in 0 ..< n {
			value |= u128(bytes[index]) << u32(8 * index)
		}
	}
	return value
}

// store_bits is the inverse of `load_bits`, writing value into n bytes at data.
@(private)
store_bits :: proc(data: rawptr, n: int, big_endian: bool, value: u128) {
	bytes := ([^]u8)(data)
	if big_endian {
		for index in 0 ..< n {
			bytes[index] = u8(value >> u32(8 * (n - 1 - index)))
		}
	} else {
		for index in 0 ..< n {
			bytes[index] = u8(value >> u32(8 * index))
		}
	}
}

// put_integer appends an integer as a varint, sign-extending first when the
// source type is signed. Widths above 64 bits are written as a high then a low
// varint, both unsigned, because a zig-zag 128 bit value is not representable
// as a single 64 bit quantity.
@(private)
put_integer :: proc(w: ^Writer, data: rawptr, n: int, signed: bool, big_endian: bool) {
	value := load_bits(data, n, big_endian)
	if n > 8 {
		put_uvarint(w, u64(value >> 64))
		put_uvarint(w, u64(value))
		return
	}
	if signed && n < 8 {
		// Extend from n bytes, so a negative `i8` does not read as a large
		// positive value.
		shift: u64 = u64(64 - n * 8)
		put_svarint(w, i64(value << shift) >> shift)
		return
	}
	if signed {
		put_svarint(w, i64(value))
		return
	}
	put_uvarint(w, u64(value))
}

// put_float appends the raw bits of a float, normalized to little-endian.
@(private)
put_float :: proc(w: ^Writer, data: rawptr, n: int, big_endian: bool) {
	bytes := ([^]u8)(data)[:n]
	if !big_endian {
		put_raw(w, bytes)
		return
	}
	// Reverse the byte order in place, one byte at a time, rather than trying to
	// transmute a differently sized integer.
	for low, high in 0 ..< n / 2 {
		flipped := bytes[low]
		bytes[low] = bytes[n - 1 - low]
		bytes[n - 1 - low] = flipped
	}
	if n % 2 == 1 {
		middle := n / 2
		byte := bytes[middle]
		flipped: u8 = 0
		for bit in 0 ..< 8 {
			flipped |= (byte >> u8(bit) & 1) << u8(7 - bit)
		}
		bytes[middle] = flipped
	}
	put_raw(w, bytes)
}

// is_pod reports whether a type's value is entirely described by its bytes, so
// that "is it zero" reduces to "are all the bytes zero" and no recursion is
// needed. Types holding a pointer, a length, or a tag are not POD.
@(private)
is_pod :: proc(info: ^Type_Info, depth: int) -> bool {
	if depth > MAX_ZERO_DEPTH {
		return false
	}
	base := reflect.type_info_base(info)
	#partial switch meta in base.variant {
	case Type_Info_Boolean,
	     Type_Info_Integer,
	     Type_Info_Rune,
	     Type_Info_Float,
	     Type_Info_Complex,
	     Type_Info_Quaternion,
	     Type_Info_Bit_Set:
		return true
	case Type_Info_Enum:
		return is_pod(meta.base, depth + 1)
	case Type_Info_Array:
		return is_pod(meta.elem, depth + 1)
	case Type_Info_Struct:
		record := base.variant.(Type_Info_Struct)
		for field_index in 0 ..< int(record.field_count) {
			if !is_pod(record.types[field_index], depth + 1) {
				return false
			}
		}
		return true
	}
	return false
}

// is_zero reports whether a value equals the zero value of its type, which is
// the condition for a struct field to be omitted from the stream.
@(private)
is_zero :: proc(data: rawptr, info: ^Type_Info, depth: int) -> bool {
	if depth > MAX_ZERO_DEPTH {
		return false
	}
	base := reflect.type_info_base(info)

	// The common case, and the only one that needs no type knowledge at all.
	if is_pod(base, depth) {
		bytes := ([^]u8)(data)
		for index in 0 ..< base.size {
			if bytes[index] != 0 {
				return false
			}
		}
		return true
	}

	#partial switch meta in base.variant {
	case Type_Info_String:
		return(
			len(string(as_cstring(data)^)) == 0 if meta.is_cstring else len(as_string(data)^) == 0 \
		)
	case Type_Info_Slice, Type_Info_Dynamic_Array, Type_Info_Fixed_Capacity_Dynamic_Array:
		return len(as_bytes(data)^) == 0
	case Type_Info_Map:
		return runtime.map_len(as_map(data)^) == 0
	case Type_Info_Pointer:
		return as_pointer(data)^ == nil
	case Type_Info_Enum:
		return is_zero(data, meta.base, depth + 1)
	case Type_Info_Array:
		record := base.variant.(Type_Info_Array)
		for index in 0 ..< meta.count {
			if !is_zero(
				rawptr(uintptr(data) + uintptr(index * meta.elem_size)),
				meta.elem,
				depth + 1,
			) {
				return false
			}
		}
		return true
	case Type_Info_Struct:
		record := base.variant.(Type_Info_Struct)
		for field_index in 0 ..< int(record.field_count) {
			at := rawptr(uintptr(data) + record.offsets[field_index])
			if !is_zero(at, record.types[field_index], depth + 1) {
				return false
			}
		}
		return true
	case Type_Info_Union:
		// A union is a value even at "zero": the tag is the value.
		return false
	}
	return false
}
