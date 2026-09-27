// Static intersection: does a pair of shapes overlap, what is the region they
// share, and what is the smallest move that separates them.
//
// Every procedure in this file works on two shapes at a time and is a pure
// function — no allocation, no mutation. The resolution procs that act on the
// answers (resolve.odin) and the continuous versions that ask "would they
// overlap at the END of the step" (sweep.odin) are separate files, so the
// static questions stay cheap enough to use as a hot broad-phase filter.
package aabb

// overlaps_rect reports whether r and other share at least one point. The
// interval is closed, so shapes that exactly touch — `max.x == other.min.x` —
// DO overlap: a body resting on the floor is in contact, and the MTV of a
// touching pair is a zero vector, so the contact is free to resolve. Use
// overlaps_rect_strict when a shared edge must not count.
overlaps_rect :: proc(r, other: Rect) -> bool {
	return(
		max(r.min.x, other.min.x) <= min(r.max.x, other.max.x) &&
		max(r.min.y, other.min.y) <= min(r.max.y, other.max.y) \
	)
}

// overlaps_rect_strict reports whether r and other share a region of strictly
// positive area. Touching edges, corners, and degenerate (zero-area) shapes all
// report false. This is the variant to use for a world tiled with adjacent
// rects, where the inclusive test would call every interior wall a collision.
overlaps_rect_strict :: proc(r, other: Rect) -> bool {
	return(
		max(r.min.x, other.min.x) < min(r.max.x, other.max.x) &&
		max(r.min.y, other.min.y) < min(r.max.y, other.max.y) \
	)
}

// overlaps_box is the 3D counterpart of overlaps_rect (closed on all three
// axes).
overlaps_box :: proc(b, other: Box) -> bool {
	return(
		max(b.min.x, other.min.x) <= min(b.max.x, other.max.x) &&
		max(b.min.y, other.min.y) <= min(b.max.y, other.max.y) &&
		max(b.min.z, other.min.z) <= min(b.max.z, other.max.z) \
	)
}

// overlaps_box_strict is the 3D counterpart of overlaps_rect_strict: it
// requires strictly positive volume, so a box sitting exactly on top of
// another is not colliding.
overlaps_box_strict :: proc(b, other: Box) -> bool {
	return(
		max(b.min.x, other.min.x) < min(b.max.x, other.max.x) &&
		max(b.min.y, other.min.y) < min(b.max.y, other.max.y) &&
		max(b.min.z, other.min.z) < min(b.max.z, other.max.z) \
	)
}

// intersection_rect returns the region r and other share. The second result is
// false when they do not overlap at all, in which case the Rect is the zero
// value. Because the intervals are closed, a pair that merely touches
// succeeds and yields a zero-area Rect (possibly zero-width or zero-height) —
// check `rect_area` on the result if you need to distinguish that from a real
// overlap.
intersection_rect :: proc(r, other: Rect) -> (Rect, bool) {
	if !overlaps_rect(r, other) {
		return {}, false
	}
	return Rect {
			min = {max(r.min.x, other.min.x), max(r.min.y, other.min.y)},
			max = {min(r.max.x, other.max.x), min(r.max.y, other.max.y)},
		},
		true
}

// intersection_box is the 3D counterpart of intersection_rect.
intersection_box :: proc(b, other: Box) -> (Box, bool) {
	if !overlaps_box(b, other) {
		return {}, false
	}
	return Box {
			min = {
				max(b.min.x, other.min.x),
				max(b.min.y, other.min.y),
				max(b.min.z, other.min.z),
			},
			max = {
				min(b.max.x, other.max.x),
				min(b.max.y, other.max.y),
				min(b.max.z, other.max.z),
			},
		},
		true
}

// intersection_area_rect returns the area of the region r and other share, and
// 0 when they are disjoint. Because a touching pair shares a line, a pair of
// fully touching rects returns 0 here while overlaps_rect still reports true —
// that difference is the whole point of this procedure.
intersection_area_rect :: proc(r, other: Rect) -> f32 {
	if !overlaps_rect(r, other) {
		return 0
	}
	w := min(r.max.x, other.max.x) - max(r.min.x, other.min.x)
	h := min(r.max.y, other.max.y) - max(r.min.y, other.min.y)
	return w * h
}

