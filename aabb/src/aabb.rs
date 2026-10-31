// (Rust port of aabb.rs — the package header lives in lib.rs.)
//
// (Rust port of the original array-vector types: Vec2/Vec3 are named-field
// structs — `.x`/`.y`/`.z` stay field accesses — with `+`, `-`, scalar `*`
// and unary `-` as operator impls, the original swizzles as `.xy()`/`.yx()` and
// `.xyz()`/`.zyx()` methods, and `v[0]`/`v[1]`/`v[2]` indexing the components
// like the original array. Every op is component-wise f32, so results are
// bit-identical.)

// Vec2 is a 2D float vector. It is a plain `[2]f32` array, so `+`, `-`, and
// scalar `*` work, and `.x` / `.y` / `.xy` are built-in swizzles.
//
// (Rust port: named-field struct as above; `.x` / `.y` are fields, `.xy` /
// `.yx` are methods, `v[0]` / `v[1]` index components.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

// Vec3 is a 3D float vector. It is a plain `[3]f32` array, so `+`, `-`, and
// scalar `*` work, and `.x` / `.y` / `.z` / `.xyz` / `.zyx` are built-in
// swizzles.
//
// (Rust port: named-field struct as above; `.x` / `.y` / `.z` are fields,
// `.xyz` / `.zyx` are methods, `v[0]` / `v[1]` / `v[2]` index components.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec2 {
    // The original built-in swizzles, as methods.
    pub fn xy(self) -> Vec2 {
        self
    }

    pub fn yx(self) -> Vec2 {
        Vec2 {
            x: self.y,
            y: self.x,
        }
    }
}

impl Vec3 {
    // The original built-in swizzles, as methods.
    pub fn xyz(self) -> Vec3 {
        self
    }

    pub fn zyx(self) -> Vec3 {
        Vec3 {
            x: self.z,
            y: self.y,
            z: self.x,
        }
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;

    fn add(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}

impl std::ops::Mul<f32> for Vec2 {
    type Output = Vec2;

    fn mul(self, s: f32) -> Vec2 {
        Vec2 {
            x: self.x * s,
            y: self.y * s,
        }
    }
}

impl std::ops::Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl std::ops::Index<usize> for Vec2 {
    type Output = f32;

    fn index(&self, i: usize) -> &f32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("Vec2 index out of range: {i}"),
        }
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;

    fn add(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: self.x + o.x,
            y: self.y + o.y,
            z: self.z + o.z,
        }
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: self.x - o.x,
            y: self.y - o.y,
            z: self.z - o.z,
        }
    }
}

impl std::ops::Mul<f32> for Vec3 {
    type Output = Vec3;

    fn mul(self, s: f32) -> Vec3 {
        Vec3 {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }
}

impl std::ops::Neg for Vec3 {
    type Output = Vec3;

    fn neg(self) -> Vec3 {
        Vec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl std::ops::Index<usize> for Vec3 {
    type Output = f32;

    fn index(&self, i: usize) -> &f32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("Vec3 index out of range: {i}"),
        }
    }
}

// The zero vectors, as named constants rather than literals, because a
// composite literal inside an `if` condition needs parentheses in the original and
// `x == ZERO_VEC2` is the readable form.
pub const ZERO_VEC2: Vec2 = Vec2 { x: 0.0, y: 0.0 };

// ZERO_VEC3 is the 3D counterpart of ZERO_VEC2.
pub const ZERO_VEC3: Vec3 = Vec3 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
};

// Rect is a 2D axis-aligned bounding box: min corner, max corner, both
// inclusive. A shape is valid when `min <= max` on both axes, and every
// procedure here assumes a valid shape. A literal with swapped corners is not
// one; neither is a constructor's result when handed a negative `size` or
// `half`, since every constructor here just places the corners the caller asked
// for rather than diagnosing the sign. Feed such a shape through
// `rect_normalized` first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

// Box is a 3D axis-aligned bounding box: min corner, max corner, both
// inclusive, with the same validity contract as Rect.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Box {
    pub min: Vec3,
    pub max: Vec3,
}

// Ray2 is a 2D ray or line segment: `origin` plus a direction `dir`. `dir` is
// NOT required to be normalized, so a hit's `t` is measured in multiples of
// `dir`: a ray from `{0, 0}` with `dir = {10, 0}` hits `x = 5` at `t = 0.5`.
// That is deliberate — it keeps callers from paying for a `sqrt` they do not
// need, and it makes `dir` directly usable as a per-step displacement.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray2 {
    pub origin: Vec2,
    pub dir: Vec2,
}

