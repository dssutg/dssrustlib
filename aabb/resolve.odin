// Collision resolution: the minimum positional corrections that turn a
// reported overlap into non-overlapping shapes.
//
// This is *positional* resolution, not impulse-based dynamics. The procs move
// shapes and hand back the correction they applied, which is enough for a
// top-down character, a tile collision pass, a stack of crates, or a
// kinematic push, and it stays zero-allocation and order-independent. A caller
// that wants real dynamics takes the returned correction, divides by the
// timestep, and adds it to a velocity — or drives its own solver and uses
// `mtv_rect` / `penetration_axis` directly to build impulses.
//
// The three knobs, shared by every correcting proc:
//
//	percent — how much of the penetration to remove this pass. 1.0 fully
//	          separates in one pass; lower values (0.2..0.8) make the motion
//	          softer and let a solver spread the work over several frames.
//	slop    — a tolerance band left unresolved. A penetration no deeper than
//	          `slop` is left alone, so a resting stack does not jitter between
//	          "just touching" and "just overlapping" every frame. The usual
//	          value is a small fraction of the smallest shape.
//	bias    — a fixed extra push beyond the penetration, so shapes come to
//	          rest slightly apart instead of exactly flush. This is what stops
//	          a "moving platform leaves a hair of overlap" feedback loop.
//
// Inverse mass is the caller's business: pass 0 for a shape that must not
// move (the ground, a wall, a kinematic platform) and 1 / mass for a dynamic
// one. Two shapes with inverse masses that sum to 0 are immovable as a pair and
// are reported as such rather than silently producing a correction of zero.
package aabb

// resolve_rect pushes `a` out of a stationary `target` along the axis of
// least penetration (see `mtv_rect`), by `max(depth - slop, 0) + bias`. It
// returns the correction it applied and true, or the zero vector and false if
// nothing needed to move — which includes the resting case where the two are
// already within `slop` of touching.
//
// This is the one-sided form: `target` never moves. Use `resolve_rect_pair`
// when both bodies should share the correction.
resolve_rect :: proc(a: ^Rect, target: Rect, slop: f32 = 0.0, bias: f32 = 0.0) -> (Vec2, bool) {
	mtv, ok := mtv_rect(a^, target)
	if !ok {
		return {}, false
	}
	depth := abs(mtv.x) + abs(mtv.y)
	normal := unit_axis2(mtv)
	if normal == ZERO_VEC2 {
		// Exactly touching: there is no minimum translation, so fall back to
		// the center-to-center direction to keep `bias` meaningful.
		normal = unit_axis2(rect_center(a^) - rect_center(target))
	}
	magnitude := max(depth - slop, 0) + bias
	if magnitude <= 0 {
		return {}, false
	}
	c := normal * magnitude
	a^ = rect_offset(a^, c)
	return c, true
}

// resolve_box is the 3D counterpart of resolve_rect.
resolve_box :: proc(a: ^Box, target: Box, slop: f32 = 0.0, bias: f32 = 0.0) -> (Vec3, bool) {
	mtv, ok := mtv_box(a^, target)
	if !ok {
		return {}, false
	}
	depth := abs(mtv.x) + abs(mtv.y) + abs(mtv.z)
	normal := unit_axis3(mtv)
	if normal == ZERO_VEC3 {
		normal = unit_axis3(box_center(a^) - box_center(target))
	}
	magnitude := max(depth - slop, 0) + bias
	if magnitude <= 0 {
		return {}, false
	}
	c := normal * magnitude
	a^ = box_offset(a^, c)
	return c, true
}

// resolve_rect_pair splits one correction between two moving bodies in
// proportion to their inverse masses, and is the form to use for real
// collision between things that both move. The single minimum translation
// found by `mtv_rect` is divided as
//
//	a moves by correction * inv_mass_a / (inv_mass_a + inv_mass_b)
//	b moves by correction * inv_mass_b / (inv_mass_a + inv_mass_b)
//
// so a heavy body barely moves, a light one is thrown clear, and one body
// with inverse mass 0 (the ground) takes none of it — which reduces this proc
// to `resolve_rect` when the caller passes 0 for `b`.
//
// Returns the correction applied to `a` (the vector to turn into a velocity
// change) and true, or the zero vector and false when they do not overlap, are
// within `slop`, or are both immovable.
resolve_rect_pair :: proc(
	a, b: ^Rect,
	inv_mass_a, inv_mass_b: f32,
	percent: f32 = 1.0,
	slop: f32 = 0.0,
	bias: f32 = 0.0,
) -> (
	Vec2,
	bool,
) {
	total_inv := inv_mass_a + inv_mass_b
	if total_inv <= 0 {
		return {}, false
	}
	mtv, ok := mtv_rect(a^, b^)
	if !ok {
		return {}, false
	}
	depth := abs(mtv.x) + abs(mtv.y)
	normal := unit_axis2(mtv)
	if normal == ZERO_VEC2 {
		normal = unit_axis2(rect_center(a^) - rect_center(b^))
	}
	magnitude := max(depth - slop, 0) * percent + bias
	if magnitude <= 0 {
		return {}, false
	}
	correction := normal * magnitude
	ca := correction * (inv_mass_a / total_inv)
	cb := correction * (inv_mass_b / total_inv)
	a^ = rect_offset(a^, ca)
	b^ = rect_offset(b^, -cb)
	return ca, true
}

