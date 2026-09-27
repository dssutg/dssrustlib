// Continuous collision detection: ray casts, and swept tests that ask "would
// these two shapes overlap by the END of this step" so a fast mover cannot
// tunnel through a thin wall.
//
// The sweep procs all return a time of impact expressed as a FRACTION of the
// swept displacement (see Sweep2), not a world-space distance. A body moving
// 10 units in a step that makes contact after 2.5 units reports `t = 0.25`, so
// the caller places it at `origin + displacement * t` without needing to know
// the speed or the timestep. The one exception is a ray cast, where `t` is
// measured in multiples of `dir` (see Ray2).
//
// The swept shape is reduced to a point against a grown obstacle. Two moving
// shapes are handled by switching to the relative frame: the swept shape is
// frozen and the obstacle is given the negated relative displacement. That
// single trick covers the static, the "one of them moves", and the "both move"
// cases with the same slab test, and it is exact for axis-aligned shapes — no
// iteration, no conservative bounding expansion.
package aabb

import "core:math"

// raycast_rect casts a ray (or a segment, if you bound it with `t_max`) at
// r and returns the first hit on the way in. `t_max` defaults to the largest
// f32, so an unbounded Ray2 is a ray and a Ray2 you bound is a segment.
//
// The slab test is exact for parallel-per-axis rays: a ray whose `dir.x` is 0
// is tested for containment in r's x range directly instead of being divided
// by zero.
//
// The normal is the outward normal of the face the ray ENTERS through, and the
// entry face is what makes the result useful: a body sliding along that face
// keeps its tangential velocity. Two boundary cases follow from that:
//
//   - A ray starting strictly INSIDE r has no entry face, so the hit is
//     reported at `t = 0` with the normal of the face it leaves through, which
//     is the answer a "I am stuck, push me out this way" query wants.
//   - A ray starting exactly ON a face and moving inward enters at `t = 0`, and
//     reports that face's normal, the same answer it would give if it had
//     started just outside. The two cases are told apart by a direct
//     containment test rather than by "the entry normal is still zero", which
//     would mistake the second for the first.
//
// A ray starting exactly on a face and moving AWAY from it reports `t = 0`
// with a zero normal: it is on the surface and departing, so there is no face
// it entered through. Treat a zero normal as "no useful direction".
raycast_rect :: proc(ray: Ray2, r: Rect, t_max: f32 = math.F32_MAX) -> (Ray_Hit2, bool) {
	hit := Ray_Hit2{}
	// The ray's own span along the traversal: it enters at t_enter (floored
	// at 0 so a ray starting inside or on the surface still hits) and must
	// leave by t_exit.
	t_enter: f32 = 0.0
	t_exit := t_max
	normal := Vec2{}
	exit_normal := Vec2{}
	// Strictly inside, so that a ray on a face counts as outside.
	origin_inside :=
		(ray.origin.x > r.min.x &&
			ray.origin.x < r.max.x &&
			ray.origin.y > r.min.y &&
			ray.origin.y < r.max.y)

	if ray.dir.x == 0 {
		if ray.origin.x < r.min.x || ray.origin.x > r.max.x {
			return {}, false
		}
	} else {
		inv := 1.0 / ray.dir.x
		ta := (r.min.x - ray.origin.x) * inv
		tb := (r.max.x - ray.origin.x) * inv
		// ta > tb means dir.x < 0, so the ray enters through the max face and
		// the outward normal of that face is +x.
		n := Vec2{-1, 0}
		if ta > tb {
			ta, tb = tb, ta
			n = -n
		}
		// `ta == 0` is an entry from the surface, which only counts when the
		// origin was not already inside.
		if ta > t_enter || (ta == 0 && !origin_inside) {
			t_enter = ta
			normal = n
		}
		if tb < t_exit {
			t_exit = tb
			exit_normal = -n
		}
	}

	if ray.dir.y == 0 {
		if ray.origin.y < r.min.y || ray.origin.y > r.max.y {
			return {}, false
		}
	} else {
		inv := 1.0 / ray.dir.y
		ta := (r.min.y - ray.origin.y) * inv
		tb := (r.max.y - ray.origin.y) * inv
		n := Vec2{0, -1}
		if ta > tb {
			ta, tb = tb, ta
			n = -n
		}
		// `ta == 0` is an entry from the surface, which only counts when the
		// origin was not already inside.
		if ta > t_enter || (ta == 0 && !origin_inside) {
			t_enter = ta
			normal = n
		}
		if tb < t_exit {
			t_exit = tb
			exit_normal = -n
		}
	}

	if t_enter > t_exit {
		return {}, false
	}

	if origin_inside {
		// Started inside: contact is immediate and the useful normal is the
		// face we come out of, not a face we never crossed.
		normal = exit_normal
		t_enter = 0
	}

	hit.t = t_enter
	hit.point = ray.origin + ray.dir * t_enter
	hit.normal = normal
	return hit, true
}

