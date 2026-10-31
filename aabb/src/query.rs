// (Rust port of query.rs.)
//
// Broad-phase helpers: finding which shapes in a caller-owned slice touch a
// query shape, without allocating.
//
// Three forms of the same answer, cheapest first. All three allocate nothing;
// what differs is what they cost and what they need from the caller:
//
//	overlaps_*_any       — return the first hit's index and stop scanning.
//	                       No output buffer at all, and the early exit makes it
//	                       the right form for a boolean "is anything near me"
//	                       question.
//	for_each_*_overlap    — hand each hit to a callback, stopping early. No
//	                       scratch array, and `visit` can bail out.
//	overlap_*_indices     — fill a caller-owned `out: []int` with every hit, in
//	                       slice order, and return how many were written. The
//	                       form to reach for when the hits all have to be
//	                       visited, e.g. to feed `relax_*`.
//
// The query shape is taken BY VALUE and compared against every element of the
// slice, so a shape that is itself an element WILL hit itself. Skip that index
// in the results, or the standard "query, then resolve each hit" loop resolves
// the body against its own copy and teleports it out of the world by its own
// minimum depth every frame.
//
// Results are INDICES, not copies, so the caller can reach the parallel
// arrays a physics world actually keeps (velocity, mass, mesh handle) without
// this package having to know any of them. the language has no closures, so the
// callback form pushes all host state through a generic `user_data`, the same
// convention the `octree` and `tilemap` iterators use; a `visit` returning
// false stops the scan.
//
// A linear scan is the right broad phase for a few hundred shapes or a
// pre-filtered candidate list. For thousands, index the shapes first and call
// these procs on the candidate slice.
//
// (Rust port notes: the defaulted `strict` parameter is spelled out by the
// *_with variants; out is a &mut [isize] (a plain integer slice) and indices are isize.
// The visit callback keeps the user_data convention — visit receives the
// user_data as a `&mut U` first argument, so closures cannot capture it and
// all host state still flows through the explicit parameter.)

use crate::aabb::{Box, Rect};
use crate::intersect::{overlaps_box, overlaps_box_strict, overlaps_rect, overlaps_rect_strict};

// overlap_rect_indices writes the indices of every rect in `others` that
// overlaps `r` into `out`, and returns how many were written. It writes at
// most `len(out)` indices and stops there, so a small scratch array is a safe
// way to take the first N hits and the results are still a valid prefix.
//
// A truncated result is SILENT, and `n == len(out)` cannot tell you it
// happened: an exact fit and a short buffer produce the same value. There is no
// overflow flag to check, so size `out` for the worst case (len(others)) or use
// `for_each_rect_overlap`, which needs no buffer and cannot truncate.
//
// The `strict` flag is the ghost-contact switch. The default (false) uses the
// inclusive test, so shapes that exactly touch are reported — correct for a
// contact-sensitive response, noisy for a world tiled with adjacent rects.
// Set it to true to keep only genuine interpenetration.
pub fn overlap_rect_indices(r: Rect, others: &[Rect], out: &mut [isize]) -> isize {
    overlap_rect_indices_with(r, others, out, false)
}

// overlap_rect_indices_with is overlap_rect_indices with the original's defaulted
// `strict` parameter made explicit.
pub fn overlap_rect_indices_with(
    r: Rect,
    others: &[Rect],
    out: &mut [isize],
    strict: bool,
) -> isize {
    let mut n: isize = 0;
    for (i, other) in others.iter().enumerate() {
        if n == out.len() as isize {
            break;
        }
        let hit = if strict {
            overlaps_rect_strict(*other, r)
        } else {
            overlaps_rect(*other, r)
        };
        if hit {
            out[n as usize] = i as isize;
            n += 1;
        }
    }
    n
}

// overlap_box_indices is the 3D counterpart of overlap_rect_indices.
pub fn overlap_box_indices(b: Box, others: &[Box], out: &mut [isize]) -> isize {
    overlap_box_indices_with(b, others, out, false)
}