// resolve_box_pair is the 3D counterpart of resolve_rect_pair.
resolve_box_pair :: proc(
	a, b: ^Box,
	inv_mass_a, inv_mass_b: f32,
	percent: f32 = 1.0,
	slop: f32 = 0.0,
	bias: f32 = 0.0,
) -> (
	Vec3,
	bool,
) {
	total_inv := inv_mass_a + inv_mass_b
	if total_inv <= 0 {
		return {}, false
	}
	mtv, ok := mtv_box(a^, b^)
	if !ok {
		return {}, false
	}
	depth := abs(mtv.x) + abs(mtv.y) + abs(mtv.z)
	normal := unit_axis3(mtv)
	if normal == ZERO_VEC3 {
		normal = unit_axis3(box_center(a^) - box_center(b^))
	}
	magnitude := max(depth - slop, 0) * percent + bias
	if magnitude <= 0 {
		return {}, false
	}
	correction := normal * magnitude
	ca := correction * (inv_mass_a / total_inv)
	cb := correction * (inv_mass_b / total_inv)
	a^ = box_offset(a^, ca)
	b^ = box_offset(b^, -cb)
	return ca, true
}

// relax_rects runs Gauss-Seidel positional relaxation over a whole set of
// rects in place — the standard fix for a stack of boxes that a
// one-shape-at-a-time pass would jitter, because each pair is separated
// immediately and the next pair sees the updated position.
//
// `inv_masses` must be the same length as `rects`; a 0 marks a shape that may
// not move. The pass is repeated up to `iterations` times and stops early the
// first time a whole sweep applies no correction, so a settled scene costs one
// wasted pass rather than `iterations`. Returns the total number of pair
// corrections applied, which is a useful "how unsettled is this scene"
// diagnostic and lets a caller detect non-convergence.
//
// A single sweep is O(n^2); keep the caller-supplied `rects` to the candidate
// set from a broad phase (`overlap_rect_indices`) rather than the whole level.
relax_rects :: proc(
	rects: []Rect,
	inv_masses: []f32,
	iterations := 8,
	percent: f32 = 1.0,
	slop: f32 = 0.0,
	bias: f32 = 0.0,
) -> int {
	applied := 0
	for _ in 0 ..< iterations {
		settled := true
		for i in 0 ..< len(rects) {
			for j in i + 1 ..< len(rects) {
				c, moved := resolve_rect_pair(
					&rects[i],
					&rects[j],
					inv_masses[i],
					inv_masses[j],
					percent,
					slop,
					bias,
				)
				if moved {
					_ = c
					applied += 1
					settled = false
				}
			}
		}
		if settled {
			break
		}
	}
	return applied
}

// relax_boxes is the 3D counterpart of relax_rects.
relax_boxes :: proc(
	boxes: []Box,
	inv_masses: []f32,
	iterations := 8,
	percent: f32 = 1.0,
	slop: f32 = 0.0,
	bias: f32 = 0.0,
) -> int {
	applied := 0
	for _ in 0 ..< iterations {
		settled := true
		for i in 0 ..< len(boxes) {
			for j in i + 1 ..< len(boxes) {
				c, moved := resolve_box_pair(
					&boxes[i],
					&boxes[j],
					inv_masses[i],
					inv_masses[j],
					percent,
					slop,
					bias,
				)
				if moved {
					_ = c
					applied += 1
					settled = false
				}
			}
		}
		if settled {
			break
		}
	}
	return applied
}

