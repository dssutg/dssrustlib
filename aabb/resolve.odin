// Collision resolution: the minimum positional corrections that turn a
// reported overlap into non-overlapping shapes.
//
// This is *positional* resolution, not impulse-based dynamics. The procs move
// shapes and hand back the correction they applied, which is enough for a
// top-down character, a tile collision pass, a stack of crates, or a
// kinematic push, and it stays zero-allocation and free of hidden state. A
// caller that wants real dynamics takes the returned correction, divides by the
// timestep, and adds it to a velocity — or drives its own solver and uses
// `mtv_rect` / `penetration_axis` directly to build impulses.
//
// Each call depends only on its arguments and allocates nothing, but the
// RESULT still depends on the order in which pairs are visited: separating one
// pair changes what the next pair sees. That is exactly what Gauss-Seidel
// relaxation (`relax_rects`) is built on, and it is why a symmetric scene has
// no single correct resolution order.
//
// The three knobs. Which proc takes which:
//
//	                percent   slop    bias
//	resolve_rect       -       yes     yes
//	resolve_box        -       yes     yes
//	resolve_*_pair     yes      yes     yes
//	relax_*           yes      yes     yes
//	resolve_*_sweep    -        -      yes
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
//	          a "moving platform leaves a hair of overlap" feedback loop, and
//	          it is what lets a body slide along a resting contact: at bias 0 a
//	          body left exactly flush is reported as blocked at `t = 0` and
//	          consumes no motion at all. `bias` must not be negative — a
//	          negative value cancels the push and drives the shape back INTO
//	          the target while still reporting a contact.
//
// Inverse mass is the caller's business: pass 0 for a shape that must not
// move (the ground, a wall, a kinematic platform) and 1 / mass for a dynamic
// one. A negative inverse mass, or a pair whose inverse masses sum to 0, is
// rejected and reported as no correction: a negative mass would make that
// body's share a negative multiplier, pushing it further INTO the other shape
// while reporting a correction that was never applied.
package aabb

// contact_normal_rect returns the unit axis that separates `a` from `other`
// plus the penetration depth along it, choosing the axis of least penetration.
// It returns false when the two do not overlap at all.
//
// This is `mtv_rect` turned into a (normal, depth) pair, but computed per axis
// through `penetration_axis` rather than by snapping the MTV vector, and that
// difference is what makes a MERELY TOUCHING pair work. When the two only touch
// the MTV is the zero vector, and a signed zero such as `(0, -0)` is the last
// place the separating side still exists: `unit_axis2` discards the sign of a
// zero and picks whichever axis compares >= first. Recovering the direction
// from `center - center` instead, as this did, is worse still — on a long
// obstacle the centers differ most along the obstacle's LONG axis, which is
// generally not the axis in contact, so a body resting under a wide floor got
// pushed sideways along the floor rather than down off it.
//
// The min-depth axis is exactly the axis in contact: for a resting body that
// axis has depth 0 while every other axis has the full overlap, so the
// tightest axis wins and carries the correct direction. The result is never the
// zero vector — two exactly coincident rects have equal depth on every axis and
// the deterministic -1 tie in `penetration_axis` still gives a usable axis.
@(private)
contact_normal_rect :: proc(a, other: Rect) -> (normal: Vec2, depth: f32, ok: bool) {
	if !overlaps_rect(a, other) {
		return {}, 0, false
	}
	// `sign` is exactly -1 or +1, so this is already a unit axis: no `unit_axis2`
	// round trip, and no magnitude for one to round off.
	dx, sx := penetration_axis(a.min.x, a.max.x, other.min.x, other.max.x)
	dy, sy := penetration_axis(a.min.y, a.max.y, other.min.y, other.max.y)
	if dx <= dy {
		return Vec2{sx, 0}, dx, true
	}
	return Vec2{0, sy}, dy, true
}

// contact_normal_box is the 3D counterpart of contact_normal_rect, including
// the reason it does not snap the MTV vector.
@(private)
contact_normal_box :: proc(a, other: Box) -> (normal: Vec3, depth: f32, ok: bool) {
	if !overlaps_box(a, other) {
		return {}, 0, false
	}
	dx, sx := penetration_axis(a.min.x, a.max.x, other.min.x, other.max.x)
	dy, sy := penetration_axis(a.min.y, a.max.y, other.min.y, other.max.y)
	dz, sz := penetration_axis(a.min.z, a.max.z, other.min.z, other.max.z)
	if dx <= dy && dx <= dz {
		return Vec3{sx, 0, 0}, dx, true
	}
	if dy <= dz {
		return Vec3{0, sy, 0}, dy, true
	}
	return Vec3{0, 0, sz}, dz, true
}

