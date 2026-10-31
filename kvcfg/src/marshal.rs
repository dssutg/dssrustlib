use std::collections::HashMap;

// marshal_string_map returns the kv-config bytes from the given string map.
// The map keys in the config are sorted lexicographically.
//
// The returned bytes are allocated with the provided allocator and must be
// freed by the caller.
pub fn marshal_string_map(m: &HashMap<&str, &str>) -> Vec<u8> {
    // Collect keys and estimate the result buffer capacity.
    let mut est: usize = 0;
    let mut keys: Vec<&str> = Vec::with_capacity(m.len());
    for k in m.keys() {
        keys.push(*k);
        est += k.len() + 1 + m[*k].len() + 1; // key + '=' + value + '\n'
    }
    keys.sort();

    let mut b: Vec<u8> = Vec::with_capacity(est);

    // Marshal the map.
    for k in keys {
        let v = m[k];

        b.extend_from_slice(k.as_bytes());

        b.push(b'=');

        b.extend_from_slice(v.as_bytes());

        b.push(b'\n');
    }

    b
}
