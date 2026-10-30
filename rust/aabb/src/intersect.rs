// (Rust port of intersect.odin.)
//
// Static intersection: does a pair of shapes overlap, what is the region they
// share, and what is the smallest move that separates them.
//
// Every procedure in this file works on two shapes at a time and is a pure
// function — no allocation, no mutation. The resolution procs that act on the
// answers (resolve.odin) and the continuous versions that ask "would they
// overlap at the END of the step" (sweep.odin) are separate files, so the
// static questions stay cheap enough to use as a hot broad-phase filter.

use crate::aabb::{Box, Rect, Vec2, Vec3};

// overlaps_rect reports whether r and other share at least one point. The
// interval is closed, so shapes that exactly touch — `max.x == other.min.x` —
// DO overlap: a body resting on the floor is in contact, and the MTV of a
// touching pair is a zero vector, so the contact is free to resolve. Use
// overlaps_rect_strict when a shared edge must not count.
pub fn overlaps_rect(r: Rect, other: Rect) -> bool {
    r.min.x.max(other.min.x) <= r.max.x.min(other.max.x)
        && r.min.y.max(other.min.y) <= r.max.y.min(other.max.y)
}

// overlaps_rect_strict reports whether r and other share a region of strictly
// positive area. Touching edges, corners, and degenerate (zero-area) shapes all
// report false. This is the variant to use for a world tiled with adjacent
// rects, where the inclusive test would call every interior wall a collision.
pub fn overlaps_rect_strict(r: Rect, other: Rect) -> bool {
    r.min.x.max(other.min.x) < r.max.x.min(other.max.x)
        && r.min.y.max(other.min.y) < r.max.y.min(other.max.y)
}

// overlaps_box is the 3D counterpart of overlaps_rect (closed on all three
// axes).
pub fn overlaps_box(b: Box, other: Box) -> bool {
    b.min.x.max(other.min.x) <= b.max.x.min(other.max.x)
        && b.min.y.max(other.min.y) <= b.max.y.min(other.max.y)
        && b.min.z.max(other.min.z) <= b.max.z.min(other.max.z)
}

// overlaps_box_strict is the 3D counterpart of overlaps_rect_strict: it
// requires strictly positive volume, so a box sitting exactly on top of
// another is not colliding.
pub fn overlaps_box_strict(b: Box, other: Box) -> bool {
    b.min.x.max(other.min.x) < b.max.x.min(other.max.x)
        && b.min.y.max(other.min.y) < b.max.y.min(other.max.y)
        && b.min.z.max(other.min.z) < b.max.z.min(other.max.z)
}

// intersection_rect returns the region r and other share. The second result is
// false when they do not overlap at all, in which case the Rect is the zero
// value. Because the intervals are closed, a pair that merely touches
// succeeds and yields a zero-area Rect (possibly zero-width or zero-height) —
// check `rect_area` on the result if you need to distinguish that from a real
// overlap.
pub fn intersection_rect(r: Rect, other: Rect) -> (Rect, bool) {
    if !overlaps_rect(r, other) {
        return (Rect::default(), false);
    }
    (
        Rect {
            min: Vec2 {
                x: r.min.x.max(other.min.x),
                y: r.min.y.max(other.min.y),
            },
            max: Vec2 {
                x: r.max.x.min(other.max.x),
                y: r.max.y.min(other.max.y),
            },
        },
        true,
    )
}

// intersection_box is the 3D counterpart of intersection_rect.
pub fn intersection_box(b: Box, other: Box) -> (Box, bool) {
    if !overlaps_box(b, other) {
        return (Box::default(), false);
    }
    (
        Box {
            min: Vec3 {
                x: b.min.x.max(other.min.x),
                y: b.min.y.max(other.min.y),
                z: b.min.z.max(other.min.z),
            },
            max: Vec3 {
                x: b.max.x.min(other.max.x),
                y: b.max.y.min(other.max.y),
                z: b.max.z.min(other.max.z),
            },
        },
        true,
    )
}

// intersection_area_rect returns the area of the region r and other share, and
// 0 when they are disjoint. Because a touching pair shares a line, a pair of
// fully touching rects returns 0 here while overlaps_rect still reports true —
// that difference is the whole point of this procedure.
pub fn intersection_area_rect(r: Rect, other: Rect) -> f32 {
    if !overlaps_rect(r, other) {
        return 0.0;
    }
    let w = r.max.x.min(other.max.x) - r.min.x.max(other.min.x);
    let h = r.max.y.min(other.max.y) - r.min.y.max(other.min.y);
    w * h
}

// intersection_volume_box is the 3D counterpart of intersection_area_rect.
pub fn intersection_volume_box(b: Box, other: Box) -> f32 {
    if !overlaps_box(b, other) {
        return 0.0;
    }
    let x = b.max.x.min(other.max.x) - b.min.x.max(other.min.x);
    let y = b.max.y.min(other.max.y) - b.min.y.max(other.min.y);
    let z = b.max.z.min(other.max.z) - b.min.z.max(other.min.z);
    x * y * z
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
pub fn penetration_axis(a_min: f32, a_max: f32, b_min: f32, b_max: f32) -> (f32, f32) {
    if a_max < b_min {
        return (b_min - a_max, -1.0);
    }
    if b_max < a_min {
        return (a_min - b_max, 1.0);
    }
    let low = a_max - b_min;
    let high = b_max - a_min;
    if low <= high {
        return (low, -1.0);
    }
    (high, 1.0)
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
pub fn mtv_rect(r: Rect, other: Rect) -> (Vec2, bool) {
    if !overlaps_rect(r, other) {
        return (Vec2::default(), false);
    }
    let (dx, sx) = penetration_axis(r.min.x, r.max.x, other.min.x, other.max.x);
    let (dy, sy) = penetration_axis(r.min.y, r.max.y, other.min.y, other.max.y);
    if dx <= dy {
        return (Vec2 { x: dx * sx, y: 0.0 }, true);
    }
    (Vec2 { x: 0.0, y: dy * sy }, true)
}

// mtv_box is the 3D counterpart of mtv_rect: the minimum translation that
// takes b out of other, along the axis of least penetration.
pub fn mtv_box(b: Box, other: Box) -> (Vec3, bool) {
    if !overlaps_box(b, other) {
        return (Vec3::default(), false);
    }
    let (dx, sx) = penetration_axis(b.min.x, b.max.x, other.min.x, other.max.x);
    let (dy, sy) = penetration_axis(b.min.y, b.max.y, other.min.y, other.max.y);
    let (dz, sz) = penetration_axis(b.min.z, b.max.z, other.min.z, other.max.z);
    if dx <= dy && dx <= dz {
        return (
            Vec3 {
                x: dx * sx,
                y: 0.0,
                z: 0.0,
            },
            true,
        );
    }
    if dy <= dz {
        return (
            Vec3 {
                x: 0.0,
                y: dy * sy,
                z: 0.0,
            },
            true,
        );
    }
    (
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: dz * sz,
        },
        true,
    )
}
