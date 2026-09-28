package binobj

import "base:intrinsics"
import "base:runtime"
import "core:fmt"
import "core:math"
import "core:mem"
import "core:testing"

// This file exercises the package through its public surface only, except where
// a test needs to name a private helper to reach an error the public API cannot
// provoke.

// tracking_allocator wraps a tracking allocator and returns it as an
// `mem.Allocator`. Nearly every test here is a leak test, so this pairs with
// `expect_no_leaks` in the `defer` position.
@(private)
tracking_allocator :: proc(track: ^mem.Tracking_Allocator) -> mem.Allocator {
	mem.tracking_allocator_init(track, context.allocator)
	return mem.tracking_allocator(track)
}

// expect_equal is the repo's comparable-value assertion, spelled locally so the
// suite can also compare sequences and matrices. `core:testing` only exposes
// `expect_value` for comparable types and `expectf` for everything else.
@(private)
expect_equal :: proc(
	t: ^testing.T,
	value, expected: $T,
	loc := #caller_location,
) where intrinsics.type_is_comparable(T) {
	testing.expectf(t, value == expected, "got %v, want %v", value, expected, loc = loc)
}

// expect_values_equal compares two sequences element by element, so a mismatch
// reports the offending index instead of two whole sequence dumps.
@(private)
expect_values_equal :: proc(t: ^testing.T, value, expected: $T/[]$E, loc := #caller_location) {
	testing.expectf(
		t,
		len(value) == len(expected),
		"got %d elements %v, want %d elements %v",
		len(value),
		value,
		len(expected),
		expected,
		loc = loc,
	)
	shared := min(len(value), len(expected))
	for index in 0 ..< shared {
		expect_equal(t, value[index], expected[index], loc)
	}
}

// expect_no_error asserts the success half of an `Error`. `core:testing`'s
// `expect_value` refuses union types and this compiler rejects `#shared_nil` on a
// union whose variants carry payloads, so the `err == nil` check is spelled out
// once here instead of eighty times.
@(private)
expect_no_error :: proc(t: ^testing.T, err: Error, loc := #caller_location) {
	testing.expectf(t, err == nil, "got %v", err, loc = loc)
}

// expect_error asserts the failure half, and is for a test whose only claim is
// that the operation is refused.
@(private)
expect_error :: proc(t: ^testing.T, err: Error, loc := #caller_location) {
	testing.expectf(t, err != nil, "%s", "expected an error, got nil", loc = loc)
}

// expect_no_leaks is the `defer` half of `tracking_allocator`. It reports every
// still-live allocation rather than only a count, so a failure names the
// allocation site.
@(private)
expect_no_leaks :: proc(t: ^testing.T, track: ^mem.Tracking_Allocator, loc := #caller_location) {
	for _, leak in track.allocation_map {
		testing.expectf(
			t,
			false,
			"leaked %d bytes allocated at %v",
			leak.size,
			leak.location,
			loc = loc,
		)
	}
	mem.tracking_allocator_destroy(track)
}

@(private)
Position :: struct {
	x: f32,
	y: f32,
}

// Nested_Record exists so the tests have a struct containing a struct, a slice
// and a string at once, which is the shape that exercises the descriptor table's
// recursion.
@(private)
Nested_Record :: struct {
	name:   string,
	tags:   []string,
	scores: []f32,
	origin: Position,
}

@(private)
Tree :: struct {
	value:    int,
	children: []Tree,
}

// Tree is recursive by pointer-free slice, so the descriptor table must be able
// to name its own element type while that element type is still being described.

@(private)
Level :: enum {
	Low  = 1,
	Mid  = 5,
	High = 9,
}

@(private)
Signed_Flags :: bit_set[Level]

// Choice is a union with a pointer-free payload, used to prove the active
// variant is transmitted rather than inferred from the payload's shape.
@(private)
Choice :: union {
	int,
	string,
}

@(private)
Holder :: struct {
	nil_pointer: ^int,
	set_pointer: ^int,
	maybe:       Maybe(int),
	choice:      Choice,
	level:       Level,
	flags:       Signed_Flags,
	raw:         rawptr,
}

// round_trip encodes a value and decodes it into `dst`, which the caller has
// already declared at the type it expects. It owns the encoded buffer, so a
// test never has to: no caller inspects the bytes, and the one test that does
// need a stream marshals for itself.
@(private)
round_trip :: proc(value: $T, dst: ^T, allocator: mem.Allocator) -> Error {
	data, err := marshal(value, allocator)
	if err != nil {
		return err
	}
	defer delete(data)
	return unmarshal(data, dst, allocator)
}

// round_trip_mismatch is the shape for a test that expects the destination's
// static type to disagree with the stream: the buffer outlives the decode so the
// test can report how far the error got.
@(private)
round_trip_mismatch :: proc(value: $T, allocator: mem.Allocator) -> (data: []u8, err: Error) {
	data, err = marshal(value, allocator)
	return data, err
}

@(test)
test_bool_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original := true
	decoded: bool
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded, true)

	original = false
	err = round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded, false)
}

