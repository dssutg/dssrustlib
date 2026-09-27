// Package aabb is zero-allocation axis-aligned bounding box math for 2D rects
// and 3D boxes: overlap tests, intersection volumes, penetration depth /
// minimum translation, and positional collision resolution, plus continuous
// (swept) collision so fast movers do not tunnel through static geometry.
//
// Nothing in this package allocates. Every procedure is a pure function or an
// in-place write into a caller-owned struct or slice, so a broad-phase scan or
// a full depenetration pass costs zero heap traffic and can run inside a
// frame budget without touching an allocator. There is no `Body` type, no
// world, and no scene graph: the host owns the state, this package only
// answers questions about axis-aligned shapes and hands back corrections.
//
// Shapes are half-open-free *closed* intervals: `min` and `max` are both
// included, so two shapes that exactly touch report an overlap. That is the
// right default for collision (a body resting on the floor is in contact) and
// it is what makes the slab tests in sweep.odin exact. Use the `_strict`
// variants when a shared edge must NOT count as a collision — that is the
// usual fix for the "two adjacent tiles are both 'colliding'" ghost contact.
//
// Everything here is f32. There is no generic-over-scalar or
// generic-over-dimension layer on purpose: a physics inner loop wants concrete
// `f32` math and the 2D/3D split is explicit (`Rect` is always 2D, `Box` is
// always 3D) so a mistyped call is a compile error rather than a silent
// dimension mismatch. The vector types are plain `[2]f32` / `[3]f32` arrays, so
// the built-in operators (`+`, `-`, `*`), the built-in `.xy` / `.zyx`
// swizzles, and everything in `core:math/linalg` work on them unchanged.
//
// Typical per-frame usage:
//
//	// Broad phase: which of my 200 crates is this player near?
//	near: [32]int
//	n := aabb.overlap_rect_indices(player_box, crates, near[:])
//
//	// Narrow phase + response: push the player out of whatever it hit.
//	// The broad phase reports the query shape's own index if it is in the
//	// slice, so skip it — resolving a shape against its own copy pushes it
//	// out of the world by its own minimum depth.
//	for i in 0 ..< n {
//	    if near[i] == player_index {continue}
//	    aabb.resolve_rect(&player_box, crates[near[i]], bias = 0.01)
//	}
//
//	// Continuous phase: a fast bullet must not skip a thin wall.
//	hit, blocked := aabb.resolve_box_sweep(&bullet, bullet_delta, wall)
//
// Sweeping instead of overlapping is what makes movement robust: a shape
// whose per-step displacement is larger than the wall is thinner than the
// shape is thick never overlaps it, and `resolve_*_sweep` reports the exact
// time of impact so the caller can place it at the contact instead.
package aabb

import "core:math"

// Vec2 is a 2D float vector. It is a plain `[2]f32` array, so `+`, `-`, and
// scalar `*` work, and `.x` / `.y` / `.xy` are built-in swizzles.
Vec2 :: [2]f32

// Vec3 is a 3D float vector. It is a plain `[3]f32` array, so `+`, `-`, and
// scalar `*` work, and `.x` / `.y` / `.z` / `.xyz` / `.zyx` are built-in
// swizzles.
Vec3 :: [3]f32

// The zero vectors, as named constants rather than literals, because a
// composite literal inside an `if` condition needs parentheses in Odin and
// `x == ZERO_VEC2` is the readable form.
@(private)
ZERO_VEC2 :: Vec2{0, 0}

// ZERO_VEC3 is the 3D counterpart of ZERO_VEC2.
@(private)
ZERO_VEC3 :: Vec3{0, 0, 0}

// Rect is a 2D axis-aligned bounding box: min corner, max corner, both
// inclusive. A shape is valid when `min <= max` on both axes, and every
// procedure here assumes a valid shape. A literal with swapped corners is not
// one; neither is a constructor's result when handed a negative `size` or
// `half`, since every constructor here just places the corners the caller asked
// for rather than diagnosing the sign. Feed such a shape through
// `rect_normalized` first.
Rect :: struct {
	min, max: Vec2,
}

// Box is a 3D axis-aligned bounding box: min corner, max corner, both
// inclusive, with the same validity contract as Rect.
Box :: struct {
	min, max: Vec3,
}

// Ray2 is a 2D ray or line segment: `origin` plus a direction `dir`. `dir` is
// NOT required to be normalized, so a hit's `t` is measured in multiples of
// `dir`: a ray from `{0, 0}` with `dir = {10, 0}` hits `x = 5` at `t = 0.5`.
// That is deliberate — it keeps callers from paying for a `sqrt` they do not
// need, and it makes `dir` directly usable as a per-step displacement.
Ray2 :: struct {
	origin, dir: Vec2,
}

