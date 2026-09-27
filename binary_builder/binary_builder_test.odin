package binary_builder

import "core:fmt"
import "core:mem"
import "core:os"
import "core:slice"
import "core:testing"

Test_Header :: struct {
	id:      u32,
	version: u8,
}

@(private = "file")
live_allocations :: proc(track: ^mem.Tracking_Allocator) -> int {
	count := 0
	for _, _ in track.allocation_map {
		count += 1
	}
	return count
}

@(test)
test_create_destroy_empty :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	b := binary_builder_create()
	testing.expect(t, binary_builder_offset(&b) == 0, "empty builder starts at offset 0")
	binary_builder_destroy(&b)

	testing.expectf(t, live_allocations(&track) == 0, "leaked %v allocations", live_allocations(&track))
	testing.expect(t, len(track.bad_free_array) == 0, "no bad/double frees")
}

@(test)
test_append_string_offsets :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off1 := binary_builder_append_string(&b, "hello")
	off2 := binary_builder_append_string(&b, " world")

	testing.expect(t, off1 == 0, "first append at offset 0")
	testing.expect(t, off2 == 5, "second append at offset 5")
	testing.expect(t, binary_builder_offset(&b) == 11, "total length 11")
	testing.expect(
		t,
		string(b.data[:]) == "hello world",
		fmt.tprintf("data = %q", string(b.data[:])),
	)
}

@(test)
test_append_string_with_nil :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off := binary_builder_append_string_with_nil(&b, "abc")
	testing.expect(t, off == 0, "starts at offset 0")
	testing.expect(t, binary_builder_offset(&b) == 4, "length includes nil terminator")
	testing.expect(t, string(b.data[:3]) == "abc", "string bytes present")
	testing.expect(t, b.data[3] == 0, "trailing nil byte")
}

@(test)
test_append_cstring :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off := binary_builder_append_cstring_with_nil(&b, cstring("abc"))
	testing.expect(t, off == 0, "with_nil starts at offset 0")
	testing.expect(t, binary_builder_offset(&b) == 4, "with_nil includes terminator")
	testing.expect(t, string(b.data[:3]) == "abc", "with_nil string bytes present")
	testing.expect(t, b.data[3] == 0, "with_nil trailing nil byte")

	// A cstring pointing into a buffer with bytes after the NUL must stop there.
	embedded_bytes := []u8{'k', 'e', 'y', 0, 'j', 'u', 'n', 'k'}
	embedded := string(embedded_bytes)
	cstr := cstring(raw_data(embedded))
	off = binary_builder_append_cstring(&b, cstr)
	testing.expect(t, off == 4, "append_cstring follows previous")
	testing.expect(t, string(b.data[4:7]) == "key", "append_cstring stops at NUL")
	testing.expect(
		t,
		binary_builder_offset(&b) == 7,
		"append_cstring emits no terminator",
	)
}

@(test)
test_copy_cstring_at :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	binary_builder_reserve_bytes(&b, 8)
	binary_builder_copy_cstring_at(&b, cstring("ab"), 3)
	expected := []u8{0, 0, 0, 'a', 'b', 0, 0, 0}
	testing.expect(
		t,
		mem.compare(b.data[:], expected) == 0,
		fmt.tprintf("data = %v", b.data[:]),
	)
}

@(test)
test_append_u32le_and_u64le :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off_u32 := binary_builder_append_u32le(&b, u32le(0x01020304))
	off_u64 := binary_builder_append_u64le(&b, u64le(0x1122334455667788))

	testing.expect(t, off_u32 == 0, "u32 at offset 0")
	testing.expect(t, off_u64 == 4, "u64 at offset 4")
	testing.expect(t, binary_builder_offset(&b) == 12, "total 12 bytes")

	expect_bytes := []u8{0x04, 0x03, 0x02, 0x01, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11}
	testing.expect(
		t,
		mem.compare(b.data[:], expect_bytes) == 0,
		fmt.tprintf("data = %v", b.data[:]),
	)
}

