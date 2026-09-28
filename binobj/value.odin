package binobj

import "base:runtime"
import "core:fmt"
import "core:mem"

// Nil_Value is the `Value` variant that stands for an absent or nil value. It is
// also the zero variant of a union, so a `Value` that was never written reads
// back as this.
Nil_Value :: distinct struct{}

// Bool_Value is a decoded `bool`.
Bool_Value :: distinct bool

// Int_Value is a decoded signed integer.
Int_Value :: distinct i64

// Uint_Value is a decoded unsigned integer, a `rune`, or a `rawptr` address.
// Which one it was is not recoverable: an enum and a `bit_set` also arrive here.
Uint_Value :: distinct u64

// Float_Value is a decoded float.
Float_Value :: distinct f64

// Complex_Value is a decoded complex number.
Complex_Value :: distinct complex128

// Quat_Value is a decoded quaternion.
Quat_Value :: distinct quaternion256

// String_Value is a decoded `string` or `cstring`.
String_Value :: distinct string

// Bytes_Value is a decoded `[]u8`.
Bytes_Value :: distinct []u8

// Struct_Value is a decoded struct. Fields keep the order they were transmitted
// in, with omitted zero fields absent, and each name is the Odin field name.
Struct_Value :: struct {
	names:  []string,
	values: []Value,
}

// Map_Entry is one key/value pair of a decoded map.
Map_Entry :: struct {
	key:   string,
	value: Value,
}

// Variant_Value is a decoded union. `index` is the position of the active
// variant in the union's declaration, or -1 when the union was nil.
Variant_Value :: struct {
	index:  int,
	value:  ^Value,
	is_nil: bool,
}

// Value is a decoded value whose type is described by the stream rather than by
// the caller. It is what `unmarshal_value` returns, and it is the fully
// memory-managed decode path: `destroy_value` releases the whole tree.
//
// The variants are declared as separate types because this compiler has no
// `Name: Type` union syntax. Note also that a `Value` must never be built with
// a compound literal -- `Value{...}` does not compile -- so assign the inner
// value to a `Value`-typed variable instead, and build any struct variant in a
// local first.
Value :: union {
	Nil_Value,
	Bool_Value,
	Int_Value,
	Uint_Value,
	Float_Value,
	Complex_Value,
	Quat_Value,
	String_Value,
	Bytes_Value,
	[]Value,
	[]string,
	Struct_Value,
	[dynamic]Map_Entry,
	^Value,
	Variant_Value,
}

// value_kind is a stable, printable identity for a `Value` variant. It is an
// enum rather than a union index so that it stays meaningful if variants are
// added.
Value_Kind :: enum u8 {
	Nil        = 0,
	Bool       = 1,
	Int        = 2,
	Uint       = 3,
	Float      = 4,
	Complex    = 5,
	Quaternion = 6,
	String     = 7,
	Bytes      = 8,
	List       = 9,
	Names      = 10,
	Struct     = 11,
	Entries    = 12,
	Pointer    = 13,
	Variant    = 14,
}

// kind returns the variant identity of a `Value`.
value_kind :: proc(v: Value) -> Value_Kind {
	#partial switch x in v {
	case Nil_Value:
		return .Nil
	case Bool_Value:
		return .Bool
	case Int_Value:
		return .Int
	case Uint_Value:
		return .Uint
	case Float_Value:
		return .Float
	case Complex_Value:
		return .Complex
	case Quat_Value:
		return .Quaternion
	case String_Value:
		return .String
	case Bytes_Value:
		return .Bytes
	case []Value:
		return .List
	case []string:
		return .Names
	case Struct_Value:
		return .Struct
	case [dynamic]Map_Entry:
		return .Entries
	case ^Value:
		return .Pointer
	case Variant_Value:
		return .Variant
	}
	return .Nil
}

// is_nil reports whether a `Value` is the nil variant, which is how a decoded
// nil pointer, a nil map entry value and a nil `Maybe` all present themselves.
value_is_nil :: proc(v: Value) -> bool {
	return value_kind(v) == .Nil
}