// resolve_rect pushes `a` out of a stationary `target` along the axis of
// least penetration (see `mtv_rect`), by `max(depth - slop, 0) + bias`. It
// returns the correction it applied and true, or the zero vector and false if
// nothing needed to move — which includes the resting case where the two are
// already within `slop` of touching.
//
// This is the one-sided form: `target` never moves. Use `resolve_rect_pair`
// when both bodies should share the correction.
resolve_rect :: proc(a: ^Rect, target: Rect, slop: f32 = 0.0, bias: f32 = 0.0) -> (Vec2, bool) {
	normal, depth, ok := contact_normal_rect(a^, target)
	if !ok {
		return {}, false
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
	normal, depth, ok := contact_normal_box(a^, target)
	if !ok {
		return {}, false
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
//
// `a` and `b` must NOT be the same shape. The two writes are sequential, so
// aliasing them means the second overwrites the first and the returned
// correction describes a move that did not happen.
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
	// A negative inverse mass would make this body's share a negative
	// multiplier, so instead of pushing `a` out it would push it further IN, and
	// the reported correction would not be the one applied. Reject it rather
	// than trust the caller's arithmetic.
	if inv_mass_a < 0 || inv_mass_b < 0 {
		return {}, false
	}
	total_inv := inv_mass_a + inv_mass_b
	if total_inv <= 0 {
		return {}, false
	}
	normal, depth, ok := contact_normal_rect(a^, b^)
	if !ok {
		return {}, false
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
	if inv_mass_a < 0 || inv_mass_b < 0 {
		return {}, false
	}
	total_inv := inv_mass_a + inv_mass_b
	if total_inv <= 0 {
		return {}, false
	}
	normal, depth, ok := contact_normal_box(a^, b^)
	if !ok {
		return {}, false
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
// wasted pass rather than `iterations`.
//
// Returns the total number of pair corrections applied over all passes. Read
// this as "how much work the pass did", NOT as a convergence test: it scales
// with `iterations` as much as with the scene, so a badly jammed stack can
// report a LARGER count than a nearly settled one. To know whether the scene
// actually settled, re-run the pass and check for zero, or query the shapes
// directly with `overlaps_*_strict`.
//
// A single sweep is O(n^2); keep the caller-supplied `rects` to the candidate
// set from a broad phase (`overlap_rect_indices`) rather than the whole level.
// The inner loop only ever pairs `i < j`, so shapes cannot collide with
// themselves.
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
//  1. `a` and `target` are already in contact — which under this package's
//     closed intervals includes merely TOUCHING: `a` is pushed clear along the
//     minimum translation plus `bias`, and the call reports `t = 0`. The motion
//     in `delta` is NOT consumed, so this is safe to call once per target per
//     step. A pair that cannot be pushed (already within `bias` of separated,
//     which at `bias == 0` is every resting body left exactly flush by the
//     previous frame) falls through to outcome 2 rather than reporting a
//     correction of zero.
//  2. `a` would reach `target` within `t_max` of the step: `a` ends up at
//     `a + delta * t + normal * bias`, so with the default `bias` of 0 it ends
//     exactly touching and never inside, and a positive `bias` opens a gap of
//     that size. The call reports that `t`.
//  3. Otherwise `a` takes the whole `delta` and the call reports false.
//
// `t_max` bounds how far into the step the sweep looks, in the same
// fractional units as `Sweep2.t`; leave it at 1.0 to consider the whole step.
// A zero `t` in outcome 2 means `a` began the step in contact with `target`,
// in which case it consumes no motion — including when `delta` points AWAY from
// the target, because at `t = 0` the two are touching either way. A body left
// exactly flush by a `bias == 0` resolve therefore cannot slide along that
// surface until something separates it; pass a small `bias` for resting
// contacts, the same advice `stack_bias` gives for stacks.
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
	// The INCLUSIVE test, matching what `sweep_rect` itself treats as an
	// overlap. Using the strict one here made the two disagree: a pair that only
	// touches skipped this branch, then hit the inclusive overlap inside the
	// sweep, came back with `t = 0`, and left the body exactly where it started
	// while reporting a contact. That froze a body resting flush against the
	// ground for good — `slide_velocity` feeds back the same delta, so the
	// documented recovery could not break the deadlock.
	if normal, _, in_contact := contact_normal_rect(a^, target); in_contact {
		// Already in contact: separate now, consuming no motion from `delta`.
		// The axis is read BEFORE resolving, since the move may end the contact
		// and leave nothing left to measure. Gated on `moved` so that a pair
		// which cannot be pushed — the resting case at `bias == 0`, where the
		// correction is legitimately zero — falls through to the sweep instead
		// of reporting a contact this proc did not act on.
		if _, moved := resolve_rect(a, target, bias = bias); moved {
			return Sweep2{t = 0, normal = normal}, true
		}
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
	if normal, _, in_contact := contact_normal_box(a^, target); in_contact {
		if _, moved := resolve_box(a, target, bias = bias); moved {
			return Sweep3{t = 0, normal = normal}, true
		}
	}
	hit, ok := sweep_box(a^, delta, target, t_max)
	if !ok {
		a^ = box_offset(a^, delta)
		return {}, false
	}
	a^ = box_offset(a^, delta * hit.t + hit.normal * bias)
	return hit, true
}

@(private)
slide_velocity2 :: proc(velocity, normal: Vec2) -> Vec2 {
	into := velocity.x * normal.x + velocity.y * normal.y
	if into < 0 {
		return velocity - normal * into
	}
	return velocity
}

@(private)
slide_velocity3 :: proc(velocity, normal: Vec3) -> Vec3 {
	into := velocity.x * normal.x + velocity.y * normal.y + velocity.z * normal.z
	if into < 0 {
		return velocity - normal * into
	}
	return velocity
}

// slide_velocity cancels the component of `velocity` that drives the body INTO
// the surface, leaving the tangential part untouched. This is what turns a
// bounce into a slide: a body moving diagonally into a wall keeps its
// along-wall speed and loses only the into-wall part, so it travels along the
// wall instead of stopping dead or sticking to it.
//
// `normal` uses the package-wide convention — it is the direction the body must
// move to separate from the surface, exactly what `Sweep2.normal` and
// `resolve_*` return, and it is that shared convention that lets a raycast or
// sweep result be fed straight in here. So a body moving INTO the surface has
// a velocity with a NEGATIVE component along `normal`, and that is the part
// removed; a body moving away (positive component) is left alone, which is why
// this is safe to call every step.
//
// The normal is expected to be a unit axis, which is what every proc in this
// package returns; the projection is exact only for such a normal, which is why
// none of them ever return a non-axis-aligned one.
slide_velocity :: proc {
	slide_velocity2,
	slide_velocity3,
}
