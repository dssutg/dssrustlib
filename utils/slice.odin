// Slice manipulation routines.
package utils

import "base:intrinsics"
import "core:fmt"
import "core:slice"
import "core:strings"

// get_slice_with_unique_elements returns a new slice containing only the unique
// elements from the provided slice. It preserves the order in which the
// elements first appeared in the original slice.
// The returned slice must be deleted with delete() by the caller.
get_slice_with_unique_elements :: proc(
	arr: []$T,
	allocator := context.allocator,
) -> []T where intrinsics.type_is_comparable(T) {
	seen := make(map[T]struct{}, len(arr), allocator)
	defer delete(seen)

	unique := make([dynamic]T, 0, len(arr), allocator)
	for value in arr {
		if value not_in seen {
			seen[value] = {}
			append(&unique, value)
		}
	}

	return unique[:]
}

// trim_slice_to_max ensures that the given slice has at most max_length elements.
// If the slice length exceeds max_length, it returns a new slice that only
// contains the first max_length elements. Otherwise, it returns the original
// slice.
trim_slice_to_max :: proc(s: []$T, max_length: int) -> []T {
	if len(s) > max_length {
		// Creating a new slice that contains only the first max_length elements.
		return s[:max_length]
	}
	return s
}

// squeeze_slice returns a slice holding only the non-zero value elements. The
// underlying array is modified during the call. The rest of the underlying array
// is filled with zero value. The complexity of this function is O(n).
squeeze_slice :: proc(v: []$T) -> []T where intrinsics.type_is_comparable(T) {
	zero: T
	i := 0
	for e, j in v {
		if e == zero {
			continue
		}
		v[i] = e
		i += 1
	}
	return v[:i]
}

// slice_every returns true if f returns true for all elements
// of the array. The function always returns true for empty arrays.
slice_every :: proc(s: []$E, f: proc(_: E) -> bool) -> bool {
	for x in s {
		if !f(x) {
			return false
		}
	}
	return true
}

// slice_get_elem_or_zero returns the element at the slice index or
// zero value if the index is outside the slice boundaries.
slice_get_elem_or_zero :: proc(s: []$V, index: int) -> V {
	if index < 0 || index >= len(s) {
		zero: V
		return zero
	}
	return s[index]
}

// map_int_slice_to_string returns the new slice whose each element
// is converted to decimal int string.
// The returned slice and each string inside must be deleted with delete().
map_int_slice_to_string :: proc(
	s: []$V,
	allocator := context.allocator,
) -> []string where intrinsics.type_is_integer(V) {
	result := make([]string, len(s), allocator)
	for &x, i in s {
		result[i] = itoa(x, allocator)
	}
	return result
}

// map_to_string_slice returns the new slice whose each element
// is converted to string as defined by to_string.
// The returned slice and each string inside must be deleted with delete().
map_to_string_slice :: proc(s: []$V, allocator := context.allocator) -> []string {
	result := make([]string, len(s), allocator)
	for &x, i in s {
		result[i] = to_string(x, allocator)
	}
	return result
}

// join_slice_to_string converts all the slice elements to strings as defined by fmt,
// and joins them with the delim.
// The returned string must be deleted with delete() by the caller.
join_slice_to_string :: proc(s: []$V, delim: string, allocator := context.allocator) -> string {
	// Fast path for empty slice.
	if len(s) == 0 {
		return ""
	}

	avg :: 16 // heuristic bytes per element
	sb := strings.builder_make_len_cap(0, avg * len(s) + len(delim) * (len(s) - 1), allocator)
	defer strings.builder_destroy(&sb)

	for &x, i in s {
		if i > 0 {
			strings.write_string(&sb, delim)
		}
		fmt.sbprint(&sb, x)
	}

	return strings.to_string(sb)
}

// find_one_missing_int returns the missing integer in a sorted, unique ascending slice.
// Assumes exactly one element is missing from what would otherwise be a consecutive
// sequence. If no missing element is detected, returns ok=false.
find_one_missing_int :: proc(v: []int) -> (missing: int, ok: bool) {
	// If sequence is too short to have anything missing.
	if len(v) < 2 {
		return 0, false
	}

	// If missing at the boundaries.
	if v[1] - v[0] != 1 {
		return v[0] + 1, true
	}
	if v[len(v) - 1] - v[len(v) - 2] != 1 {
		return v[len(v) - 2] + 1, true
	}

	// Binary search the missing slot.
	lo, hi := 0, len(v) - 1
	for lo <= hi {
		mid := int(uint(lo + hi) >> 1) // avoid overflow when computing mid
		want := v[0] + mid // wanted value at index mid if sequence were consecutive from a[0]
		if v[mid] == want {
			lo = mid + 1 // left side has no missing; move right
		} else if mid == 0 || v[mid - 1] == v[0] + (mid - 1) {
			// Missing is at or left of mid.
			// Check if this is 1st index where mismatch occurs.
			return want, true
		} else {
			hi = mid - 1 // right side has no missing; move left
		}
	}

	return 0, false
}

