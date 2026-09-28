package binobj

import "base:runtime"
import "core:fmt"
import "core:mem"
import "core:reflect"

// A decoded value is written through a raw pointer, and this compiler will not
// parse a dereference of a cast pointer (`transmute(^T)(ptr)^`). These typed
// accessors are the supported way in, and naming them also documents what the
// destination is expected to be at each site.
@(private)
as_bool :: proc(data: rawptr) -> ^u8 {return transmute(^u8)(data)}

// as_string casts a destination to a `string`, which is a `{data, len}` pair.
@(private)
as_string :: proc(data: rawptr) -> ^string {return transmute(^string)(data)}

// as_cstring casts a destination to a `cstring`. A `cstring` is *not* a `string`
// in this compiler: it is a bare pointer to a NUL terminated block, so it has to
// be read and written as a pointer rather than through a `string` header.
@(private)
as_cstring :: proc(data: rawptr) -> ^cstring {return transmute(^cstring)(data)}

// as_bytes casts a destination to a slice header.
@(private)
as_bytes :: proc(data: rawptr) -> ^[]u8 {return transmute(^[]u8)(data)}

// as_pointer casts a destination to a pointer slot.
@(private)
as_pointer :: proc(data: rawptr) -> ^rawptr {return transmute(^rawptr)(data)}

// as_map casts a destination to a map header.
@(private)
as_map :: proc(data: rawptr) -> ^Raw_Map {return transmute(^Raw_Map)(data)}

// copy_bytes copies a byte run. `copy_slice` is polymorphic and will not take a
// `[^]u8` destination, which is all a raw pointer can be cast to here, so the
// copy is written out.
@(private)
copy_bytes :: proc(dst, src: []u8) {
	for index in 0 ..< len(src) {
		dst[index] = src[index]
	}
}

// first_element is the address of a run's first element, or nil for an empty
// run. An empty allocation has no element to take the address of, and a nil
// pointer with a zero length is a valid empty slice, so this is what an empty
// decode stores.
@(private)
first_element :: proc(run: $T/[]$E) -> rawptr {
	if len(run) == 0 {
		return nil
	}
	return rawptr(&run[0])
}

// element_alignment is the alignment a run's elements are allocated with. A
// stripped runtime type can report zero, which the runtime's allocators reject
// as not a power of two, so a degenerate answer falls back to the weakest one.
@(private)
element_alignment :: proc(info: ^Type_Info) -> int {
	if info == nil || info.align <= 0 {
		return 1
	}
	return info.align
}

// as_dynamic_array casts a destination to a dynamic array's inline header. A
// slice and a dynamic array are not interchangeable: a slice is two words and
// its capacity and allocator live in a prefix inside the allocation, while a
// dynamic array carries all four words inline. `delete` on either reads the
// layout it expects, so a decode must build the shape it is writing.
@(private)
as_dynamic_array :: proc(header: rawptr) -> ^runtime.Raw_Dynamic_Array {
	return transmute(^runtime.Raw_Dynamic_Array)(header)
}

// slice_storage is the element storage a slice header points at. The header
// itself is opaque, so it is read through the runtime's own shape.
@(private)
slice_storage :: proc(header: rawptr) -> rawptr {
	raw := transmute(runtime.Raw_Slice)(as_bytes(header)^)
	return raw.data
}

// String_Header mirrors a `string`'s own representation, which is what makes a
// cast to it exact. This compiler rejects `[]u8(s)` outright, and `transmute`
// needs both sides to be the same size, so a `string` (two words) cannot be cast
// straight to a `[]u8` (four).
@(private)
String_Header :: struct {
	data: rawptr,
	len:  int,
}

// slice_from_parts builds a slice over memory this package allocated. A slice
// compound literal is not available here -- `[]u8{...}` is parsed as an array
// literal -- so the slice is taken by indexing a many-pointer instead.
@(private)
slice_from_parts :: proc(data: rawptr, length: int) -> []u8 {
	return ([^]u8)(data)[0:length]
}

