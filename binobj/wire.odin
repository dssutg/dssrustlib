package binobj

import "base:runtime"
import "core:fmt"
import "core:mem"
import "core:reflect"

// Type_Table is the growing set of type descriptions a stream refers to by
// index. Type ids are implicit: the id of a type is the position at which its
// descriptor was appended. That is what allows a descriptor to reference a
// recursive type such as `struct { next: ^Node }` -- the id is already reserved
// by the time the struct's own fields are being filled in.
//
// Types are keyed by the address of their stripped runtime type information
// rather than by `typeid`, because every nested reference Odin hands out
// (array element, struct field, map key, union variant) is a `^Type_Info`, and
// stripping the `Type_Info_Named` layer from it makes two references to the
// same shape compare equal.
Type_Table :: struct {
	// types holds every registered description. Entries are appended to during
	// registration, including from inside the registration of an enclosing
	// type, so this can be reallocated at any moment and must never be held
	// across a recursive call.
	types:     [dynamic]Wire_Type,
	// infos mirrors types, holding the address each id was keyed on.
	infos:     [dynamic]^Type_Info,
	// allocator owns the field names and id lists held by the descriptors.
	allocator: mem.Allocator,
}

// table_init returns an empty Type_Table.
table_init :: proc(allocator: mem.Allocator) -> Type_Table {
	return Type_Table {
		types = make([dynamic]Wire_Type, 0, 16, allocator),
		infos = make([dynamic]^Type_Info, 0, 16, allocator),
		allocator = allocator,
	}
}

// destroy releases every allocation the table owns.
@(private)
destroy :: proc(t: ^Type_Table) {
	for index in 0 ..< len(t.types) {
		free_description(&t.types[index], t.allocator)
	}
	delete(t.types)
	delete(t.infos)
}

// free_description releases a single descriptor's owned allocations. It takes a
// pointer so it can be used on a loop copy as well as on a table entry.
//
// The allocator is passed rather than taken from the descriptor because a
// decoded descriptor's blocks and a built one are owned by different
// allocators: a message's table is filled with the allocator the caller handed
// to the decoder, while a table built for encoding is temporary.
@(private)
free_description :: proc(description: ^Wire_Type, allocator: mem.Allocator) {
	// The fields and variants are stored as slices, not dynamic arrays, so they
	// no longer carry their allocator; every released block and name is freed
	// with the allocator passed in, which is the one they were built with.
	if description.fields != nil {
		for field in description.fields {
			mem.free(string_data(field.name), allocator)
		}
		runtime.delete_slice(description.fields, allocator)
	}
	if description.variants != nil {
		runtime.delete_slice(description.variants, allocator)
	}
	description.fields = nil
	description.variants = nil
}

// lookup returns the id already registered for a runtime type, if any.
@(private)
lookup :: proc(t: ^Type_Table, info: ^Type_Info) -> (id: int, found: bool) {
	for entry, index in t.infos {
		if entry == info {
			return index, true
		}
	}
	return 0, false
}

// reserve returns the id for a runtime type, appending an `Invalid` placeholder
// the first time it is seen. Reserving before the description is known is what
// makes recursive types work: the id exists and can be referenced by children
// while the description is still being built.
@(private)
reserve :: proc(t: ^Type_Table, info: ^Type_Info) -> int {
	if id, found := lookup(t, info); found {
		return id
	}
	id := len(t.types)
	append(&t.infos, info)
	append(&t.types, Wire_Type{kind = .Invalid})
	return id
}

// get returns the description for id, reporting `Unknown_Type_Error` when the id
// was never transmitted.
@(private)
get :: proc(t: ^Type_Table, id: int) -> (description: ^Wire_Type, err: Error) {
	if id < 0 || id >= len(t.types) {
		return nil, Unknown_Type_Error{id = id}
	}
	return &t.types[id], nil
}

// count returns how many descriptions the table holds.
@(private)
count :: proc(t: ^Type_Table) -> int {
	return len(t.types)
}

// type_kind_name renders a runtime type's kind for error messages. `^Type_Info`
// has no `kind` field in this compiler, so this goes through the reflect
// helper, which also resolves enums and bit sets.
@(private)
type_kind_name :: proc(info: ^Type_Info) -> string {
	return fmt.tprintf("%v", reflect.backing_type_kind(info.id))
}

// unsupported_type is the error reported for an Odin type with no binobj
// representation.
@(private)
unsupported_type :: proc(info: ^Type_Info) -> Error {
	return Unsupported_Type_Error{name = type_kind_name(info)}
}