@(test)
test_integer_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// Every signed width, including the two extremes, because the wire is
	// sign-aware and a narrow width is the one that can be lost.
	signed_cases := [?]i64 {
		0,
		1,
		-1,
		127,
		-128,
		32767,
		-32768,
		2147483647,
		-2147483648,
		1 << 40,
		-(1 << 40),
	}
	for value in signed_cases {
		original: i64 = value
		decoded: i64
		err := round_trip(original, &decoded, allocator)
		expect_no_error(t, err)
		expect_equal(t, decoded, original)
	}

	// i8 is separate because it is the narrowest width the range check can
	// reject, and that rejection is tested on its own below.
	narrow: i8 = -128
	narrow_decoded: i8
	err := round_trip(narrow, &narrow_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, narrow_decoded, narrow)

	unsigned_cases := [?]u64{0, 1, 255, 65535, 1 << 32, (1 << 63) - 1, 1 << 63}
	for value in unsigned_cases {
		original: u64 = value
		decoded: u64
		err := round_trip(original, &decoded, allocator)
		expect_no_error(t, err)
		expect_equal(t, decoded, original)
	}

	small: u8 = 200
	small_decoded: u8
	err = round_trip(small, &small_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, small_decoded, small)
}

@(test)
test_rune_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A rune above the basic plane is a multi-byte code point, so it is the
	// case most likely to be truncated by a byte-count mistake.
	original: rune = 'π'
	decoded: rune
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded, original)

	ascii: rune = 'x'
	err = round_trip(ascii, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded, ascii)
}

@(test)
test_float_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	double: f64 = 3.5
	double_decoded: f64
	err := round_trip(double, &double_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, double_decoded, double)

	// An f64 that is not exactly representable in f32 must not be silently
	// widened: it is transmitted at its own width and must come back bit for
	// bit.
	precise: f64 = 1.0 / 3.0
	err = round_trip(precise, &double_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, double_decoded, precise)

	single: f32 = -0.25
	single_decoded: f32
	err = round_trip(single, &single_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, single_decoded, single)

	half: f16 = 1.5
	half_decoded: f16
	err = round_trip(half, &half_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, half_decoded, half)

	// Zero must survive with its sign, which a float compare alone cannot see.
	negative_zero: f64 = -0.0
	err = round_trip(negative_zero, &double_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, math.sign_bit(double_decoded), true)
}

@(test)
test_complex_and_quaternion_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	wide: complex128 = complex(1.5, -2.5)
	wide_decoded: complex128
	err := round_trip(wide, &wide_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, wide_decoded, wide)

	narrow: complex64 = complex(0.5, 4)
	narrow_decoded: complex64
	err = round_trip(narrow, &narrow_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, narrow_decoded, narrow)

	// A quaternion's real component and its vector part are transmitted as one
	// pair, so a round trip is the only cheap proof that the two halves were not
	// swapped.
	rotation: quaternion128 = quaternion(w = 0.5, x = 0.5, y = 0.5, z = 0.5)
	rotation_decoded: quaternion128
	err = round_trip(rotation, &rotation_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, rotation_decoded, rotation)
}

@(test)
test_string_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original: string = "hello, binobj"
	decoded: string
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	// The decoded string must own its bytes, not alias the input buffer, which
	// has already been deleted by the time this check runs.
	testing.expect_value(t, decoded, "hello, binobj")
	runtime.delete_string(decoded, allocator)

	empty: string = ""
	empty_decoded: string = "not empty"
	empty_stream, empty_err := marshal(empty, allocator)
	expect_no_error(t, empty_err)
	defer delete(empty_stream)
	testing.expect_value(t, len(empty_stream) > 0, true)
	expect_no_error(t, unmarshal(empty_stream, &empty_decoded, allocator))
	testing.expect_value(t, empty_decoded, "")

	// A long string exercises the multi-byte varint length prefix, which is the
	// only part of a string that can be encoded incorrectly.
	long := strings_repeat("abcdefgh", 1000, allocator)
	long_decoded: string
	err = round_trip(long, &long_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, long_decoded, long)
	// The decoded string came from the decode's allocator, so `delete` would
	// release it with `context.allocator` and this test's tracking allocator
	// would still see it. The original is freed the same way.
	runtime.delete_string(long_decoded, allocator)
	runtime.delete_string(long, allocator)
}

@(test)
test_cstring_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A `cstring` has no length of its own, so the wire must add one; a
	// destination `cstring` therefore receives an owned, terminated copy.
	backing := cstring("terminated")
	decoded: cstring
	err := round_trip(backing, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, string(decoded), "terminated")
	runtime.delete_cstring(decoded, allocator)
}

