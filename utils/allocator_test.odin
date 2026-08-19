package utils

import "base:runtime"
import "core:bufio"
import "core:fmt"
import "core:mem"
import "core:strings"
import "core:testing"
import "core:time"
import "core:time/datetime"

// Counting_Allocator_Data tracks live allocations made through the
// counting allocator used by the allocator-parameter tests below.
Counting_Allocator_Data :: struct {
	live:  int,
	total: int,
}

// counting_allocator_proc is a minimal allocator that counts how many
// allocations are live at any moment. It is backed by the heap allocator
// directly (not context.allocator) so that it keeps working when a proc
// temporarily reassigns context.allocator to this allocator (as make_map does).
counting_allocator_proc :: proc(
	data: rawptr,
	mode: mem.Allocator_Mode,
	size, alignment: int,
	old_mem: rawptr,
	old_size: int,
	loc := #caller_location,
) -> (
	result: []byte,
	err: mem.Allocator_Error,
) {
	cd := cast(^Counting_Allocator_Data)data
	heap := runtime.heap_allocator()
	switch mode {
	case .Alloc, .Alloc_Non_Zeroed:
		res, e := heap.procedure(heap.data, mode, size, alignment, nil, 0, loc)
		if e == .None {
			cd.total += 1
			cd.live += 1
		}
		return res, e
	case .Free:
		heap.procedure(heap.data, .Free, 0, 0, old_mem, old_size, loc)
		cd.live -= 1
		return nil, .None
	case .Resize, .Resize_Non_Zeroed:
		return heap.procedure(heap.data, mode, size, alignment, old_mem, old_size, loc)
	case .Query_Info:
		info := (^mem.Allocator_Query_Info)(old_mem)
		if info != nil {
			info.pointer = nil
		}
		return nil, .None
	case .Free_All:
		return nil, .None
	case .Query_Features:
		set := (^mem.Allocator_Mode_Set)(old_mem)
		if set != nil {
			set^ = {.Alloc, .Alloc_Non_Zeroed, .Free, .Resize, .Query_Features, .Query_Info}
		}
		return nil, .None
	}
	return nil, .None
}

@(test)
test_allocator_parameter_respected :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator {
		procedure = counting_allocator_proc,
		data      = &cd,
	}

	// itoa must allocate the returned string with the given allocator.
	s := itoa(123, alloc)
	testing.expect(t, s == "123", fmt.tprintf("itoa got %q", s))
	testing.expect(
		t,
		cd.live == 1 && cd.total == 1,
		fmt.tprintf("itoa: expected 1 live/1 total, got %d/%d", cd.live, cd.total),
	)
	delete(s, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("itoa: expected 0 live after delete, got %d", cd.live),
	)

	// Reset counters before the strftime section.
	cd.total = 0

	// strftime must use the allocator for its internal buffer and the result.
	edt := Timezone {
		name   = "EDT",
		offset = -4 * 60 * 60,
	}
	f := strftime("%Y-%m-%d %z", time.unix(0, 0), edt, alloc)
	testing.expect(t, f == "1970-01-01 -0400", fmt.tprintf("strftime got %q", f))
	testing.expect(
		t,
		cd.live == 1 && cd.total == 1,
		fmt.tprintf("strftime: expected 1 live/1 total, got %d/%d", cd.live, cd.total),
	)
	delete(f, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("strftime: expected 0 live after delete, got %d", cd.live),
	)
}