// move_in_slice_to moves slice s element at index src to dst.
// If src is out of range, this function is no-op.
// If dest <= 0, it is interpreted as 0, if more than slice length,
// it is interpreted as the last element index.
move_in_slice_to :: proc(s: []$T, dst, src: int) {
	n := len(s)
	if src < 0 || src >= n || n <= 1 {
		return // index out of range or nothing to move
	}

	// Clamp the destination index.
	d := dst
	if d < 0 {
		d = 0
	} else if d >= n {
		d = n - 1
	}

	shift_slice(s, d, src)
}

// move_in_slice moves element at index src by offset positions within the slice s in-place.
// The destination index is clamped. Negative offset moves left, positive moves right.
move_in_slice :: proc(s: []$T, src, offset: int) {
	n := len(s)
	if src < 0 || src >= n || offset == 0 || n <= 1 {
		return // index out of range or nothing to move
	}

	off := offset % n // reduce offset

	dst := src + off // find destination index

	// Clamp the destination index.
	switch {
	case dst < 0:
		dst = 0
	case dst >= n:
		dst = n - 1
	}

	shift_slice(s, dst, src)
}

// move_in_slice_circular moves element at index src by offset positions within the slice s in-place,
// wrapping around circularly. Negative offset moves left, positive moves right.
move_in_slice_circular :: proc(s: []$T, src, offset: int) {
	n := len(s)
	if src < 0 || src >= n || offset == 0 || n <= 1 {
		return // index out of range or nothing to move
	}

	off := offset % n // reduce offset

	// Find the destination index.
	dst := (src + off) %% n

	shift_slice(s, dst, src)
}

// shift_slice moves the slice element at src index to dst index.
// No safety checks are performed.
shift_slice :: proc(s: []$T, dst, src: int) {
	if dst == src {
		return // nothing to move
	}

	val := s[src] // save element to move

	if dst < src { 	// move right to free the spot for the saved element
		copy(s[dst + 1:src + 1], s[dst:src])
	} else {
		copy(s[src:dst], s[src + 1:dst + 1]) // move left to free the spot for the saved element
	}

	s[dst] = val // put the saved element to the freed spot
}

// chunk_slice splits the provided slice into chunks of the given size.
// If chunk_size is not positive, an empty slice is returned.
// The returned slice and each chunk inside must be deleted with delete()
// by the caller.
chunk_slice :: proc(s: []$T, chunk_size: int, allocator := context.allocator) -> [][]T {
	if chunk_size <= 0 {
		return nil
	}

	chunk_count := (len(s) + chunk_size - 1) / chunk_size
	result := make([][]T, chunk_count, allocator)

	for i in 0 ..< chunk_count {
		low := i * chunk_size
		high := min(low + chunk_size, len(s))

		result[i] = make([]T, high - low, allocator)
		copy(result[i], s[low:high])
	}

	return result
}

// remove_duplicates_from_slice returns a new dynamic array containing only the
// unique elements from the provided slice. The order of the elements is preserved.
// The duplicate elements can be anywhere in the slice, i.e., not only consecutive.
// The returned array must be deleted with delete() by the caller.
remove_duplicates_from_slice :: proc(s: []$T, allocator := context.allocator) -> []T {
	unique := make([dynamic]T, 0, len(s), allocator)

	visited := make(map[T]struct{}, len(s), allocator)
	defer delete(visited)

	for element in s {
		if element not_in visited {
			visited[element] = {}
			append(&unique, element)
		}
	}

	return unique[:]
}

// get_string_slice_as_column_lines formats the provided strings into lines of
// column_count aligned columns separated by two spaces. Each line is prefixed
// with two spaces.
// The returned slice and each line inside must be deleted with delete()
// by the caller.
get_string_slice_as_column_lines :: proc(
	strings_arr: []string,
	column_count: int,
	allocator := context.allocator,
) -> []string {
	column_widths := make([]int, column_count, allocator)
	defer delete(column_widths, allocator)

	for i := 0; i < len(strings_arr); i += column_count {
		for j in 0 ..< column_count {
			if idx := i + j; idx < len(strings_arr) {
				column_widths[j] = max(column_widths[j], len(strings_arr[idx]))
			}
		}
	}

	lines := make([]string, (len(strings_arr) + column_count - 1) / column_count, allocator)
	line_count := 0

	for i := 0; i < len(strings_arr); i += column_count {
		sb := strings.builder_make_len_cap(0, 16 * column_count, allocator)
		strings.write_string(&sb, "  ")
		for j in 0 ..< column_count {
			if idx := i + j; idx < len(strings_arr) {
				s := strings_arr[idx]
				strings.write_string(&sb, s)
				for _ in 0 ..< column_widths[j] - len(s) {
					strings.write_byte(&sb, ' ')
				}
			}
			strings.write_string(&sb, "  ")
		}
		lines[line_count] = strings.to_string(sb)
		line_count += 1
	}

	return lines
}