// as_raw_bytes is a *borrowed* view of a string's bytes, valid exactly as long
// as the string. It exists for the writer, which copies what it is given; do not
// `delete` the result.
@(private)
as_raw_bytes :: proc(value: string) -> []u8 {
	header := transmute(String_Header)(value)
	return slice_from_parts(header.data, header.len)
}

// bytes_of exposes a `Bytes_Value`'s backing slice. `[]u8(value)` is not accepted
// by this compiler, but a `distinct` type and its base type are the same size and
// layout, so a `transmute` is exact.
@(private)
bytes_of :: proc(value: Bytes_Value) -> []u8 {
	return transmute([]u8)(value)
}

// allocate_pointee allocates zeroed storage for one pointee and returns it as a
// raw destination, so a pointer can be decoded without the destination type ever
// being named. The memory is zeroed rather than left uninitialized so a nested
// decode that fails partway cannot expose garbage through the destination.
@(private)
allocate_pointee :: proc(
	info: ^Type_Info,
	allocator: mem.Allocator,
) -> (
	data: rawptr,
	err: Error,
) {
	base := reflect.type_info_base(info)
	bytes, alloc_err := mem.alloc_bytes(base.size, base.align, allocator)
	if alloc_err != nil {
		return nil, alloc_err
	}
	// `clear` has no slice overload in this compiler, so the zeroing is an
	// explicit byte loop.
	for index in 0 ..< len(bytes) {
		bytes[index] = 0
	}
	return rawptr(&bytes[0]), nil
}

// mismatch is the error reported when a transmitted value has no representation
// at the destination, naming both sides so the mismatch is obvious from a log
// line.
@(private)
mismatch :: proc(wire: Wire_Kind, info: ^Type_Info) -> Error {
	return Type_Mismatch_Error{wire = wire, dest = type_kind_name(info)}
}

// destination_is reports whether the destination's runtime type is one of the
// given kinds, ignoring any `Named` layer. It is how a decoder checks that a
// wire kind has a legal home before writing through a raw pointer.
@(private)
destination_is :: proc(info: ^Type_Info, kinds: ..reflect.Type_Kind) -> bool {
	if info == nil {
		return false
	}
	kind := reflect.backing_type_kind(info.id)
	for candidate in kinds {
		if kind == candidate {
			return true
		}
	}
	return false
}

// destination_byte_order reports whether a destination integer or float type
// stores its bytes most significant first. Values arrive from the wire already
// in host order, so they are re-encoded in the destination's order, which is
// what makes a round trip into a `_be` type byte-exact.
@(private)
destination_byte_order :: proc(info: ^Type_Info) -> bool {
	#partial switch meta in reflect.type_info_base(info).variant {
	case Type_Info_Integer:
		return meta.endianness == .Big
	case Type_Info_Float:
		return meta.endianness == .Big
	}
	return false
}

// store_bool writes a decoded boolean at the destination.
@(private)
store_bool :: proc(data: rawptr, info: ^Type_Info, value: bool) -> Error {
	if !destination_is(info, .Boolean) {
		return mismatch(.Bool, info)
	}
	at := as_bool(data)
	at^ = 1 if value else 0
	return nil
}