// raycast_box is the 3D counterpart of raycast_rect, with the same
// parallel-axis handling and the same boundary rules: an origin strictly
// inside reports the exit face at `t = 0`, an origin exactly on a face moving
// inward reports that face's normal, and an origin on a face moving away
// reports a zero normal.
raycast_box :: proc(ray: Ray3, b: Box, t_max: f32 = math.F32_MAX) -> (Ray_Hit3, bool) {
	hit := Ray_Hit3{}
	t_enter: f32 = 0.0
	t_exit := t_max
	normal := Vec3{}
	exit_normal := Vec3{}
	origin_inside :=
		(ray.origin.x > b.min.x &&
			ray.origin.x < b.max.x &&
			ray.origin.y > b.min.y &&
			ray.origin.y < b.max.y &&
			ray.origin.z > b.min.z &&
			ray.origin.z < b.max.z)

	if ray.dir.x == 0 {
		if ray.origin.x < b.min.x || ray.origin.x > b.max.x {
			return {}, false
		}
	} else {
		inv := 1.0 / ray.dir.x
		ta := (b.min.x - ray.origin.x) * inv
		tb := (b.max.x - ray.origin.x) * inv
		n := Vec3{-1, 0, 0}
		if ta > tb {
			ta, tb = tb, ta
			n = -n
		}
		// `ta == 0` is an entry from the surface, which only counts when the
		// origin was not already inside.
		if ta > t_enter || (ta == 0 && !origin_inside) {
			t_enter = ta
			normal = n
		}
		if tb < t_exit {
			t_exit = tb
			exit_normal = -n
		}
	}

	if ray.dir.y == 0 {
		if ray.origin.y < b.min.y || ray.origin.y > b.max.y {
			return {}, false
		}
	} else {
		inv := 1.0 / ray.dir.y
		ta := (b.min.y - ray.origin.y) * inv
		tb := (b.max.y - ray.origin.y) * inv
		n := Vec3{0, -1, 0}
		if ta > tb {
			ta, tb = tb, ta
			n = -n
		}
		// `ta == 0` is an entry from the surface, which only counts when the
		// origin was not already inside.
		if ta > t_enter || (ta == 0 && !origin_inside) {
			t_enter = ta
			normal = n
		}
		if tb < t_exit {
			t_exit = tb
			exit_normal = -n
		}
	}

	if ray.dir.z == 0 {
		if ray.origin.z < b.min.z || ray.origin.z > b.max.z {
			return {}, false
		}
	} else {
		inv := 1.0 / ray.dir.z
		ta := (b.min.z - ray.origin.z) * inv
		tb := (b.max.z - ray.origin.z) * inv
		n := Vec3{0, 0, -1}
		if ta > tb {
			ta, tb = tb, ta
			n = -n
		}
		// `ta == 0` is an entry from the surface, which only counts when the
		// origin was not already inside.
		if ta > t_enter || (ta == 0 && !origin_inside) {
			t_enter = ta
			normal = n
		}
		if tb < t_exit {
			t_exit = tb
			exit_normal = -n
		}
	}

	if t_enter > t_exit {
		return {}, false
	}

	if origin_inside {
		normal = exit_normal
		t_enter = 0
	}

	hit.t = t_enter
	hit.point = ray.origin + ray.dir * t_enter
	hit.normal = normal
	return hit, true
}

// overlap_normal_rect returns the unit axis that separates r from other, and
// false when they do not overlap at all. It is the MTV turned into a contact
// normal, with the exactly-touching case (a zero MTV) resolved from the
// center-to-center direction so the caller always gets a usable axis.
//
// A pathological pair — two degenerate rects that are exactly coincident, so
// their centers are identical and there is no way to prefer a side — is the
// one input that yields a zero normal. Any caller acting on the normal should
// treat a zero normal as "no useful direction" rather than trusting it.
@(private)
overlap_normal_rect :: proc(r, other: Rect) -> (Vec2, bool) {
	c, ok := mtv_rect(r, other)
	if !ok {
		return {}, false
	}
	if c == ZERO_VEC2 {
		return unit_axis2(rect_center(r) - rect_center(other)), true
	}
	return unit_axis2(c), true
}