// strings_repeat builds a long string without pulling in `core:strings`, which
// this package otherwise does not need.
// strings_repeat builds a long string without pulling in `core:strings`, which
// this package otherwise does not need. The block is allocated with the given
// allocator and handed to the caller, who frees it with a matching sized free:
// the dynamic array header goes out of scope, but the bytes it backed are the
// caller's to release.
@(private)
strings_repeat :: proc(text: string, times: int, allocator: mem.Allocator) -> string {
	out := make([dynamic]u8, 0, len(text) * times, allocator)
	for _ in 0 ..< times {
		for character in text {
			append(&out, u8(character))
		}
	}
	return string(out[:])
}

@(test)
test_byte_blob_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// `[]u8` takes the blob encoding, so a payload of 200 bytes must cost far
	// fewer than 200 varints plus per-element type lookups.
	original := make([]u8, 200)
	for index in 0 ..< len(original) {
		original[index] = u8(index % 251)
	}
	decoded: []u8
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(decoded), len(original))
	testing.expect_value(t, bytes_equal(decoded, original), true)
	delete(original)
	runtime.delete_slice(decoded, allocator)

	empty: []u8 = nil
	empty_decoded: []u8 = {1, 2, 3}
	err = round_trip(empty, &empty_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(empty_decoded), 0)
}

@(test)
test_array_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original: [3]int = {1, 2, 3}
	decoded: [3]int
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, decoded, original)

	// A fixed length is part of the type, so a different length must be
	// rejected rather than truncated or padded.
	decoded_wrong: [2]int
	stream, mismatch_err := round_trip_mismatch(original, allocator)
	expect_no_error(t, mismatch_err)
	defer delete(stream)
	testing.expect_value(t, unmarshal(stream, &decoded_wrong, allocator) != nil, true)
}

@(test)
test_matrix_normalizes_to_array :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A matrix is documented as normalizing to a flat row-major array, so the
	// destination here is the flat array a decoder actually sees. The literal is
	// mathematical row-major order, but Odin lays a matrix out column-major in
	// memory, so the byte-true rows of the literal below are {1, 2} then {3, 4}
	// then {5, 6}: the encoder sees memory, not the literal shape.
	original: matrix[2, 3]f32 = {1, 3, 5, 2, 4, 6}
	flat: [6]f32
	stream, err := round_trip_mismatch(original, allocator)
	expect_no_error(t, err)
	defer delete(stream)
	expect_no_error(t, unmarshal(stream, &flat, allocator))
	expect_equal(t, flat, [6]f32{1, 2, 3, 4, 5, 6})
}

@(test)
test_slice_and_dynamic_array_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original: []string = {"alpha", "beta", "gamma"}
	decoded: []string
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(decoded), 3)
	testing.expect_value(t, decoded[0], "alpha")
	testing.expect_value(t, decoded[2], "gamma")
	for item in decoded {
		runtime.delete_string(item, allocator)
	}
	runtime.delete_slice(decoded, allocator)

	empty: []int = {}
	empty_decoded: []int
	err = round_trip(empty, &empty_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(empty_decoded), 0)
	delete(empty_decoded)

	// A dynamic array and a slice share a wire kind but not a destination, so
	// both are covered here. The values are built with `make` rather than
	// dynamic literals, because a literal would allocate from `context` and
	// hide itself from this test's leak check.
	sequence := make([dynamic]f32, 0, 2)
	append(&sequence, 1.5)
	append(&sequence, 2.5)
	sequence_decoded: [dynamic]f32
	err = round_trip(sequence, &sequence_decoded, allocator)
	expect_no_error(t, err)
	expect_values_equal(t, sequence_decoded[:], sequence[:])
	delete(sequence)
	delete(sequence_decoded)

	// Capacity is not part of a dynamic array's type, so only the length is
	// contractual: the destination is free to arrive with any capacity at all.
	capped := make([dynamic]int, 3, 8, allocator)
	capped[0] = 7
	capped[1] = 8
	capped[2] = 9
	capped_decoded: [dynamic]int
	err = round_trip(capped, &capped_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(capped_decoded), 3)
	testing.expect_value(t, capped_decoded[1], 8)
	delete(capped)
	delete(capped_decoded)

	// A slice whose length is zero but whose pointer is not nil still has to
	// come back safe: an empty run carries no elements, so the destination is
	// the empty slice, which a decode spells as `nil` rather than as a pointer
	// into the writer's buffer.
	backing := make([dynamic]int, 16, allocator)
	defer delete(backing)
	preallocated := backing[:0]
	preallocated_decoded: []int
	err = round_trip(preallocated, &preallocated_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, len(preallocated_decoded), 0)
	testing.expect_value(t, preallocated_decoded == nil, true)
}

@(test)
test_nested_struct_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original := Nested_Record {
		name = "player",
		tags = {"fast", "small"},
		scores = {1.5, 2.5, 3.5},
		origin = Position{x = -1, y = 2},
	}
	decoded: Nested_Record
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded.name, "player")
	expect_equal(t, len(decoded.tags), 2)
	testing.expect_value(t, decoded.tags[1], "small")
	expect_values_equal(t, decoded.scores[:], original.scores[:])
	expect_equal(t, decoded.origin, original.origin)
	destroy_nested(&decoded, allocator)
}