// store_integer writes a decoded integer at the destination, narrowing it to the
// destination's width first. This is the only place a narrow Odin type is
// protected from a wider value on the wire.
@(private)
store_integer :: proc(data: rawptr, info: ^Type_Info, value: u64, signed: bool) -> Error {
	// A `rawptr` travels as the address it holds: the builder describes it as a
	// 64 bit integer, because the compiler describes nothing about its target.
	// Accepting it here rather than in the wire switch keeps the pairing of
	// "one description, one destination shape" in the place that knows both.
	if raw, is_raw := info.variant.(Type_Info_Pointer); is_raw && raw.elem == nil {
		if signed {
			return Out_Of_Range_Error {
				message = fmt.tprintf("signed value %d cannot be an address", value),
			}
		}
		at := as_pointer(data)
		at^ = rawptr(uintptr(value))
		return nil
	}
	if !destination_is(info, .Integer, .Rune, .Enum, .Bit_Set) {
		return mismatch(.Int, info)
	}
	target := reflect.type_info_base(info)
	bits := width_bits(target)

	// The destination may be narrower than the value, so the value is
	// interpreted with the destination's signedness and then reduced to its
	// width. Reducing silently is deliberate for a sign extension and an error
	// for a truncated magnitude: one is what the caller meant, the other is a
	// value that cannot be represented.
	if signed {
		narrow := i64(value)
		if bits < 64 {
			// A round trip through the destination's width detects a value that
			// did not fit, and confirms one that did.
			shift: u64 = u64(64 - bits)
			if (narrow << shift) >> shift != narrow {
				return Out_Of_Range_Error {
					message = fmt.tprintf("value %d does not fit in %d signed bits", value, bits),
				}
			}
		}
		store_bits(data, target.size, destination_byte_order(target), u128(narrow))
		return nil
	}

	if bits < 64 && (value >> u64(bits)) != 0 {
		return Out_Of_Range_Error {
			message = fmt.tprintf("value %d does not fit in %d unsigned bits", value, bits),
		}
	}
	store_bits(data, target.size, destination_byte_order(target), u128(value))
	return nil
}

// store_scalar writes a value of a known bit width straight into the
// destination's bytes. It is used for floats, for 128 bit integers, and for the
// components of a complex number or quaternion.
@(private)
store_scalar :: proc(data: rawptr, info: ^Type_Info, value: u128, n: int) -> Error {
	if info == nil || info.size != n {
		return mismatch(.Float, info)
	}
	store_bits(data, n, destination_byte_order(info), value)
	return nil
}

// store_string writes a decoded string at the destination, which may be a
// `string` or a `cstring`. Both layouts are a pointer and a length, but a
// `cstring` also has to be NUL terminated, so its bytes are copied into a buffer
// one byte longer than the transmitted length. The caller owns either buffer, and
// the test suite releases it with the same `delete` that releases a `string`.
@(private)
store_string :: proc(
	data: rawptr,
	info: ^Type_Info,
	value: string,
	allocator: mem.Allocator,
	rollback: ^[dynamic]Alloc_Record,
) -> Error {
	base := reflect.type_info_base(info)
	meta, is_string := base.variant.(Type_Info_String)
	if !is_string {
		return mismatch(.String, info)
	}
	if !meta.is_cstring {
		own := clone_string(allocator, value)
		record_list_alloc(rollback, allocator, string_data(own), len(own))
		text := as_string(data)
		text^ = own
		return nil
	}
	block, alloc_err := mem.alloc_bytes(len(value) + 1, 1, allocator)
	if alloc_err != nil {
		return alloc_err
	}
	record_list_alloc(rollback, allocator, rawptr(&block[0]), len(value) + 1)
	copy_bytes(block, as_raw_bytes(value))
	block[len(value)] = 0
	at := as_cstring(data)
	at^ = cstring(&block[0])
	return nil
}

// store_bytes writes a decoded byte run at the destination, which must be a
// slice or dynamic array of byte-sized elements.
@(private)
store_bytes :: proc(
	data: rawptr,
	info: ^Type_Info,
	value: []u8,
	allocator: mem.Allocator,
	rollback: ^[dynamic]Alloc_Record,
) -> Error {
	base := reflect.type_info_base(info)
	#partial switch meta in base.variant {
	case Type_Info_Slice:
		if meta.elem_size != 1 {
			return mismatch(.Bytes, info)
		}
		at := as_bytes(data)
		at^ = value
		return nil
	case Type_Info_Dynamic_Array:
		if meta.elem_size != 1 {
			return mismatch(.Bytes, info)
		}
		// The bytes are handed to the destination rather than copied: the block is
		// already the right size, and the header records the allocator that
		// produced it, so a `delete` on the destination frees exactly this memory.
		array := as_dynamic_array(data)
		array.data = first_element(value)
		array.len = len(value)
		array.cap = len(value)
		array.allocator = allocator
		return nil
	}
	return mismatch(.Bytes, info)
}
