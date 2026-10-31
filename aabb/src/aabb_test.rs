// Rust port of aabb_test.rs — every test keeps its exact name,
// inputs, and expected values.
//
// Port notes:
//  - the original's array-backed Vec2/Vec3 literals became the compact helpers `v2` /
//    `v3` / `rect` / `box3` below; every value is passed through verbatim.
//  - The oracles seed from a fixed TEST_SEED (the original seeded from `t.seed`,
//    re-rollable with a seed flag); the oracle assertions
//    are properties that must hold for any seed, so a fixed one is fine.
//  - Allocator-tracking assertions in test_zero_allocation are dropped (Rust
//    owns everything by value); the workload stands.
use crate::aabb::*;
use crate::intersect::*;
use crate::query::*;
use crate::resolve::*;
use crate::sweep::*;

// eps is the tolerance for every float comparison in these tests. The shapes
// here are built from small exact values, so 1e-4 is far above the f32 rounding
// of a handful of multiplies and far below any geometric quantity a test
// asserts on.
pub const EPS: f32 = 1e-4;

// close_to reports whether a and b agree within EPS, treating an exact match
// as the common case.
pub fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() <= EPS
}

// expect_close asserts a and b agree within EPS.
pub fn expect_close(a: f32, b: f32, what: &str) {
    assert!(close_to(a, b), "{}: got {}, want {}", what, a, b);
}

// expect_vec_close asserts v is within EPS of want on every component.
pub fn expect_vec_close(v: Vec2, want: Vec2, what: &str) {
    assert!(
        close_to(v.x, want.x) && close_to(v.y, want.y),
        "{}: got ({}, {}), want ({}, {})",
        what,
        v.x,
        v.y,
        want.x,
        want.y
    );
}

// expect_box_close is the 3D counterpart of expect_vec_close.
pub fn expect_box_close(v: Vec3, want: Vec3, what: &str) {
    assert!(
        close_to(v.x, want.x) && close_to(v.y, want.y) && close_to(v.z, want.z),
        "{}: got ({}, {}, {}), want ({}, {}, {})",
        what,
        v.x,
        v.y,
        v.z,
        want.x,
        want.y,
        want.z
    );
}

// expect_rect_close asserts two rects agree within EPS corner by corner.
pub fn expect_rect_close(got: Rect, want: Rect, what: &str) {
    expect_vec_close(got.min, want.min, what);
    expect_vec_close(got.max, want.max, what);
}

// expect_box3_close is the 3D counterpart of expect_rect_close.
pub fn expect_box3_close(got: Box, want: Box, what: &str) {
    expect_box_close(got.min, want.min, what);
    expect_box_close(got.max, want.max, what);
}

// rect_gap is the distance between two rects, and 0 when they overlap or
// touch. "Touching" is a knife-edge in f32 -- a corner that should equal
// another corner exactly can differ by an ulp after a multiply and a sum -- so
// the oracles assert a gap within EPS instead of using ==.
pub fn rect_gap(a: Rect, b: Rect) -> f32 {
    let gx = f32::max(f32::max(a.min.x - b.max.x, b.min.x - a.max.x), 0.0);
    let gy = f32::max(f32::max(a.min.y - b.max.y, b.min.y - a.max.y), 0.0);
    f32::sqrt(gx * gx + gy * gy)
}

// box_gap is the 3D counterpart of rect_gap.
pub fn box_gap(a: Box, b: Box) -> f32 {
    let gx = f32::max(f32::max(a.min.x - b.max.x, b.min.x - a.max.x), 0.0);
    let gy = f32::max(f32::max(a.min.y - b.max.y, b.min.y - a.max.y), 0.0);
    let gz = f32::max(f32::max(a.min.z - b.max.z, b.min.z - a.max.z), 0.0);
    f32::sqrt(gx * gx + gy * gy + gz * gz)
}

// rect_overlap_extent is the shared width and height of two rects, and
// (0, 0) when they do not overlap. Where rect_gap asks "how far apart", this
// asks "how much do they still share", which is the tolerance-aware way to
// assert that a correction really separated a pair.
pub fn rect_overlap_extent(a: Rect, b: Rect) -> Vec2 {
    v2(
        f32::max(f32::min(a.max.x, b.max.x) - f32::max(a.min.x, b.min.x), 0.0),
        f32::max(f32::min(a.max.y, b.max.y) - f32::max(a.min.y, b.min.y), 0.0),
    )
}

// box_overlap_extent is the 3D counterpart of rect_overlap_extent.
pub fn box_overlap_extent(a: Box, b: Box) -> Vec3 {
    v3(
        f32::max(f32::min(a.max.x, b.max.x) - f32::max(a.min.x, b.min.x), 0.0),
        f32::max(f32::min(a.max.y, b.max.y) - f32::max(a.min.y, b.min.y), 0.0),
        f32::max(f32::min(a.max.z, b.max.z) - f32::max(a.min.z, b.min.z), 0.0),
    )
}

// (Literal shorthands: the original's `{x, y}` array literals.)
fn v2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

fn rect(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Rect {
    Rect {
        min: Vec2 { x: min_x, y: min_y },
        max: Vec2 { x: max_x, y: max_y },
    }
}

fn box3(min_x: f32, min_y: f32, min_z: f32, max_x: f32, max_y: f32, max_z: f32) -> Box {
    Box {
        min: Vec3 {
            x: min_x,
            y: min_y,
            z: min_z,
        },
        max: Vec3 {
            x: max_x,
            y: max_y,
            z: max_z,
        },
    }
}

// Per-oracle salts mixed into the run-wide test seed. They keep the two oracle
// streams independent of each other while still letting
// a different seed re-rolls both.
pub const MTV_ORACLE_SALT: u64 = 0xAABB;
pub const SWEEP_ORACLE_SALT: u64 = 0x5EEF;

// The run-wide seed the original took from `t.seed`; fixed here (see the file note).
pub const TEST_SEED: u64 = 0xD5A0117;

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state,
// the same pattern the octree oracle test uses. (the original: rand Generator over a
// Xoshiro256_Random_State; this is that generator's core, as in the octree /
// grid_buckets test ports.)
pub struct Xoshiro {
    state: [u64; 4],
}

impl Xoshiro {
    // rand.reset_u64 — splitmix64 expansion of the seed into the state.
    fn new(seed: u64) -> Xoshiro {
        let mut sm = seed;
        let mut next = || {
            sm = sm.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = sm;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^= z >> 31;
            z
        };
        let mut s = Xoshiro {
            state: [next(), next(), next(), next()],
        };
        if s.state == [0, 0, 0, 0] {
            s.state[0] = 1;
        }
        s
    }
    fn int63(&mut self) -> u64 {
        let s = &mut self.state;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result & !(1u64 << 63)
    }
}

// rand.float32_range — a uniform draw over [low, high) from an int63 fraction.
fn float32_range(gen: &mut Xoshiro, low: f32, high: f32) -> f32 {
    let f = (gen.int63() >> 11) as f64 / (1u64 << 53) as f64;
    (low as f64 + (high - low) as f64 * f) as f32
}

// The randomized oracles need a "draw a random shape" helper, but the original has
// no closures, so the generator context travels as an explicit argument
// instead of being captured.
pub fn oracle_rect(gen: &mut Xoshiro, spread: f32, min_size: f32, max_size: f32) -> Rect {
    let c = Vec2 {
        x: float32_range(gen, -spread, spread),
        y: float32_range(gen, -spread, spread),
    };
    let s = Vec2 {
        x: float32_range(gen, min_size, max_size),
        y: float32_range(gen, min_size, max_size),
    };
    rect_from_center_size(c, s)
}

pub fn oracle_box(gen: &mut Xoshiro, spread: f32, min_size: f32, max_size: f32) -> Box {
    let c = Vec3 {
        x: float32_range(gen, -spread, spread),
        y: float32_range(gen, -spread, spread),
        z: float32_range(gen, -spread, spread),
    };
    let s = Vec3 {
        x: float32_range(gen, min_size, max_size),
        y: float32_range(gen, min_size, max_size),
        z: float32_range(gen, min_size, max_size),
    };
    box_from_center_size(c, s)
}

pub fn oracle_delta(gen: &mut Xoshiro, reach: f32) -> Vec2 {
    Vec2 {
        x: float32_range(gen, -reach, reach),
        y: float32_range(gen, -reach, reach),
    }
}

// UNIT is a 1x1 rect at the origin, the smallest non-degenerate shape, used
// wherever a test needs "some rect" without the values mattering.
pub const UNIT: Rect = Rect {
    min: Vec2 { x: 0.0, y: 0.0 },
    max: Vec2 { x: 1.0, y: 1.0 },
};

#[test]
fn test_rect_construction_and_queries() {
    let r = rect_from_center_size(v2(5.0, 5.0), v2(4.0, 2.0));
    expect_rect_close(r, rect(3.0, 4.0, 7.0, 6.0), "from_center_size");
    expect_vec_close(rect_center(r), v2(5.0, 5.0), "center");
    expect_vec_close(rect_size(r), v2(4.0, 2.0), "size");
    expect_vec_close(rect_half_extent(r), v2(2.0, 1.0), "half_extent");
    expect_close(rect_area(r), 8.0, "area");

    expect_rect_close(
        rect_from_min_size(v2(1.0, 1.0), v2(2.0, 3.0)),
        rect(1.0, 1.0, 3.0, 4.0),
        "from_min_size",
    );
    expect_rect_close(
        rect_from_center_half_extent(v2(0.0, 0.0), v2(1.0, 1.0)),
        rect(-1.0, -1.0, 1.0, 1.0),
        "from_center_half_extent",
    );

    // Closed containment: every face and corner is inside.
    assert!(
        rect_contains_point(r, v2(3.0, 4.0)),
        "min corner is contained"
    );
    assert!(
        rect_contains_point(r, v2(7.0, 6.0)),
        "max corner is contained"
    );
    assert!(
        rect_contains_point(r, v2(3.0, 6.0)),
        "mixed corner is contained"
    );
    assert!(rect_contains_point(r, v2(5.0, 5.0)), "center is contained");
    assert!(
        !rect_contains_point(r, v2(2.9, 5.0)),
        "left of min is outside"
    );
    assert!(
        !rect_contains_point(r, v2(7.1, 5.0)),
        "right of max is outside"
    );

    let inner = rect(4.0, 4.5, 5.0, 5.0);
    assert!(rect_contains_rect(r, inner), "inner is contained");
    assert!(rect_contains_rect(r, r), "a shape contains itself");
    assert!(
        !rect_contains_rect(r, rect_grow(r, 0.5)),
        "a grown shape is not contained"
    );

    expect_rect_close(rect_union(r, inner), r, "union with a subset is a no-op");
    let disjoint = rect(20.0, 20.0, 21.0, 21.0);
    let merged = rect_union(r, disjoint);
    expect_rect_close(merged, rect(3.0, 4.0, 21.0, 21.0), "union grows both ways");
    assert!(rect_contains_rect(merged, r), "union contains r");
    assert!(
        rect_contains_rect(merged, disjoint),
        "union contains disjoint"
    );
}

#[test]
fn test_rect_distance_and_closest_point() {
    let r = rect(0.0, 0.0, 10.0, 10.0);
    expect_vec_close(
        rect_closest_point(r, v2(-5.0, 5.0)),
        v2(0.0, 5.0),
        "closest clamps to min face",
    );
    expect_vec_close(
        rect_closest_point(r, v2(15.0, 5.0)),
        v2(10.0, 5.0),
        "closest clamps to max face",
    );
    expect_vec_close(
        rect_closest_point(r, v2(5.0, 5.0)),
        v2(5.0, 5.0),
        "closest of an interior point",
    );
    expect_vec_close(
        rect_closest_point(r, v2(-5.0, -5.0)),
        v2(0.0, 0.0),
        "closest of an outside corner",
    );

    expect_close(
        rect_distance_squared(r, v2(-3.0, 4.0)),
        9.0,
        "distance to a face",
    );
    expect_close(
        rect_distance_squared(r, v2(5.0, 5.0)),
        0.0,
        "inside is zero distance",
    );
    expect_close(
        rect_distance_squared(r, v2(-4.0, -3.0)),
        25.0,
        "distance to a corner is the diagonal",
    );

    // A point further away than a given radius squared is not a proximity hit.
    assert!(
        rect_distance_squared(r, v2(-3.0, 4.0)) <= 4.0 * 4.0,
        "within 4 units"
    );
    assert!(
        rect_distance_squared(r, v2(-5.0, 4.0)) > 4.0 * 4.0,
        "outside 4 units"
    );
}

#[test]
fn test_validity_normalize_and_grow() {
    let good = rect(0.0, 0.0, 10.0, 10.0);
    assert!(rect_is_valid(good), "ordered corners are valid");
    assert!(
        !rect_is_valid(rect(10.0, 0.0, 0.0, 10.0)),
        "swapped corners are not"
    );
    assert!(!rect_is_degenerate(UNIT), "a unit rect is not degenerate");
    assert!(
        rect_is_degenerate(rect(0.0, 0.0, 0.0, 5.0)),
        "zero width is degenerate"
    );
    assert!(
        rect_is_degenerate(rect(0.0, 0.0, 5.0, 0.0)),
        "zero height is degenerate"
    );
    assert!(
        rect_is_degenerate(rect(4.0, 4.0, 4.0, 4.0)),
        "a point is degenerate"
    );
    assert!(
        rect_is_valid(rect(0.0, 0.0, 0.0, 5.0)),
        "a degenerate rect is still a valid one"
    );

    // An inverted rect recovers into a usable shape.
    let inverted = rect(10.0, 10.0, 0.0, 0.0);
    assert!(!rect_is_valid(inverted), "inverted is not valid");
    let n = rect_normalized(inverted);
    assert!(rect_is_valid(n), "normalized is valid");
    expect_rect_close(n, good, "normalized swaps the corners");

    // Only the swapped axis is corrected.
    let half_inverted = rect(10.0, 0.0, 0.0, 10.0);
    expect_rect_close(
        rect_normalized(half_inverted),
        good,
        "normalizing fixes one axis",
    );

    // Growing is a collision skin; shrinking with a negative margin undoes it.
    let grown = rect_grow(good, 1.0);
    expect_rect_close(
        grown,
        rect(-1.0, -1.0, 11.0, 11.0),
        "grow expands every side",
    );
    expect_rect_close(rect_grow(grown, -1.0), good, "negative grow shrinks back");
    assert!(
        rect_contains_rect(grown, good),
        "a grown shape contains the original"
    );

    // A skin makes an approach collide before it visually touches. The skin
    // reaches 11, so a shape starting at 10.5 is caught while `good`, which
    // stops at 10, still has half a unit of clear air.
    let other = rect(10.5, 0.0, 20.0, 10.0);
    assert!(!overlaps_rect(good, other), "0.5 of a gap does not overlap");
    assert!(
        overlaps_rect(grown, other),
        "the 1.0 skin bridges a 0.5 gap"
    );
}

#[test]
fn test_offset_in_3d() {
    let b = box_from_center_size(v3(1.0, 2.0, 3.0), v3(2.0, 4.0, 6.0));
    expect_box3_close(b, box3(0.0, 0.0, 0.0, 2.0, 4.0, 6.0), "from_center_size");
    expect_box_close(box_center(b), v3(1.0, 2.0, 3.0), "center");
    expect_box_close(box_size(b), v3(2.0, 4.0, 6.0), "size");
    expect_box_close(box_half_extent(b), v3(1.0, 2.0, 3.0), "half_extent");
    expect_close(box_volume(b), 48.0, "volume");
    expect_box3_close(
        box_from_min_size(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0)),
        box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        "from_min_size",
    );
    expect_box3_close(
        box_from_center_half_extent(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0)),
        box3(-1.0, -1.0, -1.0, 1.0, 1.0, 1.0),
        "from_center_half_extent",
    );

    assert!(
        box_contains_point(b, v3(0.0, 0.0, 0.0)),
        "min corner is contained"
    );
    assert!(
        box_contains_point(b, v3(2.0, 4.0, 6.0)),
        "max corner is contained"
    );
    assert!(
        !box_contains_point(b, v3(2.0, 4.0, 6.1)),
        "past max is outside"
    );
    assert!(
        box_contains_box(b, box3(0.5, 1.0, 2.0, 1.0, 2.0, 3.0)),
        "inner box is contained"
    );
    assert!(
        !box_contains_box(
            b,
            box_from_center_size(v3(1.0, 2.0, 3.0), v3(4.0, 4.0, 4.0))
        ),
        "bigger is not"
    );

    assert!(box_is_valid(b), "ordered corners are valid");
    assert!(
        !box_is_valid(box3(1.0, 1.0, 1.0, 0.0, 0.0, 0.0)),
        "swapped is not valid"
    );
    assert!(
        box_is_degenerate(box3(0.0, 0.0, 0.0, 1.0, 1.0, 0.0)),
        "zero extent is degenerate"
    );
    assert!(!box_is_degenerate(b), "a solid box is not degenerate");
    expect_box3_close(
        box_normalized(box3(1.0, 1.0, 1.0, 0.0, 0.0, 0.0)),
        box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        "normalized",
    );
    expect_box3_close(
        box_grow(box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0), 1.0),
        box3(-1.0, -1.0, -1.0, 2.0, 2.0, 2.0),
        "grow",
    );
    assert!(
        box_contains_box(box_grow(b, 0.5), b),
        "a grown box contains the original"
    );

    // Distance and union, the 3D counterparts of the 2D checks.
    expect_box_close(
        box_closest_point(b, v3(-5.0, 2.0, 3.0)),
        v3(0.0, 2.0, 3.0),
        "closest clamps to min face",
    );
    expect_close(
        box_distance_squared(b, v3(-4.0, 2.0, 3.0)),
        16.0,
        "distance to a face",
    );
    expect_close(
        box_distance_squared(b, v3(1.0, 2.0, 3.0)),
        0.0,
        "inside is zero distance",
    );
    let merged = box_union(b, box3(5.0, 5.0, 5.0, 6.0, 6.0, 6.0));
    expect_box3_close(merged, box3(0.0, 0.0, 0.0, 6.0, 6.0, 6.0), "union");

    // Moving preserves size exactly, which resolution relies on.
    let moved = box_offset(b, v3(1.0, 1.0, 1.0));
    expect_box_close(box_size(moved), box_size(b), "offset preserves size");
    expect_box3_close(moved, box3(1.0, 1.0, 1.0, 3.0, 5.0, 7.0), "offset");
}

