package utils

import "core:bufio"
import "core:fmt"
import "core:mem"
import "core:strings"
import "core:testing"
import "core:time"
import "core:time/datetime"

// test_no_memory_leaks exercises every allocating proc in the package under a
// tracking allocator and verifies that all allocations are freed and that no
// bad (mismatched) frees occur.
@(test)
test_no_memory_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)

	context.allocator = mem.tracking_allocator(&track)

	// conv
	{
		defer delete(itoa(123, allocator = context.allocator), context.allocator)
		defer delete(itoa(u64(18446744073709551615), allocator = context.allocator), context.allocator)
		defer delete(format_float32(1.5, allocator = context.allocator), context.allocator)
		defer delete(format_float64(2.5, allocator = context.allocator), context.allocator)
		defer delete(format_hms_time(0, allocator = context.allocator), context.allocator)
		defer delete(format_hms_time(u64(max(u64)), allocator = context.allocator), context.allocator)
		defer delete(format_hm_time(3661, allocator = context.allocator), context.allocator)
		defer delete(format_ipv4_octets(127, 0, 0, 1, allocator = context.allocator), context.allocator)
		defer delete(format_ipv4_octet_slice([]byte{192, 168, 1, 1}, allocator = context.allocator), context.allocator)
		defer delete(to_string(42, allocator = context.allocator), context.allocator)
	}

	// bcd
	{
		buf := make([]byte, 4, context.allocator)
		defer delete(buf, context.allocator)
		string_to_bcd_slice_be(buf, "12345", 0xFF)
		string_to_bcd_slice_le(buf, "12345", 0xFF)
		defer delete(bcd_to_string_be(buf, allocator = context.allocator), context.allocator)
		defer delete(bcd_to_string_le(buf, allocator = context.allocator), context.allocator)
		defer delete(bcd_to_bytes_be(buf, allocator = context.allocator), context.allocator)
		defer delete(bcd_to_bytes_le(buf, allocator = context.allocator), context.allocator)
	}

	// map
	{
		m := make(map[string]int, 8, context.allocator)
		defer delete(m)
		m["a"] = 1
		m["b"] = 2
		m["c"] = 3

		defer delete(get_map_keys(m, allocator = context.allocator), context.allocator)
		defer delete(get_sorted_map_keys(m, allocator = context.allocator), context.allocator)
		defer delete(get_map_values(m, allocator = context.allocator), context.allocator)

		entries := get_map_entries(m, allocator = context.allocator)
		defer delete(entries.data)
		sorted_entries := get_sorted_map_entries(m, allocator = context.allocator)
		defer delete(sorted_entries.data)

		rev := reversed_map(m, allocator = context.allocator)
		defer delete(rev)

		nil_map_arg: map[string]int
		nil_map := init_map(nil_map_arg, allocator = context.allocator)
		defer delete(nil_map)
		_ = init_map(m, allocator = context.allocator) // no-op on initialized map
	}

	// ranges
	{
		res := merge_nums_to_ranges([]int{1, 2, 4, 5, 9, 10, 11}, allocator = context.allocator)
		defer delete(res, context.allocator)
	}

	// ring buffer
	{
		rb: Ring_Buffer(int)
		ring_buffer_init(&rb, 4, allocator = context.allocator)
		defer delete(rb.data, context.allocator)
		ring_buffer_append(&rb, 1)
		ring_buffer_append(&rb, 2)
	}

	// time
	{
		defer delete(hour12_string(Hour_12{hour = 3, is_pm = true}, allocator = context.allocator), context.allocator)

		sb: strings.Builder
		strings.builder_init(&sb, context.allocator)
		defer strings.builder_destroy(&sb)
		print_standard_month_calendar(strings.to_writer(&sb), datetime.Month.October, 2023, allocator = context.allocator)
	}

	// semver
	{
		defer delete(parse_sem_ver_string_for_sorting("14.3.1", allocator = context.allocator), context.allocator)
	}

	// fuzzy
	{
		identity :: proc(s: string) -> string { return s }
		get_name :: proc(v: int) -> string { return "abc" }
		res := fuzzy_search("ab", []int{1, 2, 3}, identity, get_name, allocator = context.allocator)
		defer delete(res, context.allocator)
	}

	// slice
	{
		defer delete(get_slice_with_unique_elements([]int{1, 1, 2, 3, 3}, allocator = context.allocator), context.allocator)
		defer delete(map_slice([]int{1, 2, 3}, proc(x: int) -> int { return x * 2 }, allocator = context.allocator), context.allocator)

		strs := map_int_slice_to_string([]int{1, 20, 300}, allocator = context.allocator)
		for s in strs {
			delete(s, context.allocator)
		}
		defer delete(strs, context.allocator)

		strs2 := map_to_string_slice([]int{1, 2, 3}, allocator = context.allocator)
		for s in strs2 {
			delete(s, context.allocator)
		}
		defer delete(strs2, context.allocator)

		defer delete(join_slice_to_string([]int{1, 2, 3}, ", ", allocator = context.allocator), context.allocator)
	}

	// strftime
	{
		tz := Timezone{name = "EDT", offset = -4 * 60 * 60}
		defer delete(strftime("%Y-%m-%d %H:%M:%S %Z %z %:z", time.unix(0, 0), tz, allocator = context.allocator), context.allocator)
		buf := append_strftime([]byte{0}, "%Y", time.unix(0, 0), tz, allocator = context.allocator)
		defer delete(buf, context.allocator)
	}

	// string
	{
		defer delete(utf8_to_win1251_soft("Привет", allocator = context.allocator), context.allocator)
		b := utf8_to_win1251_soft("Привет", allocator = context.allocator)
		defer delete(win1251_to_string_soft(b, allocator = context.allocator), context.allocator)
		defer delete(b, context.allocator)
		defer delete(capitalize_string("привет", allocator = context.allocator), context.allocator)
		defer delete(uncapitalize_string("Привет", allocator = context.allocator), context.allocator)
		defer delete(string_collapse_spaces("  a  b ", allocator = context.allocator), context.allocator)
		_ = string_collapse_spaces("a b", allocator = context.allocator) // already clean: no allocation
	}

	// vector2f
	{
		defer delete(vector2f_to_string(new_vector2f(1.5, -2), allocator = context.allocator), context.allocator)
	}

	// yesno (allocates the reader buffer and input strings internally)
	{
		r: strings.Reader
		reader := strings.to_reader(&r, "y\n")
		br: bufio.Reader
		bufio.reader_init(&br, reader)
		defer bufio.reader_destroy(&br)
		yn_sb: strings.Builder
		strings.builder_init(&yn_sb, context.allocator)
		defer strings.builder_destroy(&yn_sb)
		_ = ask_yes_no(reader, strings.to_writer(&yn_sb), "Continue?", false)
	}

	// Sanity: allocations really did go through the tracked allocator.
	testing.expect(
		t,
		track.total_allocation_count > 0,
		fmt.tprintf("expected tracked allocations to happen, got %d", track.total_allocation_count),
	)

	// Leak check: every allocation must be freed, no mismatched frees.
	testing.expect(
		t,
		len(track.bad_free_array) == 0,
		fmt.tprintf("expected no bad frees, got %d", len(track.bad_free_array)),
	)
	testing.expect(
		t,
		len(track.allocation_map) == 0,
		fmt.tprintf("expected no leaked allocations, got %d", len(track.allocation_map)),
	)
}