// overlap_normal_box is the 3D counterpart of overlap_normal_rect.
@(private)
overlap_normal_box :: proc(b, other: Box) -> (Vec3, bool) {
	c, ok := mtv_box(b, other)
	if !ok {
		return {}, false
	}
	if c == ZERO_VEC3 {
		return unit_axis3(box_center(b) - box_center(other)), true
	}
	return unit_axis3(c), true
}

// sweep_rect reports the first contact between `mover`, translated by `delta`
// over the step, and a stationary `target`. `t` is the fraction of `delta` at
// which the contact begins and `normal` is the axis that separates them, so
// placing the mover at `rect_offset(mover, delta * t)` leaves it exactly
// touching `target`.
//
// If the two already overlap when the step begins, the answer is `t = 0` with
// the minimum-translation direction as the normal — the step is reported as
// blocked at once rather than swept through, which is what a caller resolving
// an existing overlap wants. To actually move the shape out, use
// `resolve_rect_sweep`, which pushes it clear and consumes no motion.
sweep_rect :: proc(mover: Rect, delta: Vec2, target: Rect, t_max: f32 = 1.0) -> (Sweep2, bool) {
	if n, ok := overlap_normal_rect(mover, target); ok {
		return Sweep2{t = 0, normal = n}, true
	}
	// Frozen mover in the target's frame: the two rects touch exactly when the
	// mover's center is inside the target grown by the mover's half extent.
	// That is the Minkowski sum of the two, and sweeping a point against it is
	// the same slab test a ray cast does.
	half := rect_half_extent(mover) + rect_half_extent(target)
	origin := rect_center(mover) - rect_center(target)
	hit, ok := raycast_rect(Ray2{origin, delta}, Rect{min = -half, max = half}, t_max)
	if !ok {
		return {}, false
	}
	// The slab normal is the outward normal of the Minkowski face entered, and
	// the point came from outside it, so that normal already points the way
	// out: it IS the direction the swept shape must move to separate.
	return Sweep2{t = hit.t, normal = hit.normal}, true
}

// sweep_box is the 3D counterpart of sweep_rect.
sweep_box :: proc(mover: Box, delta: Vec3, target: Box, t_max: f32 = 1.0) -> (Sweep3, bool) {
	if n, ok := overlap_normal_box(mover, target); ok {
		return Sweep3{t = 0, normal = n}, true
	}
	half := box_half_extent(mover) + box_half_extent(target)
	origin := box_center(mover) - box_center(target)
	hit, ok := raycast_box(Ray3{origin, delta}, Box{min = -half, max = half}, t_max)
	if !ok {
		return {}, false
	}
	return Sweep3{t = hit.t, normal = hit.normal}, true
}

// sweep_rect_pair is the both-moving case: `a` translates by `a_delta` while
// `b` translates by `b_delta`, and the answer is the first time they touch.
// `t` is the same fraction of the step for both, and `normal` is the axis that
// separates `a` from `b` (the direction to move `a`), so the convention is
// unchanged from the single-mover form.
sweep_rect_pair :: proc(
	a: Rect,
	a_delta: Vec2,
	b: Rect,
	b_delta: Vec2,
	t_max: f32 = 1.0,
) -> (
	Sweep2,
	bool,
) {
	if n, ok := overlap_normal_rect(a, b); ok {
		return Sweep2{t = 0, normal = n}, true
	}
	// In a's frame b is the mover and its displacement is the relative one.
	// The result separates B, which is the opposite of what the caller asked
	// for, so the normal flips.
	hit, ok := sweep_rect(b, b_delta - a_delta, a, t_max)
	if !ok {
		return {}, false
	}
	return Sweep2{t = hit.t, normal = -hit.normal}, true
}

// sweep_box_pair is the 3D counterpart of sweep_rect_pair, with the same
// "normal separates a from b" convention.
sweep_box_pair :: proc(
	a: Box,
	a_delta: Vec3,
	b: Box,
	b_delta: Vec3,
	t_max: f32 = 1.0,
) -> (
	Sweep3,
	bool,
) {
	if n, ok := overlap_normal_box(a, b); ok {
		return Sweep3{t = 0, normal = n}, true
	}
	hit, ok := sweep_box(b, b_delta - a_delta, a, t_max)
	if !ok {
		return {}, false
	}
	return Sweep3{t = hit.t, normal = -hit.normal}, true
}