// destroy_value releases every allocation a decoded `Value` tree owns, then
// clears v so that a second call is harmless. It is the counterpart to
// `unmarshal_value`, and the reason that path is preferred over decoding into a
// concrete type: Odin has no reflection-based destructor, so a value decoded
// into a concrete `T` cannot be freed this way.
destroy_value :: proc(v: ^Value, allocator: mem.Allocator) {
	#partial switch x in v^ {
	case String_Value:
		// Not `delete`: only a `[dynamic]` array records the allocator it came
		// from. A `string` does not, so `delete` would hand it back to
		// `context.allocator` and leave the decode's own allocator holding it.
		runtime.delete_string(string(x), allocator)

	case Bytes_Value:
		runtime.delete_slice(bytes_of(x), allocator)

	case []Value:
		for index in 0 ..< len(x) {
			destroy_value(&x[index], allocator)
		}
		runtime.delete_slice(x, allocator)

	case []string:
		for index in 0 ..< len(x) {
			runtime.delete_string(x[index], allocator)
		}
		runtime.delete_slice(x, allocator)

	case Struct_Value:
		for index in 0 ..< len(x.names) {
			runtime.delete_string(x.names[index], allocator)
		}
		runtime.delete_slice(x.names, allocator)
		for index in 0 ..< len(x.values) {
			destroy_value(&x.values[index], allocator)
		}
		runtime.delete_slice(x.values, allocator)

	case [dynamic]Map_Entry:
		// The one variant that is a dynamic array, and the one `delete` gets
		// right on its own, because the array records its allocator.
		for index in 0 ..< len(x) {
			runtime.delete_string(x[index].key, allocator)
			destroy_value(&x[index].value, allocator)
		}
		delete(x)

	case ^Value:
		if x != nil {
			destroy_value(x, allocator)
			mem.free(rawptr(x), allocator)
		}

	case Variant_Value:
		if x.value != nil {
			destroy_value(x.value, allocator)
			mem.free(rawptr(x.value), allocator)
		}

	case:
	// The remaining variants own nothing: a bool, a number, or a nil.
	}
	v^ = Nil_Value{}
}

// clone_value deep copies a `Value` tree into allocator. The result shares
// nothing with the original, so either may be destroyed independently.
clone_value :: proc(v: Value, allocator: mem.Allocator) -> Value {
	#partial switch x in v {
	case String_Value:
		return String_Value(clone_string(allocator, string(x)))

	case Bytes_Value:
		return Bytes_Value(clone_bytes(allocator, bytes_of(x)))

	// The lists below are allocated at exactly their final length and filled by
	// index. That is what lets `destroy_value` release them through the runtime,
	// which frees a slice by its length: a list whose capacity exceeded its
	// length could not be released at all.
	case []Value:
		items := make([]Value, len(x), allocator)
		for item, index in x {
			items[index] = clone_value(item, allocator)
		}
		copied: Value = items
		return copied

	case []string:
		names := make([]string, len(x), allocator)
		for item, index in x {
			names[index] = clone_string(allocator, item)
		}
		copied: Value = names
		return copied

	case Struct_Value:
		names := make([]string, len(x.names), allocator)
		fields := make([]Value, len(x.values), allocator)
		for name, index in x.names {
			names[index] = clone_string(allocator, name)
		}
		for field, index in x.values {
			fields[index] = clone_value(field, allocator)
		}
		tmp := Struct_Value {
			names  = names,
			values = fields,
		}
		return tmp

	case [dynamic]Map_Entry:
		entries := make([dynamic]Map_Entry, 0, len(x), allocator)
		for entry in x {
			pair := Map_Entry {
				key   = clone_string(allocator, entry.key),
				value = clone_value(entry.value, allocator),
			}
			append(&entries, pair)
		}
		// The union's map variant is the dynamic array itself, not a slice over
		// it, so the array is handed over directly.
		copied: Value = entries
		return copied

	case ^Value:
		if x == nil {
			return Nil_Value{}
		}
		inner := clone_value(x^, allocator)
		box, alloc_err := mem.new(Value, allocator)
		if alloc_err != nil {
			return Nil_Value{}
		}
		box^ = inner
		copied: Value = box
		return copied

	case Variant_Value:
		copied := Variant_Value {
			index  = x.index,
			is_nil = x.is_nil,
			value  = nil,
		}
		if x.value != nil {
			inner := clone_value(x.value^, allocator)
			copied.value = &inner
		}
		return copied

	case:
		return v
	}
	return Nil_Value{}
}

