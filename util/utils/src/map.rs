// Map manipulation routines.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map_Entry<K, V> {
    pub key: K,
    pub value: V,
}

// get_sorted_map_keys returns a sorted slice containing all keys of the given map. It accepts a map with keys of any ordered type K and values of any type V, then iterates over the map to collect all keys into a slice.
pub fn get_sorted_map_keys<K: Ord + Clone, V>(m: &HashMap<K, V>) -> Vec<K> {
    let mut keys: Vec<K> = Vec::with_capacity(m.len());
    for key in m.keys() {
        keys.push(key.clone());
    }
    keys.sort_unstable();
    keys
}

// get_sorted_map_entries returns a slice containing all entries of the given map, sorted by key in ascending order. The key type K must be ordered.
pub fn get_sorted_map_entries<K: Ord + Clone, V: Clone>(m: &HashMap<K, V>) -> Vec<Map_Entry<K, V>> {
    let mut entries: Vec<Map_Entry<K, V>> = Vec::with_capacity(m.len());
    for (key, value) in m {
        entries.push(Map_Entry {
            key: key.clone(),
            value: value.clone(),
        });
    }
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    entries
}