// Ray3 is the 3D counterpart of Ray2, with the same `dir`-scaled `t` contract.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray3 {
    pub origin: Vec3,
    pub dir: Vec3,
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray_Hit2 {
    pub t: f32,
    pub point: Vec2,
    pub normal: Vec2,
}

// Ray_Hit3 is the 3D counterpart of Ray_Hit2, with the same two non-surface
// cases: an inside start reports the exit face at `t = 0`, and a ray leaving a
// face reports a zero normal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray_Hit3 {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
}

// Sweep2 is a successful continuous (swept) collision. `t` is the fraction of
// the swept displacement at which contact begins, in [0, t_max] of the call —
// a body moving 10 units per step that hits something after 2.5 units reports
// `t = 0.25`. `normal` is the unit axis normal that SEPARATES the swept shape
// from the obstacle, i.e. the direction the swept shape must move to stop
// overlapping. At the time of impact the penetration depth is zero, so `t` and
// `normal` are the whole answer: place the shape at `t` and it is exactly
// touching.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sweep2 {
    pub t: f32,
    pub normal: Vec2,
}

// Sweep3 is the 3D counterpart of Sweep2.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sweep3 {
    pub t: f32,
    pub normal: Vec3,
}

// (the original imports core:math for `math.sign`, spelled out below: its f32 variant
// is `f32(int(0 < x) - int(x < 0))`, so a zero of either sign and NaN all give
// +0.0 — Rust's `f32::signum` differs (-0.0, NaN) and is not used.)
#[inline]
fn sign_f32(x: f32) -> f32 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

// (the original's built-in `clamp`, without Rust `f32::clamp`'s panic on min > max —
// the package assumes a valid shape, but nothing here may panic on one.)
#[inline]
fn clamp(x: f32, low: f32, high: f32) -> f32 {
    if x < low {
        low
    } else if x > high {
        high
    } else {
        x
    }
}

// unit_axis2 snaps v to the exact unit axis that dominates it (ties break
// toward x, then y). Used to turn an axis-aligned minimum translation into a
// contact normal without a `sqrt` and without the rounding that
// `linalg.normalize` would leave in a component that should be exactly ±1.
pub fn unit_axis2(v: Vec2) -> Vec2 {
    if v.x.abs() >= v.y.abs() {
        return Vec2 {
            x: sign_f32(v.x),
            y: 0.0,
        };
    }
    Vec2 {
        x: 0.0,
        y: sign_f32(v.y),
    }
}

// unit_axis3 is the 3D counterpart of unit_axis2 (ties break x, then y, then
// z).
pub fn unit_axis3(v: Vec3) -> Vec3 {
    let (ax, ay, az) = (v.x.abs(), v.y.abs(), v.z.abs());
    if ax >= ay && ax >= az {
        return Vec3 {
            x: sign_f32(v.x),
            y: 0.0,
            z: 0.0,
        };
    }
    if ay >= az {
        return Vec3 {
            x: 0.0,
            y: sign_f32(v.y),
            z: 0.0,
        };
    }
    Vec3 {
        x: 0.0,
        y: 0.0,
        z: sign_f32(v.z),
    }
}

// rect_from_min_size builds a Rect from its min corner and a full size. A
// negative size component yields an invalid (inverted) Rect; use
// `rect_normalized` on the result if that can happen.
pub fn rect_from_min_size(min: Vec2, size: Vec2) -> Rect {
    Rect {
        min,
        max: min + size,
    }
}

// rect_from_center_size builds a Rect from its center and a full size.
pub fn rect_from_center_size(center: Vec2, size: Vec2) -> Rect {
    let half = size * 0.5;
    Rect {
        min: center - half,
        max: center + half,
    }
}

// rect_from_center_half_extent builds a Rect from its center and its half
// extent (the distance from the center to each face, not the full size).
pub fn rect_from_center_half_extent(center: Vec2, half: Vec2) -> Rect {
    Rect {
        min: center - half,
        max: center + half,
    }
}

// box_from_min_size is the 3D counterpart of rect_from_min_size.
pub fn box_from_min_size(min: Vec3, size: Vec3) -> Box {
    Box {
        min,
        max: min + size,
    }
}

// box_from_center_size is the 3D counterpart of rect_from_center_size.
pub fn box_from_center_size(center: Vec3, size: Vec3) -> Box {
    let half = size * 0.5;
    Box {
        min: center - half,
        max: center + half,
    }
}

// box_from_center_half_extent is the 3D counterpart of
// rect_from_center_half_extent.
pub fn box_from_center_half_extent(center: Vec3, half: Vec3) -> Box {
    Box {
        min: center - half,
        max: center + half,
    }
}