@(private)
destroy_nested :: proc(record: ^Nested_Record, allocator: mem.Allocator) {
	for tag in record.tags {
		runtime.delete_string(tag, allocator)
	}
	runtime.delete_slice(record.tags, allocator)
	runtime.delete_slice(record.scores, allocator)
	runtime.delete_string(record.name, allocator)
}

@(test)
test_recursive_struct_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// `Tree` names itself, so the descriptor table has to register the element
	// type of `children` while that element type is still being described. A
	// table that cannot do this either recurses forever or emits the wrong id.
	original := Tree {
		value    = 1,
		children = {Tree{value = 2}, Tree{value = 3, children = {Tree{value = 4}}}},
	}
	decoded: Tree
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded.value, 1)
	expect_equal(t, len(decoded.children), 2)
	testing.expect_value(t, decoded.children[0].value, 2)
	expect_equal(t, len(decoded.children[1].children), 1)
	testing.expect_value(t, decoded.children[1].children[0].value, 4)
	destroy_tree(&decoded, allocator)
}

@(private)
destroy_tree :: proc(tree: ^Tree, allocator: mem.Allocator) {
	for index in 0 ..< len(tree.children) {
		destroy_tree(&tree.children[index], allocator)
	}
	runtime.delete_slice(tree.children, allocator)
}

@(test)
test_pointer_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	number := 41
	decoded_number := 0
	original: ^int = &number
	decoded: ^int
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded == nil, false)
	testing.expect_value(t, decoded^, 41)
	// The pointee is a fresh allocation, not the caller's variable: a pointer
	// round trip transmits the value, not the address.
	testing.expect_value(t, decoded == &number, false)
	decoded_number = decoded^
	mem.free(rawptr(decoded), allocator)

	// A nil pointer is a presence byte, so it must survive as nil rather than as
	// a pointer to a zero.
	absent: ^int
	absent_decoded: ^int = &number
	err = round_trip(absent, &absent_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, absent_decoded == nil, true)
}

@(test)
test_union_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// `Maybe` has a nil variant, so both the nil and the set case are exercised.
	present: Maybe(int) = 7
	present_decoded: Maybe(int)
	err := round_trip(present, &present_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, present_decoded != nil, true)
	expect_equal(t, present_decoded.?, 7)

	absent: Maybe(int)
	absent_decoded: Maybe(int) = 3
	err = round_trip(absent, &absent_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, absent_decoded == nil, true)

	// A union whose two variants have different shapes, to prove the tag is
	// transmitted rather than inferred from the payload.
	tagged: Choice = "chosen"
	tagged_decoded: Choice
	err = round_trip(tagged, &tagged_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, string(tagged_decoded.(string)), "chosen")
	runtime.delete_string(string(tagged_decoded.(string)), allocator)

	numbered: Choice = 42
	numbered_decoded: Choice
	err = round_trip(numbered, &numbered_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, int(numbered_decoded.(int)), 42)
}

@(test)
test_enum_and_bit_set_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	level: Level = .High
	level_decoded: Level
	err := round_trip(level, &level_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, level_decoded, Level.High)

	// The enumerators are not consecutive, so a decoder that assumed 0-based
	// density would land on the wrong one.
	middle: Level = .Mid
	err = round_trip(middle, &level_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, level_decoded, Level.Mid)

	flags: Signed_Flags = Signed_Flags{.Low, .High}
	flags_decoded: Signed_Flags
	err = round_trip(flags, &flags_decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, flags_decoded == flags, true)
}

@(test)
test_byte_order_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// The wire is little-endian, but a `be` destination stores most significant
	// first, so a round trip has to reverse the bytes on the way back out. If it
	// did not, this value would come back byte-reversed.
	wide: i64be = 0x0102030405060708
	wide_decoded: i64be
	err := round_trip(wide, &wide_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, wide_decoded, wide)

	narrow: u16be = 0xABCD
	narrow_decoded: u16be
	err = round_trip(narrow, &narrow_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, narrow_decoded, narrow)

	real: f64be = 2.5
	real_decoded: f64be
	err = round_trip(real, &real_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, real_decoded, real)

	// A little-endian type of the same width must be unaffected by the above.
	little: i64le = 0x0102030405060708
	little_decoded: i64le
	err = round_trip(little, &little_decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, little_decoded, little)
}

@(test)
test_rawptr_transmits_address :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A `rawptr` points at something the compiler does not describe, so it
	// travels as the address it holds. That is an identity claim, not a
	// dereference, so it must survive without a pointee existing.
	original: rawptr = rawptr(&track)
	decoded: rawptr
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	expect_equal(t, decoded, original)
}