@(test)
test_append_integer_widths :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	o := binary_builder_append_u8(&b, 0xAB)
	testing.expect(t, o == 0 && b.data[0] == 0xAB, "u8")

	o = binary_builder_append_i8(&b, -1)
	testing.expect(t, o == 1 && b.data[1] == 0xFF, "i8")

	o = binary_builder_append_u16le(&b, 0x1122)
	testing.expect(t, o == 2 && b.data[2] == 0x22 && b.data[3] == 0x11, "u16le")

	o = binary_builder_append_i16le(&b, -2)
	testing.expect(t, o == 4 && b.data[4] == 0xFE && b.data[5] == 0xFF, "i16le")

	o = binary_builder_append_i32le(&b, 0x01020304)
	testing.expect(t, o == 6, "i32le offset")
	expect_i32 := []u8{0x04, 0x03, 0x02, 0x01}
	testing.expect(
		t,
		mem.compare(b.data[6:10], expect_i32) == 0,
		fmt.tprintf("i32le bytes = %v", b.data[6:10]),
	)

	o = binary_builder_append_i64le(&b, 0x1122334455667788)
	testing.expect(t, o == 10, "i64le offset")
	expect_i64 := []u8{0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11}
	testing.expect(
		t,
		mem.compare(b.data[10:18], expect_i64) == 0,
		fmt.tprintf("i64le bytes = %v", b.data[10:18]),
	)

	o = binary_builder_append_u32le(&b, 0xAABBCCDD)
	o = binary_builder_append_u64le(&b, 0x0102030405060708)
	testing.expect(t, o == 22, "u64le follows u32le")
	testing.expect(t, binary_builder_offset(&b) == 30, "total 30 bytes")
	expect_tail := []u8{0xDD, 0xCC, 0xBB, 0xAA, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01}
	testing.expect(
		t,
		mem.compare(b.data[18:], expect_tail) == 0,
		fmt.tprintf("tail bytes = %v", b.data[18:]),
	)
}

@(test)
test_append_floats :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	o := binary_builder_append_f32le(&b, 1.5)
	testing.expect(t, o == 0, "f32le offset")
	expect_f32 := []u8{0x00, 0x00, 0xC0, 0x3F}
	testing.expect(
		t,
		mem.compare(b.data[0:4], expect_f32) == 0,
		fmt.tprintf("f32le bytes = %v", b.data[0:4]),
	)

	o = binary_builder_append_f64le(&b, 1.5)
	testing.expect(t, o == 4, "f64le offset")
	expect_f64 := []u8{0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF8, 0x3F}
	testing.expect(
		t,
		mem.compare(b.data[4:12], expect_f64) == 0,
		fmt.tprintf("f64le bytes = %v", b.data[4:12]),
	)
}

@(test)
test_append_bool :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	o_true := binary_builder_append_bool(&b, true)
	o_false := binary_builder_append_bool(&b, false)

	testing.expect(t, o_true == 0, "true at offset 0")
	testing.expect(t, o_false == 1, "false at offset 1")
	testing.expect(t, binary_builder_offset(&b) == 2, "one byte per bool")
	testing.expect(t, b.data[0] == 1 && b.data[1] == 0, "true=1, false=0")
}

@(test)
test_append_struct_and_create_with_header :: proc(t: ^testing.T) {
	hdr := Test_Header{id = 0xCAFEBABE, version = 3}
	expected := mem.any_to_bytes(hdr)

	b := binary_builder_create()
	defer binary_builder_destroy(&b)
	binary_builder_append_struct(&b, &hdr)
	testing.expect(
		t,
		mem.compare(b.data[:], expected) == 0,
		fmt.tprintf("struct bytes = %v", b.data[:]),
	)

	b2 := binary_builder_create_with_header(&hdr)
	defer binary_builder_destroy(&b2)
	testing.expect(
		t,
		mem.compare(b2.data[:], expected) == 0,
		"create_with_header prefixes the raw struct bytes",
	)
	testing.expect(t, binary_builder_offset(&b2) == size_of(Test_Header), "header offset")

	off := binary_builder_append_string(&b2, "body")
	testing.expect(t, off == size_of(Test_Header), "string follows header")
	expected_full := make([]byte, len(expected) + 4)
	defer delete(expected_full)
	body := "body"
	copy(expected_full[:len(expected)], expected[:])
	copy(expected_full[len(expected):], transmute([]u8)body)
	testing.expect(
		t,
		mem.compare(b2.data[:], expected_full) == 0,
		fmt.tprintf("full = %v", b2.data[:]),
	)
}