// rect_center returns the midpoint of r.
pub fn rect_center(r: Rect) -> Vec2 {
    (r.min + r.max) * 0.5
}

// box_center returns the midpoint of b.
pub fn box_center(b: Box) -> Vec3 {
    (b.min + b.max) * 0.5
}

// rect_size returns the full width and height of r.
pub fn rect_size(r: Rect) -> Vec2 {
    r.max - r.min
}

// box_size returns the full extent of b on each axis.
pub fn box_size(b: Box) -> Vec3 {
    b.max - b.min
}

// rect_half_extent returns half of r's size: the distance from its center to
// each face.
pub fn rect_half_extent(r: Rect) -> Vec2 {
    (r.max - r.min) * 0.5
}

// box_half_extent is the 3D counterpart of rect_half_extent.
pub fn box_half_extent(b: Box) -> Vec3 {
    (b.max - b.min) * 0.5
}

// rect_is_valid reports whether r is a well-formed box, i.e. its min corner
// does not exceed its max corner on either axis. Every other procedure in this
// package assumes validity; this is the check to run on data that came from
// outside (a file, a network packet, a level editor).
pub fn rect_is_valid(r: Rect) -> bool {
    r.min.x <= r.max.x && r.min.y <= r.max.y
}

// box_is_valid is the 3D counterpart of rect_is_valid.
pub fn box_is_valid(b: Box) -> bool {
    b.min.x <= b.max.x && b.min.y <= b.max.y && b.min.z <= b.max.z
}

// rect_normalized returns r with its corners swapped if needed, so the result
// satisfies rect_is_valid. It is how you recover a usable shape from a Rect
// built with a negative size, or from a literal with swapped corners.
//
// A NaN corner is the one input it cannot repair: every comparison against NaN
// is false, so no swap fires and the NaN survives. `rect_is_valid` rejects NaN,
// so check the result if the input came from untrusted arithmetic rather than
// from a known-negative size.
pub fn rect_normalized(r: Rect) -> Rect {
    let mut n = Rect {
        min: r.min,
        max: r.max,
    };
    if n.min.x > n.max.x {
        std::mem::swap(&mut n.min.x, &mut n.max.x);
    }
    if n.min.y > n.max.y {
        std::mem::swap(&mut n.min.y, &mut n.max.y);
    }
    n
}

// box_normalized is the 3D counterpart of rect_normalized, NaN corner included.
pub fn box_normalized(b: Box) -> Box {
    let mut n = Box {
        min: b.min,
        max: b.max,
    };
    if n.min.x > n.max.x {
        std::mem::swap(&mut n.min.x, &mut n.max.x);
    }
    if n.min.y > n.max.y {
        std::mem::swap(&mut n.min.y, &mut n.max.y);
    }
    if n.min.z > n.max.z {
        std::mem::swap(&mut n.min.z, &mut n.max.z);
    }
    n
}

// rect_is_degenerate reports whether r has zero width or zero height — it is a
// line segment or a point. A degenerate shape is valid (a wall seen from the
// side, a point-sized sensor) but it has zero area, so it can never produce a
// strict overlap.
pub fn rect_is_degenerate(r: Rect) -> bool {
    r.min.x == r.max.x || r.min.y == r.max.y
}

// box_is_degenerate reports whether b has zero extent on any axis — it is a
// slab, a line, or a point.
pub fn box_is_degenerate(b: Box) -> bool {
    b.min.x == b.max.x || b.min.y == b.max.y || b.min.z == b.max.z
}

// rect_offset returns r translated by delta. This is the per-step movement of
// a moving shape: `rect_offset(r, velocity * dt)`.
pub fn rect_offset(r: Rect, delta: Vec2) -> Rect {
    Rect {
        min: r.min + delta,
        max: r.max + delta,
    }
}

// box_offset is the 3D counterpart of rect_offset.
pub fn box_offset(b: Box, delta: Vec3) -> Box {
    Box {
        min: b.min + delta,
        max: b.max + delta,
    }
}

// rect_grow returns r expanded (or, for a negative margin, shrunk) by
// `margin` on every side, which turns it into a collision skin: two shapes
// then report an overlap `margin` world units before they visually touch. A
// margin whose magnitude exceeds the half-size INVERTS the shape rather than
// collapsing it, so the result is invalid; keep the margin well under half the
// smallest extent.
// Use a small positive margin to stop a fast body from skipping past a contact
// between steps, and to suppress ghost collisions on shared edges.
pub fn rect_grow(r: Rect, margin: f32) -> Rect {
    let m = Vec2 {
        x: margin,
        y: margin,
    };
    Rect {
        min: r.min - m,
        max: r.max + m,
    }
}