// value_equal compares two decoded values structurally. Two values are equal
// when they have the same variant and equal contents; unlike a Go style
// comparison this walks the whole tree rather than stopping at the first
// difference in a deep structure.
value_equal :: proc(a, b: Value, allocator := context.allocator) -> bool {
	if value_kind(a) != value_kind(b) {
		return false
	}
	#partial switch left in a {
	case Nil_Value:
		return true
	case Bool_Value:
		return bool(left) == bool(b.(Bool_Value))
	case Int_Value:
		return i64(left) == i64(b.(Int_Value))
	case Uint_Value:
		return u64(left) == u64(b.(Uint_Value))
	case Float_Value:
		return f64(left) == f64(b.(Float_Value))
	case Complex_Value:
		return complex128(left) == complex128(b.(Complex_Value))
	case Quat_Value:
		return quaternion256(left) == quaternion256(b.(Quat_Value))
	case String_Value:
		return string(left) == string(b.(String_Value))
	case Bytes_Value:
		return bytes_equal(bytes_of(left), bytes_of(b.(Bytes_Value)))
	case []Value:
		right := b.([]Value)
		if len(left) != len(right) {
			return false
		}
		for index in 0 ..< len(left) {
			if !value_equal(left[index], right[index], allocator) {
				return false
			}
		}
		return true
	case []string:
		right := b.([]string)
		if len(left) != len(right) {
			return false
		}
		for index in 0 ..< len(left) {
			if left[index] != right[index] {
				return false
			}
		}
		return true
	case Struct_Value:
		right := b.(Struct_Value)
		if len(left.names) != len(right.names) || len(left.values) != len(right.values) {
			return false
		}
		for index in 0 ..< len(left.names) {
			if left.names[index] != right.names[index] {
				return false
			}
			if !value_equal(left.values[index], right.values[index], allocator) {
				return false
			}
		}
		return true
	case [dynamic]Map_Entry:
		right := b.([dynamic]Map_Entry)
		if len(left) != len(right) {
			return false
		}
		// A map's order is unspecified, so entries are matched by key rather
		// than by position.
		for entry in left {
			found := false
			for other in right {
				if entry.key == other.key {
					found = true
					if !value_equal(entry.value, other.value, allocator) {
						return false
					}
					break
				}
			}
			if !found {
				return false
			}
		}
		return true
	case ^Value:
		right := b.(^Value)
		if left == nil || right == nil {
			return left == nil && right == nil
		}
		return value_equal(left^, right^, allocator)
	case Variant_Value:
		right := b.(Variant_Value)
		if left.index != right.index || left.is_nil != right.is_nil {
			return false
		}
		if left.is_nil {
			return true
		}
		return value_equal(left.value^, right.value^, allocator)
	}
	return false
}

// value_to_string renders a decoded value for logging and for test failures. It
// is not a serializer: it is lossy on purpose, and exists so a failure message
// can show what was actually in the stream.
value_to_string :: proc(v: Value) -> string {
	#partial switch x in v {
	case Nil_Value:
		return "nil"
	case Bool_Value:
		return fmt.tprintf("%v", bool(x))
	case Int_Value:
		return fmt.tprintf("%d", i64(x))
	case Uint_Value:
		return fmt.tprintf("%d", u64(x))
	case Float_Value:
		return fmt.tprintf("%v", f64(x))
	case Complex_Value:
		return fmt.tprintf("%v", complex128(x))
	case Quat_Value:
		return fmt.tprintf("%v", quaternion256(x))
	case String_Value:
		return fmt.tprintf("%q", string(x))
	case Bytes_Value:
		return fmt.tprintf("bytes[%d]", len(x))
	case []Value:
		parts := make([dynamic]string, len(x), context.allocator)
		defer delete(parts)
		for item in x {
			append(&parts, value_to_string(item))
		}
		return fmt.tprintf("[%s]", join(parts[:]))
	case []string:
		return fmt.tprintf("names[%d]", len(x))
	case Struct_Value:
		// The braces are spelled with `%c`: `fmt` reads `{` and `}` as format
		// delimiters, so no verb-led format string can carry a literal brace.
		return fmt.tprintf("struct%c%d fields%c", '{', len(x.names), '}')
	case [dynamic]Map_Entry:
		return fmt.tprintf("map[%d]", len(x))
	case ^Value:
		if x == nil {
			return "nil"
		}
		return fmt.tprintf("&%s", value_to_string(x^))
	case Variant_Value:
		if x.is_nil {
			return "variant(nil)"
		}
		return fmt.tprintf("variant[%d]=%s", x.index, value_to_string(x.value^))
	}
	return "?"
}

// join renders a list of rendered values as a comma separated list, kept local
// so this package does not pull in `core:strings` for one call.
@(private)
join :: proc(parts: []string) -> string {
	out := ""
	for part, index in parts {
		if index > 0 {
			out = fmt.tprintf("%s, %s", out, part)
			continue
		}
		out = part
	}
	return out
}
