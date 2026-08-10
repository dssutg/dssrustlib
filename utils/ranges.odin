package utils

import "base:intrinsics"
import "core:slice"
import "core:sort"

// Num_Range represents a numeric interval [Start, End].
Num_Range :: struct($T: typeid) where intrinsics.type_is_ordered(T) {
	start: T, // always 1st field
	end:   T, // always 2nd field
}

// merge_num_ranges merges the provided ranges in-place (no allocations) and
// returns the merged, sorted slice with the same backing array.
merge_num_ranges :: proc(ranges: []Num_Range($T)) -> []Num_Range(T) {
	n := len(ranges)
	if n == 0 {
		return ranges[:0]
	}

	// Sort by Start.
	sort.quick_sort_proc(ranges, proc(a, b: Num_Range(T)) -> int {
		return compare_ordered(a.start, b.start)
	})

	write := 0 // write index for merged ranges (the Squeeze algorithm)
	for cur in ranges {
		if write == 0 {
			ranges[write] = cur // 1st element is always left as-is
			write += 1
			continue
		}
		last := &ranges[write - 1]
		if last.end < cur.start { // non-overlapping: move cur into next write pos
			ranges[write] = cur
			write += 1
		} else if cur.end > last.end { // overlapping/adjacent: extend the end if needed
			last.end = cur.end
		}
	}

	return ranges[:write] // merged prefix
}

// merge_nums_to_ranges merges the array of numbers to ranges.
// The returned slice is allocated with allocator, so the caller must delete it.
merge_nums_to_ranges :: proc(v: []$T, allocator := context.allocator) -> []Num_Range(T) where intrinsics.type_is_integer(T) {
	n := len(v)
	if n == 0 {
		return nil
	}

	// Determine how many merges there are going to be
	// to preallocate the result array of ranges.
	merged_cap := 0
	for i in 1..<n {
		if v[i] != v[i - 1] + 1 {
			merged_cap += 1
		}
	}
	merged_cap += 1 // account for the final append

	merged := make([dynamic]Num_Range(T), 0, merged_cap, allocator)

	// Fill the merged array.
	start := v[0]
	end := start
	for val in v[1:] {
		if val != end + 1 { // if differs, end the previous range
			append(&merged, Num_Range(T){start = start, end = end})
			start = val
		}
		end = val
	}
	append(&merged, Num_Range(T){start = start, end = end}) // final range

	res := slice.clone(merged[:], allocator)
	delete(merged)
	return res
}