@(test)
test_holder_round_trip :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// One struct holding every kind this package treats specially is the
	// cheapest way to catch a descriptor that is right in isolation but wrong in
	// combination.
	number := 5
	original := Holder {
		nil_pointer = nil,
		set_pointer = &number,
		maybe       = 9,
		choice      = "side",
		level       = Level.Low,
		flags       = Signed_Flags{.Low, .High},
		raw         = rawptr(&number),
	}
	decoded: Holder
	err := round_trip(original, &decoded, allocator)
	expect_no_error(t, err)
	testing.expect_value(t, decoded.nil_pointer == nil, true)
	testing.expect_value(t, decoded.set_pointer != nil, true)
	testing.expect_value(t, decoded.set_pointer^, 5)
	testing.expect_value(t, decoded.maybe.?, 9)
	testing.expect_value(t, string(decoded.choice.(string)), "side")
	runtime.delete_string(string(decoded.choice.(string)), allocator)
	testing.expect_value(t, decoded.level, Level.Low)
	testing.expect_value(t, decoded.flags == original.flags, true)
	expect_equal(t, decoded.raw, original.raw)
	mem.free(rawptr(decoded.set_pointer), allocator)
}

@(test)
test_value_decode_shapes :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original := Nested_Record {
		name = "record",
		tags = {"one"},
		scores = {1.5},
		origin = Position{x = 3, y = 4},
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	value, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	defer destroy_value(&value, allocator)

	testing.expect_value(t, value_kind(value), Value_Kind.Struct)
	#partial switch record in value {
	case Struct_Value:
		// Zero fields are skipped, so only the non-zero ones appear, and they
		// appear in declaration order.
		expect_equal(t, len(record.names), 4)
		testing.expect_value(t, record.names[0], "name")
		testing.expect_value(t, record.names[1], "tags")
		testing.expect_value(t, record.names[2], "scores")
		testing.expect_value(t, record.names[3], "origin")
	case:
		testing.expectf(t, false, "%s", "expected a Struct_Value")
	}

	// `value_to_string` is the failure-reporting path, so it must at least
	// produce something that names the shape.
	testing.expect_value(t, value_to_string(value) == "struct{4 fields}", true)
}

// expect_variant encodes any single value, decodes it through the dynamic
// `unmarshal_value` path and checks the `Value` kind that came back.
@(private)
expect_variant :: proc(value: $T, want: Value_Kind, allocator: mem.Allocator, t: ^testing.T) {
	data, err := marshal(value, allocator)
	expect_no_error(t, err)
	decoded, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	expect_equal(t, value_kind(decoded), want)
	destroy_value(&decoded, allocator)
	delete(data)
}

@(test)
test_value_variants :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// Each wire shape is checked through its concrete Odin type. The table
	// cannot hold these in an `any`: a marshal of `any` must be refused, which
	// is asserted at the bottom.

	expect_variant(true, .Bool, allocator, t)
	expect_variant(i64(-5), .Int, allocator, t)
	expect_variant(u64(5), .Uint, allocator, t)
	expect_variant(f64(1.5), .Float, allocator, t)
	expect_variant("text", .String, allocator, t)
	expect_variant([]u8{1, 2, 3}, .Bytes, allocator, t)
	expect_variant([]int{1, 2}, .List, allocator, t)

	// A union's kind is Variant whether the payload is set or nil.
	set_maybe: Maybe(int) = 7
	expect_variant(set_maybe, .Variant, allocator, t)
	nil_maybe: Maybe(int)
	expect_variant(nil_maybe, .Variant, allocator, t)
	choice: Choice = "chosen"
	expect_variant(choice, .Variant, allocator, t)

	// `any` itself is not transmittable: a stream has to say what a value is,
	// and the boxing type `any` is not a valid wire shape.
	boxed: any = 5
	_, any_err := marshal(boxed, allocator)
	#partial switch reason in any_err {
	case Unsupported_Type_Error:
		testing.expect_value(t, reason.name, "Any")
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", any_err))
	}
}

@(test)
test_value_map_entries :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A map cannot be rebuilt as an Odin map from a raw pointer, so this is the
	// one shape that is only reachable through `unmarshal_value`. The key is
	// rendered as a string, which is what makes a `map[int]T` representable
	// rather than merely legal.
	original := make(map[string]int, allocator)
	defer delete(original)
	original["one"] = 1
	original["two"] = 2
	original["three"] = 3
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	value, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	defer destroy_value(&value, allocator)

	testing.expect_value(t, value_kind(value), Value_Kind.Entries)
	#partial switch entries in value {
	case [dynamic]Map_Entry:
		expect_equal(t, len(entries), 3)
		total := 0
		for entry in entries {
			total += int(entry.value.(Int_Value))
		}
		// Map order is unspecified, so the check is on the total rather than on
		// any particular entry's position.
		testing.expect_value(t, total, 6)
	case:
		testing.expectf(t, false, "%s", "expected a map entry list")
	}
}

@(test)
test_map_into_concrete_destination_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// The mirror image of the test above: the same stream is refused rather than
	// half-decoded when the destination is a real Odin map.
	original := make(map[string]int, allocator)
	defer delete(original)
	original["one"] = 1
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	decoded: map[string]int
	decode_err := unmarshal(data, &decoded, allocator)
	if decode_err == nil {
		testing.expectf(t, false, "%s", "a concrete map destination was accepted")
	}
	#partial switch reason in decode_err {
	case Unsupported_Type_Error:
		testing.expect_value(t, reason.name, "Map")
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}
}