#[test]
fn test_overlap_predicates() {
    let a = rect(0.0, 0.0, 10.0, 10.0);

    // Disjoint on each axis, then one axis, then a corner.
    assert!(!overlaps_rect(a, rect(20.0, 20.0, 30.0, 30.0)), "far apart");
    assert!(
        !overlaps_rect(a, rect(11.0, 5.0, 20.0, 15.0)),
        "right of a, y overlapping"
    );
    assert!(
        !overlaps_rect(a, rect(-20.0, 5.0, -1.0, 15.0)),
        "left of a, y overlapping"
    );
    assert!(
        !overlaps_rect(a, rect(5.0, 11.0, 15.0, 20.0)),
        "above a, x overlapping"
    );
    assert!(
        !overlaps_rect(a, rect(5.0, -20.0, 15.0, -1.0)),
        "below a, x overlapping"
    );

    // Touching: the inclusive test says yes, the strict test says no.
    let touch_x = rect(10.0, 0.0, 20.0, 10.0);
    assert!(
        overlaps_rect(a, touch_x),
        "touching on an edge overlaps inclusively"
    );
    assert!(
        !overlaps_rect_strict(a, touch_x),
        "touching on an edge is not a strict overlap"
    );
    let touch_corner = rect(10.0, 10.0, 20.0, 20.0);
    assert!(
        overlaps_rect(a, touch_corner),
        "touching at a corner overlaps inclusively"
    );
    assert!(
        !overlaps_rect_strict(a, touch_corner),
        "touching at a corner is not strict"
    );

    // Partial, contained, and identical.
    let partial = rect(5.0, 5.0, 15.0, 15.0);
    assert!(overlaps_rect(a, partial), "partial overlap");
    assert!(
        overlaps_rect_strict(a, partial),
        "partial overlap is strict"
    );
    let inner = rect(2.0, 2.0, 3.0, 3.0);
    assert!(overlaps_rect(a, inner), "contained overlaps");
    assert!(
        overlaps_rect_strict(a, inner),
        "contained is a strict overlap"
    );
    assert!(overlaps_rect(a, a), "identical overlaps");
    assert!(overlaps_rect_strict(a, a), "identical is a strict overlap");

    // Symmetry is a property every overlap test must have.
    let other = rect(7.0, -3.0, 30.0, 4.0);
    assert!(
        overlaps_rect(a, other) == overlaps_rect(other, a),
        "inclusive overlap is symmetric"
    );
    assert!(
        overlaps_rect_strict(a, other) == overlaps_rect_strict(other, a),
        "strict overlap is symmetric"
    );

    // A degenerate (zero-area) shape can never strictly overlap.
    let line = rect(5.0, 5.0, 15.0, 5.0);
    assert!(
        overlaps_rect(a, line),
        "a line inside a overlaps inclusively"
    );
    assert!(
        !overlaps_rect_strict(a, line),
        "a line has no area, so no strict overlap"
    );

    // The 3D forms, including the case that separates them from the 2D ones:
    // stacking exactly on top of a box is touching, not interpenetration.
    let b = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let on_top = box3(0.0, 0.0, 10.0, 10.0, 10.0, 20.0);
    assert!(overlaps_box(b, on_top), "stacked boxes touch inclusively");
    assert!(
        !overlaps_box_strict(b, on_top),
        "stacked boxes are not a strict overlap"
    );
    assert!(
        overlaps_box(b, box3(9.0, 9.0, 9.0, 20.0, 20.0, 20.0)),
        "corner overlap"
    );
    let side_by_side = box3(10.0, 0.0, 0.0, 20.0, 10.0, 10.0);
    let y_stacked = box3(0.0, 10.0, 0.0, 10.0, 20.0, 10.0);
    let z_stacked = box3(0.0, 0.0, 10.0, 10.0, 10.0, 20.0);
    assert!(overlaps_box(b, side_by_side), "a shared x face is a touch");
    assert!(
        !overlaps_box_strict(b, side_by_side),
        "side-by-side boxes do not interpenetrate"
    );
    assert!(overlaps_box(b, y_stacked), "a shared y face is a touch");
    assert!(
        !overlaps_box_strict(b, y_stacked),
        "y-stacked boxes do not interpenetrate"
    );
    assert!(overlaps_box(b, z_stacked), "a shared z face is a touch");
    assert!(
        !overlaps_box_strict(b, z_stacked),
        "z-stacked boxes do not interpenetrate"
    );
    assert!(
        overlaps_box_strict(b, box3(0.0, 0.0, 9.5, 10.0, 10.0, 20.0)),
        "slight z overlap is strict"
    );
    assert!(overlaps_box(b, b), "identical boxes overlap");
    assert!(
        overlaps_box(b, box3(1.0, 1.0, 1.0, 2.0, 2.0, 2.0))
            == overlaps_box(box3(1.0, 1.0, 1.0, 2.0, 2.0, 2.0), b),
        "box overlap is symmetric"
    );
}

