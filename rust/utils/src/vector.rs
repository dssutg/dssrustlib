// 2D/3D float-based vector type and associated operations not covered by
// core:math/linalg.  Vector2f and Vector3f are plain [2]f32 / [3]f32 arrays,
// so Odin's built-in operator overloading (+, -, *, /) and swizzling (.xy,
// .yx, .zyx, etc.) work out of the box.  For length, normalize, dot, cross,
// lerp, abs, sign, round, floor, ceil, clamp_length, projection, reflect,
// distance, angle_between and min/max component reduction, use linalg.*
// directly.
//
// Rust port adaptations:
// - Odin models Vector2f/Vector3f as [2]f32/[3]f32 arrays with swizzling; the
//   port uses plain structs with the same `x`/`y`/`z` field accessors, and the
//   Odin array operators (+, -, *, / component- and scalar-wise) are provided
//   as operator impls.
// - Odin generic `$T/[$N]$E` procs become generics over the `Vector` trait,
//   which exposes the linalg helpers (dot, length2, length, normalize, lerp)
//   used across the modules.
// - core:math/rand is replaced by the self-contained `Random_Generator`
//   below (xorshift64*), since Rust's std has no RNG.

use crate::math::{binomial, Default_Equality_Tolerance};

// Vector mirrors Odin's `$T/[$N]$E` float-vector polymorphism: it is
// implemented for Vector2f (N = 2) and Vector3f (N = 3).
// Port note: parts arrays are padded to the widest dimension (3); entries
// beyond `Self::N` are zero and ignored. (Rust forbids `[f32; Self::N]`
// associated-const array lengths.)
pub trait Vector: Copy {
    const N: usize;
    fn to_parts(self) -> [f32; 3];
    fn from_parts(parts: [f32; 3]) -> Self;

    // Odin core:math/linalg dot(a, b): sum of a[i]*b[i] in component order.
    fn dot(self, rhs: Self) -> f32 {
        let (a, b) = (self.to_parts(), rhs.to_parts());
        let mut c: f32 = 0.0;
        for i in 0..Self::N {
            c += a[i] * b[i];
        }
        c
    }
    // Odin core:math/linalg vector_length2: dot(v, v).
    fn length2(self) -> f32 {
        self.dot(self)
    }
    // Odin core:math/linalg vector_length: sqrt(dot(v, v)).
    fn length(self) -> f32 {
        self.length2().sqrt()
    }
    // Odin core:math/linalg vector_normalize: v / length(v).
    fn normalize(self) -> Self {
        let len = self.length();
        let mut out = [0.0f32; 3];
        for i in 0..Self::N {
            out[i] = self.to_parts()[i] / len;
        }
        Self::from_parts(out)
    }
    // Odin core:math/linalg lerp: out[i] = a[i]*(1-t) + b[i]*t.
    fn lerp(self, rhs: Self, t: f32) -> Self {
        let (a, b) = (self.to_parts(), rhs.to_parts());
        let mut out = [0.0f32; 3];
        for i in 0..Self::N {
            out[i] = a[i] * (1.0 - t) + b[i] * t;
        }
        Self::from_parts(out)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2f {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector for Vector2f {
    const N: usize = 2;
    fn to_parts(self) -> [f32; 3] {
        [self.x, self.y, 0.0]
    }
    fn from_parts(parts: [f32; 3]) -> Self {
        Vector2f {
            x: parts[0],
            y: parts[1],
        }
    }
}

impl Vector for Vector3f {
    const N: usize = 3;
    fn to_parts(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    fn from_parts(parts: [f32; 3]) -> Self {
        Vector3f {
            x: parts[0],
            y: parts[1],
            z: parts[2],
        }
    }
}

// Display mimics Odin's %v formatting of the [2]f32 / [3]f32 arrays.
impl std::fmt::Display for Vector2f {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}]", self.x, self.y)
    }
}

impl std::fmt::Display for Vector3f {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}, {}]", self.x, self.y, self.z)
    }
}