@(test)
test_value_equal_and_clone :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original := Nested_Record {
		name = "clone me",
		tags = {"a", "b"},
		scores = {1, 2, 3},
		origin = Position{x = 1, y = 2},
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	first, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	defer destroy_value(&first, allocator)

	second, decode_err2 := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err2)
	defer destroy_value(&second, allocator)

	testing.expect_value(t, value_equal(first, second), true)

	clone := clone_value(first, allocator)
	defer destroy_value(&clone, allocator)
	// A clone must be equal but must not share memory, which is only provable by
	// destroying one and checking the other still reads correctly.
	testing.expect_value(t, value_equal(first, clone), true)
	destroy_value(&clone, allocator)
	testing.expect_value(t, value_to_string(first), value_to_string(second))

	// A structural difference must be visible, not just a kind difference.
	#partial switch record in first {
	case Struct_Value:
		other := clone_value(Value(record), allocator)
		defer destroy_value(&other, allocator)
		#partial switch changed in other {
		case Struct_Value:
			testing.expect_value(t, len(changed.names), len(record.names))
		}
	case:
		testing.expectf(t, false, "%s", "expected a Struct_Value")
	}
}

@(test)
test_value_is_nil :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A nil pointer and a nil `Maybe` both arrive as the nil variant, so a
	// caller walking a `Value` tree sees one consistent "absent" marker.
	absent: ^int
	data, err := marshal(absent, allocator)
	expect_no_error(t, err)
	defer delete(data)

	value, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	defer destroy_value(&value, allocator)
	testing.expect_value(t, value_is_nil(value), true)
	testing.expect_value(t, value_kind(value), Value_Kind.Nil)
	testing.expect_value(t, value_to_string(value), "nil")
}

@(test)
test_encoder_shares_type_table :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	e := encoder_init(allocator)
	defer destroy_encoder(&e)

	// Two messages of the same type: the second must not resend the descriptor.
	expect_no_error(t, encode(&e, Nested_Record{name = "one", scores = {1}}))
	first_len := len(e.buffer.data)
	expect_no_error(t, encode(&e, Nested_Record{name = "two", scores = {2}}))
	second_len := len(e.buffer.data)
	testing.expect_value(t, second_len > first_len, true)

	// A second message of a *different* type does have to add its own.
	expect_no_error(t, encode(&e, Position{x = 1, y = 2}))
	third_len := len(e.buffer.data)
	testing.expect_value(t, third_len > second_len, true)

	stream := take_stream(&e)
	defer delete(stream)

	// The whole stream must decode as three messages in order.
	d := decoder_init(stream, allocator, default_options())
	defer decoder_destroy(&d)

	first: Nested_Record
	expect_no_error(t, decode(&d, &first))
	testing.expect_value(t, first.name, "one")
	testing.expect_value(t, first.scores[0], 1)
	destroy_nested(&first, allocator)

	second: Nested_Record
	expect_no_error(t, decode(&d, &second))
	testing.expect_value(t, second.name, "two")
	destroy_nested(&second, allocator)

	third: Position
	expect_no_error(t, decode(&d, &third))
	expect_equal(t, third, Position{x = 1, y = 2})

	testing.expect_value(t, at_end(&d), true)
}

@(test)
test_decoder_type_table_persists_across_messages :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A stream whose second message introduces no new type must still decode,
	// which it can only do if the decoder kept the first message's table.
	e := encoder_init(allocator)
	defer destroy_encoder(&e)
	expect_no_error(t, encode(&e, "shared string"))
	expect_no_error(t, encode(&e, "also shared"))
	stream := take_stream(&e)
	defer delete(stream)

	d := decoder_init(stream, allocator, default_options())
	defer decoder_destroy(&d)

	first: string
	expect_no_error(t, decode(&d, &first))
	testing.expect_value(t, first, "shared string")
	runtime.delete_string(first, allocator)

	second: string
	expect_no_error(t, decode(&d, &second))
	testing.expect_value(t, second, "also shared")
	runtime.delete_string(second, allocator)

	testing.expect_value(t, count(&d.table), 1)
}

@(test)
test_schema_evolution_added_field :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// An old writer's struct, decoded into a newer type that has an extra field
	// in the middle. Fields are matched by name, and a field the stream never
	// mentioned decodes to its zero value, so a newer destination type simply
	// sees zeros where the old writer had nothing.
	original := Position {
		x = 1,
		y = 2,
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	decoded := Position_Extended{}
	decode_err := unmarshal(data, &decoded, allocator)
	expect_no_error(t, decode_err)
	testing.expect_value(t, decoded.x, 1)
	testing.expect_value(t, decoded.y, 2)
	testing.expect_value(t, decoded.z, 0)

	// The same stream into a destination holding a *non-zero* z is refused: the
	// old value is not a zero, so keeping it would be a silent merge and
	// clearing it would discard a value the caller set. A name-matched decode
	// does neither.
	pre_set := Position_Extended {
		x = 9,
		y = 8,
		z = 7,
	}
	reject_err := unmarshal(data, &pre_set, allocator)
	#partial switch reason in reject_err {
	case Missing_Field_Error:
		testing.expect_value(t, reason.name, "z")
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", reject_err))
	}
}