@(test)
test_allocator_parameter_map_and_slice :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator {
		procedure = counting_allocator_proc,
		data      = &cd,
	}

	// map_int_slice_to_string threads the allocator to both the result slice
	// and each itoa string inside it.
	strs := map_int_slice_to_string([]int{1, 20, 300}, alloc)
	testing.expect(
		t,
		strs[0] == "1" && strs[1] == "20" && strs[2] == "300",
		"map_int_slice_to_string values",
	)
	testing.expect(
		t,
		cd.live == 4 && cd.total == 4,
		fmt.tprintf(
			"map_int_slice_to_string: expected 4 live/4 total, got %d/%d",
			cd.live,
			cd.total,
		),
	)
	for str in strs {
		delete(str, alloc)
	}
	delete(strs, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("map_int_slice_to_string: expected 0 live after cleanup, got %d", cd.live),
	)

	// bcd_to_string_be with a custom allocator.
	buf := make([]byte, 2, alloc)
	buf[0] = 0x12
	buf[1] = 0x34
	bcd := bcd_to_string_be(buf, alloc)
	testing.expect(t, bcd == "1234", fmt.tprintf("bcd got %q", bcd))
	// 2 live allocations: buf and the returned string; the internal builder
	// is freed by builder_destroy.
	testing.expect(
		t,
		cd.live == 2,
		fmt.tprintf("bcd: expected 2 live allocations, got %d", cd.live),
	)
	delete(bcd, alloc)
	delete(buf, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("bcd: expected 0 live after delete, got %d", cd.live),
	)
}

// test_allocator_param_distinct_context verifies that the allocating procs keep
// working when the passed allocator differs from context.allocator. Any proc
// that frees its temporaries through context.allocator instead of the passed
// one would report live allocations here.
@(test)
test_allocator_param_distinct_context :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator {
		procedure = counting_allocator_proc,
		data      = &cd,
	}

	// capitalize_string frees its intermediate rune slice internally; it must
	// use the passed allocator for that free.
	s := capitalize_string("привет", alloc)
	testing.expect(t, s == "Привет", fmt.tprintf("capitalize_string got %q", s))
	testing.expect(
		t,
		cd.live == 1 && cd.total == 2,
		fmt.tprintf("capitalize: expected 1 live/2 total, got %d/%d", cd.live, cd.total),
	)
	delete(s, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("capitalize: expected 0 live after delete, got %d", cd.live),
	)

	cd.total = 0

	u := uncapitalize_string("Привет", alloc)
	testing.expect(t, u == "привет", fmt.tprintf("uncapitalize_string got %q", u))
	testing.expect(
		t,
		cd.live == 1 && cd.total == 2,
		fmt.tprintf("uncapitalize: expected 1 live/2 total, got %d/%d", cd.live, cd.total),
	)
	delete(u, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("uncapitalize: expected 0 live after delete, got %d", cd.live),
	)

	cd.total = 0

	// string_collapse_spaces must free its internal builder through allocator.
	c := string_collapse_spaces("  a  b ", alloc)
	testing.expect(t, c == "a b", fmt.tprintf("collapse got %q", c))
	testing.expect(t, cd.live == 1, fmt.tprintf("collapse: expected 1 live, got %d", cd.live))
	delete(c, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("collapse: expected 0 live after delete, got %d", cd.live),
	)

	cd.total = 0

	// print_standard_month_calendar must free its internal padding strings
	// through the passed allocator.
	sb: strings.Builder
	strings.builder_init(&sb, alloc)
	print_standard_month_calendar(strings.to_writer(&sb), datetime.Month.October, 2023, alloc)
	testing.expect(
		t,
		cd.live == 1,
		fmt.tprintf("calendar: expected 1 live (the writer builder), got %d", cd.live),
	)
	delete(sb.buf)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("calendar: expected 0 live after destroy, got %d", cd.live),
	)
}