// box_grow is the 3D counterpart of rect_grow.
pub fn box_grow(b: Box, margin: f32) -> Box {
    let m = Vec3 {
        x: margin,
        y: margin,
        z: margin,
    };
    Box {
        min: b.min - m,
        max: b.max + m,
    }
}

// rect_contains_point reports whether p is inside r or on its boundary
// (closed interval, so a point exactly on a face counts as contained).
pub fn rect_contains_point(r: Rect, p: Vec2) -> bool {
    p.x >= r.min.x && p.x <= r.max.x && p.y >= r.min.y && p.y <= r.max.y
}

// box_contains_point is the 3D counterpart of rect_contains_point.
pub fn box_contains_point(b: Box, p: Vec3) -> bool {
    p.x >= b.min.x
        && p.x <= b.max.x
        && p.y >= b.min.y
        && p.y <= b.max.y
        && p.z >= b.min.z
        && p.z <= b.max.z
}

// rect_contains_rect reports whether r fully encloses other, boundary
// included. A shape always contains itself.
pub fn rect_contains_rect(r: Rect, other: Rect) -> bool {
    r.min.x <= other.min.x
        && r.max.x >= other.max.x
        && r.min.y <= other.min.y
        && r.max.y >= other.max.y
}

// box_contains_box is the 3D counterpart of rect_contains_rect.
pub fn box_contains_box(b: Box, other: Box) -> bool {
    b.min.x <= other.min.x
        && b.max.x >= other.max.x
        && b.min.y <= other.min.y
        && b.max.y >= other.max.y
        && b.min.z <= other.min.z
        && b.max.z >= other.max.z
}

// rect_union returns the smallest Rect containing both r and other.
pub fn rect_union(r: Rect, other: Rect) -> Rect {
    Rect {
        min: Vec2 {
            x: r.min.x.min(other.min.x),
            y: r.min.y.min(other.min.y),
        },
        max: Vec2 {
            x: r.max.x.max(other.max.x),
            y: r.max.y.max(other.max.y),
        },
    }
}

// box_union is the 3D counterpart of rect_union.
pub fn box_union(b: Box, other: Box) -> Box {
    Box {
        min: Vec3 {
            x: b.min.x.min(other.min.x),
            y: b.min.y.min(other.min.y),
            z: b.min.z.min(other.min.z),
        },
        max: Vec3 {
            x: b.max.x.max(other.max.x),
            y: b.max.y.max(other.max.y),
            z: b.max.z.max(other.max.z),
        },
    }
}

// rect_closest_point returns the point of r nearest to p. A point inside r is
// its own closest point, so this is the clamp that `rect_distance_squared`
// builds on.
pub fn rect_closest_point(r: Rect, p: Vec2) -> Vec2 {
    Vec2 {
        x: clamp(p.x, r.min.x, r.max.x),
        y: clamp(p.y, r.min.y, r.max.y),
    }
}

// box_closest_point is the 3D counterpart of rect_closest_point.
pub fn box_closest_point(b: Box, p: Vec3) -> Vec3 {
    Vec3 {
        x: clamp(p.x, b.min.x, b.max.x),
        y: clamp(p.y, b.min.y, b.max.y),
        z: clamp(p.z, b.min.z, b.max.z),
    }
}

// rect_distance_squared returns the squared distance from p to the nearest
// point of r, and 0 when p is inside r. Squared, so it needs no `sqrt` and
// can be compared directly against a radius squared — the usual form for
// proximity and "is it close enough to grab" tests.
pub fn rect_distance_squared(r: Rect, p: Vec2) -> f32 {
    let c = rect_closest_point(r, p);
    let d = p - c;
    d.x * d.x + d.y * d.y
}

// box_distance_squared is the 3D counterpart of rect_distance_squared.
pub fn box_distance_squared(b: Box, p: Vec3) -> f32 {
    let c = box_closest_point(b, p);
    let d = p - c;
    d.x * d.x + d.y * d.y + d.z * d.z
}

// rect_area returns the area of r, or 0 if it is degenerate. An INVERTED shape
// is not degenerate (see `rect_is_degenerate`) and returns the product of its
// extents, which for a shape inverted on one axis is positive. Normalize or
// reject an invalid shape first; note the 3D form's sign differs, below.
pub fn rect_area(r: Rect) -> f32 {
    let s = rect_size(r);
    s.x * s.y
}

// box_volume returns the volume of b, or 0 if it is degenerate. As with
// `rect_area`, an inverted shape is not degenerate and returns the product of
// its extents — negative, since one of its three extents is. Normalize or
// reject an invalid shape first.
pub fn box_volume(b: Box) -> f32 {
    let s = box_size(b);
    s.x * s.y * s.z
}