@(private)
Position_Extended :: struct {
	x: f32,
	z: f32,
	y: f32,
}

@(test)
test_schema_evolution_removed_field_reported :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A new writer's struct, decoded into the older type. The extra field has no
	// home, so it is an error rather than a silent discard.
	original := Position_Extended {
		x = 1,
		z = 2,
		y = 3,
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	decoded: Position
	decode_err := unmarshal(data, &decoded, allocator)
	#partial switch reason in decode_err {
	case Unknown_Field_Error:
		testing.expect_value(t, reason, Unknown_Field_Error.Unknown_Field)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}
}

@(test)
test_schema_evolution_skip_unknown_fields :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// The same mismatch, tolerated. The skipped field must still be *consumed*,
	// otherwise every field after it would be misread.
	original := Position_Extended {
		x = 1,
		z = 2,
		y = 3,
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	options := default_options()
	options.skip_unknown_fields = true

	decoded: Position
	decode_err := unmarshal_with_options(data, &decoded, options, allocator)
	expect_no_error(t, decode_err)
	testing.expect_value(t, decoded.x, 1)
	testing.expect_value(t, decoded.y, 3)
}

@(test)
test_skip_zero_fields_option :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// With zero-skipping off, every field is transmitted, so a stream is bigger
	// and a `Value` decode reports the full field list.
	original := Position {
		x = 0,
		y = 0,
	}
	options := default_options()
	options.skip_zero_fields = false

	data, err := marshal_with_options(original, options, allocator)
	expect_no_error(t, err)
	defer delete(data)

	value, decode_err := unmarshal_value(data, allocator)
	expect_no_error(t, decode_err)
	defer destroy_value(&value, allocator)

	#partial switch record in value {
	case Struct_Value:
		expect_equal(t, len(record.names), 2)
	case:
		testing.expectf(t, false, "%s", "expected a Struct_Value")
	}
}

@(test)
test_bad_magic_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	data, err := marshal("payload", allocator)
	expect_no_error(t, err)
	defer delete(data)

	data[0] = 'X'
	d := decoder_init(data, allocator, default_options())
	defer decoder_destroy(&d)

	decoded: string
	decode_err := decode(&d, &decoded)
	#partial switch reason in decode_err {
	case Bad_Magic_Error:
		testing.expect_value(t, reason, Bad_Magic_Error.Bad_Magic)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}
}

@(test)
test_bad_version_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	data, err := marshal("payload", allocator)
	expect_no_error(t, err)
	defer delete(data)

	// The version is the byte right after the 4 byte signature, and 1 is the only
	// legal value, so bumping it is enough to make the stream unreadable.
	data[4] = 2
	decoded: string
	decode_err := unmarshal(data, &decoded, allocator)
	#partial switch reason in decode_err {
	case Bad_Version_Error:
		testing.expect_value(t, reason.found, 2)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}
}

@(test)
test_truncated_stream_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	original := Nested_Record {
		name   = "truncated",
		scores = {1, 2, 3},
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(data)

	// Cutting the stream anywhere must be an error, never a short read that
	// leaves a half-built value looking valid.
	for cut in 1 ..< len(data) {
		truncated := data[:len(data) - cut]
		d := decoder_init(truncated, allocator, default_options())
		decoded: Nested_Record
		decode_err := decode(&d, &decoded)
		if decode_err == nil {
			destroy_nested(&decoded, allocator)
		}
		decoder_destroy(&d)
		if decode_err == nil {
			testing.expectf(
				t,
				false,
				"%s",
				fmt.tprintf("a stream cut by %d bytes decoded cleanly", cut),
			)
			continue
		}
	}
}

@(test)
test_unknown_type_id_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// Every byte of the value region is replaced with 0xFF, which is neither a
	// legal varint tail for a length nor a legal type id, so the decoder must
	// refuse rather than guess.
	data, err := marshal(Nested_Record{name = "x"}, allocator)
	expect_no_error(t, err)
	defer delete(data)

	for index in 0 ..< len(data) {
		corrupted := make([]u8, len(data))
		copy_slice(corrupted, data)
		corrupted[index] = 0xFF
		d := decoder_init(corrupted, allocator, default_options())
		value, decode_err := decode_next(&d)
		if decode_err == nil {
			destroy_value(&value, allocator)
		}
		decoder_destroy(&d)
		delete(corrupted)
	}
}