// group_slice_by_property groups the slice elements by the value returned by
// get_property_value for each element. The order of elements inside each group
// preserves the order in which they appeared in the original slice.
// The returned map's keys and slices must be deleted with delete() by the
// caller.
group_slice_by_property :: proc(
	s: []$T,
	get_property_value: proc(_: T) -> string,
	allocator := context.allocator,
) -> map[string][dynamic]T {
	groups := make(map[string][dynamic]T, allocator)

	for item in s {
		value := get_property_value(item)
		if value not_in groups {
			groups[value] = make([dynamic]T, allocator)
		}
		append(&groups[value], item)
	}

	return groups
}

// group_slice_by_property_unique maps the slice elements by the value returned
// by get_property_value for each element. If several elements share the same
// key, the last one wins.
// The returned map must be deleted with delete() by the caller.
group_slice_by_property_unique :: proc(
	s: []$T,
	get_property_value: proc(_: T) -> string,
	allocator := context.allocator,
) -> map[string]T {
	result := make(map[string]T, len(s), allocator)

	for item in s {
		result[get_property_value(item)] = item
	}

	return result
}

// max_in_slice_mapped returns the maximum value produced by element_mapper
// together with the element and its index that produced it.
// If the slice is empty, ok is false.
max_in_slice_mapped :: proc(
	s: []$T,
	element_mapper: proc(element: T, index: int) -> f64,
) -> (
	max: f64,
	max_element: T,
	max_element_index: int,
	ok: bool,
) {
	if len(s) == 0 {
		return
	}

	max = element_mapper(s[0], 0)
	max_element_index = 0
	ok = true

	for i in 1 ..< len(s) {
		element_value := element_mapper(s[i], i)
		if element_value > max {
			max = element_value
			max_element_index = i
		}
	}

	max_element = s[max_element_index]
	return
}

// min_in_slice_mapped returns the minimum value produced by element_mapper
// together with the element and its index that produced it.
// If the slice is empty, ok is false.
min_in_slice_mapped :: proc(
	s: []$T,
	element_mapper: proc(element: T, index: int) -> f64,
) -> (
	min: f64,
	min_element: T,
	min_element_index: int,
	ok: bool,
) {
	if len(s) == 0 {
		return
	}

	min = element_mapper(s[0], 0)
	min_element_index = 0
	ok = true

	for i in 1 ..< len(s) {
		element_value := element_mapper(s[i], i)
		if element_value < min {
			min = element_value
			min_element_index = i
		}
	}

	min_element = s[min_element_index]
	return
}

// sum_slice returns the sum of all the elements of the provided slice.
// The sum of an empty slice is zero.
sum_slice :: proc(s: []$T) -> T where intrinsics.type_is_numeric(T) {
	sum: T
	for element in s {
		sum += element
	}
	return sum
}

// average_slice returns the arithmetic mean of the provided slice.
// The average of an empty slice is zero.
average_slice :: proc(s: []$T) -> f64 where intrinsics.type_is_numeric(T) {
	if len(s) == 0 {
		return 0
	}
	return f64(sum_slice(s)) / f64(len(s))
}

// median_in_sorted_slice returns the median of the provided slice sorted in ascending order.
// The slice is not modified. If the slice is empty, zero is returned.
median_in_sorted_slice :: proc(s: []$T) -> f64 where intrinsics.type_is_numeric(T) {
	n := len(s)
	if n == 0 {
		return 0
	}
	middle := n / 2
	if n % 2 == 0 {
		return (f64(s[middle - 1]) + f64(s[middle])) / 2
	}
	return f64(s[middle])
}

// mode_in_slice returns all the modes of the provided slice, i.e. the elements
// that appear most frequently. The returned slice preserves the order in which
// the modes first appeared in the original slice.
// If the slice is empty, an empty slice is returned.
// The returned slice must be deleted with delete() by the caller.
mode_in_slice :: proc(
	s: []$T,
	allocator := context.allocator,
) -> []T where intrinsics.type_is_comparable(T) {
	if len(s) == 0 {
		return nil
	}

	frequency_map := make(map[T]int, len(s), allocator)
	defer delete(frequency_map)

	for element in s {
		frequency_map[element] += 1
	}

	max_frequency := 0
	for _, frequency in frequency_map {
		if frequency > max_frequency {
			max_frequency = frequency
		}
	}

	modes := make([dynamic]T, 0, 4, allocator)
	defer delete(modes)
	added := make(map[T]struct{}, 4, allocator)
	defer delete(added)
	for element in s {
		if frequency_map[element] == max_frequency && element not_in added {
			added[element] = {}
			append(&modes, element)
		}
	}

	return modes[:]
}

// sorted_slice returns a sorted slice of the provided one.
// This sort is not guaranteed to be stable.
sorted_slice :: proc(data: $T/[]$E, allocator := context.allocator) {
	clone := slice.clone(data, allocator)
	slice.sort(data)
	return clone
}

// sorted_slice_stable returns a sorted slice of the provided one.
// It maintains the relative order of elements with the same key.
sorted_slice_stable :: proc(data: $T/[]$E, allocator := context.allocator) {
	clone := slice.clone(data, allocator)
	slice.stable_sort(data)
	return clone
}