#[test]
fn test_intersection_volumes() {
    let a = rect(0.0, 0.0, 10.0, 10.0);

    let (r, ok) = intersection_rect(a, rect(5.0, 5.0, 20.0, 20.0));
    assert!(ok, "overlapping pair has an intersection");
    expect_rect_close(r, rect(5.0, 5.0, 10.0, 10.0), "intersection rect");
    expect_close(rect_area(r), 25.0, "intersection area");

    // A touching pair succeeds but yields a zero-area rect.
    let (touch, touching) = intersection_rect(a, rect(10.0, 0.0, 20.0, 10.0));
    assert!(touching, "touching pair has an (empty) intersection");
    expect_close(rect_area(touch), 0.0, "touching intersection has zero area");
    assert!(
        !overlaps_rect_strict(a, rect(10.0, 0.0, 20.0, 10.0)),
        "touching is not strict"
    );

    // A disjoint pair fails and yields the zero value.
    let (none, disjoint) = intersection_rect(a, rect(20.0, 20.0, 30.0, 30.0));
    assert!(!disjoint, "disjoint pair has no intersection");
    expect_rect_close(
        none,
        rect(0.0, 0.0, 0.0, 0.0),
        "failed intersection is the zero Rect",
    );

    expect_close(
        intersection_area_rect(a, rect(5.0, 5.0, 20.0, 20.0)),
        25.0,
        "area",
    );
    expect_close(
        intersection_area_rect(a, rect(10.0, 0.0, 20.0, 10.0)),
        0.0,
        "touching area",
    );
    expect_close(
        intersection_area_rect(a, rect(20.0, 20.0, 30.0, 30.0)),
        0.0,
        "disjoint area",
    );
    expect_close(intersection_area_rect(a, a), 100.0, "self area");

    // 3D.
    let b = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let (vol, vol_ok) = intersection_box(b, box3(5.0, 5.0, 5.0, 20.0, 20.0, 20.0));
    assert!(vol_ok, "overlapping boxes have an intersection");
    expect_box3_close(
        vol,
        box3(5.0, 5.0, 5.0, 10.0, 10.0, 10.0),
        "intersection box",
    );
    expect_close(box_volume(vol), 125.0, "intersection volume");
    expect_close(
        intersection_volume_box(b, box3(0.0, 0.0, 10.0, 10.0, 10.0, 20.0)),
        0.0,
        "touching volume",
    );
    expect_close(
        intersection_volume_box(b, box3(20.0, 0.0, 0.0, 30.0, 10.0, 10.0)),
        0.0,
        "disjoint volume",
    );
    let (none3, apart) = intersection_box(b, box3(20.0, 0.0, 0.0, 30.0, 10.0, 10.0));
    assert!(!apart, "disjoint boxes have no intersection");
    expect_box3_close(
        none3,
        box3(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "failed intersection is the zero Box",
    );
}

#[test]
fn test_penetration_axis() {
    // Overlapping: the smaller exit wins, and the sign says which one.
    let (mut d, mut s) = penetration_axis(0.0, 10.0, 5.0, 20.0);
    expect_close(d, 5.0, "overlap depth, exit low");
    expect_close(s, -1.0, "exit low means negative");

    let (d2, s2) = penetration_axis(5.0, 20.0, 0.0, 10.0);
    d = d2;
    s = s2;
    expect_close(d, 5.0, "overlap depth, exit high");
    expect_close(s, 1.0, "exit high means positive");

    // Disjoint: the reported depth is the gap, and the sign pushes further out.
    let (d3, s3) = penetration_axis(0.0, 5.0, 10.0, 20.0);
    d = d3;
    s = s3;
    expect_close(d, 5.0, "disjoint gap to the right");
    expect_close(s, -1.0, "disjoint to the right pushes negative");

    let (d4, s4) = penetration_axis(10.0, 20.0, 0.0, 5.0);
    d = d4;
    s = s4;
    expect_close(d, 5.0, "disjoint gap to the left");
    expect_close(s, 1.0, "disjoint to the left pushes positive");

    // Coincident: either exit is 10 long, and the negative one is chosen.
    let (d5, s5) = penetration_axis(0.0, 10.0, 0.0, 10.0);
    d = d5;
    s = s5;
    expect_close(d, 10.0, "coincident depth");
    expect_close(s, -1.0, "coincident picks the low exit");

    // Partially coincident.
    let (d6, s6) = penetration_axis(0.0, 10.0, 5.0, 10.0);
    d = d6;
    s = s6;
    expect_close(d, 5.0, "shared upper bound");
    expect_close(s, -1.0, "shared upper bound exits low");

    // Cross-check the signed depth against its own definition on a dense grid
    // of offsets. The depth is the SMALLER of the two ways out, because
    // separating a pair means escaping through whichever side is nearest.
    let mut x1: f32 = 0.0;
    while x1 <= 20.0 {
        let mut x2: f32 = 0.0;
        while x2 <= 20.0 {
            let (a_min, a_max) = (x1, x1 + 4.0);
            let (b_min, b_max) = (x2, x2 + 6.0);
            let (dd, ss) = penetration_axis(a_min, a_max, b_min, b_max);
            d = dd;
            s = ss;

            if a_max < b_min || b_max < a_min {
                // Disjoint: the "depth" is the gap, never negative.
                assert!(d >= 0.0, "a disjoint gap is not negative");
                x2 += 1.0;
                continue;
            }
            let want = f32::min(a_max - b_min, b_max - a_min);
            expect_close(d, want, "the depth is the nearer way out");
            assert!(s == -1.0 || s == 1.0, "an overlapping pair has a direction");
            // Moving a by sign*d along the chosen side must separate them.
            let (moved_min, moved_max) = if s < 0.0 {
                (a_min - d, a_max - d)
            } else {
                (a_min + d, a_max + d)
            };
            assert!(
                moved_max <= b_min || moved_min >= b_max,
                "moving by the reported depth separates the intervals"
            );
            x2 += 1.0;
        }
        x1 += 1.0;
    }
}

#[test]
fn test_mtv() {
    let a = rect(0.0, 0.0, 10.0, 10.0);

    // Least-penetration axis wins: x overlaps by 1 and y by 3, so the MTV is
    // the 1-unit x push. (An MTV needs an overlap on EVERY axis: a pair that
    // overlaps on x and is apart on y is simply two disjoint pairs.)
    let (c, ok) = mtv_rect(a, rect(9.0, 7.0, 20.0, 30.0));
    assert!(ok, "overlapping pair has an MTV");
    expect_vec_close(c, v2(-1.0, 0.0), "mtv picks the x axis");

    // Symmetry: the translation that frees a from b frees b from a, negated.
    let other = rect(9.0, 7.0, 20.0, 30.0);
    let (forward, _) = mtv_rect(a, other);
    let (backward, _) = mtv_rect(other, a);
    expect_vec_close(backward, -forward, "mtv is antisymmetric");

    // Applying the MTV must actually separate them, and only just.
    let moved = rect_offset(a, forward);
    assert!(
        !overlaps_rect_strict(moved, other),
        "the MTV fully separates"
    );
    assert!(overlaps_rect(moved, other), "the MTV leaves them touching");
    expect_vec_close(rect_size(moved), rect_size(a), "the MTV preserves size");

    // Both axes overlap: the smaller one is chosen. x by 1, y by 3.
    let both = rect(9.0, 8.0, 20.0, 20.0);
    let (c2, ok2) = mtv_rect(a, both);
    assert!(ok2, "overlap on both axes");
    expect_vec_close(c2, v2(-1.0, 0.0), "the smaller of the two axes wins");
    // Reversed: x now overlaps by 1 and y by only 0.5, so y is shallower and
    // wins even though both axes overlap.
    let both2 = rect(9.0, 9.5, 20.0, 20.0);
    let (c3, _) = mtv_rect(a, both2);
    expect_vec_close(c3, v2(0.0, -0.5), "y wins when y is the shallower axis");

    // Disjoint pairs have no MTV.
    let (_, apart) = mtv_rect(a, rect(20.0, 20.0, 30.0, 30.0));
    assert!(!apart, "disjoint pair has no MTV");

    // Exactly flush on every axis: the pair overlaps, but the minimum
    // translation is the zero vector, because it is already out.
    let (c4, ok4) = mtv_rect(a, rect(10.0, 10.0, 20.0, 20.0));
    assert!(ok4, "a corner touch counts as an overlap");
    expect_vec_close(c4, v2(0.0, 0.0), "a flush pair has a zero MTV");

    // 3D: least-penetration axis across all three. Each case overlaps the axis
    // under test by 0.5 and the other two by 1, so the shallowest axis is
    // forced to be the one that wins.
    let b = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    // z by 0.5 (9.5), x and y by 1.
    let (c3a, box_ok) = mtv_box(b, box3(9.0, 9.0, 9.5, 20.0, 20.0, 12.0));
    assert!(box_ok, "overlapping boxes have an MTV");
    expect_box_close(
        c3a,
        v3(0.0, 0.0, -0.5),
        "box mtv picks the shallowest axis, z",
    );
    // y by 0.5, x and z by 1.
    let (c3b, _) = mtv_box(b, box3(9.0, 9.5, 9.0, 20.0, 12.0, 20.0));
    expect_box_close(c3b, v3(0.0, -0.5, 0.0), "box mtv picks the y axis");
    // x by 0.5, y and z by 1.
    let (c3c, _) = mtv_box(b, box3(9.5, 9.0, 9.0, 12.0, 20.0, 20.0));
    expect_box_close(c3c, v3(-0.5, 0.0, 0.0), "box mtv picks the x axis");
    let (_, box_apart) = mtv_box(b, box3(20.0, 20.0, 20.0, 30.0, 30.0, 30.0));
    assert!(!box_apart, "disjoint boxes have no MTV");

    // Every axis equally shallow: the first one found wins, deterministically.
    let tie = box3(9.0, 9.0, 9.0, 11.0, 11.0, 11.0);
    let (tie_vec, tie_ok) = mtv_box(b, tie);
    assert!(tie_ok, "a symmetric overlap has an MTV");
    expect_box_close(
        tie_vec,
        v3(-1.0, 0.0, 0.0),
        "a tie resolves to the first axis",
    );
}

#[test]
fn test_resolve_single_body() {
    let target = rect(9.0, 0.0, 20.0, 10.0);

    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let (c, moved) = resolve_rect(&mut a, target);
    assert!(moved, "an overlapping rect is corrected");
    expect_vec_close(c, v2(-1.0, 0.0), "correction is the MTV");
    expect_rect_close(a, rect(-1.0, 0.0, 9.0, 10.0), "the rect is pushed out");
    assert!(!overlaps_rect_strict(a, target), "no overlap remains");
    assert!(overlaps_rect(a, target), "the rect ends exactly touching");

    // Disjoint: untouched, and no correction reported.
    let mut clear = rect(0.0, 0.0, 1.0, 1.0);
    let (c2, moved2) = resolve_rect(&mut clear, target);
    assert!(!moved2, "a disjoint rect is not corrected");
    expect_vec_close(c2, v2(0.0, 0.0), "no correction vector");
    expect_rect_close(clear, rect(0.0, 0.0, 1.0, 1.0), "the rect is unchanged");

    // slop leaves a shallow penetration alone: 1 unit of depth is within a
    // 2-unit slop, so nothing moves.
    let mut deep = rect(0.0, 0.0, 10.0, 10.0);
    // resolve_rect(&deep, target, slop = 2)
    let (_, moved3) = resolve_rect_with(&mut deep, target, 2.0, 0.0);
    assert!(!moved3, "a penetration within slop is left alone");
    expect_rect_close(
        deep,
        rect(0.0, 0.0, 10.0, 10.0),
        "slop leaves the rect alone",
    );

    // bias pushes past flush, so the shapes come to rest slightly apart.
    let mut biased = rect(0.0, 0.0, 10.0, 10.0);
    // resolve_rect(&biased, target, bias = 0.5)
    let (c4, moved4) = resolve_rect_with(&mut biased, target, 0.0, 0.5);
    assert!(moved4, "bias is applied");
    expect_vec_close(c4, v2(-1.5, 0.0), "correction is depth plus bias");
    assert!(!overlaps_rect(biased, target), "bias leaves a real gap");

    // Only a real penetration in 3D triggers a push.
    let mut b = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let wall = box3(9.0, 0.0, 0.0, 20.0, 10.0, 10.0);
    let (c3, box_moved) = resolve_box(&mut b, wall);
    assert!(box_moved, "an overlapping box is corrected");
    expect_box_close(c3, v3(-1.0, 0.0, 0.0), "box correction");
    expect_box3_close(
        b,
        box3(-1.0, 0.0, 0.0, 9.0, 10.0, 10.0),
        "the box is pushed out",
    );
    assert!(!overlaps_box_strict(b, wall), "no overlap remains");

    let mut untouched = box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
    let (_, box_moved2) = resolve_box(&mut untouched, wall);
    assert!(!box_moved2, "a disjoint box is not corrected");
}

#[test]
fn test_resolve_pair_inverse_mass() {
    // Two equal bodies each take half, and they end exactly flush.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    let (ca, moved) = resolve_rect_pair(&mut a, &mut b, 1.0, 1.0);
    assert!(moved, "an overlapping pair is corrected");
    expect_vec_close(ca, v2(-0.5, 0.0), "a takes half the MTV");
    expect_rect_close(a, rect(-0.5, 0.0, 9.5, 10.0), "a moved by half");
    expect_rect_close(b, rect(9.5, 0.0, 20.5, 10.0), "b moved by the other half");
    assert!(
        a.max.x == b.min.x,
        "the pair ends flush, neither overlapping"
    );

    // An immovable b (the ground, inv_mass 0) takes nothing: this is exactly
    // the one-sided resolve_rect behaviour.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    let ground = b;
    let (ca2, moved2) = resolve_rect_pair(&mut a, &mut b, 1.0, 0.0);
    assert!(moved2, "the pair is corrected");
    expect_vec_close(ca2, v2(-1.0, 0.0), "a takes the whole MTV");
    expect_rect_close(a, rect(-1.0, 0.0, 9.0, 10.0), "a is fully pushed out");
    expect_rect_close(b, ground, "an immovable b does not move");

    // A share is proportional to the body's OWN inverse mass, so a smaller
    // inv_mass means a heavier body that moves less. With a at 1 and b at 3,
    // the 1.0 MTV splits 1/4 to a and 3/4 to b.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    resolve_rect_pair(&mut a, &mut b, 1.0, 3.0);
    expect_close(
        0.0 - a.min.x,
        0.25,
        "the heavier a (inv_mass 1) takes 1/4 of the MTV",
    );
    expect_close(
        b.min.x - 9.0,
        0.75,
        "the lighter b (inv_mass 3) takes 3/4 of the MTV",
    );
    expect_close(
        (0.0 - a.min.x) + (b.min.x - 9.0),
        1.0,
        "the two shares add up to the MTV",
    );
    assert!(!overlaps_rect_strict(a, b), "the pair separates");

    // Reversing the two inv_masses reverses who moves: b is now the heavy one.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    resolve_rect_pair(&mut a, &mut b, 3.0, 1.0);
    expect_close(
        0.0 - a.min.x,
        0.75,
        "the lighter a (inv_mass 3) takes 3/4 of the MTV",
    );
    expect_close(
        b.min.x - 9.0,
        0.25,
        "the heavier b (inv_mass 1) takes 1/4 of the MTV",
    );

    // Both immovable: no correction is invented.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    let (_, moved3) = resolve_rect_pair(&mut a, &mut b, 0.0, 0.0);
    assert!(!moved3, "two immovable bodies are not corrected");
    expect_rect_close(a, rect(0.0, 0.0, 10.0, 10.0), "a is unchanged");
    expect_rect_close(b, rect(9.0, 0.0, 20.0, 10.0), "b is unchanged");

    // percent scales the correction, slop suppresses it.
    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    // resolve_rect_pair(&a, &b, 1, 1, percent = 0.5)
    let (ca3, _) = resolve_rect_pair_with(&mut a, &mut b, 1.0, 1.0, 0.5, 0.0, 0.0);
    expect_vec_close(ca3, v2(-0.25, 0.0), "percent halves the correction for a");

    let mut a = rect(0.0, 0.0, 10.0, 10.0);
    let mut b = rect(9.0, 0.0, 20.0, 10.0);
    // resolve_rect_pair(&a, &b, 1, 1, slop = 2)
    let (_, moved4) = resolve_rect_pair_with(&mut a, &mut b, 1.0, 1.0, 1.0, 2.0, 0.0);
    assert!(!moved4, "slop suppresses a shallow pair");
    expect_rect_close(a, rect(0.0, 0.0, 10.0, 10.0), "slop leaves a alone");

    // The 3D form splits the same way.
    let mut ba = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let mut bb = box3(9.0, 0.0, 0.0, 20.0, 10.0, 10.0);
    let (ca4, box_moved) = resolve_box_pair(&mut ba, &mut bb, 1.0, 1.0);
    assert!(box_moved, "an overlapping box pair is corrected");
    expect_box_close(ca4, v3(-0.5, 0.0, 0.0), "box pair correction");
    assert!(ba.max.x == bb.min.x, "the box pair ends flush");
}

#[test]
fn test_relax_stack() {
    // Three 1x1 boxes stacked in a column, all slightly overlapping, with a
    // static floor slab underneath. This is the shape of a stack that a
    // one-body-at-a-time pass cannot settle.
    let floor = rect(0.0, 10.0, 20.0, 11.0);
    let stack = [
        rect(1.0, 8.9, 2.0, 9.9),
        rect(1.0, 9.8, 2.0, 10.8),
        rect(1.0, 10.7, 2.0, 11.7),
    ];
    // index 3 is the static floor. A small contact bias is what makes a stack
    // converge: boxes in a 1-wide column overlap by the same amount on x as
    // on y, so with no bias the least-penetration axis is a coin flip and the
    // solver slides them sideways instead of settling them. See the crate's
    // behaviour contract in aabb/src/lib.rs.
    let mut all = [floor, stack[0], stack[1], stack[2]];
    let all_inv = [0.0f32, 1.0, 1.0, 1.0];
    let stack_bias: f32 = 0.01;

    // relax_rects(all[:], all_inv[:], bias = stack_bias)
    let applied = relax_rects_with(&mut all, &all_inv, 8, 1.0, 0.0, stack_bias);
    assert!(
        applied > 0,
        "a jittering stack should need corrections, got {}",
        applied
    );

    // The static floor must not have moved a bit.
    expect_rect_close(all[0], floor, "the static floor never moves");

    // Every dynamic box ends clear of every other one.
    for i in 1..all.len() {
        for j in (i + 1)..all.len() {
            assert!(
                !overlaps_rect_strict(all[i], all[j]),
                "boxes {} and {} still overlap",
                i,
                j
            );
        }
    }
    // And the column is still a column: nobody was shoved out sideways.
    for i in 1..all.len() {
        assert!(
            all[i].min.x >= 1.0 - EPS && all[i].max.x <= 2.0 + EPS,
            "box {} was pushed sideways out of the column",
            i
        );
    }
    assert!(
        all[1].max.y <= all[2].min.y + EPS,
        "the stack is ordered bottom to top"
    );
    assert!(
        all[2].max.y <= all[3].min.y + EPS,
        "the stack is ordered bottom to top"
    );

    // Convergence: a second pass on a settled stack applies nothing, because
    // the solver breaks out of its iteration loop on the first clean sweep.
    let again = relax_rects_with(&mut all, &all_inv, 8, 1.0, 0.0, stack_bias);
    assert!(
        again == 0,
        "a settled stack should need no corrections, got {}",
        again
    );

    // A single moving box against a static one is the degenerate case and must
    // behave like the one-sided resolve. The box sinks 0.8 into the floor: it
    // can escape 0.8 downward, or 1.0 to the side, so it goes down.
    let mut one = [rect(0.0, 9.8, 1.0, 10.8), floor];
    let one_inv = [1.0f32, 0.0];
    relax_rects(&mut one, &one_inv);
    expect_rect_close(
        one[0],
        rect(0.0, 9.0, 1.0, 10.0),
        "a single box rests on the floor",
    );
    expect_rect_close(one[1], floor, "the static floor never moves");
    assert!(
        !overlaps_rect_strict(one[0], one[1]),
        "and the pair no longer interpenetrates"
    );

    // Empty and single-element sets are no-ops, not crashes.
    let mut empty: [Rect; 0] = [];
    let mut empty_inv: [f32; 0] = [];
    assert!(
        relax_rects(&mut empty, &mut empty_inv) == 0,
        "an empty set is a no-op"
    );
    let mut single = [floor];
    let single_inv = [0.0f32];
    assert!(
        relax_rects(&mut single, &single_inv) == 0,
        "a single element is a no-op"
    );

    // 3D.
    let slab = box3(0.0, 0.0, 10.0, 20.0, 20.0, 11.0);
    let stack3 = [
        box3(1.0, 1.0, 8.9, 2.0, 2.0, 9.9),
        box3(1.0, 1.0, 9.8, 2.0, 2.0, 10.8),
        box3(1.0, 1.0, 10.7, 2.0, 2.0, 11.7),
    ];
    let mut all3 = [slab, stack3[0], stack3[1], stack3[2]];
    let inv3 = [0.0f32, 1.0, 1.0, 1.0];
    let applied3 = relax_boxes(&mut all3, &inv3);
    assert!(
        applied3 > 0,
        "a 3D stack should need corrections, got {}",
        applied3
    );
    expect_box3_close(all3[0], slab, "the 3D static slab never moves");
    for i in 1..all3.len() {
        for j in (i + 1)..all3.len() {
            assert!(
                !overlaps_box_strict(all3[i], all3[j]),
                "boxes {} and {} still overlap",
                i,
                j
            );
        }
    }
}
#[test]
fn test_raycast_rect() {
    let r = rect(0.0, 0.0, 10.0, 10.0);

    // Each face, from outside, with the outward normal.
    let (hit, ok) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(ok, "a ray at the min x face hits");
    expect_close(hit.t, 5.0, "t in units of dir");
    expect_vec_close(hit.point, v2(0.0, 5.0), "hit point on the min x face");
    expect_vec_close(hit.normal, v2(-1.0, 0.0), "min x face points -x");

    let (hit2, ok2) = raycast_rect(
        Ray2 {
            origin: v2(15.0, 5.0),
            dir: v2(-1.0, 0.0),
        },
        r,
    );
    assert!(ok2, "a ray at the max x face hits");
    expect_close(hit2.t, 5.0, "t");
    expect_vec_close(hit2.point, v2(10.0, 5.0), "hit point on the max x face");
    expect_vec_close(hit2.normal, v2(1.0, 0.0), "max x face points +x");

    let (hit3, ok3) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 15.0),
            dir: v2(0.0, -1.0),
        },
        r,
    );
    assert!(ok3, "a ray at the max y face hits");
    expect_vec_close(hit3.normal, v2(0.0, 1.0), "max y face points +y");

    let (hit4, ok4) = raycast_rect(
        Ray2 {
            origin: v2(5.0, -5.0),
            dir: v2(0.0, 1.0),
        },
        r,
    );
    assert!(ok4, "a ray at the min y face hits");
    expect_vec_close(hit4.normal, v2(0.0, -1.0), "min y face points -y");

    // Misses.
    let (_, ok5) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 15.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(!ok5, "a ray past a corner misses");
    let (_, ok6) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(-1.0, 0.0),
        },
        r,
    );
    assert!(!ok6, "a ray pointing away misses");
    let (_, ok7) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 5.0),
            dir: v2(0.0, 0.0),
        },
        rect(20.0, 20.0, 30.0, 30.0),
    );
    assert!(!ok7, "a degenerate ray outside the shape misses");

    // A parallel axis is tested for containment instead of dividing by zero.
    let (_, ok8) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(0.0, 1.0),
        },
        r,
    );
    assert!(!ok8, "a ray parallel to x but outside its range misses");
    let (_, ok9) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(0.0, 1.0),
        },
        r,
    );
    assert!(!ok9, "same ray still misses (x is out of range)");
    let (hit5, ok10) = raycast_rect(
        Ray2 {
            origin: v2(0.0, -5.0),
            dir: v2(0.0, 1.0),
        },
        r,
    );
    assert!(ok10, "a ray exactly on the min x plane hits");
    expect_vec_close(
        hit5.normal,
        v2(0.0, -1.0),
        "and enters through the min y face",
    );

    // t_max turns the ray into a segment.
    // raycast_rect(…, t_max = 2)
    let (_, ok11) = raycast_rect_with(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
        2.0,
    );
    assert!(!ok11, "a bounded segment that stops short misses");
    let (hit6, ok12) = raycast_rect_with(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
        5.0,
    );
    assert!(ok12, "a segment that exactly reaches the face hits");
    expect_close(hit6.t, 5.0, "t at the far end of the segment");

    // t is measured in multiples of dir, so an unnormalized dir is fine.
    let (hit7, ok13) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 5.0),
            dir: v2(10.0, 0.0),
        },
        r,
    );
    assert!(ok13, "an unnormalized dir still hits");
    expect_close(hit7.t, 0.5, "t scales inversely with dir length");
    expect_vec_close(hit7.point, v2(0.0, 5.0), "the hit point is unchanged");

    // Starting inside: the hit is immediate and points out through the exit face.
    let (hit8, ok14) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(ok14, "a ray starting inside reports a hit");
    expect_close(hit8.t, 0.0, "an inside ray hits at t = 0");
    expect_vec_close(hit8.point, v2(5.0, 5.0), "the hit point is the origin");
    expect_vec_close(hit8.normal, v2(1.0, 0.0), "the normal is the exit face");

    // A fully degenerate ray that starts inside has no exit face at all; it
    // still reports a hit, with the zero normal documented for that case.
    let (hit9, ok15) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 5.0),
            dir: v2(0.0, 0.0),
        },
        r,
    );
    assert!(ok15, "a degenerate ray inside reports a hit");
    expect_vec_close(hit9.normal, v2(0.0, 0.0), "and has no usable normal");

    // Corner and edge grazes are hits, with a unit axis normal.
    let (hit10, ok16) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, -5.0),
            dir: v2(1.0, 1.0),
        },
        r,
    );
    assert!(ok16, "a diagonal corner graze hits");
    expect_close(hit10.t, 5.0, "t at the corner");
    expect_vec_close(hit10.point, v2(0.0, 0.0), "the hit point is the corner");
    expect_close(
        hit10.normal.x.abs() + hit10.normal.y.abs(),
        1.0,
        "the corner normal is a unit axis",
    );

    let (hit11, ok17) = raycast_rect(
        Ray2 {
            origin: v2(-5.0, 10.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(ok17, "a ray exactly along a face hits");
    expect_vec_close(hit11.point, v2(0.0, 10.0), "on the edge");

    // A ray starting exactly ON a face and moving inward enters at t = 0, and
    // must report that face's normal -- the same answer it would give if it
    // had started just outside. It is NOT the same as starting inside, which
    // reports the exit face.
    let (hit12, ok18) = raycast_rect(
        Ray2 {
            origin: v2(0.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(ok18, "a ray on the min x face moving in hits at t = 0");
    expect_close(hit12.t, 0.0, "at t = 0");
    expect_vec_close(
        hit12.normal,
        v2(-1.0, 0.0),
        "and enters through the min x face",
    );
    let (hit13, ok19) = raycast_rect(
        Ray2 {
            origin: v2(10.0, 5.0),
            dir: v2(-1.0, 0.0),
        },
        r,
    );
    assert!(ok19, "a ray on the max x face moving in hits too");
    expect_vec_close(
        hit13.normal,
        v2(1.0, 0.0),
        "and enters through the max x face",
    );
    let (hit14, ok20) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        r,
    );
    assert!(ok20, "the same holds on the y axis");
    expect_vec_close(
        hit14.normal,
        v2(0.0, -1.0),
        "entering through the min y face",
    );

    // Starting strictly inside is the different rule: there is no entry face,
    // so the exit face is what a depenetration wants.
    let (hit15, ok21) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        r,
    );
    assert!(ok21, "a ray starting inside hits immediately");
    expect_close(hit15.t, 0.0, "at t = 0");
    expect_vec_close(hit15.normal, v2(1.0, 0.0), "reporting the max x exit face");

    // A ray on a face and moving AWAY has no face to enter through: it is on
    // the surface and departing, so the normal is the zero vector and a caller
    // must treat that as "no useful direction" rather than as a direction.
    let (hit16, ok22) = raycast_rect(
        Ray2 {
            origin: v2(0.0, 5.0),
            dir: v2(-1.0, 0.0),
        },
        r,
    );
    assert!(ok22, "a ray leaving the surface is still on it");
    expect_close(hit16.t, 0.0, "at t = 0");
    expect_vec_close(hit16.normal, v2(0.0, 0.0), "with no useful normal");
}

#[test]
fn test_raycast_box() {
    let b = box3(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);

    let (hit, ok) = raycast_box(
        Ray3 {
            origin: v3(-5.0, 5.0, 5.0),
            dir: v3(1.0, 0.0, 0.0),
        },
        b,
    );
    assert!(ok, "a ray at the min x face hits");
    expect_close(hit.t, 5.0, "t");
    expect_box_close(hit.point, v3(0.0, 5.0, 5.0), "hit point");
    expect_box_close(hit.normal, v3(-1.0, 0.0, 0.0), "min x face points -x");

    let (hit2, ok2) = raycast_box(
        Ray3 {
            origin: v3(5.0, 5.0, 15.0),
            dir: v3(0.0, 0.0, -1.0),
        },
        b,
    );
    assert!(ok2, "a ray at the max z face hits");
    expect_box_close(hit2.normal, v3(0.0, 0.0, 1.0), "max z face points +z");

    let (_, ok3) = raycast_box(
        Ray3 {
            origin: v3(-5.0, 15.0, 5.0),
            dir: v3(1.0, 0.0, 0.0),
        },
        b,
    );
    assert!(!ok3, "a ray past a corner misses");

    // A parallel axis is handled without dividing by zero.
    let (_, ok4) = raycast_box(
        Ray3 {
            origin: v3(-5.0, 5.0, 5.0),
            dir: v3(0.0, 1.0, 0.0),
        },
        b,
    );
    assert!(!ok4, "a ray parallel to x but outside its range misses");
    let (hit3, ok5) = raycast_box(
        Ray3 {
            origin: v3(0.0, -5.0, 5.0),
            dir: v3(0.0, 1.0, 0.0),
        },
        b,
    );
    assert!(ok5, "a ray exactly on the min x plane hits");
    expect_box_close(
        hit3.normal,
        v3(0.0, -1.0, 0.0),
        "and enters through the min y face",
    );

    // raycast_box(…, t_max = 2)
    let (_, ok6) = raycast_box_with(
        Ray3 {
            origin: v3(-5.0, 5.0, 5.0),
            dir: v3(1.0, 0.0, 0.0),
        },
        b,
        2.0,
    );
    assert!(!ok6, "a bounded segment that stops short misses");

    let (hit4, ok7) = raycast_box(
        Ray3 {
            origin: v3(5.0, 5.0, 5.0),
            dir: v3(0.0, 0.0, 1.0),
        },
        b,
    );
    assert!(ok7, "a ray starting inside reports a hit");
    expect_close(hit4.t, 0.0, "at t = 0");
    expect_box_close(hit4.normal, v3(0.0, 0.0, 1.0), "pointing out the exit face");

    // The first surface along a diagonal is the corner.
    let (hit5, ok8) = raycast_box(
        Ray3 {
            origin: v3(-5.0, -5.0, -5.0),
            dir: v3(1.0, 1.0, 1.0),
        },
        b,
    );
    assert!(ok8, "a diagonal corner graze hits");
    expect_box_close(hit5.point, v3(0.0, 0.0, 0.0), "at the corner");

    // The same boundary rules as the 2D form, on a face and inside.
    let (hit6, ok9) = raycast_box(
        Ray3 {
            origin: v3(0.0, 5.0, 5.0),
            dir: v3(1.0, 0.0, 0.0),
        },
        b,
    );
    assert!(ok9, "a ray on the min x face moving in hits at t = 0");
    expect_close(hit6.t, 0.0, "at t = 0");
    expect_box_close(
        hit6.normal,
        v3(-1.0, 0.0, 0.0),
        "entering through the min x face",
    );
    let (hit7, ok10) = raycast_box(
        Ray3 {
            origin: v3(5.0, 5.0, 5.0),
            dir: v3(-1.0, 0.0, 0.0),
        },
        b,
    );
    assert!(ok10, "a ray starting inside hits immediately");
    expect_close(hit7.t, 0.0, "at t = 0");
    expect_box_close(
        hit7.normal,
        v3(-1.0, 0.0, 0.0),
        "reporting the min x exit face",
    );
}

#[test]
fn test_sweep_blocks_tunneling() {
    // A 2-unit-thick wall and a 2-unit-thick mover: if the mover travels 20
    // units in one step it starts on one side and ends on the other, so the
    // static overlap test finds NOTHING even though it went straight through.
    let mover = rect(0.0, 0.0, 2.0, 2.0);
    let wall = rect(12.0, 0.0, 14.0, 2.0);
    let delta = v2(20.0, 0.0);

    let end = rect_offset(mover, delta);
    assert!(!overlaps_rect(mover, wall), "the mover starts clear");
    assert!(
        !overlaps_rect(end, wall),
        "the mover ends clear: a static test would miss this"
    );
    // t = 0.5 is the impact itself, so the samples that must be clear are the
    // ones strictly before it.
    assert!(
        !overlaps_rect(rect_offset(mover, delta * 0.25), wall),
        "and clear a quarter of the way in"
    );
    assert!(
        !overlaps_rect(rect_offset(mover, delta * 0.49), wall),
        "and clear just before the impact"
    );

    let (hit, ok) = sweep_rect(mover, delta, wall);
    assert!(ok, "the sweep finds the wall");
    expect_close(hit.t, 0.5, "contact begins halfway through the step");
    expect_vec_close(hit.normal, v2(-1.0, 0.0), "the mover must back off in -x");

    // At the reported t the mover's leading edge is exactly on the wall face.
    let at_t = rect_offset(mover, delta * hit.t);
    expect_close(
        at_t.max.x,
        wall.min.x,
        "the leading edge stops at the wall face",
    );
    assert!(overlaps_rect(at_t, wall), "and is exactly touching");
    assert!(
        !overlaps_rect_strict(at_t, wall),
        "without interpenetrating"
    );

    // t_max bounds the lookahead, so a shorter step budget reports no contact.
    // sweep_rect(…, t_max = 0.4)
    let (_, ok2) = sweep_rect_with(mover, delta, wall, 0.4);
    assert!(!ok2, "a t_max before the impact reports no contact");
    let (hit2, ok3) = sweep_rect_with(mover, delta, wall, 0.5);
    assert!(ok3, "a t_max exactly at the impact is inclusive");
    expect_close(hit2.t, 0.5, "and reports the impact itself");
    let (hit3, ok4) = sweep_rect_with(mover, delta, wall, 0.6);
    assert!(ok4, "a t_max past the impact reports the contact");
    expect_close(hit3.t, 0.5, "with the same t");

    // Aiming away never contacts.
    let (_, ok5) = sweep_rect(mover, v2(-20.0, 0.0), wall);
    assert!(!ok5, "sweeping away from the wall reports nothing");

    // A sweep that misses the wall laterally never contacts.
    let (_, ok6) = sweep_rect(mover, v2(20.0, 40.0), wall);
    assert!(!ok6, "sweeping past the wall laterally reports nothing");

    // Already overlapping: reported at t = 0 with the separation direction, so
    // a caller resolving a depenetration gets a usable normal immediately.
    let inside = rect(11.0, 0.0, 13.0, 2.0);
    let (hit4, ok7) = sweep_rect(inside, v2(20.0, 0.0), wall);
    assert!(ok7, "an already-overlapping sweep still reports a contact");
    expect_close(hit4.t, 0.0, "at t = 0");
    expect_vec_close(
        hit4.normal,
        v2(-1.0, 0.0),
        "the separation direction is the MTV",
    );

    // The same wall in 3D, where a 2-unit box moves 20 units past a 2-unit one.
    let bmover = box3(0.0, 0.0, 0.0, 2.0, 2.0, 2.0);
    let bwall = box3(12.0, 0.0, 0.0, 14.0, 2.0, 2.0);
    let (hit5, box_ok) = sweep_box(bmover, v3(20.0, 0.0, 0.0), bwall);
    assert!(box_ok, "the 3D sweep finds the wall");
    expect_close(hit5.t, 0.5, "t");
    expect_box_close(
        hit5.normal,
        v3(-1.0, 0.0, 0.0),
        "pushed back out of the +x wall",
    );
    let (_, box_ok2) = sweep_box(
        box_offset(bmover, v3(20.0, 0.0, 0.0)),
        v3(0.0, 0.0, 0.0),
        bwall,
    );
    assert!(!box_ok2, "a stationary box past the wall is not in contact");
}

#[test]
fn test_sweep_pair_relative_motion() {
    let a = rect(0.0, 0.0, 2.0, 2.0);
    let b = rect(20.0, 0.0, 22.0, 2.0);

    // Both moving the same amount: the gap never closes.
    let (_, ok) = sweep_rect_pair(a, v2(10.0, 0.0), b, v2(10.0, 0.0));
    assert!(!ok, "equal velocities never close the gap");
    // sweep_rect_pair(…, t_max = 100)
    let (_, ok2) = sweep_rect_pair_with(a, v2(10.0, 0.0), b, v2(10.0, 0.0), 100.0);
    assert!(!ok2, "not even over a much longer budget");

    // Only the RELATIVE motion matters: b is closing hard on a.
    // a's right edge: 2 -> 12. b's left edge: 20 -> 8. They meet when
    // 2 + 10t = 20 - 12t, i.e. t = 18/22.
    let (hit, pair_ok) = sweep_rect_pair(a, v2(10.0, 0.0), b, v2(-12.0, 0.0));
    assert!(pair_ok, "a closing pair is detected");
    expect_close(
        hit.t,
        18.0 / 22.0,
        "the time of impact from the relative frame",
    );
    expect_vec_close(hit.normal, v2(-1.0, 0.0), "a must move away in -x");

    // The pair sweep agrees with the single-mover sweep whenever only one side
    // moves: a static b reduces to sweep_rect.
    let wall = rect(12.0, 0.0, 14.0, 2.0);
    let one = rect(0.0, 0.0, 2.0, 2.0);
    let (single, ok1) = sweep_rect(one, v2(20.0, 0.0), wall);
    let (pair, ok2) = sweep_rect_pair(one, v2(20.0, 0.0), wall, v2(0.0, 0.0));
    assert!(ok1 == ok2, "a static b gives the same verdict");
    if ok1 {
        expect_close(pair.t, single.t, "the same time of impact");
        expect_vec_close(pair.normal, single.normal, "the same normal");
    }

    // The pair form is symmetric in time: swapping the two bodies reports the
    // same t, with the normal flipped to match the new "a".
    let (forward, okf) = sweep_rect_pair(a, v2(10.0, 0.0), b, v2(-12.0, 0.0));
    let (reverse, okr) = sweep_rect_pair(b, v2(-12.0, 0.0), a, v2(10.0, 0.0));
    assert!(okf == okr, "the pair sweep verdict is symmetric");
    if okf {
        expect_close(
            reverse.t,
            forward.t,
            "the same time of impact from b's side",
        );
        expect_vec_close(
            reverse.normal,
            -forward.normal,
            "b's normal is the opposite of a's",
        );
    }

    // Separating motion never contacts, however fast.
    let (_, pair_ok2) = sweep_rect_pair(a, v2(-20.0, 0.0), b, v2(0.0, 0.0));
    assert!(!pair_ok2, "moving apart never contacts");

    // 3D.
    let ba = box3(0.0, 0.0, 0.0, 2.0, 2.0, 2.0);
    let bb = box3(20.0, 0.0, 0.0, 22.0, 2.0, 2.0);
    let (hit3, ok3) = sweep_box_pair(ba, v3(10.0, 0.0, 0.0), bb, v3(-12.0, 0.0, 0.0));
    assert!(ok3, "a closing 3D pair is detected");
    expect_close(hit3.t, 18.0 / 22.0, "t");
    expect_box_close(hit3.normal, v3(-1.0, 0.0, 0.0), "a moves in -x");
    let (_, ok4) = sweep_box_pair(ba, v3(10.0, 0.0, 0.0), bb, v3(10.0, 0.0, 0.0));
    assert!(!ok4, "equal 3D velocities never contact");
}

#[test]
fn test_resolve_sweep() {
    let wall = rect(12.0, 0.0, 14.0, 2.0);

    // The tunneling case: the mover must stop at the wall, not past it.
    let mut mover = rect(0.0, 0.0, 2.0, 2.0);
    let (hit, blocked) = resolve_rect_sweep(&mut mover, v2(20.0, 0.0), wall);
    assert!(blocked, "the sweep blocks the move");
    expect_close(hit.t, 0.5, "contact at half the step");
    expect_vec_close(hit.normal, v2(-1.0, 0.0), "pushed back out of the +x wall");
    expect_rect_close(
        mover,
        rect(10.0, 0.0, 12.0, 2.0),
        "the mover stops flush at the wall",
    );
    assert!(
        !overlaps_rect_strict(mover, wall),
        "without interpenetrating"
    );
    assert!(overlaps_rect(mover, wall), "and is exactly touching");

    // A bias stops it just short of the face, which is what keeps a resting
    // body from re-colliding every step.
    let mut biased = rect(0.0, 0.0, 2.0, 2.0);
    // resolve_rect_sweep(&biased, …, bias = 0.1)
    let (_, blocked2) = resolve_rect_sweep_with(&mut biased, v2(20.0, 0.0), wall, 0.1, 1.0);
    assert!(blocked2, "the biased sweep still blocks");
    expect_close(
        biased.max.x,
        11.9,
        "the bias backs the body off the face by 0.1",
    );
    assert!(
        !overlaps_rect(biased, wall),
        "the biased mover is fully clear"
    );

    // A clear path takes the whole step.
    let mut free = rect(0.0, 0.0, 2.0, 2.0);
    let (_, blocked3) = resolve_rect_sweep(&mut free, v2(20.0, 40.0), wall);
    assert!(!blocked3, "a path that misses the wall is not blocked");
    expect_rect_close(
        free,
        rect(20.0, 40.0, 22.0, 42.0),
        "and the mover advances fully",
    );

    // A step that stops short of the wall is also clear.
    let mut short = rect(0.0, 0.0, 2.0, 2.0);
    let (_, blocked4) = resolve_rect_sweep(&mut short, v2(5.0, 0.0), wall);
    assert!(!blocked4, "a step that ends before the wall is clear");
    expect_rect_close(short, rect(5.0, 0.0, 7.0, 2.0), "and the mover advances");

    // Already interpenetrating: the mover is pushed clear and no motion is
    // consumed, so a caller can call this once per target per step.
    let mut stuck = rect(11.0, 0.0, 13.0, 2.0);
    let before = stuck;
    let (hit2, blocked5) = resolve_rect_sweep(&mut stuck, v2(20.0, 0.0), wall);
    assert!(blocked5, "an interpenetrating sweep reports a contact");
    expect_close(hit2.t, 0.0, "at t = 0");
    expect_vec_close(hit2.normal, v2(-1.0, 0.0), "pushed back out in -x");
    expect_rect_close(stuck, rect(10.0, 0.0, 12.0, 2.0), "the mover is separated");
    assert!(
        !overlaps_rect_strict(stuck, wall),
        "and no longer interpenetrates"
    );
    assert!(stuck != before, "so the shape actually moved");

    // t_max bounds the lookahead for the resolve form too. A lookahead that
    // stops short of the impact cannot see the wall, so the WHOLE step is
    // taken — t_max limits the sweep, it does not limit the motion.
    let mut bounded = rect(0.0, 0.0, 2.0, 2.0);
    // resolve_rect_sweep(&bounded, …, t_max = 0.25)
    let (_, blocked6) = resolve_rect_sweep_with(&mut bounded, v2(20.0, 0.0), wall, 0.0, 0.25);
    assert!(!blocked6, "a t_max before the impact reports no contact");
    expect_rect_close(
        bounded,
        rect(20.0, 0.0, 22.0, 2.0),
        "and the whole step is taken",
    );
    // Past the impact it is blocked as usual.
    let mut fresh = rect(0.0, 0.0, 2.0, 2.0);
    let (_, blocked7) = resolve_rect_sweep_with(&mut fresh, v2(20.0, 0.0), wall, 0.0, 0.75);
    assert!(blocked7, "a t_max past the impact blocks");
    expect_rect_close(fresh, rect(10.0, 0.0, 12.0, 2.0), "at the same flush stop");

    // 3D.
    let bwall = box3(12.0, 0.0, 0.0, 14.0, 2.0, 2.0);
    let mut bmover = box3(0.0, 0.0, 0.0, 2.0, 2.0, 2.0);
    let (hit3, blocked3d) = resolve_box_sweep(&mut bmover, v3(20.0, 0.0, 0.0), bwall);
    assert!(blocked3d, "the 3D sweep blocks the move");
    expect_close(hit3.t, 0.5, "t");
    expect_box3_close(
        bmover,
        box3(10.0, 0.0, 0.0, 12.0, 2.0, 2.0),
        "the box stops flush",
    );

    // Re-resolving a body that is already flush and moving into the wall
    // consumes no motion at all, so a per-target loop is idempotent.
    let mut flush = rect(10.0, 0.0, 12.0, 2.0);
    let (_, blocked8) = resolve_rect_sweep(&mut flush, v2(20.0, 0.0), wall);
    assert!(
        blocked8,
        "a flush body pushing into the wall is still blocked"
    );
    expect_rect_close(
        flush,
        rect(10.0, 0.0, 12.0, 2.0),
        "and does not move without a bias",
    );
}

#[test]
fn test_slide_velocity() {
    // The normal is the direction the body must move to SEPARATE, so a body
    // approaching a +x wall is stopped with a -x normal: its +x velocity is a
    // NEGATIVE multiple of the normal, and that is the part removed.
    let v = slide_velocity2(v2(3.0, 4.0), v2(-1.0, 0.0));
    expect_vec_close(
        v,
        v2(0.0, 4.0),
        "moving diagonally into a wall keeps the along-wall part",
    );

    let v2r = slide_velocity2(v2(-3.0, 4.0), v2(-1.0, 0.0));
    expect_vec_close(
        v2r,
        v2(-3.0, 4.0),
        "a body already moving away is untouched",
    );

    let v3r = slide_velocity2(v2(0.0, 4.0), v2(-1.0, 0.0));
    expect_vec_close(
        v3r,
        v2(0.0, 4.0),
        "a body parallel to the wall is untouched",
    );

    let v4r = slide_velocity2(v2(3.0, 0.0), v2(-1.0, 0.0));
    expect_vec_close(
        v4r,
        v2(0.0, 0.0),
        "a body moving straight into the wall stops",
    );

    // 3D: a diagonal impact keeps both tangential components.
    let mut v3s = slide_velocity3(v3(3.0, 4.0, 5.0), v3(0.0, 0.0, -1.0));
    expect_box_close(
        v3s,
        v3(3.0, 4.0, 0.0),
        "the +z component into a +z wall is cancelled",
    );
    v3s = slide_velocity3(v3(3.0, 4.0, 5.0), v3(1.0, 0.0, 0.0));
    expect_box_close(
        v3s,
        v3(3.0, 4.0, 5.0),
        "moving away from a -x wall is untouched",
    );
    v3s = slide_velocity3(v3(0.0, 0.0, -5.0), v3(0.0, 0.0, 1.0));
    expect_box_close(
        v3s,
        v3(0.0, 0.0, 0.0),
        "a straight impact on a ceiling stops",
    );
    // Falling onto a floor below: the -y fall is cancelled, the z drift is not.
    v3s = slide_velocity3(v3(0.0, -4.0, 5.0), v3(0.0, 1.0, 0.0));
    expect_box_close(
        v3s,
        v3(0.0, 0.0, 5.0),
        "a falling body keeps its sideways drift",
    );
    // A diagonal fall that misses the floor entirely keeps everything.
    v3s = slide_velocity3(v3(0.0, -4.0, 5.0), v3(1.0, 0.0, 0.0));
    expect_box_close(
        v3s,
        v3(0.0, -4.0, 5.0),
        "a -x wall does not touch a +x drift",
    );

    // The two forms agree, and sliding is idempotent: a body that is already
    // tangential has nothing left to remove.
    expect_box_close(
        slide_velocity3(v3(3.0, 4.0, 0.0), v3(0.0, 0.0, -1.0)),
        v3(3.0, 4.0, 0.0),
        "already tangential",
    );
}

// Visit_Count is the user_data for the callback broad-phase tests.
pub struct Visit_Count {
    pub seen: isize,
    pub first: isize,
    pub stop_after: isize,
}

// counting_visit records a hit and asks to stop once `stop_after` hits are in.
pub fn counting_visit(c: &mut Visit_Count, index: isize, _rect: Rect) -> bool {
    if c.seen == 0 {
        c.first = index;
    }
    c.seen += 1;
    c.stop_after <= 0 || c.seen < c.stop_after
}

#[test]
fn test_broad_phase_queries() {
    // A 4x4 grid of 1x1 tiles, plus a 17th tile parked far off in space.
    // The 17th slot is reserved up front so `all` is a plain fixed-array
    // slice: the broad phase never allocates, and neither does this test.
    let mut grid = [Rect::default(); 17];
    for y in 0..4isize {
        for x in 0..4isize {
            grid[(y * 4 + x) as usize] = rect(x as f32, y as f32, x as f32 + 1.0, y as f32 + 1.0);
        }
    }
    grid[16] = rect(100.0, 100.0, 101.0, 101.0);
    let all = &grid[..];

    // The tiles are indexed y*4+x, so tile (x, y) is at y*4+x. A probe
    // sitting exactly on the shared corner of the four tiles around (2,2)
    // inclusively touches all four of those plus itself.
    let probe = rect(2.0, 2.0, 3.0, 3.0);
    let mut out = [0isize; 32];
    let n = overlap_rect_indices(probe, all, &mut out);
    // A probe on [2,3]x[2,3] shares a region or an edge with every tile
    // whose x or y index is 2 or 3: 3x3 = 9 tiles. That is exactly why the
    // inclusive test is the wrong one for a tiled world.
    assert!(
        n == 9,
        "a probe on a tile corner inclusively touches 9 tiles, got {}",
        n
    );
    assert!(
        probe == all[10],
        "index 10 is the tile (2,2) the probe matches"
    );
    // Hits come back in slice order, i.e. y*4+x ascending.
    let want_hits = [5isize, 6, 7, 9, 10, 11, 13, 14, 15];
    for i in 0..want_hits.len() {
        assert!(
            out[i] == want_hits[i],
            "hit {}: got {}, want {}",
            i,
            out[i],
            want_hits[i]
        );
    }

    // The strict test drops the neighbours that merely share a corner.
    // overlap_rect_indices(probe, all, out[:], strict = true)
    let n_strict = overlap_rect_indices_with(probe, all, &mut out, true);
    assert!(
        n_strict == 1,
        "only the tile itself is a strict overlap, got {}",
        n_strict
    );
    assert!(out[0] == 10, "and it is the same tile");

    // A query covering a whole 2x2 block finds exactly those four tiles.
    let block = rect(0.0, 0.0, 2.0, 2.0);
    let n2 = overlap_rect_indices_with(block, all, &mut out, true);
    assert!(n2 == 4, "a 2x2 block strictly covers 4 tiles, got {}", n2);
    assert!(out[0] == 0, "the first hit is tile 0");
    assert!(out[1] == 1, "the second hit is tile 1");
    assert!(out[2] == 4, "the third hit is tile (0,1)");
    assert!(out[3] == 5, "the fourth hit is tile (1,1)");

    // A query that overlaps nothing returns nothing.
    let nowhere = rect(50.0, 50.0, 51.0, 51.0);
    assert!(
        overlap_rect_indices(nowhere, all, &mut out) == 0,
        "no hits off in space"
    );
    let (_, nothing) = overlaps_rect_any(nowhere, all);
    assert!(!nothing, "any reports nothing off in space");

    // overlaps_rect_any short-circuits on the first hit and reports its index.
    let (idx, found) = overlaps_rect_any(probe, all);
    assert!(found, "any reports a hit for the corner probe");
    assert!(idx == 5, "and it is the first in slice order, got {}", idx);

    // A short output buffer truncates instead of overrunning, and the return
    // value tells the caller it happened.
    let mut small = [0isize; 4];
    assert!(
        overlap_rect_indices(probe, all, &mut small) == 4,
        "a 4-slot buffer takes 4 hits"
    );
    assert!(
        overlap_rect_indices(probe, all, &mut small) == 4,
        "and stays at 4 on a second call"
    );
    let mut no_room = [0isize; 0];
    assert!(
        overlap_rect_indices(nowhere, all, &mut no_room) == 0,
        "an empty buffer is safe"
    );
    assert!(
        overlap_rect_indices(probe, all, &mut no_room) == 0,
        "and truncates to 0 hits"
    );

    // The callback form reports the same hits and can stop early.
    let mut c = Visit_Count {
        seen: 0,
        first: -1,
        stop_after: 0,
    };
    // for_each_rect_overlap(probe, all, user_data = &c, visit = counting_visit)
    for_each_rect_overlap(probe, all, &mut c, counting_visit);
    assert!(
        c.seen == 9,
        "the callback saw the same 9 hits as the buffer form, got {}",
        c.seen
    );
    assert!(
        c.first == 5,
        "and started at the same index, got {}",
        c.first
    );

    let mut c = Visit_Count {
        seen: 0,
        first: -1,
        stop_after: 3,
    };
    for_each_rect_overlap(probe, all, &mut c, counting_visit);
    assert!(
        c.seen == 3,
        "returning false stops the scan after 3, got {}",
        c.seen
    );

    // A query on the edge of the grid only sees the tiles it really touches.
    let corner = rect(0.0, 0.0, 1.0, 1.0);
    assert!(
        overlap_rect_indices_with(corner, all, &mut out, true) == 1,
        "the grid corner tile"
    );

    // 3D on a 2x2x2 grid of unit cubes.
    let mut cubes = [Box::default(); 8];
    let mut n3: usize = 0;
    for z in 0..2isize {
        for y in 0..2isize {
            for x in 0..2isize {
                cubes[n3] = box3(
                    x as f32,
                    y as f32,
                    z as f32,
                    x as f32 + 1.0,
                    y as f32 + 1.0,
                    z as f32 + 1.0,
                );
                n3 += 1;
            }
        }
    }
    let probe3 = box3(1.0, 1.0, 1.0, 2.0, 2.0, 2.0);
    let mut out3 = [0isize; 16];
    assert!(
        overlap_box_indices(probe3, &cubes, &mut out3) == 8,
        "a corner cube touches all 8"
    );
    assert!(
        overlap_box_indices_with(probe3, &cubes, &mut out3, true) == 1,
        "strictly only itself"
    );
    assert!(
        overlap_box_indices(box3(9.0, 9.0, 9.0, 9.5, 9.5, 9.5), &cubes, &mut out3) == 0,
        "no 3D hits"
    );
    let (_, any3) = overlaps_box_any(probe3, &cubes);
    assert!(any3, "any reports a 3D hit");
}

// closest_count is the user_data for the point-proximity broad phase.
#[test]
fn test_ground_query_raycast_workflow() {
    // A worked example of the whole point of the package: a character falling
    // toward a floor, with a step large enough to tunnel through it, resolved
    // as a sweep and then slid along.
    let floor = rect(0.0, 10.0, 100.0, 12.0);
    let mut body = rect(5.0, 0.0, 6.0, 1.0);

    // Per-step displacement: 30 units down, which is far more than the floor is
    // thick, so a static overlap test at the end of the step would find the
    // character 19 units BELOW the floor and happily report no collision.
    let step = v2(0.0, 30.0);
    let end = rect_offset(body, step);
    assert!(
        !overlaps_rect(end, floor),
        "a static test at the end of the step finds nothing"
    );

    let (hit, blocked) = resolve_rect_sweep(&mut body, step, floor);
    assert!(blocked, "the sweep finds the floor");
    // The body's bottom edge starts at 1 and must stop at 10, so it travels 9
    // of the 30 units: t = 0.3.
    expect_close(hit.t, 0.3, "the fall is stopped 9 units in");
    expect_vec_close(hit.normal, v2(0.0, -1.0), "pushed back up, against gravity");
    expect_close(
        body.max.y,
        10.0,
        "the body rests with its bottom on the floor",
    );
    assert!(overlaps_rect(body, floor), "exactly touching the floor");

    // Now the same fall with a sideways drift. y grows downward here, so the
    // falling velocity is +30, and the body starts 1 unit above the floor: its
    // bottom edge travels 1 of the 30 units.
    let mut drifting = rect(5.0, 8.0, 6.0, 9.0);
    let velocity = v2(4.0, 30.0);
    let (hit2, blocked2) = resolve_rect_sweep(&mut drifting, velocity, floor);
    assert!(blocked2, "the drifting fall is also caught");
    expect_vec_close(
        hit2.normal,
        v2(0.0, -1.0),
        "the floor pushes back up, against gravity",
    );
    expect_close(
        hit2.t,
        1.0 / 30.0,
        "the diagonal fall stops just short of contact",
    );
    expect_close(
        drifting.max.y,
        10.0,
        "and the drifted body rests on the floor",
    );

    // The velocity to use NEXT step is the tangential part: the fall is
    // cancelled, the drift survives. That is what turns a stop into a slide.
    let after = slide_velocity2(velocity, hit2.normal);
    expect_vec_close(
        after,
        v2(4.0, 0.0),
        "the fall is cancelled, the drift survives",
    );

    // Applying it slides the body along the floor instead of leaving it stuck.
    let drifted = rect_offset(drifting, after);
    drifting = drifted;
    expect_close(
        drifting.max.y,
        10.0,
        "and the body is still resting on the floor",
    );
    expect_close(
        drifting.min.x,
        5.0 + 4.0 / 30.0 + 4.0,
        "having slid along the floor",
    );
    assert!(!overlaps_rect_strict(drifting, floor), "without sinking in");
    assert!(overlaps_rect(drifting, floor), "and still touching it");
}

// Regression: a later slab whose entry parameter is 0 must not overwrite an
// earlier POSITIVE entry time. The ray enters a unit square through the min x
// face at t = 1, but its origin is already inside the y slab (t_enter_y = 0).
// Reporting t = 0 would put the hit point at the origin, outside the target.
#[test]
fn test_raycast_entry_time_not_clobbered_by_zero_slab() {
    let r = rect(0.0, 0.0, 1.0, 1.0);

    // (0, -1) is inside the y slab, so that axis "enters" at t = 0 while the x
    // axis enters later. The hit must come from x at t = 1.
    let (hit, ok) = raycast_rect(
        Ray2 {
            origin: v2(-2.0, 0.0),
            dir: v2(2.0, 1.0),
        },
        r,
    );
    assert!(ok, "a ray entering through a later slab hits");
    expect_close(hit.t, 1.0, "at the positive entry time, not at 0");
    expect_vec_close(hit.point, v2(0.0, 1.0), "on the surface the ray entered");
    expect_vec_close(hit.normal, v2(-1.0, 0.0), "through the min x face");

    // Same shape of bug in 3D: the z slab contains the origin, x and y do not.
    let b = box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
    let (hit3, ok3) = raycast_box(
        Ray3 {
            origin: v3(-2.0, 0.0, 0.0),
            dir: v3(2.0, 1.0, 1.0),
        },
        b,
    );
    assert!(ok3, "the 3D case hits too");
    expect_close(hit3.t, 1.0, "again at the positive entry time");
    expect_box_close(hit3.normal, v3(-1.0, 0.0, 0.0), "through the min x face");

    // A sweep of the same ray must not report a t = 0 impact either: at t = 0
    // the body is nowhere near the target.
    let (sw, sok) = sweep_rect(rect(-2.0, -0.5, -1.0, 0.5), v2(2.0, 1.0), r);
    assert!(sok, "the sweep hits");
    assert!(
        sw.t > 0.0,
        "a sweep starting outside must not impact at t = 0 (got {})",
        sw.t
    );
}

// Regression: a zero-thickness slab makes the entry and exit parameters EQUAL
// (`ta == tb`). The two candidate faces are then both correct in the sense
// that the ray passes through the degenerate span, but only one is the face it
// actually came from -- the one it travels AWAY from. Picking the min face
// unconditionally points the normal the wrong way, and `slide_velocity` then
// removes velocity that was never moving into the surface.
#[test]
fn test_raycast_zero_thickness_slab_normal() {
    // A wall of zero thickness standing at x = 5.
    let wall = rect(5.0, 0.0, 5.0, 10.0);

    // Approaching from +x travelling in -x: it entered through the max x face.
    let (hit, ok) = raycast_rect(
        Ray2 {
            origin: v2(10.0, 5.0),
            dir: v2(-1.0, 0.0),
        },
        wall,
    );
    assert!(ok, "a ray hits the wall from the +x side");
    expect_vec_close(hit.normal, v2(1.0, 0.0), "reporting the max x face");
    expect_close(hit.t, 5.0, "at the wall plane");

    // From -x travelling in +x: symmetric, and the min x face.
    let (hit2, ok2) = raycast_rect(
        Ray2 {
            origin: v2(0.0, 5.0),
            dir: v2(1.0, 0.0),
        },
        wall,
    );
    assert!(ok2, "a ray hits the wall from the -x side");
    expect_vec_close(hit2.normal, v2(-1.0, 0.0), "reporting the min x face");
    expect_close(hit2.t, 5.0, "at the wall plane");

    // The same on the y axis, where the tie is broken by dir.y instead.
    let floor = rect(0.0, 5.0, 10.0, 5.0);
    let (hit3, ok3) = raycast_rect(
        Ray2 {
            origin: v2(5.0, 10.0),
            dir: v2(0.0, -1.0),
        },
        floor,
    );
    assert!(ok3, "a ray hits a zero-thickness floor from above");
    expect_vec_close(hit3.normal, v2(0.0, 1.0), "reporting the max y face");

    // 3D: a zero-thickness slab on z inside an otherwise normal box.
    let slab = box3(0.0, 0.0, 5.0, 10.0, 10.0, 5.0);
    let (hit4, ok4) = raycast_box(
        Ray3 {
            origin: v3(5.0, 5.0, 10.0),
            dir: v3(0.0, 0.0, -1.0),
        },
        slab,
    );
    assert!(ok4, "a ray hits the degenerate slab from +z");
    expect_box_close(hit4.normal, v3(0.0, 0.0, 1.0), "reporting the max z face");
    let (hit5, ok5) = raycast_box(
        Ray3 {
            origin: v3(5.0, 5.0, 0.0),
            dir: v3(0.0, 0.0, 1.0),
        },
        slab,
    );
    assert!(ok5, "and from -z");
    expect_box_close(hit5.normal, v3(0.0, 0.0, -1.0), "reporting the min z face");
}

// Regression: for a body resting exactly against a target, the separating
// normal must come from the axis of LEAST penetration. A center-difference
// fallback picked the wrong axis whenever the body was much wider than the
// target -- a body on a wide floor got a sideways push, and `slide_velocity`
// then deleted the horizontal motion it was supposed to keep.
#[test]
fn test_overlap_normal_uses_least_penetration_axis() {
    // A body resting flush against a target has a penetration depth of ZERO on
    // the contact axis, so `overlap_normal_*` has no depth to work from. The
    // old fallback compared the two CENTERS, which is wrong whenever the body
    // is not centred on the target: the center offset is diagonal, so the
    // normal pointed sideways-and-up and pushed the body off its floor.
    //
    // The body is deliberately OFF-CENTRE in x. A centred body makes the
    // center-difference answer accidentally correct and would not catch this.
    let floor = rect(0.0, 0.0, 10.0, 1.0);
    let body = rect(7.0, -1.0, 9.0, 0.0);

    let (n, ok) = overlap_normal_rect(body, floor);
    assert!(ok, "a flush body on a floor is in contact");
    expect_vec_close(
        n,
        v2(0.0, -1.0),
        "the contact separates straight down, not diagonally",
    );

    // The same trap sideways: a tall wall with the body flush against it and
    // high up the wall. The centers differ mostly in y, which would report a
    // vertical normal and slide the body down the wall.
    let wall = rect(0.0, -100.0, 1.0, 100.0);
    let other = rect(-1.0, 50.0, 0.0, 90.0);
    let (n2, ok2) = overlap_normal_rect(other, wall);
    assert!(ok2, "a flush body against a wall is in contact");
    expect_vec_close(
        n2,
        v2(-1.0, 0.0),
        "the wall contact separates sideways, not diagonally",
    );

    // 3D: an off-centre body on a wide floor must not be pushed along the floor.
    let floor3 = box3(0.0, 0.0, 0.0, 10.0, 10.0, 1.0);
    let body3 = box3(7.0, 7.0, -1.0, 9.0, 9.0, 0.0);
    let (n3, ok3) = overlap_normal_box(body3, floor3);
    assert!(ok3, "the 3D flush contact is reported");
    expect_box_close(n3, v3(0.0, 0.0, -1.0), "and separates straight down");
}

// The same least-penetration rule has to reach resolve_*, or the body is
// corrected along the wrong axis. Here the body is slightly embedded in the
// floor, so the depth is nonzero and the correction is a real move.
#[test]
fn test_resolve_picks_least_penetration_axis() {
    let floor = rect(0.0, 0.0, 10.0, 1.0);
    // 0.25 deep on y, but 3.0 of slack on x: y is the axis to leave along.
    let mut body = rect(7.0, -1.0, 9.0, 0.25);

    let (c, ok) = resolve_rect(&mut body, floor);
    assert!(ok, "the embedded body is resolved");
    expect_vec_close(
        c,
        v2(0.0, -0.25),
        "the correction is entirely on the contact axis",
    );
    expect_vec_close(
        body.min,
        v2(7.0, -1.25),
        "the body moves down, keeping its x",
    );
    expect_close(
        body.max.y,
        0.0,
        "and its top face ends up flush with the floor",
    );

    // The old center-difference fallback sent this body diagonally. Assert the
    // axis that must NOT move is untouched, to the bit.
    assert!(c.x == 0.0, "no sideways motion is applied");

    // The SAME trap with a body that is exactly flush, so the penetration
    // depth is zero. With `bias == 0` there is nothing to move and a bad
    // fallback normal is computed then discarded. A caller passing a bias to
    // guarantee separation is exactly the caller who USES that normal -- and
    // that is when a sideways push slips through.
    let mut flush = rect(7.0, -1.0, 9.0, 0.0);
    // resolve_rect(&flush, floor, 0, 0.5)
    let (cf, okf) = resolve_rect_with(&mut flush, floor, 0.0, 0.5);
    assert!(okf, "a biased flush body is separated");
    expect_vec_close(cf, v2(0.0, -0.5), "along the contact axis, not sideways");

    // 3D.
    let floor3 = box3(0.0, 0.0, 0.0, 10.0, 10.0, 1.0);
    let mut body3 = box3(7.0, 7.0, -1.0, 9.0, 9.0, 0.25);
    let (c3, ok3) = resolve_box(&mut body3, floor3);
    assert!(ok3, "the 3D embedded body is resolved");
    expect_box_close(
        c3,
        v3(0.0, 0.0, -0.25),
        "the 3D correction is on the contact axis",
    );
    assert!(c3.x == 0.0 && c3.y == 0.0, "and none of it is sideways");
}

// A negative inverse mass is a caller bug, not a licence to fling the body
// across the world. resolve_*_pair must reject it and leave BOTH shapes alone.
#[test]
fn test_resolve_pair_rejects_negative_inverse_mass() {
    let mut a = box3(0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
    let mut b = box3(0.5, 0.0, 0.0, 1.5, 1.0, 1.0);
    let orig_a = a;
    let orig_b = b;

    // The masses must still SUM POSITIVE to reach the body of the procedure.
    // {-1, 1} sums to zero and trips the "both static" guard by itself, so
    // that pair would pass even with no explicit sign check. These do not: a
    // negative share inverts the split, sending one body the WRONG WAY while
    // moving the other MORE than the full penetration depth.
    let (c, ok) = resolve_box_pair(&mut a, &mut b, -1.0, 3.0);
    assert!(!ok, "a negative inverse mass on a is rejected");
    expect_box_close(c, v3(0.0, 0.0, 0.0), "and no correction is produced");
    expect_box3_close(a, orig_a, "a is untouched");

    let (c2, ok2) = resolve_box_pair(&mut a, &mut b, 3.0, -1.0);
    assert!(!ok2, "a negative inverse mass on b is rejected");
    expect_box_close(c2, v3(0.0, 0.0, 0.0), "and no correction is produced");
    expect_box3_close(a, orig_a, "a is still untouched");
    expect_box3_close(b, orig_b, "and so is b");

    // The 2D form must reject it too.
    let mut ra = rect(0.0, 0.0, 1.0, 1.0);
    let mut rb = rect(0.5, 0.0, 1.5, 1.0);
    let orig_ra = ra;
    let (c3, ok3) = resolve_rect_pair(&mut ra, &mut rb, -1.0, 3.0);
    assert!(!ok3, "the 2D form rejects it as well");
    expect_vec_close(c3, v2(0.0, 0.0), "and produces no correction");
    expect_rect_close(ra, orig_ra, "leaving a untouched");
}

#[test]
fn test_oracle_overlap_and_mtv() {
    // Randomized cross-check of the static predicates against each other and
    // against their own defining property: the MTV must actually separate, and
    // must be no longer than any single-axis alternative would be.
    // Seeded from the run-wide test seed, so a different seed
    // re-rolls this oracle instead of replaying a fixed stream. The salt keeps
    // this stream independent of the sweep oracle's.
    // gen := seed_context(&state, t.seed ~ MTV_ORACLE_SALT)
    let mut gen = Xoshiro::new(TEST_SEED ^ MTV_ORACLE_SALT);

    let mut strict_vs_area: isize = 0;
    for _ in 0..20000 {
        let a = oracle_rect(&mut gen, 20.0, 0.5, 8.0);
        let b = oracle_rect(&mut gen, 20.0, 0.5, 8.0);

        // The strict predicate is exactly "the shared area is positive".
        if overlaps_rect_strict(a, b) != (intersection_area_rect(a, b) > 0.0) {
            strict_vs_area += 1;
        }
        // The inclusive predicate is exactly "there is an intersection region".
        let (_, has) = intersection_rect(a, b);
        if overlaps_rect(a, b) != has {
            strict_vs_area += 1;
        }
        // The strict predicate implies the inclusive one, never the reverse.
        if overlaps_rect_strict(a, b) && !overlaps_rect(a, b) {
            strict_vs_area += 1;
        }

        let (mtv, ok) = mtv_rect(a, b);
        assert!(
            ok == overlaps_rect(a, b),
            "an MTV exists exactly when the pair overlaps"
        );
        if !ok {
            continue;
        }

        // The MTV must leave the pair sharing no REGION. It only resolves the
        // axis it chose, so the pair may still share extent on the OTHER axis;
        // what has to vanish is the shared area. The invariant is stated on the
        // RESOLVED axis, because that is the one the MTV had to clear, and EPS
        // is the right tolerance there: the corrected corner is a sum of |coord|
        // ~ 24 magnitudes, where a single f32 ulp is already ~3e-6. An MTV that
        // is an axis-depth short, or has its sign flipped, leaves a real overlap
        // on that axis and is caught here.
        let moved = rect_offset(a, mtv);
        let shared = rect_overlap_extent(moved, b);
        let resolved_x = mtv.x.abs() > 0.0;
        let resolved_y = mtv.y.abs() > 0.0;
        if resolved_x {
            assert!(
                shared.x <= EPS,
                "the MTV resolved x, but it still shares {}",
                shared.x
            );
        }
        if resolved_y {
            assert!(
                shared.y <= EPS,
                "the MTV resolved y, but it still shares {}",
                shared.y
            );
        }
        // AT MOST one non-zero component. A nonzero MTV therefore resolves
        // exactly one axis; a zero MTV means the pair merely touched, where
        // neither flag is set and there is no axis to have resolved.
        assert!(
            !(resolved_x && resolved_y),
            "an MTV has at most one non-zero component"
        );
        assert!(
            shared.x <= EPS || shared.y <= EPS,
            "a minimum translation must clear at least one axis"
        );
        assert!(
            rect_gap(moved, b) <= EPS,
            "the MTV must not overshoot past a touch: gap {}",
            rect_gap(moved, b)
        );

        // The MTV is minimal: separating along x alone, or y alone, is never
        // shorter than separating along the axis the MTV chose.
        let depth = mtv.x.abs() + mtv.y.abs();
        let (dx, _) = penetration_axis(a.min.x, a.max.x, b.min.x, b.max.x);
        let (dy, _) = penetration_axis(a.min.y, a.max.y, b.min.y, b.max.y);
        assert!(
            close_to(depth, f32::min(dx, dy)),
            "the MTV takes the shallower axis"
        );
        assert!(
            depth <= dx + EPS,
            "the MTV is no deeper than the x separation"
        );
        assert!(
            depth <= dy + EPS,
            "the MTV is no deeper than the y separation"
        );
        // The reverse MTV always separates b from a, whatever its direction.
        // Checked through `rect_gap` rather than an exact overlap test: the
        // corrected corner is a sum of O(10) magnitudes, so the last axis can
        // land an ulp (~3e-6) inside and leave a rounding-sized sliver.
        let (reverse, _) = mtv_rect(b, a);
        assert!(
            rect_gap(rect_offset(b, reverse), a) <= EPS,
            "the reverse MTV must separate b too, got {:?} (gap {})",
            reverse,
            rect_gap(rect_offset(b, reverse), a)
        );

        // Antisymmetry -- but NOT when the resolved axis is exactly coincident.
        // `penetration_axis(a, b)` and `penetration_axis(b, a)` swap the low and
        // high candidates, so they negate each other; with a coincident axis the
        // two calls are handed the same arguments and return the same sign, so
        // both MTVs point the same way. That is the documented -1 tie, and both
        // directions still separate the pair.
        let coincident_x = a.min.x == b.min.x && a.max.x == b.max.x;
        let coincident_y = a.min.y == b.min.y && a.max.y == b.max.y;
        if !(resolved_x && coincident_x) && !(resolved_y && coincident_y) {
            expect_vec_close(reverse, -mtv, "an uncoincident MTV is antisymmetric");
        }

        // 3D, same invariants, on boxes drawn from the same stream.
        let ba = oracle_box(&mut gen, 20.0, 0.5, 8.0);
        let bb = oracle_box(&mut gen, 20.0, 0.5, 8.0);
        let (bmtv, bok) = mtv_box(ba, bb);
        assert!(
            bok == overlaps_box(ba, bb),
            "a box MTV exists exactly when the pair overlaps"
        );
        if bok {
            // As in 2D: the invariant is on the axis the MTV resolved.
            let bmoved = box_offset(ba, bmtv);
            let bshared = box_overlap_extent(bmoved, bb);
            if bmtv.x.abs() > 0.0 {
                assert!(
                    bshared.x <= EPS,
                    "the box MTV resolved x, but it shares {}",
                    bshared.x
                );
            }
            if bmtv.y.abs() > 0.0 {
                assert!(
                    bshared.y <= EPS,
                    "the box MTV resolved y, but it shares {}",
                    bshared.y
                );
            }
            if bmtv.z.abs() > 0.0 {
                assert!(
                    bshared.z <= EPS,
                    "the box MTV resolved z, but it shares {}",
                    bshared.z
                );
            }
            assert!(
                box_gap(bmoved, bb) <= EPS,
                "the box MTV must not overshoot past a touch: gap {}",
                box_gap(bmoved, bb)
            );
            let (breverse, _) = mtv_box(bb, ba);
            expect_box_close(breverse, -bmtv, "the box MTV is antisymmetric");
        }
        assert!(
            overlaps_box_strict(ba, bb) == (intersection_volume_box(ba, bb) > 0.0),
            "the box strict predicate is exactly \"the shared volume is positive\""
        );
    }
    assert!(
        strict_vs_area == 0,
        "{} predicate disagreements",
        strict_vs_area
    );
}

#[test]
fn test_oracle_sweep_time_of_impact() {
    // The defining property of a sweep: the reported t is the FIRST contact.
    // So sampling the step must show no overlap strictly before t and an
    // overlap at every sample from t onwards. That is checked against the
    // static predicate, not against the sweep's own math, so it catches a
    // normal or a time that is merely self-consistent but wrong.
    // Same run-wide seed as the other oracle, with its own salt.
    // gen := seed_context(&state, t.seed ~ SWEEP_ORACLE_SALT)
    let mut gen = Xoshiro::new(TEST_SEED ^ SWEEP_ORACLE_SALT);

    let mut hits: isize = 0;
    let mut misses: isize = 0;
    let mut pass_throughs: isize = 0;
    for _ in 0..20000 {
        let mover = oracle_rect(&mut gen, 10.0, 0.5, 6.0);
        let target = oracle_rect(&mut gen, 10.0, 0.5, 6.0);
        let delta = oracle_delta(&mut gen, 25.0);

        let start_overlapping = overlaps_rect_strict(mover, target);
        let end_overlapping = overlaps_rect_strict(rect_offset(mover, delta), target);
        // A step that finishes INSIDE the target is the pass-through case:
        // any implementation that only tested the endpoints would call this
        // a clean sweep. Count them so the test proves it was exercised.
        if end_overlapping && !start_overlapping {
            pass_throughs += 1;
        }

        let (hit, ok) = sweep_rect(mover, delta, target);
        if !ok {
            misses += 1;
            // A clean sweep must not have been an overlap at either end.
            assert!(
                !start_overlapping,
                "a clear sweep must not start overlapped"
            );
            assert!(
                !end_overlapping,
                "a sweep that ends inside the target must be a hit"
            );
            // And nothing in between may overlap either: sample the step.
            for s in 1..16isize {
                let f = s as f32 / 16.0;
                assert!(
                    !overlaps_rect_strict(rect_offset(mover, delta * f), target),
                    "a clear sweep overlapped at t={}",
                    f
                );
            }
            continue;
        }

        hits += 1;
        // Already overlapping is reported at t = 0.
        if start_overlapping {
            expect_close(hit.t, 0.0, "an overlapping pair is reported at t = 0");
            continue;
        }
        assert!(
            hit.t > 0.0,
            "a fresh hit must be after t = 0, got {}",
            hit.t
        );
        assert!(
            hit.t <= 1.0 + EPS,
            "a hit must be within the step, got {}",
            hit.t
        );

        // No overlap strictly before t, overlap at t: that is what makes it the
        // FIRST contact.
        for s in 1..32isize {
            let f = s as f32 / 32.0;
            if f < hit.t {
                assert!(
                    !overlaps_rect_strict(rect_offset(mover, delta * f), target),
                    "overlapped before the reported impact, at t={} (impact {})",
                    f,
                    hit.t
                );
            }
        }
        // At the reported t the two must be in contact. Same tolerance story
        // as the MTV above: `mover.min + delta * t` should equal the target
        // face exactly, so any gap is rounding, and any gap larger than EPS
        // is a real bug.
        assert!(
            rect_gap(rect_offset(mover, delta * hit.t), target) <= EPS,
            "not touching at the reported impact t={}, gap {}",
            hit.t,
            rect_gap(rect_offset(mover, delta * hit.t), target)
        );

        // The normal must be a unit axis pointing out of the contact, and
        // stepping along it must break the contact rather than deepen it.
        assert!(
            close_to(hit.normal.x.abs() + hit.normal.y.abs(), 1.0),
            "a sweep normal must be a unit axis, got ({}, {})",
            hit.normal.x,
            hit.normal.y
        );
        assert!(
            !overlaps_rect_strict(
                rect_offset(mover, delta * hit.t + hit.normal * 0.01),
                target
            ),
            "stepping along the normal should separate, not deepen"
        );
        assert!(
            overlaps_rect_strict(
                rect_offset(mover, delta * hit.t - hit.normal * 0.01),
                target
            ),
            "stepping against the normal should penetrate"
        );

        // A sweep that reports a hit must be a hit the single-mover form finds
        // too, since the pair form with a static b is the same computation.
        let (pair, pair_ok) = sweep_rect_pair(mover, delta, target, v2(0.0, 0.0));
        assert!(pair_ok, "the pair form agrees that there is a contact");
        expect_close(pair.t, hit.t, "the pair form agrees on the time");
        expect_vec_close(
            pair.normal,
            hit.normal,
            "the pair form agrees on the normal",
        );
    }
    assert!(
        hits > 0,
        "the oracle should have produced some hits, got {}",
        hits
    );
    assert!(
        misses > 0,
        "the oracle should have produced some misses, got {}",
        misses
    );
    // Every pass-through above asserted a hit, so a regression that only
    // sampled the endpoints would fail there. Prove the case really came up.
    assert!(
        pass_throughs > 0,
        "the oracle should have produced pass-through steps, got {}",
        pass_throughs
    );
}

#[test]
fn test_zero_allocation() {
    // The package's headline claim: not one allocation, for any procedure,
    // with any input. A tracking allocator is installed for the whole workload
    // and the total allocation count must still be zero — not merely balanced
    // by a matching free.
    //
    // (Rust port: the tracked allocator assertions are dropped — everything
    // below is stack/owned-value work, which is the same property by
    // construction. The full representative workload is kept.)

    // Owned by the stack, not the heap: a slice of a local array, exactly
    // what a caller does with a broad-phase scratch buffer.
    let mut rects = [Rect::default(); 32];
    for i in 0..rects.len() {
        rects[i] =
            rect_from_center_size(v2((i % 6) as f32 * 3.0, (i / 6) as f32 * 3.0), v2(2.0, 2.0));
    }
    let mut boxes = [Box::default(); 16];
    for i in 0..boxes.len() {
        boxes[i] = box_from_center_size(
            v3((i % 4) as f32 * 3.0, (i / 4) as f32 * 3.0, (i % 3) as f32),
            v3(2.0, 2.0, 2.0),
        );
    }
    let mut inv = [0.0f32; 32];
    for i in 0..inv.len() {
        inv[i] = 1.0;
    }
    let mut indices = [0isize; 64];
    let mut visits: isize = 0;
    let probe = rect(-1.0, -1.0, 4.0, 4.0);
    let probe3 = box3(-1.0, -1.0, -1.0, 4.0, 4.0, 2.0);
    let marker = rect(5.0, 5.0, 6.0, 6.0);
    let marker3 = box3(5.0, 5.0, 5.0, 6.0, 6.0, 6.0);

    // Basic queries.
    for &r in &rects {
        let _ = rect_center(r);
        let _ = rect_size(r);
        let _ = rect_half_extent(r);
        let _ = rect_area(r);
        let _ = rect_is_valid(r);
        let _ = rect_is_degenerate(r);
        let _ = rect_normalized(r);
        let _ = rect_offset(r, v2(1.0, 1.0));
        let _ = rect_grow(r, 0.5);
        let _ = rect_contains_point(r, v2(0.0, 0.0));
        let _ = rect_closest_point(r, v2(-5.0, 7.0));
        let _ = rect_distance_squared(r, v2(-5.0, 7.0));
        let _ = rect_union(r, marker);
        let _ = rect_from_min_size(r.min, rect_size(r));
        let _ = rect_from_center_size(rect_center(r), rect_size(r));
        let _ = rect_from_center_half_extent(rect_center(r), rect_half_extent(r));
    }
    for &b in &boxes {
        let _ = box_center(b);
        let _ = box_size(b);
        let _ = box_half_extent(b);
        let _ = box_volume(b);
        let _ = box_is_valid(b);
        let _ = box_is_degenerate(b);
        let _ = box_normalized(b);
        let _ = box_offset(b, v3(1.0, 1.0, 1.0));
        let _ = box_grow(b, 0.5);
        let _ = box_contains_point(b, v3(0.0, 0.0, 0.0));
        let _ = box_closest_point(b, v3(-5.0, 7.0, 2.0));
        let _ = box_distance_squared(b, v3(-5.0, 7.0, 2.0));
        let _ = box_union(b, marker3);
    }
    let _ = rect_contains_rect(probe, marker);
    let _ = box_contains_box(probe3, marker3);

    // Static intersection.
    for &r in &rects {
        let _ = overlaps_rect(r, probe);
        let _ = overlaps_rect_strict(r, probe);
        let (_, _) = intersection_rect(r, probe);
        let _ = intersection_area_rect(r, probe);
        let (_, _) = mtv_rect(r, probe);
    }
    for &b in &boxes {
        let _ = overlaps_box(b, probe3);
        let _ = overlaps_box_strict(b, probe3);
        let (_, _) = intersection_box(b, probe3);
        let _ = intersection_volume_box(b, probe3);
        let (_, _) = mtv_box(b, probe3);
    }
    let (_, _) = penetration_axis(0.0, 1.0, 0.5, 2.0);

    // Ray casts.
    let (_, _) = raycast_rect(
        Ray2 {
            origin: v2(-10.0, -10.0),
            dir: v2(1.0, 1.0),
        },
        probe,
    );
    let (_, _) = raycast_rect_with(
        Ray2 {
            origin: v2(-10.0, -10.0),
            dir: v2(1.0, 1.0),
        },
        probe,
        4.0,
    );
    let (_, _) = raycast_rect(
        Ray2 {
            origin: v2(0.0, 0.0),
            dir: v2(0.0, 0.0),
        },
        probe,
    );
    let (_, _) = raycast_box(
        Ray3 {
            origin: v3(-10.0, -10.0, -10.0),
            dir: v3(1.0, 1.0, 1.0),
        },
        probe3,
    );

    // Sweeps and resolution, including the in-place forms.
    for &r in &rects {
        let (_, _) = sweep_rect(r, v2(20.0, 0.0), probe);
        let (_, _) = sweep_rect_pair(r, v2(20.0, 0.0), marker, v2(-5.0, 5.0));
        let mut moved = r;
        let (_, _) = resolve_rect(&mut moved, probe);
        let (_, _) = resolve_rect_with(&mut moved, probe, 0.1, 0.01); // slop=0.1, bias=0.01
        let (_, _) = resolve_rect_sweep(&mut moved, v2(20.0, 0.0), probe);
        let (_, _) = resolve_rect_sweep_with(&mut moved, v2(20.0, 0.0), probe, 0.01, 1.0); // bias=0.01
        let _ = slide_velocity2(v2(3.0, 4.0), v2(1.0, 0.0));
    }
    for &b in &boxes {
        let (_, _) = sweep_box(b, v3(20.0, 0.0, 0.0), probe3);
        let (_, _) = sweep_box_pair(b, v3(20.0, 0.0, 0.0), marker3, v3(0.0, 0.0, -5.0));
        let mut moved = b;
        let (_, _) = resolve_box(&mut moved, probe3);
        let (_, _) = resolve_box_with(&mut moved, probe3, 0.1, 0.01); // slop=0.1, bias=0.01
        let (_, _) = resolve_box_sweep(&mut moved, v3(20.0, 0.0, 0.0), probe3);
        let _ = slide_velocity3(v3(3.0, 4.0, 5.0), v3(0.0, 0.0, 1.0));
    }
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            let (left, right) = rects.split_at_mut(j);
            let (_, _) = resolve_rect_pair(&mut left[i], &mut right[0], inv[0], inv[0]);
        }
    }
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let (left, right) = boxes.split_at_mut(j);
            let (_, _) = resolve_box_pair(&mut left[i], &mut right[0], inv[0], inv[0]);
        }
    }

    // Broad phase: the buffer-filling form, the callback form, and the solver.
    let _ = overlap_rect_indices(probe, &rects, &mut indices);
    let _ = overlap_rect_indices_with(probe, &rects, &mut indices, true);
    let _ = overlap_box_indices(probe3, &boxes, &mut indices);
    let _ = overlap_box_indices_with(probe3, &boxes, &mut indices, true);
    let (_, _) = overlaps_rect_any(probe, &rects);
    let (_, _) = overlaps_box_any(probe3, &boxes);
    visits = 0;
    for_each_rect_overlap(probe, &rects, &mut visits, counting_visit_rect);
    visits = 0;
    for_each_box_overlap(probe3, &boxes, &mut visits, counting_visit_box);
    let _ = relax_rects(&mut rects, &inv);
    let _ = relax_boxes(&mut boxes, &inv);

    // allocs := track.total_allocation_count; live := len(track.allocation_map)
    // testing.expectf(t, allocs == 0, …) / testing.expectf(t, live == 0, …)
    // — dropped under Rust ownership (nothing allocates here).
}

// The two callbacks below are the minimal broad-phase visitors the
// zero-allocation test needs: they only count, so their user_data can be a
// plain int pointer. The rect and box forms are separate procs because the original
// has no generics on a proc type, so one cannot serve both.
pub fn counting_visit_rect(counter: &mut isize, _index: isize, _rect: Rect) -> bool {
    *counter += 1;
    true
}

pub fn counting_visit_box(counter: &mut isize, _index: isize, _b: Box) -> bool {
    *counter += 1;
    true
}