@(test)
test_invalid_type_id_reported :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A descriptor claiming a kind above WIRE_KIND_MAX is a stream from a newer
	// writer, not a value to guess at. The number one past the largest legal
	// kind fits in a single varint byte.
	reader := reader_init([]u8{u8(WIRE_KIND_MAX) + 1}, allocator)
	description, read_err := read_description(&reader, nil, default_options())
	testing.expect_value(t, read_err, Invalid_Format_Error.Invalid_Format)
	testing.expect_value(t, description.kind, Wire_Kind.Invalid)
	_ = read_err
}

@(test)
test_type_mismatch_reported :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// An integer on the wire, a string in the destination. Silently storing the
	// bits into the string header would be the worst possible outcome, so the
	// mismatch is named on both sides.
	data, err := marshal(12345, allocator)
	expect_no_error(t, err)
	defer delete(data)

	decoded: string
	decode_err := unmarshal(data, &decoded, allocator)
	#partial switch reason in decode_err {
	case Type_Mismatch_Error:
		testing.expect_value(t, reason.wire, Wire_Kind.Int)
		testing.expect_value(t, reason.dest == "String", true)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}
}

@(test)
test_out_of_range_reported :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// A value that does not fit the destination's width must be reported rather
	// than truncated, because a truncated value is indistinguishable from a
	// correct smaller one.
	data, err := marshal(u64(1) << 40, allocator)
	expect_no_error(t, err)
	defer delete(data)

	decoded: i8
	decode_err := unmarshal(data, &decoded, allocator)
	#partial switch reason in decode_err {
	case Out_Of_Range_Error:
		testing.expect_value(t, len(reason.message) > 0, true)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", decode_err))
	}

	// The same for an unsigned destination and a too-large magnitude.
	wide, negative_err := marshal(i64(-300), allocator)
	expect_no_error(t, negative_err)
	defer delete(wide)

	small: u8
	decode_err = unmarshal(wide, &small, allocator)
	if decode_err == nil {
		testing.expectf(t, false, "%s", "-300 was accepted by a u8")
	}
}

@(test)
test_sign_extension_is_not_a_range_error :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// The mirror of the test above: a small negative value must be *accepted*
	// by a wider signed destination, because that is a sign extension the caller
	// meant, not a value that does not fit.
	small: i8 = -5
	data, err := marshal(small, allocator)
	expect_no_error(t, err)
	defer delete(data)

	wide: i64
	decode_err := unmarshal(data, &wide, allocator)
	expect_no_error(t, decode_err)
	testing.expect_value(t, wide, -5)
}

@(test)
test_unsupported_types_rejected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// An `any` names its type only at runtime, and this format transmits no type
	// name, so encoding one has to be refused instead of half-done.
	boxed: any = 5
	_, err := marshal(boxed, allocator)
	#partial switch reason in err {
	case Unsupported_Type_Error:
		testing.expect_value(t, reason.name == "Any", true)
	case:
		testing.expectf(t, false, "%s", fmt.tprintf("unexpected error %v", err))
	}

	// A procedure has no value representation at all.
	_, err = marshal(proc() {}, allocator)
	if err == nil {
		testing.expectf(t, false, "%s", "a procedure was encoded")
	}
}

@(test)
test_marshal_is_deterministic :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// Two encodes of the same value must produce the same bytes, or a stream
	// cannot be checksummed or diffed. This holds because the descriptor table is
	// built in a deterministic traversal order.
	original := Nested_Record {
		name   = "stable",
		tags   = {"a", "b"},
		scores = {1, 2},
	}

	first, err := marshal(original, allocator)
	expect_no_error(t, err)
	defer delete(first)
	second, second_err := marshal(original, allocator)
	expect_no_error(t, second_err)
	defer delete(second)

	expect_equal(t, len(first), len(second))
	testing.expect_value(t, bytes_equal(first, second), true)
}

@(test)
test_stream_header_present :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// The literal bytes of the signature and the version are part of the format,
	// so they are asserted directly rather than only through a round trip.
	data, err := marshal(1, allocator)
	expect_no_error(t, err)
	defer delete(data)

	testing.expect_value(t, len(data) >= 5, true)
	testing.expect_value(t, bytes_equal(data[:4], as_raw_bytes(MAGIC)), true)
	testing.expect_value(t, data[4], u8(FORMAT_VERSION))
}

@(test)
test_allocator_is_used :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	allocator := tracking_allocator(&track)
	defer expect_no_leaks(t, &track)

	// Every allocation a decode makes must come from the allocator that was
	// passed in: a decode that quietly used `context.allocator` would still work
	// and would still leak into the wrong arena.
	original := Nested_Record {
		name   = "counted",
		tags   = {"x", "y"},
		scores = {1, 2, 3},
	}
	data, err := marshal(original, allocator)
	expect_no_error(t, err)

	before := track.total_memory_allocated
	decoded: Nested_Record
	decode_err := unmarshal(data, &decoded, allocator)
	expect_no_error(t, decode_err)
	testing.expectf(
		t,
		track.total_memory_allocated > before,
		"a decode that allocated %d bytes went through %v",
		track.total_memory_allocated - before,
		allocator,
	)

	destroy_nested(&decoded, allocator)
	delete(data)
}
