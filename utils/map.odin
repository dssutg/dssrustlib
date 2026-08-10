// Map manipulation routines.
package utils

import "base:intrinsics"
import "core:sort"

// Map_Entry represents a key-value pair from a map.
Map_Entry :: struct($K: typeid, $V: typeid) {
	key:   K,
	value: V,
}

// Map_Entries represents a list of key-value pairs from a map.
Map_Entries :: struct($K: typeid, $V: typeid) {
	data: [dynamic]Map_Entry(K, V),
}

// map_entries_keys returns a slice containing all keys of the given map entries.
// The returned slice is allocated with allocator, so the caller must delete it.
map_entries_keys :: proc(e: Map_Entries($K, $V), allocator := context.allocator) -> []K {
	keys := make([]K, len(e.data), allocator)
	for v, i in e.data {
		keys[i] = v.key
	}
	return keys
}

// map_entries_values returns a slice containing all values of the given map entries.
// The returned slice is allocated with allocator, so the caller must delete it.
map_entries_values :: proc(e: Map_Entries($K, $V), allocator := context.allocator) -> []V {
	values := make([]V, len(e.data), allocator)
	for v, i in e.data {
		values[i] = v.value
	}
	return values
}

// get_map_keys returns a slice containing all keys of the given map. It accepts
// a map with keys of any comparable type K and values of any type V, then
// iterates over the map to collect all keys into a slice.
// The returned slice is allocated with allocator, so the caller must delete it.
get_map_keys :: proc(m: map[$K]$V, allocator := context.allocator) -> []K where intrinsics.type_is_comparable(K) {
	keys := make([]K, len(m), allocator)
	i := 0
	for k in m {
		keys[i] = k
		i += 1
	}
	return keys
}

// get_sorted_map_keys returns a sorted slice containing all keys of the given
// map. It accepts a map with keys of any ordered type K and values of any type
// V, then iterates over the map to collect all keys into a slice.
// The returned slice is allocated with allocator, so the caller must delete it.
get_sorted_map_keys :: proc(m: map[$K]$V, allocator := context.allocator) -> []K where intrinsics.type_is_ordered(K) {
	keys := get_map_keys(m, allocator)
	sort.quick_sort_proc(keys, proc(a, b: K) -> int {
		return compare_ordered(a, b)
	})
	return keys
}

// get_map_values returns a slice containing all values of the given map.
// It accepts a map with keys of any comparable type K and values of any type V,
// then iterates over the map to collect all values into a slice.
// The returned slice is allocated with allocator, so the caller must delete it.
get_map_values :: proc(m: map[$K]$V, allocator := context.allocator) -> []V {
	values := make([]V, len(m), allocator)
	i := 0
	for _, v in m {
		values[i] = v
		i += 1
	}
	return values
}

// get_map_entries returns a slice containing all entries of the given map. It
// accepts a map with keys of any comparable type K and values of any type V,
// then iterates over the map to collect all key-value pairs into a slice of
// entry structs.
// The returned entries are allocated with allocator, so the caller must delete
// them with `delete(entries.data)`.
get_map_entries :: proc(m: map[$K]$V, allocator := context.allocator) -> Map_Entries(K, V) {
	entries := Map_Entries(K, V){data = make([dynamic]Map_Entry(K, V), 0, len(m), allocator)}
	for k, v in m {
		append(&entries.data, Map_Entry(K, V){key = k, value = v})
	}
	return entries
}

// get_sorted_map_entries returns a slice containing all entries of the given
// map, sorted by key in ascending order. The key type K must be ordered.
// The returned entries are allocated with allocator, so the caller must delete
// them with `delete(entries.data)`.
get_sorted_map_entries :: proc(m: map[$K]$V, allocator := context.allocator) -> Map_Entries(K, V) where intrinsics.type_is_ordered(K) {
	entries := get_map_entries(m, allocator)
	sort.quick_sort_proc(entries.data[:], proc(a, b: Map_Entry(K, V)) -> int {
		return compare_ordered(a.key, b.key)
	})
	return entries
}

// map_key_exists checks if a key exists in the provided map.
map_key_exists :: proc(m: map[$K]$V, key: K) -> bool {
	return key in m
}

// reversed_map returns the reverse of the map m that maps values to keys.
// The returned map is allocated with allocator, so the caller must delete it.
reversed_map :: proc(m: map[$K]$V, allocator := context.allocator) -> map[V]K where intrinsics.type_is_comparable(V) {
	rv := make(map[V]K, len(m), allocator)
	for k, v in m {
		rv[v] = k
	}
	return rv
}

// init_map ensures the map is initialized. If the map has already been
// initialized, this procedure is a no-op. A newly created map is allocated
// with allocator.
init_map :: proc(m: map[$K]$V, allocator := context.allocator) -> map[K]V {
	if m == nil {
		return make(map[K]V, 0, allocator)
	}
	return m
}