impl std::ops::Add for Vector2f {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Vector2f {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Vector2f {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Vector2f {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Mul for Vector2f {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Vector2f {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl std::ops::Mul<f32> for Vector2f {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Vector2f {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Div for Vector2f {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        Vector2f {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

impl std::ops::Div<f32> for Vector2f {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Vector2f {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl std::ops::Neg for Vector2f {
    type Output = Self;
    fn neg(self) -> Self {
        Vector2f {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl std::ops::Add for Vector3f {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Vector3f {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl std::ops::Sub for Vector3f {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Vector3f {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl std::ops::Mul for Vector3f {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Vector3f {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

impl std::ops::Mul<f32> for Vector3f {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Vector3f {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl std::ops::Div for Vector3f {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        Vector3f {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
        }
    }
}

impl std::ops::Div<f32> for Vector3f {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Vector3f {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}

impl std::ops::Neg for Vector3f {
    type Output = Self;
    fn neg(self) -> Self {
        Vector3f {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

pub const Vector2f_North: Vector2f = Vector2f { x: 0.0, y: 1.0 };
pub const Vector2f_North_West: Vector2f = Vector2f { x: -1.0, y: 1.0 };
pub const Vector2f_North_East: Vector2f = Vector2f { x: 1.0, y: 1.0 };
pub const Vector2f_South: Vector2f = Vector2f { x: 0.0, y: -1.0 };
pub const Vector2f_South_West: Vector2f = Vector2f { x: -1.0, y: -1.0 };
pub const Vector2f_South_East: Vector2f = Vector2f { x: 1.0, y: -1.0 };
pub const Vector2f_West: Vector2f = Vector2f { x: -1.0, y: 0.0 };
pub const Vector2f_East: Vector2f = Vector2f { x: 1.0, y: 0.0 };

pub const Vector3f_North: Vector3f = Vector3f {
    x: 0.0,
    y: 1.0,
    z: 0.0,
};
pub const Vector3f_North_West: Vector3f = Vector3f {
    x: -1.0,
    y: 1.0,
    z: 0.0,
};
pub const Vector3f_North_East: Vector3f = Vector3f {
    x: 1.0,
    y: 1.0,
    z: 0.0,
};
pub const Vector3f_South: Vector3f = Vector3f {
    x: 0.0,
    y: -1.0,
    z: 0.0,
};
pub const Vector3f_South_West: Vector3f = Vector3f {
    x: -1.0,
    y: -1.0,
    z: 0.0,
};
pub const Vector3f_South_East: Vector3f = Vector3f {
    x: 1.0,
    y: -1.0,
    z: 0.0,
};
pub const Vector3f_West: Vector3f = Vector3f {
    x: -1.0,
    y: 0.0,
    z: 0.0,
};
pub const Vector3f_East: Vector3f = Vector3f {
    x: 1.0,
    y: 0.0,
    z: 0.0,
};
pub const Vector3f_Up: Vector3f = Vector3f {
    x: 0.0,
    y: 0.0,
    z: 1.0,
};
pub const Vector3f_Down: Vector3f = Vector3f {
    x: 0.0,
    y: 0.0,
    z: -1.0,
};

// Vector3f_Axis identifies one of the three spatial axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vector3f_Axis {
    x,
    y,
    z,
}

// new_nan_vector2f returns a Vector2f with both components set to NaN.
pub fn new_nan_vector2f() -> Vector2f {
    Vector2f {
        x: f32::NAN,
        y: f32::NAN,
    }
}

// new_nan_vector3f returns a Vector3f with all components set to NaN.
pub fn new_nan_vector3f() -> Vector3f {
    Vector3f {
        x: f32::NAN,
        y: f32::NAN,
        z: f32::NAN,
    }
}

// vector2f_from_radians returns a unit vector pointing in the given direction
// specified by radians from the positive x-axis.
pub fn vector2f_from_radians(radians: f32) -> Vector2f {
    let s = radians.sin();
    let c = radians.cos();
    Vector2f { x: c, y: s }
}

// vector2f_from_polar returns a vector from the given polar coordinates.
pub fn vector2f_from_polar(angle: f32, radius: f32) -> Vector2f {
    vector2f_from_radians(angle) * radius
}

// vector_is_nan reports whether any component of a is NaN.
pub fn vector_is_nan<T: Vector>(a: T) -> bool {
    vector_is_any_of(a, |x: f32| x.is_nan())
}

pub fn vector_is_any_of<T: Vector, F: Fn(f32) -> bool>(a: T, f: F) -> bool {
    let parts = a.to_parts();
    for i in 0..T::N {
        if f(parts[i]) {
            return true;
        }
    }
    false
}

// vector_to_string returns a human-readable representation of the vector.
// The returned string is allocated with allocator, so the caller must delete it.
// Port adaptation: the Odin result string is caller-freed; the Rust String is
// owned and simply dropped.
pub fn vector_to_string<T: Vector>(a: T) -> String {
    // Odin builds this with a strings.Builder + fmt.sbprint (shortest float
    // formatting, i.e. Rust's Display for f32).
    let mut sb = String::new();

    sb.push_str("Vector{");
    let parts = a.to_parts();
    for i in 0..T::N {
        if i > 0 {
            sb.push_str(", ");
        }
        sb.push_str(&format!("{}", parts[i]));
    }
    sb.push('}');

    sb
}

// vector_equals reports whether a and b are equal within the given tolerance.
// (Odin's tolerance parameter defaults to Default_Equality_Tolerance, which
// Rust callers pass explicitly.)
pub fn vector_equals<T: Vector>(a: T, b: T, tolerance: f32) -> bool {
    for i in 0..T::N {
        let (ai, bi) = (a.to_parts()[i], b.to_parts()[i]);
        if (ai - bi).abs() >= tolerance {
            return false;
        }
    }
    true
}

// vector_is_zero reports whether a is the zero vector within the default tolerance.
pub fn vector_is_zero<T: Vector>(a: T) -> bool {
    a.length2() < Default_Equality_Tolerance
}

// vector_is_zero_with_tolerance reports whether a is the zero vector within the
// given tolerance.
// (Odin's tolerance parameter defaults to Default_Equality_Tolerance.)
pub fn vector_is_zero_with_tolerance<T: Vector>(a: T, tolerance: f32) -> bool {
    a.length2() < tolerance
}

// vector_is_unit reports whether a is a unit vector within the given tolerance.
// (Odin's tolerance parameter defaults to Default_Equality_Tolerance.)
pub fn vector_is_unit<T: Vector>(a: T, tolerance: f32) -> bool {
    (a.length() - 1.0).abs() < tolerance
}

// vector_scale_to returns a in the direction of a scaled to the given length.
// (Odin declares the return type as Vector2f, so only Vector2f instantiations
// compile there; the Rust generic returns the same vector type it is given.)
pub fn vector_scale_to<T: Vector>(a: T, length: f32) -> T {
    // linalg.normalize(a) * length — componentwise, same op order per part.
    let len = a.length();
    let parts = a.to_parts();
    let mut scaled = [0.0f32; 3];
    for i in 0..T::N {
        scaled[i] = (parts[i] / len) * length;
    }
    T::from_parts(scaled)
}

// vector_inside_radius reports whether the length of a is less than or equal to
// radius.
pub fn vector_inside_radius<T: Vector>(a: T, radius: f32) -> bool {
    a.length() <= radius
}

// vector_snapped_round snaps each component of a to the nearest multiple of the
// corresponding component in b.
pub fn vector_snapped_round<T: Vector>(a: T, b: T) -> T {
    let (a, b) = (a.to_parts(), b.to_parts());
    let mut out = [0.0f32; 3];
    for i in 0..T::N {
        out[i] = (a[i] / b[i]).round() * b[i];
    }
    T::from_parts(out)
}

// vector_snapped_floor snaps each component of a down to the nearest multiple of
// the corresponding component in b.
pub fn vector_snapped_floor<T: Vector>(a: T, b: T) -> T {
    let (a, b) = (a.to_parts(), b.to_parts());
    let mut out = [0.0f32; 3];
    for i in 0..T::N {
        out[i] = (a[i] / b[i]).floor() * b[i];
    }
    T::from_parts(out)
}

// vector_snapped_ceil snaps each component of a up to the nearest multiple of
// the corresponding component in b.
pub fn vector_snapped_ceil<T: Vector>(a: T, b: T) -> T {
    let (a, b) = (a.to_parts(), b.to_parts());
    let mut out = [0.0f32; 3];
    for i in 0..T::N {
        out[i] = (a[i] / b[i]).ceil() * b[i];
    }
    T::from_parts(out)
}

// vector2f_polar_angle returns the angle in radians of a measured from the
// positive x-axis.
pub fn vector2f_polar_angle(a: Vector2f) -> f32 {
    a.y.atan2(a.x)
}

// vector2f_polar returns the polar coordinates (radius and angle in radians) of
// a.
pub fn vector2f_polar(a: Vector2f) -> (f32, f32) {
    let radius = a.length();
    let radians = a.y.atan2(a.x);
    (radius, radians)
}

// vector2f_rotate returns a rotated by the given angle in radians.
pub fn vector2f_rotate(a: Vector2f, radians: f32) -> Vector2f {
    // Odin core:math sincos(radians) -> (s, c).
    let s = radians.sin();
    let c = radians.cos();
    Vector2f {
        x: a.x * c - a.y * s,
        y: a.x * s + a.y * c,
    }
}

// vector2f_rotate_around returns a rotated around point p by the given angle in
// radians.
pub fn vector2f_rotate_around(a: Vector2f, p: Vector2f, radians: f32) -> Vector2f {
    vector2f_rotate(a - p, radians) + p
}

// vector2f_normal returns a 90-degree counter-clockwise rotation of a (the
// perpendicular / outward normal).
pub fn vector2f_normal(a: Vector2f) -> Vector2f {
    Vector2f { x: -a.y, y: a.x }
}

// vector2f_aspect returns the aspect ratio (x / y) of a.
pub fn vector2f_aspect(a: Vector2f) -> f32 {
    a.x / a.y
}

// vector2f_get_intersection returns the intersection point of the two line
// segments. Returns ok=false if the segments do not intersect.
pub fn vector2f_get_intersection(
    v1_start: Vector2f,
    v1_end: Vector2f,
    v2_start: Vector2f,
    v2_end: Vector2f,
) -> (Vector2f, bool) {
    let x1 = v1_start.x;
    let y1 = v1_start.y;
    let x2 = v1_end.x;
    let y2 = v1_end.y;
    let x3 = v2_start.x;
    let y3 = v2_start.y;
    let x4 = v2_end.x;
    let y4 = v2_end.y;

    let denominator = (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1);
    if denominator == 0.0 {
        return (Vector2f::default(), false);
    }

    let t = ((x3 - x1) * (y4 - y3) - (y3 - y1) * (x4 - x3)) / denominator;
    let u = ((x3 - x1) * (y2 - y1) - (y3 - y1) * (x2 - x1)) / denominator;
    if t < 0.0 || t > 1.0 || u < 0.0 || u > 1.0 {
        return (Vector2f::default(), false);
    }

    (v1_start.lerp(v1_end, t), true)
}

// vector3f_rotate returns a rotated around the given axis by the specified angle
// in radians.
pub fn vector3f_rotate(a: Vector3f, radians: f32, axis: Vector3f_Axis) -> Vector3f {
    match axis {
        Vector3f_Axis::x => {
            let s = radians.sin();
            let c = radians.cos();
            Vector3f {
                x: a.x,
                y: a.y * c - a.z * s,
                z: a.y * s + a.z * c,
            }
        }
        Vector3f_Axis::y => {
            let s = radians.sin();
            let c = radians.cos();
            Vector3f {
                x: a.x * c + a.z * s,
                y: a.y,
                z: -a.x * s + a.z * c,
            }
        }
        Vector3f_Axis::z => {
            let s = radians.sin();
            let c = radians.cos();
            Vector3f {
                x: a.x * c - a.y * s,
                y: a.x * s + a.y * c,
                z: a.z,
            }
        }
    }
}

// vector3f_normal returns the surface normal of the triangle defined by vertices
// a, b, and c.
pub fn vector3f_normal(a: Vector3f, b: Vector3f, c: Vector3f) -> Vector3f {
    vector_cross3(b - a, c - a)
}

// vector_cross3 is Odin core:math/linalg's 3D cross product (a.yzx*b.zxy -
// b.yzx*a.zxy).
pub fn vector_cross3(a: Vector3f, b: Vector3f) -> Vector3f {
    Vector3f {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

// vector_cross2 is Odin core:math/linalg's 2D cross product
// (a[0]*b[1] - b[0]*a[1], i.e. the z component of the 3D cross).
pub fn vector_cross2(a: Vector2f, b: Vector2f) -> f32 {
    a.x * b.y - b.x * a.y
}

// vector3f_get_intersection returns the intersection point of the two line
// segments projected onto the xy-plane. Returns ok=false if the segments do
// not intersect.
pub fn vector3f_get_intersection(
    v1_start: Vector3f,
    v1_end: Vector3f,
    v2_start: Vector3f,
    v2_end: Vector3f,
) -> (Vector3f, bool) {
    let x1 = v1_start.x;
    let y1 = v1_start.y;
    let x2 = v1_end.x;
    let y2 = v1_end.y;
    let x3 = v2_start.x;
    let y3 = v2_start.y;
    let x4 = v2_end.x;
    let y4 = v2_end.y;

    let d1 = Vector3f {
        x: x2 - x1,
        y: y2 - y1,
        z: v1_end.z - v1_start.z,
    };
    let d2 = Vector3f {
        x: x4 - x3,
        y: y4 - y3,
        z: v2_end.z - v2_start.z,
    };

    let denominator = d1.x * d2.y - d1.y * d2.x;
    if denominator == 0.0 {
        return (Vector3f::default(), false);
    }

    let t = ((x3 - x1) * d2.y - (y3 - y1) * d2.x) / denominator;
    let u = ((x3 - x1) * d1.y - (y3 - y1) * d1.x) / denominator;
    if t < 0.0 || t > 1.0 || u < 0.0 || u > 1.0 {
        return (Vector3f::default(), false);
    }

    (v1_start.lerp(v1_end, t), true)
}

// Random_Generator is the port's stand-in for core:math/rand's default random
// generator: a self-contained xorshift64* PRNG (std-only, no external crates).
#[derive(Debug, Clone)]
pub struct Random_Generator {
    state: u64,
}

impl Default for Random_Generator {
    fn default() -> Self {
        // Seed from the wall clock; forced non-zero for xorshift64*.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        Random_Generator::from_seed((nanos ^ (nanos << 32)) | 1)
    }
}

impl Random_Generator {
    pub fn from_seed(seed: u64) -> Self {
        Random_Generator { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    // Odin core:math/rand float32: uniform in [0, 1) with a 24-bit mantissa.
    pub fn float32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16777216.0
    }

    // Odin core:math/rand float32_range: (high-low)*float32(gen) + low, with
    // the source's saturation guard against rounding up to `high`.
    pub fn float32_range(&mut self, min: f32, max: f32) -> f32 {
        let mut val = (max - min) * self.float32() + min;
        if val >= max {
            val = if min > max * (1.0 - f32::EPSILON) {
                min
            } else {
                max * (1.0 - f32::EPSILON)
            };
        }
        val
    }
}

// vector_random_direction returns a random unit vector of dimension N with
// element type E.
// Port adaptations: Odin's `$N`/`$E` generics become a `const N` generic (the
// element type is always f32 here, matching rand.float32_range), and Odin's
// default `gen := context.random_generator` becomes an explicit generator
// argument (Random_Generator::default() for an ad-hoc seeded one).
pub fn vector_random_direction<const N: usize>(gen: &mut Random_Generator) -> [f32; N] {
    let mut out = [0.0f32; N];
    for i in 0..N {
        out[i] = gen.float32_range(-1.0, 1.0);
    }
    // core:math/linalg normalize: out / length(out).
    let mut length2: f32 = 0.0;
    for i in 0..N {
        length2 += out[i] * out[i];
    }
    let len = length2.sqrt();
    for i in 0..N {
        out[i] /= len;
    }
    out
}

// vector_bezier returns a current point that belongs to the Bezier curve
// defined by the pivot points. The curve is linearly interpolated by the provided
// parameter t, which is within [0,1] range. Time complexity is O(len(points)).
pub fn vector_bezier<T: Vector>(points: &[T], t: f64) -> T {
    let n = points.len() as i64 - 1;
    let mut acc = [0.0f64; 3];
    for (i, point) in points.iter().enumerate() {
        let k = binomial(n, i as i64) as f64;
        let term = k * (1.0 - t).powf((n - i as i64) as f64) * t.powf(i as f64);
        let parts = point.to_parts();
        // acc += p * term, componentwise.
        for j in 0..T::N {
            acc[j] += parts[j] as f64 * term;
        }
    }
    let mut result = [0.0f32; 3];
    for i in 0..T::N {
        result[i] = acc[i] as f32;
    }
    T::from_parts(result)
}