// Ray3 is the 3D counterpart of Ray2, with the same `dir`-scaled `t` contract.
Ray3 :: struct {
	origin, dir: Vec3,
}

// Ray_Hit2 is a successful ray cast. `t` is the ray parameter of the hit (see
// Ray2), `point` is the surface point, and `normal` is the unit axis normal of
// the face that was hit, pointing OUT of the shape.
//
// Two cases are not a surface point. When the ray started strictly INSIDE the
// shape there is no entry face, so `t` is 0, `normal` is the face the ray
// EXITS through, and `point` is the origin — an interior point, not a surface
// one. And a ray that starts exactly on a face and moves away reports `t = 0`
// with a ZERO `normal`, meaning "no useful direction"; treat that as a miss for
// any caller that needs a direction.
Ray_Hit2 :: struct {
	t:      f32,
	point:  Vec2,
	normal: Vec2,
}

// Ray_Hit3 is the 3D counterpart of Ray_Hit2, with the same two non-surface
// cases: an inside start reports the exit face at `t = 0`, and a ray leaving a
// face reports a zero normal.
Ray_Hit3 :: struct {
	t:      f32,
	point:  Vec3,
	normal: Vec3,
}

// Sweep2 is a successful continuous (swept) collision. `t` is the fraction of
// the swept displacement at which contact begins, in [0, t_max] of the call —
// a body moving 10 units per step that hits something after 2.5 units reports
// `t = 0.25`. `normal` is the unit axis normal that SEPARATES the swept shape
// from the obstacle, i.e. the direction the swept shape must move to stop
// overlapping. At the time of impact the penetration depth is zero, so `t` and
// `normal` are the whole answer: place the shape at `t` and it is exactly
// touching.
Sweep2 :: struct {
	t:      f32,
	normal: Vec2,
}

// Sweep3 is the 3D counterpart of Sweep2.
Sweep3 :: struct {
	t:      f32,
	normal: Vec3,
}

// unit_axis2 snaps v to the exact unit axis that dominates it (ties break
// toward x, then y). Used to turn an axis-aligned minimum translation into a
// contact normal without a `sqrt` and without the rounding that
// `linalg.normalize` would leave in a component that should be exactly ±1.
@(private)
unit_axis2 :: proc(v: Vec2) -> Vec2 {
	if abs(v.x) >= abs(v.y) {
		return Vec2{math.sign(v.x), 0}
	}
	return Vec2{0, math.sign(v.y)}
}

// unit_axis3 is the 3D counterpart of unit_axis2 (ties break x, then y, then
// z).
@(private)
unit_axis3 :: proc(v: Vec3) -> Vec3 {
	ax, ay, az := abs(v.x), abs(v.y), abs(v.z)
	if ax >= ay && ax >= az {
		return Vec3{math.sign(v.x), 0, 0}
	}
	if ay >= az {
		return Vec3{0, math.sign(v.y), 0}
	}
	return Vec3{0, 0, math.sign(v.z)}
}

// rect_from_min_size builds a Rect from its min corner and a full size. A
// negative size component yields an invalid (inverted) Rect; use
// `rect_normalized` on the result if that can happen.
rect_from_min_size :: proc(min, size: Vec2) -> Rect {
	return Rect{min = min, max = min + size}
}

// rect_from_center_size builds a Rect from its center and a full size.
rect_from_center_size :: proc(center, size: Vec2) -> Rect {
	half := size * 0.5
	return Rect{min = center - half, max = center + half}
}

// rect_from_center_half_extent builds a Rect from its center and its half
// extent (the distance from the center to each face, not the full size).
rect_from_center_half_extent :: proc(center, half: Vec2) -> Rect {
	return Rect{min = center - half, max = center + half}
}

// box_from_min_size is the 3D counterpart of rect_from_min_size.
box_from_min_size :: proc(min, size: Vec3) -> Box {
	return Box{min = min, max = min + size}
}

// box_from_center_size is the 3D counterpart of rect_from_center_size.
box_from_center_size :: proc(center, size: Vec3) -> Box {
	half := size * 0.5
	return Box{min = center - half, max = center + half}
}

// box_from_center_half_extent is the 3D counterpart of
// rect_from_center_half_extent.
box_from_center_half_extent :: proc(center, half: Vec3) -> Box {
	return Box{min = center - half, max = center + half}
}

