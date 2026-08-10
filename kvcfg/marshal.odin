package kvcfg

import "core:slice"

// marshal_string_map returns the kv-config bytes from the given string map.
// The map keys in the config are sorted lexicographically.
//
// The returned bytes are allocated with the provided allocator and must be
// freed by the caller.
marshal_string_map :: proc(m: map[string]string, allocator := context.allocator) -> []byte {
	// Collect keys and estimate the result buffer capacity.
	est := 0
	keys := make([]string, len(m), allocator)
	defer delete(keys)
	i := 0
	for k in m {
		keys[i] = k
		est += len(k) + 1 + len(m[k]) + 1 // key + '=' + value + '\n'
		i += 1
	}
	slice.sort(keys)

	b := make([]byte, est, allocator)

	// Marshal the map.
	i = 0
	for k in keys {
		v := m[k]

		copy(b[i:], k)
		i += len(k)

		b[i] = '='
		i += 1

		copy(b[i:], v)
		i += len(v)

		b[i] = '\n'
		i += 1
	}

	return b
}