@(test)
test_reserve_bytes_zeroed :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off := binary_builder_reserve_bytes(&b, 4)
	testing.expect(t, off == 0, "reserve returns current offset")
	testing.expect(t, binary_builder_offset(&b) == 4, "length grown by 4")
	all_zero := true
	for byte in b.data[:] {
		all_zero &= byte == 0
	}
	testing.expect(t, all_zero, "newly reserved bytes are zeroed")

	off2 := binary_builder_append_u32le(&b, u32le(0xDEADBEEF))
	testing.expect(t, off2 == 4, "append continues after reserved region")
}

@(test)
test_reserve_slice :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	nums := []u32{1, 2, 3}
	off := binary_builder_reserve_slice(&b, nums)
	testing.expect(t, off == 0, "reserve_slice returns current offset")
	testing.expect(t, binary_builder_offset(&b) == 12, "3 * u32 = 12 bytes reserved")
	all_zero := true
	for byte in b.data[:] {
		all_zero &= byte == 0
	}
	testing.expect(t, all_zero, "reserved slice region is zeroed")
}

@(test)
test_copy_slice_at :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	binary_builder_reserve_bytes(&b, 8)

	nums := []u16{0x1122, 0x3344}
	copy_off := 2
	binary_builder_copy_slice_at(&b, nums, copy_off)

	expected := []u8{0, 0, 0x22, 0x11, 0x44, 0x33, 0, 0}
	testing.expect(
		t,
		mem.compare(b.data[:], expected) == 0,
		fmt.tprintf("data = %v", b.data[:]),
	)

	partial := []u32{0x0A0B0C0D}
	binary_builder_copy_slice_at(&b, partial, 6)
	testing.expect(
		t,
		b.data[6] == 0x0D && b.data[7] == 0x0C,
		"copy truncates at the buffer end, no overflow",
	)
}

@(test)
test_append_bytes_and_slice :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off1 := binary_builder_append_bytes(&b, []u8{0xDE, 0xAD, 0xBE, 0xEF})
	testing.expect(t, off1 == 0, "append_bytes at offset 0")
	testing.expect(t, binary_builder_offset(&b) == 4, "4 raw bytes appended")

	nums := []u16{0x1000, 0x2000, 0x3000}
	expected := slice.to_bytes(nums)
	off2 := binary_builder_append_slice(&b, nums)
	testing.expect(t, off2 == 4, "append_slice follows raw bytes")
	testing.expect(t, binary_builder_offset(&b) == 10, "3 * u16 = 6 bytes appended")
	testing.expect(
		t,
		mem.compare(b.data[4:], expected) == 0,
		fmt.tprintf("slice bytes = %v", b.data[4:]),
	)
}

@(test)
test_copy_string_at :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	off := binary_builder_append_string(&b, "xxxxxxxxx")
	binary_builder_copy_string_at(&b, "abc", off)
	testing.expect(
		t,
		string(b.data[:]) == "abcxxxxxx",
		fmt.tprintf("data = %q", string(b.data[:])),
	)
	testing.expect(
		t,
		binary_builder_offset(&b) == 9,
		"copy_string_at overwrites in place, does not grow",
	)
}

@(test)
test_clear :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)

	binary_builder_append_string_with_nil(&b, "junk")
	testing.expect(t, binary_builder_offset(&b) == 5, "built something first")

	binary_builder_clear(&b)
	testing.expect(t, binary_builder_offset(&b) == 0, "clear resets length to 0")
	testing.expect(t, cap(b.data) >= 5, "clear keeps the backing buffer")

	off := binary_builder_append_string(&b, "fresh")
	testing.expect(t, off == 0 && binary_builder_offset(&b) == 5, "builder is reusable after clear")
}

@(test)
test_write_to_file :: proc(t: ^testing.T) {
	b := binary_builder_create()
	defer binary_builder_destroy(&b)
	binary_builder_append_string_with_nil(&b, "binary_builder")

	dir, err := os.temp_directory(context.temp_allocator)
	testing.expect(t, err == nil, fmt.tprint("temp_directory:", err))
	if err != nil {
		return
	}
	path := fmt.tprintf("%v/binary_builder_test.bin", dir)
	defer os.remove(path)

	werr := binary_builder_write_to_file(&b, path)
	testing.expect(t, werr == nil, fmt.tprint("write_to_file:", werr))

	data, rerr := os.read_entire_file(path, context.temp_allocator)
	testing.expect(t, rerr == nil, fmt.tprint("read_entire_file:", rerr))
	testing.expect(
		t,
		mem.compare(data, b.data[:]) == 0,
		fmt.tprintf("file bytes = %v", data),
	)
}