// intersection_volume_box is the 3D counterpart of intersection_area_rect.
intersection_volume_box :: proc(b, other: Box) -> f32 {
	if !overlaps_box(b, other) {
		return 0
	}
	x := min(b.max.x, other.max.x) - max(b.min.x, other.min.x)
	y := min(b.max.y, other.max.y) - max(b.min.y, other.min.y)
	z := min(b.max.z, other.max.z) - max(b.min.z, other.min.z)
	return x * y * z
}

// penetration_axis returns how far two closed 1D intervals overlap and which
// way to move to separate them.
//
// `depth` is always non-negative and `sign` is -1 when the first interval must
// move in the negative direction and +1 for the positive, so `axis * sign *
// depth` is always a usable move along one axis.
//
// The two candidates are `a_max - b_min` (exit low) and `b_max - a_min` (exit
// high). When the intervals OVERLAP both are positive penetrations and the
// smaller one wins, which is what makes the result the MINIMUM translation
// along this axis. When they are DISJOINT one of them is negative — it is the
// signed gap, and the two no longer compare the same way — so the code returns
// that gap's absolute value with the sign that CLOSES it, which is the same
// quantity with the same meaning, just never negative.
//
// `sign` is never 0. Exactly coincident intervals can be separated either
// way, and a 0 would be a trap: a caller computing `axis * sign * depth` would
// move by nothing and call the overlap resolved. A tie resolves to -1
// deterministically, so a caller can rely on the direction being stable.
//
// This is the per-axis primitive the MTV procedures are built from, exposed so
// a caller with a preferred axis order (a stack solver that wants to prefer
// vertical separation) can assemble its own minimum translation.
penetration_axis :: proc(a_min, a_max, b_min, b_max: f32) -> (depth: f32, sign: f32) {
	if a_max < b_min {
		return b_min - a_max, -1
	}
	if b_max < a_min {
		return a_min - b_max, +1
	}
	low := a_max - b_min
	high := b_max - a_min
	if low <= high {
		return low, -1
	}
	return high, +1
}

// mtv_rect returns the minimum translation vector: the smallest single move
// that takes r out of other without ending up inside it, plus a `true` when
// the two overlap at all.
//
// The result has at most one non-zero component, along the axis of least
// penetration — this is why MTV pushes a jammed box out the nearest face
// instead of along a diagonal that would leave it stuck. Sign convention: the
// vector moves `r`. When r and other merely touch, the minimum translation is
// the zero vector and the second result is still `true`, so `false` means
// genuinely separated, never "touching".
mtv_rect :: proc(r, other: Rect) -> (Vec2, bool) {
	if !overlaps_rect(r, other) {
		return {}, false
	}
	dx, sx := penetration_axis(r.min.x, r.max.x, other.min.x, other.max.x)
	dy, sy := penetration_axis(r.min.y, r.max.y, other.min.y, other.max.y)
	if dx <= dy {
		return {dx * sx, 0}, true
	}
	return {0, dy * sy}, true
}

// mtv_box is the 3D counterpart of mtv_rect: the minimum translation that
// takes b out of other, along the axis of least penetration.
mtv_box :: proc(b, other: Box) -> (Vec3, bool) {
	if !overlaps_box(b, other) {
		return {}, false
	}
	dx, sx := penetration_axis(b.min.x, b.max.x, other.min.x, other.max.x)
	dy, sy := penetration_axis(b.min.y, b.max.y, other.min.y, other.max.y)
	dz, sz := penetration_axis(b.min.z, b.max.z, other.min.z, other.max.z)
	if dx <= dy && dx <= dz {
		return {dx * sx, 0, 0}, true
	}
	if dy <= dz {
		return {0, dy * sy, 0}, true
	}
	return {0, 0, dz * sz}, true
}
