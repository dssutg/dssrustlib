// Broad-phase helpers: finding which shapes in a caller-owned slice touch a
// query shape, without allocating.
//
// Three shapes of the same answer, in increasing order of allocation-freedom
// (all three are allocation-free, but the callback form never needs a scratch
// array at all):
//
//	overlap_rect_indices  — fill a caller-owned `out: []int` with the indices
//	                       of the hits, and return how many were written.
//	for_each_rect_overlap  — hand each hit to a callback, stopping early.
//
// Results are INDICES, not copies, so the caller can reach the parallel
// arrays a physics world actually keeps (velocity, mass, mesh handle) without
// this package having to know any of them. Odin has no closures, so the
// callback form pushes all host state through a generic `user_data`, the same
// convention the `octree` and `tilemap` iterators use; a `visit` returning
// false stops the scan.
//
// A linear scan is the right broad phase for a few hundred shapes or a
// pre-filtered candidate list. For thousands, index the shapes first
// (`grid_buckets` / `quadtree` in this repository) and call these procs on the
// candidate slice.
package aabb

// overlap_rect_indices writes the indices of every rect in `others` that
// overlaps `r` into `out`, and returns how many were written. It writes at
// most `len(out)` indices and stops there, so a small scratch array is a safe
// way to take the first N hits; the return value tells you whether the buffer
// was too small (compare against the same overlap count for the full slice, or
// just make `out` as long as `others` and use it for everything).
//
// The `strict` flag is the ghost-contact switch. The default (false) uses the
// inclusive test, so shapes that exactly touch are reported — correct for a
// contact-sensitive response, noisy for a world tiled with adjacent rects.
// Set it to true to keep only genuine interpenetration.
overlap_rect_indices :: proc(r: Rect, others: []Rect, out: []int, strict := false) -> int {
	n := 0
	for other, i in others {
		if n == len(out) {
			break
		}
		hit := overlaps_rect_strict(other, r) if strict else overlaps_rect(other, r)
		if hit {
			out[n] = i
			n += 1
		}
	}
	return n
}

// overlap_box_indices is the 3D counterpart of overlap_rect_indices.
overlap_box_indices :: proc(b: Box, others: []Box, out: []int, strict := false) -> int {
	n := 0
	for other, i in others {
		if n == len(out) {
			break
		}
		hit := overlaps_box_strict(other, b) if strict else overlaps_box(other, b)
		if hit {
			out[n] = i
			n += 1
		}
	}
	return n
}

// for_each_rect_overlap calls `visit` once for every rect in `others` that
// overlaps `r`, passing the host's `user_data`, the index into `others`, and
// the rect itself. A `visit` that returns false stops the scan immediately,
// which is what makes this the allocation-free form: the common "find the
// first thing I hit" query needs no scratch array and no post-pass.
//
// The `visit` proc is called with `user_data` BY VALUE, matching the
// `octree` / `tilemap` iterator convention: pass a `^` to your state struct
// (`&ctx`) and mutate through it from inside the callback.
for_each_rect_overlap :: proc(
	r: Rect,
	others: []Rect,
	strict := false,
	user_data: $T,
	visit: proc(user_data: T, index: int, rect: Rect) -> bool,
) {
	for other, i in others {
		hit := overlaps_rect_strict(other, r) if strict else overlaps_rect(other, r)
		if hit && !visit(user_data, i, other) {
			return
		}
	}
}

// for_each_box_overlap is the 3D counterpart of for_each_rect_overlap.
for_each_box_overlap :: proc(
	b: Box,
	others: []Box,
	strict := false,
	user_data: $T,
	visit: proc(user_data: T, index: int, box: Box) -> bool,
) {
	for other, i in others {
		hit := overlaps_box_strict(other, b) if strict else overlaps_box(other, b)
		if hit && !visit(user_data, i, other) {
			return
		}
	}
}

// overlaps_rect_any reports whether `r` overlaps at least one rect in `others`,
// and which index it was (the first one, scanning in order). This is the
// cheap early-out for "am I touching anything at all", which most frames can
// answer without ever looking at the rest of the candidate set.
overlaps_rect_any :: proc(r: Rect, others: []Rect, strict := false) -> (int, bool) {
	for other, i in others {
		hit := overlaps_rect_strict(other, r) if strict else overlaps_rect(other, r)
		if hit {
			return i, true
		}
	}
	return 0, false
}

// overlaps_box_any is the 3D counterpart of overlaps_rect_any.
overlaps_box_any :: proc(b: Box, others: []Box, strict := false) -> (int, bool) {
	for other, i in others {
		hit := overlaps_box_strict(other, b) if strict else overlaps_box(other, b)
		if hit {
			return i, true
		}
	}
	return 0, false
}