// overlap_box_indices_with is overlap_box_indices with the original's defaulted
// `strict` parameter made explicit.
pub fn overlap_box_indices_with(b: Box, others: &[Box], out: &mut [isize], strict: bool) -> isize {
    let mut n: isize = 0;
    for (i, other) in others.iter().enumerate() {
        if n == out.len() as isize {
            break;
        }
        let hit = if strict {
            overlaps_box_strict(*other, b)
        } else {
            overlaps_box(*other, b)
        };
        if hit {
            out[n as usize] = i as isize;
            n += 1;
        }
    }
    n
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
//
// (Rust: `user_data` is passed as a `&mut U` borrow, matching the octree and
// grid_buckets ports.)
pub fn for_each_rect_overlap<U, F>(r: Rect, others: &[Rect], user_data: &mut U, visit: F)
where
    F: FnMut(&mut U, isize, Rect) -> bool,
{
    for_each_rect_overlap_with(r, others, false, user_data, visit)
}

// for_each_rect_overlap_with is for_each_rect_overlap with the original's defaulted
// `strict` parameter made explicit.
pub fn for_each_rect_overlap_with<U, F>(
    r: Rect,
    others: &[Rect],
    strict: bool,
    user_data: &mut U,
    mut visit: F,
) where
    F: FnMut(&mut U, isize, Rect) -> bool,
{
    for (i, other) in others.iter().enumerate() {
        let hit = if strict {
            overlaps_rect_strict(*other, r)
        } else {
            overlaps_rect(*other, r)
        };
        if hit && !visit(user_data, i as isize, *other) {
            return;
        }
    }
}

// for_each_box_overlap is the 3D counterpart of for_each_rect_overlap.
pub fn for_each_box_overlap<U, F>(b: Box, others: &[Box], user_data: &mut U, visit: F)
where
    F: FnMut(&mut U, isize, Box) -> bool,
{
    for_each_box_overlap_with(b, others, false, user_data, visit)
}

// for_each_box_overlap_with is for_each_box_overlap with the original's defaulted
// `strict` parameter made explicit.
pub fn for_each_box_overlap_with<U, F>(
    b: Box,
    others: &[Box],
    strict: bool,
    user_data: &mut U,
    mut visit: F,
) where
    F: FnMut(&mut U, isize, Box) -> bool,
{
    for (i, other) in others.iter().enumerate() {
        let hit = if strict {
            overlaps_box_strict(*other, b)
        } else {
            overlaps_box(*other, b)
        };
        if hit && !visit(user_data, i as isize, *other) {
            return;
        }
    }
}

// overlaps_rect_any reports whether `r` overlaps at least one rect in `others`,
// and which index it was (the first one, scanning in order). This is the
// cheap early-out for "am I touching anything at all", which most frames can
// answer without ever looking at the rest of the candidate set.
pub fn overlaps_rect_any(r: Rect, others: &[Rect]) -> (isize, bool) {
    overlaps_rect_any_with(r, others, false)
}

// overlaps_rect_any_with is overlaps_rect_any with the original's defaulted `strict`
// parameter made explicit.
pub fn overlaps_rect_any_with(r: Rect, others: &[Rect], strict: bool) -> (isize, bool) {
    for (i, other) in others.iter().enumerate() {
        let hit = if strict {
            overlaps_rect_strict(*other, r)
        } else {
            overlaps_rect(*other, r)
        };
        if hit {
            return (i as isize, true);
        }
    }
    (0, false)
}

// overlaps_box_any is the 3D counterpart of overlaps_rect_any.
pub fn overlaps_box_any(b: Box, others: &[Box]) -> (isize, bool) {
    overlaps_box_any_with(b, others, false)
}

// overlaps_box_any_with is overlaps_box_any with the original's defaulted `strict`
// parameter made explicit.
pub fn overlaps_box_any_with(b: Box, others: &[Box], strict: bool) -> (isize, bool) {
    for (i, other) in others.iter().enumerate() {
        let hit = if strict {
            overlaps_box_strict(*other, b)
        } else {
            overlaps_box(*other, b)
        };
        if hit {
            return (i as isize, true);
        }
    }
    (0, false)
}
