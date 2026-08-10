// Package utils implements a collection of miscellaneous routines: basic
// mathematics, time and date formatting, string and slice manipulation,
// mapping and range helpers, byte encoding utilities, and more.
//
// This is an Odin port of the original Go package (dssodinlib/utils).
package utils

import "base:intrinsics"

// compare_ordered returns -1 if a < b, 1 if a > b, and 0 if a == b.
// The type T must be ordered (integers, floats, strings, ...).
compare_ordered :: proc(a, b: $T) -> int where intrinsics.type_is_ordered(T) {
	return a < b ? -1 : (a > b ? 1 : 0)
}