// test_allocator_param_new_slice_features verifies that the newly added
// allocating array/vector procs allocate and free their temporaries through the
// passed allocator even when it differs from context.allocator.
@(test)
test_allocator_param_new_slice_features :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator {
		procedure = counting_allocator_proc,
		data      = &cd,
	}

	// median_in_sorted_slice does not allocate; verify no counting-allocator traffic.
	cd.total = 0
	m := median_in_sorted_slice([]int{1, 2, 3})
	testing.expect(t, m == 2, fmt.tprintf("median got %v", m))
	testing.expect(
		t,
		cd.live == 0 && cd.total == 0,
		fmt.tprintf("median: expected 0 live/0 total, got %d live/%d total", cd.live, cd.total),
	)

	// remove_duplicate_objects_from_array must allocate its result with alloc
	// and free the JSON data through alloc as well.
	cd.total = 0
	unique := remove_duplicates_from_slice([]int{1, 1, 2}, alloc)
	testing.expect(t, len(unique) == 2, fmt.tprintf("unique got %v", unique))
	testing.expect(
		t,
		cd.live == 1,
		fmt.tprintf("unique: expected 1 live (result), got %d live/%d total", cd.live, cd.total),
	)
	delete(unique, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("unique: expected 0 live after delete, got %d", cd.live),
	)

	// get_string_slice_as_column_lines must allocate its builders and result
	// with alloc.
	cd.total = 0
	lines := get_string_slice_as_column_lines([]string{"a", "bb"}, 2, alloc)
	testing.expect(t, len(lines) == 1, fmt.tprintf("column lines got %v", lines))
	testing.expect(
		t,
		cd.live == 2,
		fmt.tprintf(
			"column lines: expected 2 live (outer + line string), got %d live/%d total",
			cd.live,
			cd.total,
		),
	)
	delete(lines[0], alloc)
	delete(lines, alloc)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("column lines: expected 0 live after delete, got %d", cd.live),
	)

	// group_slice_by_property must allocate the result map, its keys, and the
	// group backing slices with alloc.
	cd.total = 0
	groups := group_slice_by_property([]int{1, 2, 3}, proc(v: int) -> string {return "k"}, alloc)
	testing.expect(t, len(groups) == 1, fmt.tprintf("groups got %v", groups))
	for _, values in groups {
		delete(values)
	}
	delete(groups)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf(
			"groups: expected 0 live after delete, got %d live/%d total",
			cd.live,
			cd.total,
		),
	)

	// bezier allocates and frees its 3D conversion buffer internally.
	cd.total = 0
	_ = vector_bezier([]Vector2f{{0, 0}, {1, 1}, {2, 0}}, 0.5)
	testing.expect(
		t,
		cd.live == 0,
		fmt.tprintf("bezier: expected 0 live, got %d live/%d total", cd.live, cd.total),
	)
}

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
		defer delete(
			itoa(u64(18446744073709551615), allocator = context.allocator),
			context.allocator,
		)
		defer delete(format_float32(1.5, allocator = context.allocator), context.allocator)
		defer delete(format_float64(2.5, allocator = context.allocator), context.allocator)
		defer delete(format_hms_time(0, allocator = context.allocator), context.allocator)
		defer delete(
			format_hms_time(u64(max(u64)), allocator = context.allocator),
			context.allocator,
		)
		defer delete(format_hm_time(3661, allocator = context.allocator), context.allocator)
		defer delete(
			format_ipv4_octets(127, 0, 0, 1, allocator = context.allocator),
			context.allocator,
		)
		defer delete(
			format_ipv4_octet_slice([]byte{192, 168, 1, 1}, allocator = context.allocator),
			context.allocator,
		)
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
		defer delete(
			hour12_string(Hour_12{hour = 3, is_pm = true}, allocator = context.allocator),
			context.allocator,
		)

		sb: strings.Builder
		strings.builder_init(&sb, context.allocator)
		defer strings.builder_destroy(&sb)
		print_standard_month_calendar(
			strings.to_writer(&sb),
			datetime.Month.October,
			2023,
			allocator = context.allocator,
		)
	}

	// semver
	{
		defer delete(
			parse_sem_ver_string_for_sorting("14.3.1", allocator = context.allocator),
			context.allocator,
		)
	}

	// fuzzy
	{
		identity :: proc(s: string) -> string {return s}
		get_name :: proc(v: int) -> string {return "abc"}
		res := fuzzy_search(
			"ab",
			[]int{1, 2, 3},
			identity,
			get_name,
			allocator = context.allocator,
		)
		defer delete(res, context.allocator)
	}

	// slice
	{
		defer delete(
			get_slice_with_unique_elements([]int{1, 1, 2, 3, 3}, allocator = context.allocator),
			context.allocator,
		)

		strs := map_int_slice_to_string([]int{1, 20, 300}, allocator = context.allocator)
		defer delete(strs, context.allocator)
		for s in strs {
			defer delete(s, context.allocator)
		}

		strs2 := map_to_string_slice([]int{1, 2, 3}, allocator = context.allocator)
		defer delete(strs2, context.allocator)
		for s in strs2 {
			defer delete(s, context.allocator)
		}

		defer delete(
			join_slice_to_string([]int{1, 2, 3}, ", ", allocator = context.allocator),
			context.allocator,
		)
	}

	// strftime
	{
		tz := Timezone {
			name   = "EDT",
			offset = -4 * 60 * 60,
		}
		defer delete(
			strftime(
				"%Y-%m-%d %H:%M:%S %Z %z %:z",
				time.unix(0, 0),
				tz,
				allocator = context.allocator,
			),
			context.allocator,
		)
		buf := append_strftime([]byte{0}, "%Y", time.unix(0, 0), tz, allocator = context.allocator)
		defer delete(buf, context.allocator)
	}

	// string
	{
		defer delete(
			utf8_to_win1251_soft("Привет", allocator = context.allocator),
			context.allocator,
		)
		b := utf8_to_win1251_soft("Привет", allocator = context.allocator)
		defer delete(win1251_to_string_soft(b, allocator = context.allocator), context.allocator)
		defer delete(b, context.allocator)
		defer delete(
			capitalize_string("привет", allocator = context.allocator),
			context.allocator,
		)
		defer delete(
			uncapitalize_string("Привет", allocator = context.allocator),
			context.allocator,
		)
		defer delete(
			string_collapse_spaces("  a  b ", allocator = context.allocator),
			context.allocator,
		)
		_ = string_collapse_spaces("a b", allocator = context.allocator) // already clean: no allocation
	}

	// vector2f
	{
		defer delete(
			vector_to_string(Vector2f{1.5, -2}, allocator = context.allocator),
			context.allocator,
		)
	}

	// array
	{
		src := []int{1, 2, 3, 4, 5, 6, 7}

		chunks := chunk_slice(src, 3, allocator = context.allocator)
		defer delete(chunks, context.allocator)
		for chunk in chunks {
			defer delete(chunk, context.allocator)
		}

		col_lines := get_string_slice_as_column_lines(
			[]string{"a", "bb", "c"},
			2,
			allocator = context.allocator,
		)
		defer delete(col_lines, context.allocator)
		defer for line in col_lines {
			delete(line, context.allocator)
		}

		groups := group_slice_by_property(
			src,
			proc(v: int) -> string {return "k"},
			allocator = context.allocator,
		)
		defer delete(groups)
		defer for _, values in groups {
			delete(values)
		}

		unique_groups := group_slice_by_property_unique(
			src,
			proc(v: int) -> string {return "k"},
			allocator = context.allocator,
		)
		defer delete(unique_groups)

		_ = median_in_sorted_slice(src)

		modes := mode_in_slice(src, allocator = context.allocator)
		defer delete(modes)

		unique_objects := remove_duplicates_from_slice(
			[]int{1, 1, 2, 3},
			allocator = context.allocator,
		)
		defer delete(unique_objects)

		mat_a := [][]int{{1, 2, 3}, {4, 5, 6}}
		mat_b := [][]int{{7, 8}, {9, 10}, {11, 12}}
		mat_result, mat_ok := multiply_matrices(mat_a, mat_b, allocator = context.allocator)
		if mat_ok {
			for row in mat_result {
				delete(row, context.allocator)
			}
		}
		defer delete(mat_result, context.allocator)
	}

	// vector3f / rectangle
	{
		defer delete(
			vector_to_string(Vector3f{1, 2, 3}, allocator = context.allocator),
			context.allocator,
		)
		defer delete(
			rectangle_to_string(Rectangle(f32){0, 0, 1, 1}, allocator = context.allocator),
			context.allocator,
		)
		_ = vector_bezier([]Vector2f{{0, 0}, {1, 1}, {2, 0}}, 0.5)
	}

	// circle / triangle
	{
		defer delete(
			circle_to_string(new_circle(Vector2f{0, 0}, 5), allocator = context.allocator),
			context.allocator,
		)
		defer delete(
			triangle_to_string(
				Triangle{Vector2f{0, 0}, Vector2f{1, 0}, Vector2f{0, 1}},
				allocator = context.allocator,
			),
			context.allocator,
		)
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
		fmt.tprintf(
			"expected tracked allocations to happen, got %d",
			track.total_allocation_count,
		),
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