// register returns the id of the description for info, building it and
// everything it references on first use. info is stripped of its `Named` layer
// internally, so callers may pass either form.
@(private)
register :: proc(t: ^Type_Table, info: ^Type_Info) -> (id: int, err: Error) {
	base := reflect.type_info_base(info)
	if found, exists := lookup(t, base); exists {
		return found, nil
	}
	// Reserve before building, so a self-referential type finds its own id.
	id = reserve(t, base)

	description, build_err := build(t, base)
	if build_err != nil {
		return 0, build_err
	}
	// Assign by index rather than through a pointer: building a composite type
	// appended to t.types and may have reallocated it.
	t.types[id] = description
	return id, nil
}

// width_bits returns the width of a runtime type in bits, taken from the type
// information header because the per-kind records do not carry a size: a rune,
// a float and an integer all differ only in how their bits are interpreted.
@(private)
width_bits :: proc(info: ^Type_Info) -> int {
	return info.size * 8
}

// build turns one stripped runtime type into its wire description, registering
// the types it references as a side effect.
@(private)
build :: proc(t: ^Type_Table, info: ^Type_Info) -> (description: Wire_Type, err: Error) {
	// The union variant holds a *value*, not a pointer, so each arm makes its
	// own copy of the small record and follows the `^Type_Info` members.
	#partial switch meta in info.variant {
	case Type_Info_Boolean:
		return Wire_Type{kind = .Bool}, nil

	case Type_Info_Integer:
		return Wire_Type {
				kind = .Int,
				size_bits = width_bits(info),
				signed = meta.signed,
				big_endian = meta.endianness == .Big,
			},
			nil

	case Type_Info_Rune:
		// A rune is a code point: signed, with no byte order of its own.
		return Wire_Type{kind = .Int, size_bits = width_bits(info), signed = true}, nil

	case Type_Info_Enum:
		// An enum travels as its backing integer. The names are not sent: the
		// integer is the whole of the value, and re-deriving a name on decode
		// would be a guess rather than data.
		backing, backing_err := register(t, meta.base)
		if backing_err != nil {
			return Wire_Type{}, backing_err
		}
		backing_type := t.infos[backing]
		return Wire_Type {
				kind = .Enum,
				elem = backing,
				size_bits = width_bits(backing_type),
				signed = int_signed(backing_type),
				big_endian = int_big_endian(backing_type),
			},
			nil

	case Type_Info_Float:
		return Wire_Type {
				kind = .Float,
				size_bits = width_bits(info),
				big_endian = meta.endianness == .Big,
			},
			nil

	case Type_Info_Complex:
		// A complex is two components, so the width that travels is the width of
		// one of them: `complex64` is 8 bytes of two 32 bit halves. The runtime
		// describes neither the component type nor a component count, so the
		// count of two is the one thing this package knows for certain.
		return Wire_Type{kind = .Complex, size_bits = info.size * 8 / 2}, nil

	case Type_Info_Quaternion:
		// A quaternion is four components of the same width as each other, so
		// the same reasoning applies to a quarter of the whole.
		return Wire_Type{kind = .Quaternion, size_bits = info.size * 8 / 4}, nil

	case Type_Info_String:
		return Wire_Type{kind = .String, is_cstring = meta.is_cstring}, nil

	case Type_Info_Pointer:
		if meta.elem == nil {
			// `rawptr` points at something the compiler does not describe, so
			// it travels as the address it holds.
			return Wire_Type{kind = .Int, size_bits = 64, signed = false}, nil
		}
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Pointer, elem = elem}, nil

	case Type_Info_Array:
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Array, count = meta.count, elem = elem}, nil

	case Type_Info_Matrix:
		// A matrix is stored row-major with no padding between rows, so it
		// normalizes into a flat array of `row_count * column_count` elements and
		// needs no kind of its own. Decoding needs a matrix-shaped destination to
		// put it back into.
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Array, count = meta.row_count * meta.column_count, elem = elem},
			nil

	case Type_Info_Simd_Vector:
		// A SIMD vector is a plain run of `count` elements, which is already
		// what a fixed array is.
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Array, count = meta.count, elem = elem}, nil

	case Type_Info_Slice:
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		// `[]u8` is a blob, not a run of one-byte varints.
		if is_byte_type(meta.elem) {
			return Wire_Type{kind = .Bytes}, nil
		}
		return Wire_Type{kind = .Slice, elem = elem}, nil

	case Type_Info_Dynamic_Array:
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Dynamic_Array, elem = elem}, nil

	case Type_Info_Fixed_Capacity_Dynamic_Array:
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		return Wire_Type{kind = .Fixed_Capacity_Dynamic_Array, count = meta.capacity, elem = elem},
			nil

	case Type_Info_Soa_Pointer:
		// Struct-of-arrays storage has no sensible element-at-a-time view, so
		// it is rejected rather than silently re-laid-out.
		return Wire_Type{}, unsupported_type(info)

	case Type_Info_Map:
		key, key_err := register(t, meta.key)
		if key_err != nil {
			return Wire_Type{}, key_err
		}
		val, val_err := register(t, meta.value)
		if val_err != nil {
			return Wire_Type{}, val_err
		}
		return Wire_Type{kind = .Map, key = key, val = val}, nil

	case Type_Info_Struct:
		return build_struct(t, info, meta)

	case Type_Info_Union:
		return build_union(t, info, meta)

	case Type_Info_Bit_Set:
		elem, elem_err := register(t, meta.elem)
		if elem_err != nil {
			return Wire_Type{}, elem_err
		}
		// A bit set is one unsigned integer of the backing type's width.
		underlying := reflect.type_info_base(meta.underlying)
		return Wire_Type {
				kind = .Bit_Set,
				elem = elem,
				lower = int(meta.lower),
				upper = int(meta.upper),
				size_bits = width_bits(underlying),
			},
			nil

	case:
		// `Bit_Field`, `Enumerated_Array`, `Multi_Pointer`, `Procedure` and
		// `Type_Id` all land here, and so does `Any`: an `any` names its type at
		// runtime, so encoding one would need a name transmitted with the
		// descriptor and a resolver to turn that name back into a `typeid`. This
		// package has no such table, so an `any` is rejected rather than
		// half-encoded. The rejected set is fixed and documented in SPEC.md.
		return Wire_Type{}, unsupported_type(info)
	}
	return Wire_Type{}, Invalid_Format_Error.Invalid_Format
}