// test_allocator_param_distinct_context verifies that the allocating procs keep
// working when the passed allocator differs from context.allocator. Any proc
// that frees its temporaries through context.allocator instead of the passed
// one would report live allocations here.
@(test)
test_allocator_param_distinct_context :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator{procedure = counting_allocator_proc, data = &cd}

	// capitalize_string frees its intermediate rune slice internally; it must
	// use the passed allocator for that free.
	s := capitalize_string("привет", alloc)
	testing.expect(t, s == "Привет", fmt.tprintf("capitalize_string got %q", s))
	testing.expect(t, cd.live == 1 && cd.total == 2, fmt.tprintf("capitalize: expected 1 live/2 total, got %d/%d", cd.live, cd.total))
	delete(s, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("capitalize: expected 0 live after delete, got %d", cd.live))

	cd.total = 0

	u := uncapitalize_string("Привет", alloc)
	testing.expect(t, u == "привет", fmt.tprintf("uncapitalize_string got %q", u))
	testing.expect(t, cd.live == 1 && cd.total == 2, fmt.tprintf("uncapitalize: expected 1 live/2 total, got %d/%d", cd.live, cd.total))
	delete(u, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("uncapitalize: expected 0 live after delete, got %d", cd.live))

	cd.total = 0

	// string_collapse_spaces must free its internal builder through allocator.
	c := string_collapse_spaces("  a  b ", alloc)
	testing.expect(t, c == "a b", fmt.tprintf("collapse got %q", c))
	testing.expect(t, cd.live == 1, fmt.tprintf("collapse: expected 1 live, got %d", cd.live))
	delete(c, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("collapse: expected 0 live after delete, got %d", cd.live))

	cd.total = 0

	// print_standard_month_calendar must free its internal padding strings
	// through the passed allocator.
	sb: strings.Builder
	strings.builder_init(&sb, alloc)
	defer strings.builder_destroy(&sb)
	print_standard_month_calendar(strings.to_writer(&sb), datetime.Month.October, 2023, alloc)
	testing.expect(t, cd.live == 1, fmt.tprintf("calendar: expected 1 live (the writer builder), got %d", cd.live))
}

// test_bcd_behavior_parity locks in BCD behavior that mirrors the Go tests.
@(test)
test_bcd_behavior_parity :: proc(t: ^testing.T) {
	// Round trip through string_to_bcd_slice_be / bcd_to_string_be.
	buf := make([]byte, 4)
	defer delete(buf)
	string_to_bcd_slice_be(buf, "1234", 0xFF)
	got := bcd_to_string_be(buf)
	defer delete(got)
	testing.expect(t, got == "1234", fmt.tprintf("be round trip got %q", got))

	// BE vs LE encode the same digits differently.
	be_buf := make([]byte, 3)
	le_buf := make([]byte, 3)
	defer delete(be_buf)
	defer delete(le_buf)
	string_to_bcd_slice_be(be_buf, "12", 0xFF)
	string_to_bcd_slice_le(le_buf, "12", 0xFF)
	testing.expect(t, be_buf[0] == 0x12 && le_buf[0] == 0x21, fmt.tprintf("be=%02X le=%02X", be_buf[0], le_buf[0]))

	// Decoding stops on a nibble greater than 9.
	bad := []byte{0x9A}
	got2 := bcd_to_string_be(bad)
	defer delete(got2)
	testing.expect(t, got2 == "9", fmt.tprintf("nibble > 9 stop got %q", got2))
}