// resolve_rect_sweep is the tunneling-proof step: it moves `a` by `delta` but
// stops it at the first contact with `target` instead of at the end of the
// step, and returns the time of impact and the separating normal.
//
// The three outcomes, in order of the checks made:
//
//  1. `a` and `target` already interpenetrate: `a` is pushed clear along the
//     minimum translation plus `bias`, and the call reports `t = 0`. The
//     motion in `delta` is NOT consumed — a caller that re-checks after
//     resolving sees the same non-overlapping state, so this is safe to call
//     once per target per step.
//  2. `a` would reach `target` within `t_max` of the step: `a` ends up at
//     `a + delta * t + normal * bias`, so with the default `bias` of 0 it ends
//     exactly touching and never inside, and a positive `bias` opens a gap of
//     that size. The call reports that `t`.
//  3. Otherwise `a` takes the whole `delta` and the call reports false.
//
// `t_max` bounds how far into the step the sweep looks, in the same
// fractional units as `Sweep2.t`; leave it at 1.0 to consider the whole step.
// A zero `t` in outcome 2 means `a` began the step exactly flush with
// `target` and moving into it, so with `bias == 0` it correctly does not move.
resolve_rect_sweep :: proc(
	a: ^Rect,
	delta: Vec2,
	target: Rect,
	bias: f32 = 0.0,
	t_max: f32 = 1.0,
) -> (
	Sweep2,
	bool,
) {
	if overlaps_rect_strict(a^, target) {
		// Already inside: separate now. Resolve reports the direction, and
		// the magnitude it used is the depth plus `bias`.
		correction, _ := resolve_rect(a, target, bias = bias)
		normal := unit_axis2(correction)
		if normal == ZERO_VEC2 {
			// Degenerate zero correction: recover the direction from centers.
			normal = unit_axis2(rect_center(a^) - rect_center(target))
		}
		return Sweep2{t = 0, normal = normal}, true
	}
	hit, ok := sweep_rect(a^, delta, target, t_max)
	if !ok {
		a^ = rect_offset(a^, delta)
		return {}, false
	}
	a^ = rect_offset(a^, delta * hit.t + hit.normal * bias)
	return hit, true
}

// resolve_box_sweep is the 3D counterpart of resolve_rect_sweep, with the same
// three outcomes and the same conventions.
resolve_box_sweep :: proc(
	a: ^Box,
	delta: Vec3,
	target: Box,
	bias: f32 = 0.0,
	t_max: f32 = 1.0,
) -> (
	Sweep3,
	bool,
) {
	if overlaps_box_strict(a^, target) {
		correction, _ := resolve_box(a, target, bias = bias)
		normal := unit_axis3(correction)
		if normal == ZERO_VEC3 {
			normal = unit_axis3(box_center(a^) - box_center(target))
		}
		return Sweep3{t = 0, normal = normal}, true
	}
	hit, ok := sweep_box(a^, delta, target, t_max)
	if !ok {
		a^ = box_offset(a^, delta)
		return {}, false
	}
	a^ = box_offset(a^, delta * hit.t + hit.normal * bias)
	return hit, true
}

// slide_velocity cancels the component of `velocity` that drives the body INTO
// the surface, leaving the tangential part untouched. This is what turns a
// bounce into a slide: a body moving diagonally into a wall keeps its
// along-wall speed and loses only the into-wall part, so it travels along the
// wall instead of stopping dead or sticking to it.
//
// `normal` uses the package-wide convention — it is the direction the body
// must move to separate from the surface, exactly what `Sweep2.normal` and
// `resolve_*` return. So a body moving into the surface has a velocity with a
// NEGATIVE component along `normal`, and that is the part removed here. A
// body moving away from the surface (positive component) is left alone, which
// is why this is safe to call every step.
//
// The normal is expected to be a unit axis, which is what every proc in this
// package returns; the projection is exact only for such a normal, which is
// why none of them ever return a non-axis-aligned one.
@(private)
slide_velocity2 :: proc(velocity, normal: Vec2) -> Vec2 {
	into := velocity.x * normal.x + velocity.y * normal.y
	if into < 0 {
		return velocity - normal * into
	}
	return velocity
}

// slide_velocity3 is the 3D counterpart of slide_velocity2.
@(private)
slide_velocity3 :: proc(velocity, normal: Vec3) -> Vec3 {
	into := velocity.x * normal.x + velocity.y * normal.y + velocity.z * normal.z
	if into < 0 {
		return velocity - normal * into
	}
	return velocity
}

// slide_velocity removes the into-surface component of a velocity, so a
// blocked body slides along the obstacle instead of stopping or rebounding.
slide_velocity :: proc {
	slide_velocity2,
	slide_velocity3,
}
