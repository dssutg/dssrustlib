// Map manipulation routines.
//
// Port adaptation: Odin's map[K]V becomes std::collections::HashMap<K, V>.
// The Odin procs take an allocator and return (slice, optional
// Allocator_Error); the Rust port returns an owned Vec — no manual free and no
// allocator error channel.

use std::collections::HashMap;

// Map_Entry mirrors core:slice.Map_Entry(K, V): one key/value pair of a map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map_Entry<K, V> {
    pub key: K,
    pub value: V,
}

// get_sorted_map_keys returns a sorted slice containing all keys of the given
// map. It accepts a map with keys of any ordered type K and values of any type
// V, then iterates over the map to collect all keys into a slice.
// The returned slice is allocated with allocator, so the caller must delete it.
// Port adaptation: the returned Vec is owned and simply dropped by the caller.
pub fn get_sorted_map_keys<K: Ord + Clone, V>(m: &HashMap<K, V>) -> Vec<K> {
    let mut keys: Vec<K> = Vec::with_capacity(m.len());
    for key in m.keys() {
        keys.push(key.clone());
    }
    // Odin core:slice.sort is an unstable ascending sort.
    keys.sort_unstable();
    keys
}

// get_sorted_map_entries returns a slice containing all entries of the given
// map, sorted by key in ascending order. The key type K must be ordered.
// The returned entries are allocated with allocator, so the caller must delete
// them with `delete(entries.data)`.
// Port adaptation: the returned Vec is owned and simply dropped by the caller.
pub fn get_sorted_map_entries<K: Ord + Clone, V: Clone>(m: &HashMap<K, V>) -> Vec<Map_Entry<K, V>> {
    let mut entries: Vec<Map_Entry<K, V>> = Vec::with_capacity(m.len());
    for (key, value) in m {
        entries.push(Map_Entry {
            key: key.clone(),
            value: value.clone(),
        });
    }
    // Odin core:slice.stable_sort_by is a stable ascending sort by key.
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    entries
}