// rect_center returns the midpoint of r.
rect_center :: proc(r: Rect) -> Vec2 {return (r.min + r.max) * 0.5}

// box_center returns the midpoint of b.
box_center :: proc(b: Box) -> Vec3 {return (b.min + b.max) * 0.5}

// rect_size returns the full width and height of r.
rect_size :: proc(r: Rect) -> Vec2 {return r.max - r.min}

// box_size returns the full extent of b on each axis.
box_size :: proc(b: Box) -> Vec3 {return b.max - b.min}

// rect_half_extent returns half of r's size: the distance from its center to
// each face.
rect_half_extent :: proc(r: Rect) -> Vec2 {return (r.max - r.min) * 0.5}

// box_half_extent is the 3D counterpart of rect_half_extent.
box_half_extent :: proc(b: Box) -> Vec3 {return (b.max - b.min) * 0.5}

// rect_is_valid reports whether r is a well-formed box, i.e. its min corner
// does not exceed its max corner on either axis. Every other procedure in this
// package assumes validity; this is the check to run on data that came from
// outside (a file, a network packet, a level editor).
rect_is_valid :: proc(r: Rect) -> bool {
	return r.min.x <= r.max.x && r.min.y <= r.max.y
}

// box_is_valid is the 3D counterpart of rect_is_valid.
box_is_valid :: proc(b: Box) -> bool {
	return b.min.x <= b.max.x && b.min.y <= b.max.y && b.min.z <= b.max.z
}

// rect_normalized returns r with its corners swapped if needed, so the result
// satisfies rect_is_valid. It is how you recover a usable shape from a Rect
// built with a negative size, or from a literal with swapped corners.
//
// A NaN corner is the one input it cannot repair: every comparison against NaN
// is false, so no swap fires and the NaN survives. `rect_is_valid` rejects NaN,
// so check the result if the input came from untrusted arithmetic rather than
// from a known-negative size.
rect_normalized :: proc(r: Rect) -> Rect {
	n := Rect {
		min = r.min,
		max = r.max,
	}
	if n.min.x > n.max.x {n.min.x, n.max.x = n.max.x, n.min.x}
	if n.min.y > n.max.y {n.min.y, n.max.y = n.max.y, n.min.y}
	return n
}

// box_normalized is the 3D counterpart of rect_normalized, NaN corner included.
box_normalized :: proc(b: Box) -> Box {
	n := Box {
		min = b.min,
		max = b.max,
	}
	if n.min.x > n.max.x {n.min.x, n.max.x = n.max.x, n.min.x}
	if n.min.y > n.max.y {n.min.y, n.max.y = n.max.y, n.min.y}
	if n.min.z > n.max.z {n.min.z, n.max.z = n.max.z, n.min.z}
	return n
}

// rect_is_degenerate reports whether r has zero width or zero height — it is a
// line segment or a point. A degenerate shape is valid (a wall seen from the
// side, a point-sized sensor) but it has zero area, so it can never produce a
// strict overlap.
rect_is_degenerate :: proc(r: Rect) -> bool {
	return r.min.x == r.max.x || r.min.y == r.max.y
}

// box_is_degenerate reports whether b has zero extent on any axis — it is a
// slab, a line, or a point.
box_is_degenerate :: proc(b: Box) -> bool {
	return b.min.x == b.max.x || b.min.y == b.max.y || b.min.z == b.max.z
}

// rect_offset returns r translated by delta. This is the per-step movement of
// a moving shape: `rect_offset(r, velocity * dt)`.
rect_offset :: proc(r: Rect, delta: Vec2) -> Rect {
	return Rect{min = r.min + delta, max = r.max + delta}
}

// box_offset is the 3D counterpart of rect_offset.
box_offset :: proc(b: Box, delta: Vec3) -> Box {
	return Box{min = b.min + delta, max = b.max + delta}
}

// rect_grow returns r expanded (or, for a negative margin, shrunk) by
// `margin` on every side, which turns it into a collision skin: two shapes
// then report an overlap `margin` world units before they visually touch. A
// margin whose magnitude exceeds the half-size INVERTS the shape rather than
// collapsing it, so the result is invalid; keep the margin well under half the
// smallest extent.
// Use a small positive margin to stop a fast body from skipping past a contact
// between steps, and to suppress ghost collisions on shared edges.
rect_grow :: proc(r: Rect, margin: f32) -> Rect {
	m := Vec2{margin, margin}
	return Rect{min = r.min - m, max = r.max + m}
}

