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
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod aabb;
pub mod intersect;
pub mod query;
pub mod resolve;
pub mod sweep;

pub use aabb::*;
pub use intersect::*;
pub use query::*;
pub use resolve::*;
pub use sweep::*;

#[cfg(test)]
mod aabb_test;
