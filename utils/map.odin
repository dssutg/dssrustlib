// Map manipulation routines.
package utils

import "base:runtime"
import "core:slice"

// get_sorted_map_keys returns a sorted slice containing all keys of the given
// map. It accepts a map with keys of any ordered type K and values of any type
// V, then iterates over the map to collect all keys into a slice.
// The returned slice is allocated with allocator, so the caller must delete it.
get_sorted_map_keys :: proc(
	m: map[$K]$V,
	allocator := context.allocator,
) -> (
	keys: []K,
	err: runtime.Allocator_Error,
) #optional_allocator_error {
	keys = slice.map_keys(m, allocator) or_return
	slice.sort(keys)
	return
}

// get_sorted_map_entries returns a slice containing all entries of the given
// map, sorted by key in ascending order. The key type K must be ordered.
// The returned entries are allocated with allocator, so the caller must delete
// them with `delete(entries.data)`.
get_sorted_map_entries :: proc(
	m: map[$K]$V,
	allocator := context.allocator,
) -> (
	entries: []slice.Map_Entry(K, V),
	err: runtime.Allocator_Error,
) #optional_allocator_error {
	entries = slice.map_entries(m, allocator) or_return
	slice.stable_sort_by(entries, proc(a, b: slice.Map_Entry(K, V)) -> bool {
		return a.key < b.key
	})
	return
}