// box_grow is the 3D counterpart of rect_grow.
box_grow :: proc(b: Box, margin: f32) -> Box {
	m := Vec3{margin, margin, margin}
	return Box{min = b.min - m, max = b.max + m}
}

// rect_contains_point reports whether p is inside r or on its boundary
// (closed interval, so a point exactly on a face counts as contained).
rect_contains_point :: proc(r: Rect, p: Vec2) -> bool {
	return p.x >= r.min.x && p.x <= r.max.x && p.y >= r.min.y && p.y <= r.max.y
}

// box_contains_point is the 3D counterpart of rect_contains_point.
box_contains_point :: proc(b: Box, p: Vec3) -> bool {
	return(
		p.x >= b.min.x &&
		p.x <= b.max.x &&
		p.y >= b.min.y &&
		p.y <= b.max.y &&
		p.z >= b.min.z &&
		p.z <= b.max.z \
	)
}

// rect_contains_rect reports whether r fully encloses other, boundary
// included. A shape always contains itself.
rect_contains_rect :: proc(r, other: Rect) -> bool {
	return(
		r.min.x <= other.min.x &&
		r.max.x >= other.max.x &&
		r.min.y <= other.min.y &&
		r.max.y >= other.max.y \
	)
}

// box_contains_box is the 3D counterpart of rect_contains_rect.
box_contains_box :: proc(b, other: Box) -> bool {
	return(
		b.min.x <= other.min.x &&
		b.max.x >= other.max.x &&
		b.min.y <= other.min.y &&
		b.max.y >= other.max.y &&
		b.min.z <= other.min.z &&
		b.max.z >= other.max.z \
	)
}

// rect_union returns the smallest Rect containing both r and other.
rect_union :: proc(r, other: Rect) -> Rect {
	return Rect {
		min = {min(r.min.x, other.min.x), min(r.min.y, other.min.y)},
		max = {max(r.max.x, other.max.x), max(r.max.y, other.max.y)},
	}
}

// box_union is the 3D counterpart of rect_union.
box_union :: proc(b, other: Box) -> Box {
	return Box {
		min = {min(b.min.x, other.min.x), min(b.min.y, other.min.y), min(b.min.z, other.min.z)},
		max = {max(b.max.x, other.max.x), max(b.max.y, other.max.y), max(b.max.z, other.max.z)},
	}
}

// rect_closest_point returns the point of r nearest to p. A point inside r is
// its own closest point, so this is the clamp that `rect_distance_squared`
// builds on.
rect_closest_point :: proc(r: Rect, p: Vec2) -> Vec2 {
	return {clamp(p.x, r.min.x, r.max.x), clamp(p.y, r.min.y, r.max.y)}
}

// box_closest_point is the 3D counterpart of rect_closest_point.
box_closest_point :: proc(b: Box, p: Vec3) -> Vec3 {
	return {
		clamp(p.x, b.min.x, b.max.x),
		clamp(p.y, b.min.y, b.max.y),
		clamp(p.z, b.min.z, b.max.z),
	}
}

// rect_distance_squared returns the squared distance from p to the nearest
// point of r, and 0 when p is inside r. Squared, so it needs no `sqrt` and
// can be compared directly against a radius squared — the usual form for
// proximity and "is it close enough to grab" tests.
rect_distance_squared :: proc(r: Rect, p: Vec2) -> f32 {
	c := rect_closest_point(r, p)
	d := p - c
	return d.x * d.x + d.y * d.y
}

// box_distance_squared is the 3D counterpart of rect_distance_squared.
box_distance_squared :: proc(b: Box, p: Vec3) -> f32 {
	c := box_closest_point(b, p)
	d := p - c
	return d.x * d.x + d.y * d.y + d.z * d.z
}

// rect_area returns the area of r, or 0 if it is degenerate. An INVERTED shape
// is not degenerate (see `rect_is_degenerate`) and returns the product of its
// extents, which for a shape inverted on one axis is positive. Normalize or
// reject an invalid shape first; note the 3D form's sign differs, below.
rect_area :: proc(r: Rect) -> f32 {
	s := rect_size(r)
	return s.x * s.y
}

// box_volume returns the volume of b, or 0 if it is degenerate. As with
// `rect_area`, an inverted shape is not degenerate and returns the product of
// its extents — negative, since one of its three extents is. Normalize or
// reject an invalid shape first.
box_volume :: proc(b: Box) -> f32 {
	s := box_size(b)
	return s.x * s.y * s.z
}
