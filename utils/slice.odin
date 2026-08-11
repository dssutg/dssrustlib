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
get_slice_with_unique_elements :: proc(arr: []$T, allocator := context.allocator) -> []T where intrinsics.type_is_comparable(T) {
	seen := make(map[T]struct{}, len(arr), allocator)
	defer delete(seen)

	unique := make([dynamic]T, 0, len(arr), allocator)
	defer delete(unique)
	for value in arr {
		if _, exists := seen[value]; exists {
			continue
		}
		seen[value] = {}
		append(&unique, value)
	}

	out := make([]T, len(unique), allocator)
	copy(out, unique[:])
	return out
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
	for j in 0..<len(v) {
		e := v[j]
		if e == zero {
			continue
		}
		v[i] = e
		if j != i {
			// Fill with zero value to make GC collect it.
			v[j] = zero
		}
		i += 1
	}
	return v[:i]
}

// slice_every returns true if f returns true for all elements
// of the array. The function always returns true for empty arrays.
slice_every :: proc(s: []$E, f: proc(E) -> bool) -> bool {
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

// map_slice returns the new slice whose each element
// transformed with the mapper function.
// The returned slice must be deleted with delete() by the caller.
map_slice :: proc(s: []$V, mapper: proc(x: V) -> $R, allocator := context.allocator) -> []R {
	result := make([]R, len(s), allocator)
	for i in 0..<len(s) {
		result[i] = mapper(s[i])
	}
	return result
}

// map_int_slice_to_string returns the new slice whose each element
// is converted to decimal int string.
// The returned slice and each string inside must be deleted with delete().
map_int_slice_to_string :: proc(s: []$V, allocator := context.allocator) -> []string where intrinsics.type_is_integer(V) {
	result := make([]string, len(s), allocator)
	for i in 0..<len(s) {
		result[i] = itoa(s[i], allocator)
	}
	return result
}

// map_to_string_slice returns the new slice whose each element
// is converted to string as defined by to_string.
// The returned slice and each string inside must be deleted with delete().
map_to_string_slice :: proc(s: []$V, allocator := context.allocator) -> []string {
	result := make([]string, len(s), allocator)
	for i in 0..<len(s) {
		result[i] = to_string(s[i], allocator)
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

	sb := strings.builder_make_len_cap(0, 16 * len(s) + len(delim) * (len(s) - 1), allocator)
	defer strings.builder_destroy(&sb)

	for i in 0..<len(s) {
		if i > 0 {
			strings.write_string(&sb, delim)
		}
		fmt.sbprint(&sb, s[i])
	}

	return strings.clone(strings.to_string(sb), allocator)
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
		want := v[0] + mid             // wanted value at index mid if sequence were consecutive from a[0]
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

	off := offset
	off %= n // reduce offset

	dst := src + off // find destination index

	// Clamp the destination index.
	if dst < 0 {
		dst = 0
	} else if dst >= n {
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

	off := offset
	off %= n // reduce offset

	// Find the destination index.
	dst := (src + off) % n
	if dst < 0 {
		dst += n
	}

	shift_slice(s, dst, src)
}

// shift_slice moves the slice element at src index to dst index.
// No safety checks are performed.
shift_slice :: proc(s: []$T, dst, src: int) {
	if dst == src {
		return // nothing to move
	}

	val := s[src] // save element to move

	if dst < src { // move right to free the spot for the saved element
		copy(s[dst + 1:src + 1], s[dst:src])
	} else {
		copy(s[src:dst], s[src + 1:dst + 1]) // move left to free the spot for the saved element
	}

	s[dst] = val // put the saved element to the freed spot
}