// raw_pointer_int is the description used for pointers the compiler does not
// describe: a 64 bit unsigned integer holding the address.
@(private)
raw_pointer_int :: proc() -> Wire_Type {
	return Wire_Type{kind = .Int, size_bits = 64, signed = false}
}

// is_byte_type reports whether a runtime type is `u8` or `i8`, the element types
// that make a slice a blob rather than a sequence.
@(private)
is_byte_type :: proc(info: ^Type_Info) -> bool {
	base := reflect.type_info_base(info)
	if _, is_integer := base.variant.(Type_Info_Integer); !is_integer {
		return false
	}
	return base.size == 1
}

// int_signed reads the signedness of a registered integer description's runtime
// type, which is how an Enum borrows its backing integer's shape.
@(private)
int_signed :: proc(info: ^Type_Info) -> bool {
	if meta, is_integer := info.variant.(Type_Info_Integer); is_integer {
		return meta.signed
	}
	return true
}

// int_big_endian reads the byte order of a registered integer description's
// runtime type.
@(private)
int_big_endian :: proc(info: ^Type_Info) -> bool {
	if meta, is_integer := info.variant.(Type_Info_Integer); is_integer {
		return meta.endianness == .Big
	}
	return false
}

// build_struct builds a struct description, copying each field name so the table
// does not depend on Odin read-only data staying alive.
@(private)
build_struct :: proc(
	t: ^Type_Table,
	info: ^Type_Info,
	meta: Type_Info_Struct,
) -> (
	Wire_Type,
	Error,
) {
	count := int(meta.field_count)
	fields := make([dynamic]Wire_Field, 0, count, t.allocator)
	for field_index in 0 ..< count {
		field_type, field_err := register(t, meta.types[field_index])
		if field_err != nil {
			release_fields(fields, t.allocator)
			return Wire_Type{}, field_err
		}
		append(
			&fields,
			Wire_Field {
				name = clone_string(t.allocator, meta.names[field_index]),
				type = field_type,
			},
		)
	}
	return Wire_Type{kind = .Struct, fields = fields[:]}, nil
}

// release_fields frees a partially built field list.
@(private)
release_fields :: proc(fields: [dynamic]Wire_Field, allocator: mem.Allocator) {
	for field in fields {
		mem.free(string_data(field.name), allocator)
	}
	delete(fields)
}

// build_union builds a union description. `Maybe` needs no special case: in this
// compiler it is a one variant union whose variant is a pointer, which the
// Variant kind already describes.
@(private)
build_union :: proc(
	t: ^Type_Table,
	info: ^Type_Info,
	meta: Type_Info_Union,
) -> (
	Wire_Type,
	Error,
) {
	variants := make([dynamic]int, 0, len(meta.variants), t.allocator)
	for variant in meta.variants {
		id, variant_err := register(t, variant)
		if variant_err != nil {
			delete(variants)
			return Wire_Type{}, variant_err
		}
		append(&variants, id)
	}
	return Wire_Type {
			kind = .Variant,
			count = len(variants),
			no_nil = meta.no_nil,
			variants = variants[:],
		},
		nil
}
