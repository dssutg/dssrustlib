//! Field-based f32/i32/u32 vector, matrix, quaternion and affine types.
//!
//! Matrices are column-major with public axis fields. Vectors are `repr(C)`
//! structs with public `x`, `y`, `z`, `w` fields.

use std::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign,
};

fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    return value;
}

fn clamp_i32(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    return value;
}

fn clamp_u32(value: u32, min: u32, max: u32) -> u32 {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    return value;
}

fn determinant3(
    a00: f32,
    a01: f32,
    a02: f32,
    a10: f32,
    a11: f32,
    a12: f32,
    a20: f32,
    a21: f32,
    a22: f32,
) -> f32 {
    return a00 * (a11 * a22 - a12 * a21) - a01 * (a10 * a22 - a12 * a20)
        + a02 * (a10 * a21 - a11 * a20);
}

/// Two-component `f32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vec2 {
    /// First component.
    pub x: f32,
    /// Second component.
    pub y: f32,
}

impl Vec2 {
    /// All zeroes.
    pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);
    /// All ones.
    pub const ONE: Vec2 = Vec2::new(1.0, 1.0);
    /// All negative ones.
    pub const NEG_ONE: Vec2 = Vec2::new(-1.0, -1.0);
    /// Unit X vector.
    pub const X: Vec2 = Vec2::new(1.0, 0.0);
    /// Unit Y vector.
    pub const Y: Vec2 = Vec2::new(0.0, 1.0);
    /// Negative unit X vector.
    pub const NEG_X: Vec2 = Vec2::new(-1.0, 0.0);
    /// Negative unit Y vector.
    pub const NEG_Y: Vec2 = Vec2::new(0.0, -1.0);
    /// Minimum finite components.
    pub const MIN: Vec2 = Vec2::new(f32::MIN, f32::MIN);
    /// Maximum finite components.
    pub const MAX: Vec2 = Vec2::new(f32::MAX, f32::MAX);
    /// Positive infinity components.
    pub const INFINITY: Vec2 = Vec2::new(f32::INFINITY, f32::INFINITY);
    /// Negative infinity components.
    pub const NEG_INFINITY: Vec2 = Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    /// NaN components.
    pub const NAN: Vec2 = Vec2::new(f32::NAN, f32::NAN);

    /// Builds a vector from `x` and `y`.
    pub const fn new(x: f32, y: f32) -> Vec2 {
        return Vec2 { x, y };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: f32) -> Vec2 {
        return Vec2 { x: v, y: v };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [f32; 2]) -> Vec2 {
        return Vec2 { x: a[0], y: a[1] };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [f32; 2] {
        return [self.x, self.y];
    }

    /// Returns a copy with `x` replaced.
    pub fn with_x(self, x: f32) -> Vec2 {
        return Vec2::new(x, self.y);
    }

    /// Returns a copy with `y` replaced.
    pub fn with_y(self, y: f32) -> Vec2 {
        return Vec2::new(self.x, y);
    }

    /// Extends this vector into a 3-vector with `z`.
    pub fn extend(self, z: f32) -> Vec3 {
        return Vec3::new(self.x, self.y, z);
    }

    /// Dot product.
    pub fn dot(self, rhs: Vec2) -> f32 {
        return self.x * rhs.x + self.y * rhs.y;
    }

    /// Squared Euclidean length.
    pub fn length_squared(self) -> f32 {
        return self.dot(self);
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        return self.length_squared().sqrt();
    }

    /// Reciprocal Euclidean length.
    pub fn length_recip(self) -> f32 {
        return 1.0 / self.length();
    }

    /// Returns a unit vector in the same direction.
    pub fn normalize(self) -> Vec2 {
        return self / self.length();
    }

    /// Returns a unit vector, or zero when the length is zero.
    pub fn normalize_or_zero(self) -> Vec2 {
        let len = self.length();
        if len > 0.0 {
            return self / len;
        }
        return Vec2::ZERO;
    }

    /// Returns a unit vector, or `None` when the length is zero.
    pub fn try_normalize(self) -> Option<Vec2> {
        let len = self.length();
        if len > 0.0 {
            return Some(self / len);
        }
        return None;
    }

    /// Distance between two points.
    pub fn distance(self, rhs: Vec2) -> f32 {
        return (rhs - self).length();
    }

    /// Squared distance between two points.
    pub fn distance_squared(self, rhs: Vec2) -> f32 {
        return (rhs - self).length_squared();
    }

    /// Linear interpolation component-wise.
    pub fn lerp(self, rhs: Vec2, s: f32) -> Vec2 {
        return self + (rhs - self) * s;
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: Vec2, max: Vec2) -> Vec2 {
        return Vec2::new(
            clamp_f32(self.x, min.x, max.x),
            clamp_f32(self.y, min.y, max.y),
        );
    }

    /// Clamps the length of this vector between `min` and `max`.
    pub fn clamp_length(self, min: f32, max: f32) -> Vec2 {
        let len = self.length();
        if len == 0.0 {
            return Vec2::ZERO;
        }
        let clamped = clamp_f32(len, min, max);
        return self * (clamped / len);
    }

    /// Clamps the length to at most `max`.
    pub fn clamp_length_max(self, max: f32) -> Vec2 {
        return self.clamp_length(0.0, max);
    }

    /// Clamps the length to at least `min`.
    pub fn clamp_length_min(self, min: f32) -> Vec2 {
        let len = self.length();
        if len == 0.0 {
            return Vec2::ZERO;
        }
        if len < min {
            return self * (min / len);
        }
        return self;
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x.min(rhs.x), self.y.min(rhs.y));
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x.max(rhs.x), self.y.max(rhs.y));
    }

    /// Smallest component.
    pub fn min_element(self) -> f32 {
        return self.x.min(self.y);
    }

    /// Largest component.
    pub fn max_element(self) -> f32 {
        return self.x.max(self.y);
    }

    /// Sum of components.
    pub fn element_sum(self) -> f32 {
        return self.x + self.y;
    }

    /// Product of components.
    pub fn element_product(self) -> f32 {
        return self.x * self.y;
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> Vec2 {
        return Vec2::new(self.x.abs(), self.y.abs());
    }

    /// Component-wise floor.
    pub fn floor(self) -> Vec2 {
        return Vec2::new(self.x.floor(), self.y.floor());
    }

    /// Component-wise round.
    pub fn round(self) -> Vec2 {
        return Vec2::new(self.x.round(), self.y.round());
    }

    /// Component-wise ceiling.
    pub fn ceil(self) -> Vec2 {
        return Vec2::new(self.x.ceil(), self.y.ceil());
    }

    /// Component-wise truncation.
    pub fn trunc(self) -> Vec2 {
        return Vec2::new(self.x.trunc(), self.y.trunc());
    }

    /// Component-wise fractional part.
    pub fn fract(self) -> Vec2 {
        return Vec2::new(self.x.fract(), self.y.fract());
    }

    /// Component-wise `powf`.
    pub fn powf(self, n: f32) -> Vec2 {
        return Vec2::new(self.x.powf(n), self.y.powf(n));
    }

    /// Component-wise square root.
    pub fn sqrt(self) -> Vec2 {
        return Vec2::new(self.x.sqrt(), self.y.sqrt());
    }

    /// Component-wise exponential.
    pub fn exp(self) -> Vec2 {
        return Vec2::new(self.x.exp(), self.y.exp());
    }

    /// Component-wise sine.
    pub fn sin(self) -> Vec2 {
        return Vec2::new(self.x.sin(), self.y.sin());
    }

    /// Component-wise cosine.
    pub fn cos(self) -> Vec2 {
        return Vec2::new(self.x.cos(), self.y.cos());
    }

    /// Component-wise tangent.
    pub fn tan(self) -> Vec2 {
        return Vec2::new(self.x.tan(), self.y.tan());
    }

    /// Component-wise reciprocal.
    pub fn recip(self) -> Vec2 {
        return Vec2::new(self.x.recip(), self.y.recip());
    }

    /// Component-wise sign.
    pub fn signum(self) -> Vec2 {
        return Vec2::new(self.x.signum(), self.y.signum());
    }

    /// Component-wise multiply-add.
    pub fn mul_add(self, a: Vec2, b: Vec2) -> Vec2 {
        return Vec2::new(self.x.mul_add(a.x, b.x), self.y.mul_add(a.y, b.y));
    }

    /// Perpendicular dot product.
    pub fn perp_dot(self, rhs: Vec2) -> f32 {
        return self.x * rhs.y - self.y * rhs.x;
    }

    /// Rotates this vector by 90 degrees counter-clockwise.
    pub fn perp(self) -> Vec2 {
        return Vec2::new(-self.y, self.x);
    }

    /// Rotates this vector by `angle` radians.
    pub fn rotate(self, angle: f32) -> Vec2 {
        let c = angle.cos();
        let s = angle.sin();
        return Vec2::new(self.x * c - self.y * s, self.x * s + self.y * c);
    }

    /// Signed angle from this vector to `rhs` in radians.
    pub fn angle_between(self, rhs: Vec2) -> f32 {
        return self.perp_dot(rhs).atan2(self.dot(rhs));
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x.is_finite() && self.y.is_finite();
    }

    /// Returns true when any component is NaN.
    pub fn is_nan(self) -> bool {
        return self.x.is_nan() || self.y.is_nan();
    }

    /// Component-wise approximate equality.
    pub fn abs_diff_eq(self, rhs: Vec2, max_abs_diff: f32) -> bool {
        return (self.x - rhs.x).abs() <= max_abs_diff && (self.y - rhs.y).abs() <= max_abs_diff;
    }

    /// Component-wise approximate inequality.
    pub fn abs_diff_ne(self, rhs: Vec2, max_abs_diff: f32) -> bool {
        return !self.abs_diff_eq(rhs, max_abs_diff);
    }
}

impl Index<usize> for Vec2 {
    type Output = f32;
    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            _ => panic!("Vec2 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for Vec2 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            _ => panic!("Vec2 index out of bounds"),
        }
    }
}

impl From<[f32; 2]> for Vec2 {
    fn from(a: [f32; 2]) -> Vec2 {
        return Vec2::new(a[0], a[1]);
    }
}

impl From<Vec2> for [f32; 2] {
    fn from(v: Vec2) -> [f32; 2] {
        return v.to_array();
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x + rhs.x, self.y + rhs.y);
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x - rhs.x, self.y - rhs.y);
    }
}

impl Mul for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x * rhs.x, self.y * rhs.y);
    }
}

impl Div for Vec2 {
    type Output = Vec2;
    fn div(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self.x / rhs.x, self.y / rhs.y);
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f32) -> Vec2 {
        return Vec2::new(self.x * rhs, self.y * rhs);
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    fn mul(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self * rhs.x, self * rhs.y);
    }
}

impl Div<f32> for Vec2 {
    type Output = Vec2;
    fn div(self, rhs: f32) -> Vec2 {
        return Vec2::new(self.x / rhs, self.y / rhs);
    }
}

impl Div<Vec2> for f32 {
    type Output = Vec2;
    fn div(self, rhs: Vec2) -> Vec2 {
        return Vec2::new(self / rhs.x, self / rhs.y);
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        return Vec2::new(-self.x, -self.y);
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Vec2) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        return;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        return;
    }
}

impl MulAssign for Vec2 {
    fn mul_assign(&mut self, rhs: Vec2) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        return;
    }
}

impl DivAssign for Vec2 {
    fn div_assign(&mut self, rhs: Vec2) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        return;
    }
}

impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        return;
    }
}

impl DivAssign<f32> for Vec2 {
    fn div_assign(&mut self, rhs: f32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        return;
    }
}

/// Three-component `f32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vec3 {
    /// First component.
    pub x: f32,
    /// Second component.
    pub y: f32,
    /// Third component.
    pub z: f32,
}

impl Vec3 {
    /// All zeroes.
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    /// All ones.
    pub const ONE: Vec3 = Vec3::new(1.0, 1.0, 1.0);
    /// All negative ones.
    pub const NEG_ONE: Vec3 = Vec3::new(-1.0, -1.0, -1.0);
    /// Unit X vector.
    pub const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    /// Unit Y vector.
    pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    /// Unit Z vector.
    pub const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);
    /// Negative unit X vector.
    pub const NEG_X: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
    /// Negative unit Y vector.
    pub const NEG_Y: Vec3 = Vec3::new(0.0, -1.0, 0.0);
    /// Negative unit Z vector.
    pub const NEG_Z: Vec3 = Vec3::new(0.0, 0.0, -1.0);
    /// Minimum finite components.
    pub const MIN: Vec3 = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
    /// Maximum finite components.
    pub const MAX: Vec3 = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    /// Positive infinity components.
    pub const INFINITY: Vec3 = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    /// Negative infinity components.
    pub const NEG_INFINITY: Vec3 =
        Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    /// NaN components.
    pub const NAN: Vec3 = Vec3::new(f32::NAN, f32::NAN, f32::NAN);

    /// Builds a vector from `x`, `y` and `z`.
    pub const fn new(x: f32, y: f32, z: f32) -> Vec3 {
        return Vec3 { x, y, z };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: f32) -> Vec3 {
        return Vec3 { x: v, y: v, z: v };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [f32; 3]) -> Vec3 {
        return Vec3 {
            x: a[0],
            y: a[1],
            z: a[2],
        };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [f32; 3] {
        return [self.x, self.y, self.z];
    }

    /// Returns a copy with `x` replaced.
    pub fn with_x(self, x: f32) -> Vec3 {
        return Vec3::new(x, self.y, self.z);
    }

    /// Returns a copy with `y` replaced.
    pub fn with_y(self, y: f32) -> Vec3 {
        return Vec3::new(self.x, y, self.z);
    }

    /// Returns a copy with `z` replaced.
    pub fn with_z(self, z: f32) -> Vec3 {
        return Vec3::new(self.x, self.y, z);
    }

    /// Extends this vector into a 4-vector with `w`.
    pub fn extend(self, w: f32) -> Vec4 {
        return Vec4::new(self.x, self.y, self.z, w);
    }

    /// Drops `z` and returns a 2-vector.
    pub fn truncate(self) -> Vec2 {
        return Vec2::new(self.x, self.y);
    }

    /// Dot product.
    pub fn dot(self, rhs: Vec3) -> f32 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z;
    }

    /// Cross product.
    pub fn cross(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        );
    }

    /// Squared Euclidean length.
    pub fn length_squared(self) -> f32 {
        return self.dot(self);
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        return self.length_squared().sqrt();
    }

    /// Reciprocal Euclidean length.
    pub fn length_recip(self) -> f32 {
        return 1.0 / self.length();
    }

    /// Returns a unit vector in the same direction.
    pub fn normalize(self) -> Vec3 {
        return self / self.length();
    }

    /// Returns a unit vector, or zero when the length is zero.
    pub fn normalize_or_zero(self) -> Vec3 {
        let len = self.length();
        if len > 0.0 {
            return self / len;
        }
        return Vec3::ZERO;
    }

    /// Returns a unit vector, or `None` when the length is zero.
    pub fn try_normalize(self) -> Option<Vec3> {
        let len = self.length();
        if len > 0.0 {
            return Some(self / len);
        }
        return None;
    }

    /// Distance between two points.
    pub fn distance(self, rhs: Vec3) -> f32 {
        return (rhs - self).length();
    }

    /// Squared distance between two points.
    pub fn distance_squared(self, rhs: Vec3) -> f32 {
        return (rhs - self).length_squared();
    }

    /// Linear interpolation component-wise.
    pub fn lerp(self, rhs: Vec3, s: f32) -> Vec3 {
        return self + (rhs - self) * s;
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: Vec3, max: Vec3) -> Vec3 {
        return Vec3::new(
            clamp_f32(self.x, min.x, max.x),
            clamp_f32(self.y, min.y, max.y),
            clamp_f32(self.z, min.z, max.z),
        );
    }

    /// Clamps the length of this vector between `min` and `max`.
    pub fn clamp_length(self, min: f32, max: f32) -> Vec3 {
        let len = self.length();
        if len == 0.0 {
            return Vec3::ZERO;
        }
        let clamped = clamp_f32(len, min, max);
        return self * (clamped / len);
    }

    /// Clamps the length to at most `max`.
    pub fn clamp_length_max(self, max: f32) -> Vec3 {
        return self.clamp_length(0.0, max);
    }

    /// Clamps the length to at least `min`.
    pub fn clamp_length_min(self, min: f32) -> Vec3 {
        let len = self.length();
        if len == 0.0 {
            return Vec3::ZERO;
        }
        if len < min {
            return self * (min / len);
        }
        return self;
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x.min(rhs.x), self.y.min(rhs.y), self.z.min(rhs.z));
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x.max(rhs.x), self.y.max(rhs.y), self.z.max(rhs.z));
    }

    /// Smallest component.
    pub fn min_element(self) -> f32 {
        return self.x.min(self.y).min(self.z);
    }

    /// Largest component.
    pub fn max_element(self) -> f32 {
        return self.x.max(self.y).max(self.z);
    }

    /// Sum of components.
    pub fn element_sum(self) -> f32 {
        return self.x + self.y + self.z;
    }

    /// Product of components.
    pub fn element_product(self) -> f32 {
        return self.x * self.y * self.z;
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> Vec3 {
        return Vec3::new(self.x.abs(), self.y.abs(), self.z.abs());
    }

    /// Component-wise floor.
    pub fn floor(self) -> Vec3 {
        return Vec3::new(self.x.floor(), self.y.floor(), self.z.floor());
    }

    /// Component-wise round.
    pub fn round(self) -> Vec3 {
        return Vec3::new(self.x.round(), self.y.round(), self.z.round());
    }

    /// Component-wise ceiling.
    pub fn ceil(self) -> Vec3 {
        return Vec3::new(self.x.ceil(), self.y.ceil(), self.z.ceil());
    }

    /// Component-wise truncation.
    pub fn trunc(self) -> Vec3 {
        return Vec3::new(self.x.trunc(), self.y.trunc(), self.z.trunc());
    }

    /// Component-wise fractional part.
    pub fn fract(self) -> Vec3 {
        return Vec3::new(self.x.fract(), self.y.fract(), self.z.fract());
    }

    /// Component-wise `powf`.
    pub fn powf(self, n: f32) -> Vec3 {
        return Vec3::new(self.x.powf(n), self.y.powf(n), self.z.powf(n));
    }

    /// Component-wise square root.
    pub fn sqrt(self) -> Vec3 {
        return Vec3::new(self.x.sqrt(), self.y.sqrt(), self.z.sqrt());
    }

    /// Component-wise exponential.
    pub fn exp(self) -> Vec3 {
        return Vec3::new(self.x.exp(), self.y.exp(), self.z.exp());
    }

    /// Component-wise sine.
    pub fn sin(self) -> Vec3 {
        return Vec3::new(self.x.sin(), self.y.sin(), self.z.sin());
    }

    /// Component-wise cosine.
    pub fn cos(self) -> Vec3 {
        return Vec3::new(self.x.cos(), self.y.cos(), self.z.cos());
    }

    /// Component-wise tangent.
    pub fn tan(self) -> Vec3 {
        return Vec3::new(self.x.tan(), self.y.tan(), self.z.tan());
    }

    /// Component-wise reciprocal.
    pub fn recip(self) -> Vec3 {
        return Vec3::new(self.x.recip(), self.y.recip(), self.z.recip());
    }

    /// Component-wise sign.
    pub fn signum(self) -> Vec3 {
        return Vec3::new(self.x.signum(), self.y.signum(), self.z.signum());
    }

    /// Component-wise multiply-add.
    pub fn mul_add(self, a: Vec3, b: Vec3) -> Vec3 {
        return Vec3::new(
            self.x.mul_add(a.x, b.x),
            self.y.mul_add(a.y, b.y),
            self.z.mul_add(a.z, b.z),
        );
    }

    /// Angle between two vectors in radians.
    pub fn angle_between(self, rhs: Vec3) -> f32 {
        let denominator = self.length() * rhs.length();
        if denominator == 0.0 {
            return 0.0;
        }
        return clamp_f32(self.dot(rhs) / denominator, -1.0, 1.0).acos();
    }

    /// Returns any unit vector orthogonal to this vector.
    pub fn any_orthogonal_vector(self) -> Vec3 {
        let ax = self.x.abs();
        let ay = self.y.abs();
        let az = self.z.abs();
        if ax <= ay && ax <= az {
            return Vec3::new(0.0, -self.z, self.y).normalize_or_zero();
        }
        if ay <= az {
            return Vec3::new(-self.z, 0.0, self.x).normalize_or_zero();
        }
        return Vec3::new(-self.y, self.x, 0.0).normalize_or_zero();
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x.is_finite() && self.y.is_finite() && self.z.is_finite();
    }

    /// Returns true when any component is NaN.
    pub fn is_nan(self) -> bool {
        return self.x.is_nan() || self.y.is_nan() || self.z.is_nan();
    }

    /// Component-wise approximate equality.
    pub fn abs_diff_eq(self, rhs: Vec3, max_abs_diff: f32) -> bool {
        return (self.x - rhs.x).abs() <= max_abs_diff
            && (self.y - rhs.y).abs() <= max_abs_diff
            && (self.z - rhs.z).abs() <= max_abs_diff;
    }

    /// Component-wise approximate inequality.
    pub fn abs_diff_ne(self, rhs: Vec3, max_abs_diff: f32) -> bool {
        return !self.abs_diff_eq(rhs, max_abs_diff);
    }
}

impl Index<usize> for Vec3 {
    type Output = f32;
    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            2 => return &self.z,
            _ => panic!("Vec3 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            2 => return &mut self.z,
            _ => panic!("Vec3 index out of bounds"),
        }
    }
}

impl From<[f32; 3]> for Vec3 {
    fn from(a: [f32; 3]) -> Vec3 {
        return Vec3::new(a[0], a[1], a[2]);
    }
}

impl From<Vec3> for [f32; 3] {
    fn from(v: Vec3) -> [f32; 3] {
        return v.to_array();
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z);
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z);
    }
}

impl Mul for Vec3 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z);
    }
}

impl Div for Vec3 {
    type Output = Vec3;
    fn div(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z);
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, rhs: f32) -> Vec3 {
        return Vec3::new(self.x * rhs, self.y * rhs, self.z * rhs);
    }
}

impl Mul<Vec3> for f32 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self * rhs.x, self * rhs.y, self * rhs.z);
    }
}

impl Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, rhs: f32) -> Vec3 {
        return Vec3::new(self.x / rhs, self.y / rhs, self.z / rhs);
    }
}

impl Div<Vec3> for f32 {
    type Output = Vec3;
    fn div(self, rhs: Vec3) -> Vec3 {
        return Vec3::new(self / rhs.x, self / rhs.y, self / rhs.z);
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        return Vec3::new(-self.x, -self.y, -self.z);
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Vec3) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        self.z = self.z + rhs.z;
        return;
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, rhs: Vec3) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        self.z = self.z - rhs.z;
        return;
    }
}

impl MulAssign for Vec3 {
    fn mul_assign(&mut self, rhs: Vec3) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        self.z = self.z * rhs.z;
        return;
    }
}

impl DivAssign for Vec3 {
    fn div_assign(&mut self, rhs: Vec3) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        self.z = self.z / rhs.z;
        return;
    }
}

impl MulAssign<f32> for Vec3 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        self.z = self.z * rhs;
        return;
    }
}

impl DivAssign<f32> for Vec3 {
    fn div_assign(&mut self, rhs: f32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        self.z = self.z / rhs;
        return;
    }
}

/// Four-component `f32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vec4 {
    /// First component.
    pub x: f32,
    /// Second component.
    pub y: f32,
    /// Third component.
    pub z: f32,
    /// Fourth component.
    pub w: f32,
}

impl Vec4 {
    /// All zeroes.
    pub const ZERO: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.0);
    /// All ones.
    pub const ONE: Vec4 = Vec4::new(1.0, 1.0, 1.0, 1.0);
    /// All negative ones.
    pub const NEG_ONE: Vec4 = Vec4::new(-1.0, -1.0, -1.0, -1.0);
    /// Unit X vector.
    pub const X: Vec4 = Vec4::new(1.0, 0.0, 0.0, 0.0);
    /// Unit Y vector.
    pub const Y: Vec4 = Vec4::new(0.0, 1.0, 0.0, 0.0);
    /// Unit Z vector.
    pub const Z: Vec4 = Vec4::new(0.0, 0.0, 1.0, 0.0);
    /// Unit W vector.
    pub const W: Vec4 = Vec4::new(0.0, 0.0, 0.0, 1.0);
    /// Negative unit X vector.
    pub const NEG_X: Vec4 = Vec4::new(-1.0, 0.0, 0.0, 0.0);
    /// Negative unit Y vector.
    pub const NEG_Y: Vec4 = Vec4::new(0.0, -1.0, 0.0, 0.0);
    /// Negative unit Z vector.
    pub const NEG_Z: Vec4 = Vec4::new(0.0, 0.0, -1.0, 0.0);
    /// Negative unit W vector.
    pub const NEG_W: Vec4 = Vec4::new(0.0, 0.0, 0.0, -1.0);
    /// Minimum finite components.
    pub const MIN: Vec4 = Vec4::new(f32::MIN, f32::MIN, f32::MIN, f32::MIN);
    /// Maximum finite components.
    pub const MAX: Vec4 = Vec4::new(f32::MAX, f32::MAX, f32::MAX, f32::MAX);
    /// Positive infinity components.
    pub const INFINITY: Vec4 =
        Vec4::new(f32::INFINITY, f32::INFINITY, f32::INFINITY, f32::INFINITY);
    /// Negative infinity components.
    pub const NEG_INFINITY: Vec4 = Vec4::new(
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    /// NaN components.
    pub const NAN: Vec4 = Vec4::new(f32::NAN, f32::NAN, f32::NAN, f32::NAN);

    /// Builds a vector from `x`, `y`, `z` and `w`.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Vec4 {
        return Vec4 { x, y, z, w };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: f32) -> Vec4 {
        return Vec4 {
            x: v,
            y: v,
            z: v,
            w: v,
        };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [f32; 4]) -> Vec4 {
        return Vec4 {
            x: a[0],
            y: a[1],
            z: a[2],
            w: a[3],
        };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [f32; 4] {
        return [self.x, self.y, self.z, self.w];
    }

    /// Returns a copy with `x` replaced.
    pub fn with_x(self, x: f32) -> Vec4 {
        return Vec4::new(x, self.y, self.z, self.w);
    }

    /// Returns a copy with `y` replaced.
    pub fn with_y(self, y: f32) -> Vec4 {
        return Vec4::new(self.x, y, self.z, self.w);
    }

    /// Returns a copy with `z` replaced.
    pub fn with_z(self, z: f32) -> Vec4 {
        return Vec4::new(self.x, self.y, z, self.w);
    }

    /// Returns a copy with `w` replaced.
    pub fn with_w(self, w: f32) -> Vec4 {
        return Vec4::new(self.x, self.y, self.z, w);
    }

    /// Drops `w` and returns a 3-vector.
    pub fn truncate(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.z);
    }

    /// Dot product.
    pub fn dot(self, rhs: Vec4) -> f32 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w;
    }

    /// Squared Euclidean length.
    pub fn length_squared(self) -> f32 {
        return self.dot(self);
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        return self.length_squared().sqrt();
    }

    /// Reciprocal Euclidean length.
    pub fn length_recip(self) -> f32 {
        return 1.0 / self.length();
    }

    /// Returns a unit vector in the same direction.
    pub fn normalize(self) -> Vec4 {
        return self / self.length();
    }

    /// Returns a unit vector, or zero when the length is zero.
    pub fn normalize_or_zero(self) -> Vec4 {
        let len = self.length();
        if len > 0.0 {
            return self / len;
        }
        return Vec4::ZERO;
    }

    /// Returns a unit vector, or `None` when the length is zero.
    pub fn try_normalize(self) -> Option<Vec4> {
        let len = self.length();
        if len > 0.0 {
            return Some(self / len);
        }
        return None;
    }

    /// Distance between two points.
    pub fn distance(self, rhs: Vec4) -> f32 {
        return (rhs - self).length();
    }

    /// Squared distance between two points.
    pub fn distance_squared(self, rhs: Vec4) -> f32 {
        return (rhs - self).length_squared();
    }

    /// Linear interpolation component-wise.
    pub fn lerp(self, rhs: Vec4, s: f32) -> Vec4 {
        return self + (rhs - self) * s;
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: Vec4, max: Vec4) -> Vec4 {
        return Vec4::new(
            clamp_f32(self.x, min.x, max.x),
            clamp_f32(self.y, min.y, max.y),
            clamp_f32(self.z, min.z, max.z),
            clamp_f32(self.w, min.w, max.w),
        );
    }

    /// Clamps the length of this vector between `min` and `max`.
    pub fn clamp_length(self, min: f32, max: f32) -> Vec4 {
        let len = self.length();
        if len == 0.0 {
            return Vec4::ZERO;
        }
        let clamped = clamp_f32(len, min, max);
        return self * (clamped / len);
    }

    /// Clamps the length to at most `max`.
    pub fn clamp_length_max(self, max: f32) -> Vec4 {
        return self.clamp_length(0.0, max);
    }

    /// Clamps the length to at least `min`.
    pub fn clamp_length_min(self, min: f32) -> Vec4 {
        let len = self.length();
        if len == 0.0 {
            return Vec4::ZERO;
        }
        if len < min {
            return self * (min / len);
        }
        return self;
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x.min(rhs.x),
            self.y.min(rhs.y),
            self.z.min(rhs.z),
            self.w.min(rhs.w),
        );
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x.max(rhs.x),
            self.y.max(rhs.y),
            self.z.max(rhs.z),
            self.w.max(rhs.w),
        );
    }

    /// Smallest component.
    pub fn min_element(self) -> f32 {
        return self.x.min(self.y).min(self.z).min(self.w);
    }

    /// Largest component.
    pub fn max_element(self) -> f32 {
        return self.x.max(self.y).max(self.z).max(self.w);
    }

    /// Sum of components.
    pub fn element_sum(self) -> f32 {
        return self.x + self.y + self.z + self.w;
    }

    /// Product of components.
    pub fn element_product(self) -> f32 {
        return self.x * self.y * self.z * self.w;
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> Vec4 {
        return Vec4::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs());
    }

    /// Component-wise floor.
    pub fn floor(self) -> Vec4 {
        return Vec4::new(
            self.x.floor(),
            self.y.floor(),
            self.z.floor(),
            self.w.floor(),
        );
    }

    /// Component-wise round.
    pub fn round(self) -> Vec4 {
        return Vec4::new(
            self.x.round(),
            self.y.round(),
            self.z.round(),
            self.w.round(),
        );
    }

    /// Component-wise ceiling.
    pub fn ceil(self) -> Vec4 {
        return Vec4::new(self.x.ceil(), self.y.ceil(), self.z.ceil(), self.w.ceil());
    }

    /// Component-wise truncation.
    pub fn trunc(self) -> Vec4 {
        return Vec4::new(
            self.x.trunc(),
            self.y.trunc(),
            self.z.trunc(),
            self.w.trunc(),
        );
    }

    /// Component-wise fractional part.
    pub fn fract(self) -> Vec4 {
        return Vec4::new(
            self.x.fract(),
            self.y.fract(),
            self.z.fract(),
            self.w.fract(),
        );
    }

    /// Component-wise `powf`.
    pub fn powf(self, n: f32) -> Vec4 {
        return Vec4::new(
            self.x.powf(n),
            self.y.powf(n),
            self.z.powf(n),
            self.w.powf(n),
        );
    }

    /// Component-wise square root.
    pub fn sqrt(self) -> Vec4 {
        return Vec4::new(self.x.sqrt(), self.y.sqrt(), self.z.sqrt(), self.w.sqrt());
    }

    /// Component-wise exponential.
    pub fn exp(self) -> Vec4 {
        return Vec4::new(self.x.exp(), self.y.exp(), self.z.exp(), self.w.exp());
    }

    /// Component-wise sine.
    pub fn sin(self) -> Vec4 {
        return Vec4::new(self.x.sin(), self.y.sin(), self.z.sin(), self.w.sin());
    }

    /// Component-wise cosine.
    pub fn cos(self) -> Vec4 {
        return Vec4::new(self.x.cos(), self.y.cos(), self.z.cos(), self.w.cos());
    }

    /// Component-wise tangent.
    pub fn tan(self) -> Vec4 {
        return Vec4::new(self.x.tan(), self.y.tan(), self.z.tan(), self.w.tan());
    }

    /// Component-wise reciprocal.
    pub fn recip(self) -> Vec4 {
        return Vec4::new(
            self.x.recip(),
            self.y.recip(),
            self.z.recip(),
            self.w.recip(),
        );
    }

    /// Component-wise sign.
    pub fn signum(self) -> Vec4 {
        return Vec4::new(
            self.x.signum(),
            self.y.signum(),
            self.z.signum(),
            self.w.signum(),
        );
    }

    /// Component-wise multiply-add.
    pub fn mul_add(self, a: Vec4, b: Vec4) -> Vec4 {
        return Vec4::new(
            self.x.mul_add(a.x, b.x),
            self.y.mul_add(a.y, b.y),
            self.z.mul_add(a.z, b.z),
            self.w.mul_add(a.w, b.w),
        );
    }

    /// Angle between two vectors in radians.
    pub fn angle_between(self, rhs: Vec4) -> f32 {
        let denominator = self.length() * rhs.length();
        if denominator == 0.0 {
            return 0.0;
        }
        return clamp_f32(self.dot(rhs) / denominator, -1.0, 1.0).acos();
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x.is_finite()
            && self.y.is_finite()
            && self.z.is_finite()
            && self.w.is_finite();
    }

    /// Returns true when any component is NaN.
    pub fn is_nan(self) -> bool {
        return self.x.is_nan() || self.y.is_nan() || self.z.is_nan() || self.w.is_nan();
    }

    /// Component-wise approximate equality.
    pub fn abs_diff_eq(self, rhs: Vec4, max_abs_diff: f32) -> bool {
        return (self.x - rhs.x).abs() <= max_abs_diff
            && (self.y - rhs.y).abs() <= max_abs_diff
            && (self.z - rhs.z).abs() <= max_abs_diff
            && (self.w - rhs.w).abs() <= max_abs_diff;
    }

    /// Component-wise approximate inequality.
    pub fn abs_diff_ne(self, rhs: Vec4, max_abs_diff: f32) -> bool {
        return !self.abs_diff_eq(rhs, max_abs_diff);
    }
}

impl Index<usize> for Vec4 {
    type Output = f32;
    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            2 => return &self.z,
            3 => return &self.w,
            _ => panic!("Vec4 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for Vec4 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            2 => return &mut self.z,
            3 => return &mut self.w,
            _ => panic!("Vec4 index out of bounds"),
        }
    }
}

impl From<[f32; 4]> for Vec4 {
    fn from(a: [f32; 4]) -> Vec4 {
        return Vec4::new(a[0], a[1], a[2], a[3]);
    }
}

impl From<Vec4> for [f32; 4] {
    fn from(v: Vec4) -> [f32; 4] {
        return v.to_array();
    }
}

impl Add for Vec4 {
    type Output = Vec4;
    fn add(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        );
    }
}

impl Sub for Vec4 {
    type Output = Vec4;
    fn sub(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        );
    }
}

impl Mul for Vec4 {
    type Output = Vec4;
    fn mul(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x * rhs.x,
            self.y * rhs.y,
            self.z * rhs.z,
            self.w * rhs.w,
        );
    }
}

impl Div for Vec4 {
    type Output = Vec4;
    fn div(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(
            self.x / rhs.x,
            self.y / rhs.y,
            self.z / rhs.z,
            self.w / rhs.w,
        );
    }
}

impl Mul<f32> for Vec4 {
    type Output = Vec4;
    fn mul(self, rhs: f32) -> Vec4 {
        return Vec4::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs);
    }
}

impl Mul<Vec4> for f32 {
    type Output = Vec4;
    fn mul(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(self * rhs.x, self * rhs.y, self * rhs.z, self * rhs.w);
    }
}

impl Div<f32> for Vec4 {
    type Output = Vec4;
    fn div(self, rhs: f32) -> Vec4 {
        return Vec4::new(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs);
    }
}

impl Div<Vec4> for f32 {
    type Output = Vec4;
    fn div(self, rhs: Vec4) -> Vec4 {
        return Vec4::new(self / rhs.x, self / rhs.y, self / rhs.z, self / rhs.w);
    }
}

impl Neg for Vec4 {
    type Output = Vec4;
    fn neg(self) -> Vec4 {
        return Vec4::new(-self.x, -self.y, -self.z, -self.w);
    }
}

impl AddAssign for Vec4 {
    fn add_assign(&mut self, rhs: Vec4) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        self.z = self.z + rhs.z;
        self.w = self.w + rhs.w;
        return;
    }
}

impl SubAssign for Vec4 {
    fn sub_assign(&mut self, rhs: Vec4) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        self.z = self.z - rhs.z;
        self.w = self.w - rhs.w;
        return;
    }
}

impl MulAssign for Vec4 {
    fn mul_assign(&mut self, rhs: Vec4) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        self.z = self.z * rhs.z;
        self.w = self.w * rhs.w;
        return;
    }
}

impl DivAssign for Vec4 {
    fn div_assign(&mut self, rhs: Vec4) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        self.z = self.z / rhs.z;
        self.w = self.w / rhs.w;
        return;
    }
}

impl MulAssign<f32> for Vec4 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        self.z = self.z * rhs;
        self.w = self.w * rhs;
        return;
    }
}

impl DivAssign<f32> for Vec4 {
    fn div_assign(&mut self, rhs: f32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        self.z = self.z / rhs;
        self.w = self.w / rhs;
        return;
    }
}

/// Two-component `i32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IVec2 {
    /// First component.
    pub x: i32,
    /// Second component.
    pub y: i32,
}

impl IVec2 {
    /// All zeroes.
    pub const ZERO: IVec2 = IVec2::new(0, 0);
    /// All ones.
    pub const ONE: IVec2 = IVec2::new(1, 1);
    /// All negative ones.
    pub const NEG_ONE: IVec2 = IVec2::new(-1, -1);
    /// Unit X vector.
    pub const X: IVec2 = IVec2::new(1, 0);
    /// Unit Y vector.
    pub const Y: IVec2 = IVec2::new(0, 1);
    /// Negative unit X vector.
    pub const NEG_X: IVec2 = IVec2::new(-1, 0);
    /// Negative unit Y vector.
    pub const NEG_Y: IVec2 = IVec2::new(0, -1);
    /// Minimum component values.
    pub const MIN: IVec2 = IVec2::new(i32::MIN, i32::MIN);
    /// Maximum component values.
    pub const MAX: IVec2 = IVec2::new(i32::MAX, i32::MAX);

    /// Builds a vector from `x` and `y`.
    pub const fn new(x: i32, y: i32) -> IVec2 {
        return IVec2 { x, y };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: i32) -> IVec2 {
        return IVec2 { x: v, y: v };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [i32; 2]) -> IVec2 {
        return IVec2 { x: a[0], y: a[1] };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [i32; 2] {
        return [self.x, self.y];
    }

    /// Converts each component to `f32`.
    pub fn as_vec2(self) -> Vec2 {
        return Vec2::new(self.x as f32, self.y as f32);
    }

    /// Converts each component to `u32`.
    pub fn as_uvec2(self) -> UVec2 {
        return UVec2::new(self.x as u32, self.y as u32);
    }

    /// Dot product.
    pub fn dot(self, rhs: IVec2) -> i32 {
        return self.x * rhs.x + self.y * rhs.y;
    }

    /// Squared length.
    pub fn length_squared(self) -> i32 {
        return self.x * self.x + self.y * self.y;
    }

    /// Extends this vector into a 3-vector with `z`.
    pub fn extend(self, z: i32) -> IVec3 {
        return IVec3::new(self.x, self.y, z);
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x.min(rhs.x), self.y.min(rhs.y));
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x.max(rhs.x), self.y.max(rhs.y));
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: IVec2, max: IVec2) -> IVec2 {
        return IVec2::new(
            clamp_i32(self.x, min.x, max.x),
            clamp_i32(self.y, min.y, max.y),
        );
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> IVec2 {
        return IVec2::new(self.x.abs(), self.y.abs());
    }

    /// Sum of components.
    pub fn element_sum(self) -> i32 {
        return self.x + self.y;
    }

    /// Product of components.
    pub fn element_product(self) -> i32 {
        return self.x * self.y;
    }
}

impl Index<usize> for IVec2 {
    type Output = i32;
    fn index(&self, index: usize) -> &i32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            _ => panic!("IVec2 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for IVec2 {
    fn index_mut(&mut self, index: usize) -> &mut i32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            _ => panic!("IVec2 index out of bounds"),
        }
    }
}

impl From<[i32; 2]> for IVec2 {
    fn from(a: [i32; 2]) -> IVec2 {
        return IVec2::new(a[0], a[1]);
    }
}

impl From<IVec2> for [i32; 2] {
    fn from(v: IVec2) -> [i32; 2] {
        return v.to_array();
    }
}

impl Add for IVec2 {
    type Output = IVec2;
    fn add(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x + rhs.x, self.y + rhs.y);
    }
}

impl Sub for IVec2 {
    type Output = IVec2;
    fn sub(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x - rhs.x, self.y - rhs.y);
    }
}

impl Mul for IVec2 {
    type Output = IVec2;
    fn mul(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x * rhs.x, self.y * rhs.y);
    }
}

impl Div for IVec2 {
    type Output = IVec2;
    fn div(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self.x / rhs.x, self.y / rhs.y);
    }
}

impl Mul<i32> for IVec2 {
    type Output = IVec2;
    fn mul(self, rhs: i32) -> IVec2 {
        return IVec2::new(self.x * rhs, self.y * rhs);
    }
}

impl Mul<IVec2> for i32 {
    type Output = IVec2;
    fn mul(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self * rhs.x, self * rhs.y);
    }
}

impl Div<i32> for IVec2 {
    type Output = IVec2;
    fn div(self, rhs: i32) -> IVec2 {
        return IVec2::new(self.x / rhs, self.y / rhs);
    }
}

impl Div<IVec2> for i32 {
    type Output = IVec2;
    fn div(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self / rhs.x, self / rhs.y);
    }
}

impl Add<i32> for IVec2 {
    type Output = IVec2;
    fn add(self, rhs: i32) -> IVec2 {
        return IVec2::new(self.x + rhs, self.y + rhs);
    }
}

impl Add<IVec2> for i32 {
    type Output = IVec2;
    fn add(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self + rhs.x, self + rhs.y);
    }
}

impl Sub<i32> for IVec2 {
    type Output = IVec2;
    fn sub(self, rhs: i32) -> IVec2 {
        return IVec2::new(self.x - rhs, self.y - rhs);
    }
}

impl Sub<IVec2> for i32 {
    type Output = IVec2;
    fn sub(self, rhs: IVec2) -> IVec2 {
        return IVec2::new(self - rhs.x, self - rhs.y);
    }
}

impl Neg for IVec2 {
    type Output = IVec2;
    fn neg(self) -> IVec2 {
        return IVec2::new(-self.x, -self.y);
    }
}

impl AddAssign for IVec2 {
    fn add_assign(&mut self, rhs: IVec2) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        return;
    }
}

impl SubAssign for IVec2 {
    fn sub_assign(&mut self, rhs: IVec2) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        return;
    }
}

impl MulAssign for IVec2 {
    fn mul_assign(&mut self, rhs: IVec2) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        return;
    }
}

impl DivAssign for IVec2 {
    fn div_assign(&mut self, rhs: IVec2) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        return;
    }
}

impl AddAssign<i32> for IVec2 {
    fn add_assign(&mut self, rhs: i32) {
        self.x = self.x + rhs;
        self.y = self.y + rhs;
        return;
    }
}

impl SubAssign<i32> for IVec2 {
    fn sub_assign(&mut self, rhs: i32) {
        self.x = self.x - rhs;
        self.y = self.y - rhs;
        return;
    }
}

impl MulAssign<i32> for IVec2 {
    fn mul_assign(&mut self, rhs: i32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        return;
    }
}

impl DivAssign<i32> for IVec2 {
    fn div_assign(&mut self, rhs: i32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        return;
    }
}

/// Three-component `i32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IVec3 {
    /// First component.
    pub x: i32,
    /// Second component.
    pub y: i32,
    /// Third component.
    pub z: i32,
}

impl IVec3 {
    /// All zeroes.
    pub const ZERO: IVec3 = IVec3::new(0, 0, 0);
    /// All ones.
    pub const ONE: IVec3 = IVec3::new(1, 1, 1);
    /// All negative ones.
    pub const NEG_ONE: IVec3 = IVec3::new(-1, -1, -1);
    /// Unit X vector.
    pub const X: IVec3 = IVec3::new(1, 0, 0);
    /// Unit Y vector.
    pub const Y: IVec3 = IVec3::new(0, 1, 0);
    /// Unit Z vector.
    pub const Z: IVec3 = IVec3::new(0, 0, 1);
    /// Negative unit X vector.
    pub const NEG_X: IVec3 = IVec3::new(-1, 0, 0);
    /// Negative unit Y vector.
    pub const NEG_Y: IVec3 = IVec3::new(0, -1, 0);
    /// Negative unit Z vector.
    pub const NEG_Z: IVec3 = IVec3::new(0, 0, -1);
    /// Minimum component values.
    pub const MIN: IVec3 = IVec3::new(i32::MIN, i32::MIN, i32::MIN);
    /// Maximum component values.
    pub const MAX: IVec3 = IVec3::new(i32::MAX, i32::MAX, i32::MAX);

    /// Builds a vector from `x`, `y` and `z`.
    pub const fn new(x: i32, y: i32, z: i32) -> IVec3 {
        return IVec3 { x, y, z };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: i32) -> IVec3 {
        return IVec3 { x: v, y: v, z: v };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [i32; 3]) -> IVec3 {
        return IVec3 {
            x: a[0],
            y: a[1],
            z: a[2],
        };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [i32; 3] {
        return [self.x, self.y, self.z];
    }

    /// Converts each component to `f32`.
    pub fn as_vec3(self) -> Vec3 {
        return Vec3::new(self.x as f32, self.y as f32, self.z as f32);
    }

    /// Drops `z` and returns a 2-vector.
    pub fn truncate(self) -> IVec2 {
        return IVec2::new(self.x, self.y);
    }

    /// Dot product.
    pub fn dot(self, rhs: IVec3) -> i32 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z;
    }

    /// Squared length.
    pub fn length_squared(self) -> i32 {
        return self.x * self.x + self.y * self.y + self.z * self.z;
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x.min(rhs.x), self.y.min(rhs.y), self.z.min(rhs.z));
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x.max(rhs.x), self.y.max(rhs.y), self.z.max(rhs.z));
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: IVec3, max: IVec3) -> IVec3 {
        return IVec3::new(
            clamp_i32(self.x, min.x, max.x),
            clamp_i32(self.y, min.y, max.y),
            clamp_i32(self.z, min.z, max.z),
        );
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> IVec3 {
        return IVec3::new(self.x.abs(), self.y.abs(), self.z.abs());
    }

    /// Sum of components.
    pub fn element_sum(self) -> i32 {
        return self.x + self.y + self.z;
    }

    /// Product of components.
    pub fn element_product(self) -> i32 {
        return self.x * self.y * self.z;
    }
}

impl Index<usize> for IVec3 {
    type Output = i32;
    fn index(&self, index: usize) -> &i32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            2 => return &self.z,
            _ => panic!("IVec3 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for IVec3 {
    fn index_mut(&mut self, index: usize) -> &mut i32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            2 => return &mut self.z,
            _ => panic!("IVec3 index out of bounds"),
        }
    }
}

impl From<[i32; 3]> for IVec3 {
    fn from(a: [i32; 3]) -> IVec3 {
        return IVec3::new(a[0], a[1], a[2]);
    }
}

impl From<IVec3> for [i32; 3] {
    fn from(v: IVec3) -> [i32; 3] {
        return v.to_array();
    }
}

impl Add for IVec3 {
    type Output = IVec3;
    fn add(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z);
    }
}

impl Sub for IVec3 {
    type Output = IVec3;
    fn sub(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z);
    }
}

impl Mul for IVec3 {
    type Output = IVec3;
    fn mul(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z);
    }
}

impl Div for IVec3 {
    type Output = IVec3;
    fn div(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z);
    }
}

impl Mul<i32> for IVec3 {
    type Output = IVec3;
    fn mul(self, rhs: i32) -> IVec3 {
        return IVec3::new(self.x * rhs, self.y * rhs, self.z * rhs);
    }
}

impl Mul<IVec3> for i32 {
    type Output = IVec3;
    fn mul(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self * rhs.x, self * rhs.y, self * rhs.z);
    }
}

impl Div<i32> for IVec3 {
    type Output = IVec3;
    fn div(self, rhs: i32) -> IVec3 {
        return IVec3::new(self.x / rhs, self.y / rhs, self.z / rhs);
    }
}

impl Div<IVec3> for i32 {
    type Output = IVec3;
    fn div(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self / rhs.x, self / rhs.y, self / rhs.z);
    }
}

impl Add<i32> for IVec3 {
    type Output = IVec3;
    fn add(self, rhs: i32) -> IVec3 {
        return IVec3::new(self.x + rhs, self.y + rhs, self.z + rhs);
    }
}

impl Add<IVec3> for i32 {
    type Output = IVec3;
    fn add(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self + rhs.x, self + rhs.y, self + rhs.z);
    }
}

impl Sub<i32> for IVec3 {
    type Output = IVec3;
    fn sub(self, rhs: i32) -> IVec3 {
        return IVec3::new(self.x - rhs, self.y - rhs, self.z - rhs);
    }
}

impl Sub<IVec3> for i32 {
    type Output = IVec3;
    fn sub(self, rhs: IVec3) -> IVec3 {
        return IVec3::new(self - rhs.x, self - rhs.y, self - rhs.z);
    }
}

impl Neg for IVec3 {
    type Output = IVec3;
    fn neg(self) -> IVec3 {
        return IVec3::new(-self.x, -self.y, -self.z);
    }
}

impl AddAssign for IVec3 {
    fn add_assign(&mut self, rhs: IVec3) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        self.z = self.z + rhs.z;
        return;
    }
}

impl SubAssign for IVec3 {
    fn sub_assign(&mut self, rhs: IVec3) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        self.z = self.z - rhs.z;
        return;
    }
}

impl MulAssign for IVec3 {
    fn mul_assign(&mut self, rhs: IVec3) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        self.z = self.z * rhs.z;
        return;
    }
}

impl DivAssign for IVec3 {
    fn div_assign(&mut self, rhs: IVec3) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        self.z = self.z / rhs.z;
        return;
    }
}

impl AddAssign<i32> for IVec3 {
    fn add_assign(&mut self, rhs: i32) {
        self.x = self.x + rhs;
        self.y = self.y + rhs;
        self.z = self.z + rhs;
        return;
    }
}

impl SubAssign<i32> for IVec3 {
    fn sub_assign(&mut self, rhs: i32) {
        self.x = self.x - rhs;
        self.y = self.y - rhs;
        self.z = self.z - rhs;
        return;
    }
}

impl MulAssign<i32> for IVec3 {
    fn mul_assign(&mut self, rhs: i32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        self.z = self.z * rhs;
        return;
    }
}

impl DivAssign<i32> for IVec3 {
    fn div_assign(&mut self, rhs: i32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        self.z = self.z / rhs;
        return;
    }
}

/// Two-component `u32` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct UVec2 {
    /// First component.
    pub x: u32,
    /// Second component.
    pub y: u32,
}

impl UVec2 {
    /// All zeroes.
    pub const ZERO: UVec2 = UVec2::new(0, 0);
    /// All ones.
    pub const ONE: UVec2 = UVec2::new(1, 1);
    /// Unit X vector.
    pub const X: UVec2 = UVec2::new(1, 0);
    /// Unit Y vector.
    pub const Y: UVec2 = UVec2::new(0, 1);
    /// Minimum component values.
    pub const MIN: UVec2 = UVec2::new(u32::MIN, u32::MIN);
    /// Maximum component values.
    pub const MAX: UVec2 = UVec2::new(u32::MAX, u32::MAX);

    /// Builds a vector from `x` and `y`.
    pub const fn new(x: u32, y: u32) -> UVec2 {
        return UVec2 { x, y };
    }

    /// Builds a vector with all components set to `v`.
    pub const fn splat(v: u32) -> UVec2 {
        return UVec2 { x: v, y: v };
    }

    /// Builds a vector from an array.
    pub const fn from_array(a: [u32; 2]) -> UVec2 {
        return UVec2 { x: a[0], y: a[1] };
    }

    /// Returns the components as an array.
    pub fn to_array(self) -> [u32; 2] {
        return [self.x, self.y];
    }

    /// Converts each component to `f32`.
    pub fn as_vec2(self) -> Vec2 {
        return Vec2::new(self.x as f32, self.y as f32);
    }

    /// Converts each component to `i32`.
    pub fn as_ivec2(self) -> IVec2 {
        return IVec2::new(self.x as i32, self.y as i32);
    }

    /// Dot product.
    pub fn dot(self, rhs: UVec2) -> u32 {
        return self.x * rhs.x + self.y * rhs.y;
    }

    /// Squared length.
    pub fn length_squared(self) -> u32 {
        return self.x * self.x + self.y * self.y;
    }

    /// Component-wise minimum.
    pub fn min(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x.min(rhs.x), self.y.min(rhs.y));
    }

    /// Component-wise maximum.
    pub fn max(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x.max(rhs.x), self.y.max(rhs.y));
    }

    /// Component-wise clamp.
    pub fn clamp(self, min: UVec2, max: UVec2) -> UVec2 {
        return UVec2::new(
            clamp_u32(self.x, min.x, max.x),
            clamp_u32(self.y, min.y, max.y),
        );
    }

    /// Sum of components.
    pub fn element_sum(self) -> u32 {
        return self.x + self.y;
    }

    /// Product of components.
    pub fn element_product(self) -> u32 {
        return self.x * self.y;
    }
}

impl Index<usize> for UVec2 {
    type Output = u32;
    fn index(&self, index: usize) -> &u32 {
        match index {
            0 => return &self.x,
            1 => return &self.y,
            _ => panic!("UVec2 index out of bounds"),
        }
    }
}

impl IndexMut<usize> for UVec2 {
    fn index_mut(&mut self, index: usize) -> &mut u32 {
        match index {
            0 => return &mut self.x,
            1 => return &mut self.y,
            _ => panic!("UVec2 index out of bounds"),
        }
    }
}

impl From<[u32; 2]> for UVec2 {
    fn from(a: [u32; 2]) -> UVec2 {
        return UVec2::new(a[0], a[1]);
    }
}

impl From<UVec2> for [u32; 2] {
    fn from(v: UVec2) -> [u32; 2] {
        return v.to_array();
    }
}

impl Add for UVec2 {
    type Output = UVec2;
    fn add(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x + rhs.x, self.y + rhs.y);
    }
}

impl Sub for UVec2 {
    type Output = UVec2;
    fn sub(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x - rhs.x, self.y - rhs.y);
    }
}

impl Mul for UVec2 {
    type Output = UVec2;
    fn mul(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x * rhs.x, self.y * rhs.y);
    }
}

impl Div for UVec2 {
    type Output = UVec2;
    fn div(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self.x / rhs.x, self.y / rhs.y);
    }
}

impl Mul<u32> for UVec2 {
    type Output = UVec2;
    fn mul(self, rhs: u32) -> UVec2 {
        return UVec2::new(self.x * rhs, self.y * rhs);
    }
}

impl Mul<UVec2> for u32 {
    type Output = UVec2;
    fn mul(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self * rhs.x, self * rhs.y);
    }
}

impl Div<u32> for UVec2 {
    type Output = UVec2;
    fn div(self, rhs: u32) -> UVec2 {
        return UVec2::new(self.x / rhs, self.y / rhs);
    }
}

impl Div<UVec2> for u32 {
    type Output = UVec2;
    fn div(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self / rhs.x, self / rhs.y);
    }
}

impl Add<u32> for UVec2 {
    type Output = UVec2;
    fn add(self, rhs: u32) -> UVec2 {
        return UVec2::new(self.x + rhs, self.y + rhs);
    }
}

impl Add<UVec2> for u32 {
    type Output = UVec2;
    fn add(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self + rhs.x, self + rhs.y);
    }
}

impl Sub<u32> for UVec2 {
    type Output = UVec2;
    fn sub(self, rhs: u32) -> UVec2 {
        return UVec2::new(self.x - rhs, self.y - rhs);
    }
}

impl Sub<UVec2> for u32 {
    type Output = UVec2;
    fn sub(self, rhs: UVec2) -> UVec2 {
        return UVec2::new(self - rhs.x, self - rhs.y);
    }
}

impl AddAssign for UVec2 {
    fn add_assign(&mut self, rhs: UVec2) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        return;
    }
}

impl SubAssign for UVec2 {
    fn sub_assign(&mut self, rhs: UVec2) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        return;
    }
}

impl MulAssign for UVec2 {
    fn mul_assign(&mut self, rhs: UVec2) {
        self.x = self.x * rhs.x;
        self.y = self.y * rhs.y;
        return;
    }
}

impl DivAssign for UVec2 {
    fn div_assign(&mut self, rhs: UVec2) {
        self.x = self.x / rhs.x;
        self.y = self.y / rhs.y;
        return;
    }
}

impl AddAssign<u32> for UVec2 {
    fn add_assign(&mut self, rhs: u32) {
        self.x = self.x + rhs;
        self.y = self.y + rhs;
        return;
    }
}

impl SubAssign<u32> for UVec2 {
    fn sub_assign(&mut self, rhs: u32) {
        self.x = self.x - rhs;
        self.y = self.y - rhs;
        return;
    }
}

impl MulAssign<u32> for UVec2 {
    fn mul_assign(&mut self, rhs: u32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        return;
    }
}

impl DivAssign<u32> for UVec2 {
    fn div_assign(&mut self, rhs: u32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        return;
    }
}

/// Swizzle operations on `Vec2`.
pub trait Vec2Swizzles: Sized + Copy {
    fn x(self) -> f32;
    fn y(self) -> f32;
    fn xx(self) -> Vec2;
    fn xy(self) -> Vec2;
    fn yx(self) -> Vec2;
    fn yy(self) -> Vec2;
    fn xxx(self) -> Vec3;
    fn xxy(self) -> Vec3;
    fn xyx(self) -> Vec3;
    fn xyy(self) -> Vec3;
    fn yxx(self) -> Vec3;
    fn yxy(self) -> Vec3;
    fn yyx(self) -> Vec3;
    fn yyy(self) -> Vec3;
    fn xxxx(self) -> Vec4;
    fn xxxy(self) -> Vec4;
    fn xxyx(self) -> Vec4;
    fn xxyy(self) -> Vec4;
    fn xyxx(self) -> Vec4;
    fn xyxy(self) -> Vec4;
    fn xyyx(self) -> Vec4;
    fn xyyy(self) -> Vec4;
    fn yxxx(self) -> Vec4;
    fn yxxy(self) -> Vec4;
    fn yxyx(self) -> Vec4;
    fn yxyy(self) -> Vec4;
    fn yyxx(self) -> Vec4;
    fn yyxy(self) -> Vec4;
    fn yyyx(self) -> Vec4;
    fn yyyy(self) -> Vec4;
}

impl Vec2Swizzles for Vec2 {
    fn x(self) -> f32 {
        return self.x;
    }
    fn y(self) -> f32 {
        return self.y;
    }
    fn xx(self) -> Vec2 {
        return Vec2::new(self.x, self.x);
    }
    fn xy(self) -> Vec2 {
        return Vec2::new(self.x, self.y);
    }
    fn yx(self) -> Vec2 {
        return Vec2::new(self.y, self.x);
    }
    fn yy(self) -> Vec2 {
        return Vec2::new(self.y, self.y);
    }
    fn xxx(self) -> Vec3 {
        return Vec3::new(self.x, self.x, self.x);
    }
    fn xxy(self) -> Vec3 {
        return Vec3::new(self.x, self.x, self.y);
    }
    fn xyx(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.x);
    }
    fn xyy(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.y);
    }
    fn yxx(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.x);
    }
    fn yxy(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.y);
    }
    fn yyx(self) -> Vec3 {
        return Vec3::new(self.y, self.y, self.x);
    }
    fn yyy(self) -> Vec3 {
        return Vec3::new(self.y, self.y, self.y);
    }
    fn xxxx(self) -> Vec4 {
        return Vec4::new(self.x, self.x, self.x, self.x);
    }
    fn xxxy(self) -> Vec4 {
        return Vec4::new(self.x, self.x, self.x, self.y);
    }
    fn xxyx(self) -> Vec4 {
        return Vec4::new(self.x, self.x, self.y, self.x);
    }
    fn xxyy(self) -> Vec4 {
        return Vec4::new(self.x, self.x, self.y, self.y);
    }
    fn xyxx(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.x, self.x);
    }
    fn xyxy(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.x, self.y);
    }
    fn xyyx(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.y, self.x);
    }
    fn xyyy(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.y, self.y);
    }
    fn yxxx(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.x, self.x);
    }
    fn yxxy(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.x, self.y);
    }
    fn yxyx(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.y, self.x);
    }
    fn yxyy(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.y, self.y);
    }
    fn yyxx(self) -> Vec4 {
        return Vec4::new(self.y, self.y, self.x, self.x);
    }
    fn yyxy(self) -> Vec4 {
        return Vec4::new(self.y, self.y, self.x, self.y);
    }
    fn yyyx(self) -> Vec4 {
        return Vec4::new(self.y, self.y, self.y, self.x);
    }
    fn yyyy(self) -> Vec4 {
        return Vec4::new(self.y, self.y, self.y, self.y);
    }
}

/// Swizzle operations on `Vec3`.
pub trait Vec3Swizzles: Sized + Copy {
    fn x(self) -> f32;
    fn y(self) -> f32;
    fn z(self) -> f32;
    fn xx(self) -> Vec2;
    fn xy(self) -> Vec2;
    fn xz(self) -> Vec2;
    fn yx(self) -> Vec2;
    fn yy(self) -> Vec2;
    fn yz(self) -> Vec2;
    fn zx(self) -> Vec2;
    fn zy(self) -> Vec2;
    fn zz(self) -> Vec2;
    fn xxx(self) -> Vec3;
    fn xxy(self) -> Vec3;
    fn xxz(self) -> Vec3;
    fn xyx(self) -> Vec3;
    fn xyy(self) -> Vec3;
    fn xyz(self) -> Vec3;
    fn xzx(self) -> Vec3;
    fn xzy(self) -> Vec3;
    fn xzz(self) -> Vec3;
    fn yxx(self) -> Vec3;
    fn yxy(self) -> Vec3;
    fn yxz(self) -> Vec3;
    fn yyx(self) -> Vec3;
    fn yyy(self) -> Vec3;
    fn yyz(self) -> Vec3;
    fn yzx(self) -> Vec3;
    fn yzy(self) -> Vec3;
    fn yzz(self) -> Vec3;
    fn zxx(self) -> Vec3;
    fn zxy(self) -> Vec3;
    fn zxz(self) -> Vec3;
    fn zyx(self) -> Vec3;
    fn zyy(self) -> Vec3;
    fn zyz(self) -> Vec3;
    fn zzx(self) -> Vec3;
    fn zzy(self) -> Vec3;
    fn zzz(self) -> Vec3;
}

impl Vec3Swizzles for Vec3 {
    fn x(self) -> f32 {
        return self.x;
    }
    fn y(self) -> f32 {
        return self.y;
    }
    fn z(self) -> f32 {
        return self.z;
    }
    fn xx(self) -> Vec2 {
        return Vec2::new(self.x, self.x);
    }
    fn xy(self) -> Vec2 {
        return Vec2::new(self.x, self.y);
    }
    fn xz(self) -> Vec2 {
        return Vec2::new(self.x, self.z);
    }
    fn yx(self) -> Vec2 {
        return Vec2::new(self.y, self.x);
    }
    fn yy(self) -> Vec2 {
        return Vec2::new(self.y, self.y);
    }
    fn yz(self) -> Vec2 {
        return Vec2::new(self.y, self.z);
    }
    fn zx(self) -> Vec2 {
        return Vec2::new(self.z, self.x);
    }
    fn zy(self) -> Vec2 {
        return Vec2::new(self.z, self.y);
    }
    fn zz(self) -> Vec2 {
        return Vec2::new(self.z, self.z);
    }
    fn xxx(self) -> Vec3 {
        return Vec3::new(self.x, self.x, self.x);
    }
    fn xxy(self) -> Vec3 {
        return Vec3::new(self.x, self.x, self.y);
    }
    fn xxz(self) -> Vec3 {
        return Vec3::new(self.x, self.x, self.z);
    }
    fn xyx(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.x);
    }
    fn xyy(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.y);
    }
    fn xyz(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.z);
    }
    fn xzx(self) -> Vec3 {
        return Vec3::new(self.x, self.z, self.x);
    }
    fn xzy(self) -> Vec3 {
        return Vec3::new(self.x, self.z, self.y);
    }
    fn xzz(self) -> Vec3 {
        return Vec3::new(self.x, self.z, self.z);
    }
    fn yxx(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.x);
    }
    fn yxy(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.y);
    }
    fn yxz(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.z);
    }
    fn yyx(self) -> Vec3 {
        return Vec3::new(self.y, self.y, self.x);
    }
    fn yyy(self) -> Vec3 {
        return Vec3::new(self.y, self.y, self.y);
    }
    fn yyz(self) -> Vec3 {
        return Vec3::new(self.y, self.y, self.z);
    }
    fn yzx(self) -> Vec3 {
        return Vec3::new(self.y, self.z, self.x);
    }
    fn yzy(self) -> Vec3 {
        return Vec3::new(self.y, self.z, self.y);
    }
    fn yzz(self) -> Vec3 {
        return Vec3::new(self.y, self.z, self.z);
    }
    fn zxx(self) -> Vec3 {
        return Vec3::new(self.z, self.x, self.x);
    }
    fn zxy(self) -> Vec3 {
        return Vec3::new(self.z, self.x, self.y);
    }
    fn zxz(self) -> Vec3 {
        return Vec3::new(self.z, self.x, self.z);
    }
    fn zyx(self) -> Vec3 {
        return Vec3::new(self.z, self.y, self.x);
    }
    fn zyy(self) -> Vec3 {
        return Vec3::new(self.z, self.y, self.y);
    }
    fn zyz(self) -> Vec3 {
        return Vec3::new(self.z, self.y, self.z);
    }
    fn zzx(self) -> Vec3 {
        return Vec3::new(self.z, self.z, self.x);
    }
    fn zzy(self) -> Vec3 {
        return Vec3::new(self.z, self.z, self.y);
    }
    fn zzz(self) -> Vec3 {
        return Vec3::new(self.z, self.z, self.z);
    }
}

/// Swizzle operations on `Vec4`.
pub trait Vec4Swizzles: Sized + Copy {
    fn x(self) -> f32;
    fn y(self) -> f32;
    fn z(self) -> f32;
    fn w(self) -> f32;
    fn xx(self) -> Vec2;
    fn xy(self) -> Vec2;
    fn xz(self) -> Vec2;
    fn xw(self) -> Vec2;
    fn yx(self) -> Vec2;
    fn yy(self) -> Vec2;
    fn yz(self) -> Vec2;
    fn yw(self) -> Vec2;
    fn zx(self) -> Vec2;
    fn zy(self) -> Vec2;
    fn zz(self) -> Vec2;
    fn zw(self) -> Vec2;
    fn wx(self) -> Vec2;
    fn wy(self) -> Vec2;
    fn wz(self) -> Vec2;
    fn ww(self) -> Vec2;
    fn xyz(self) -> Vec3;
    fn xzy(self) -> Vec3;
    fn yxz(self) -> Vec3;
    fn yzx(self) -> Vec3;
    fn zxy(self) -> Vec3;
    fn zyx(self) -> Vec3;
    fn xyw(self) -> Vec3;
    fn xwy(self) -> Vec3;
    fn yxw(self) -> Vec3;
    fn ywx(self) -> Vec3;
    fn wxy(self) -> Vec3;
    fn wyx(self) -> Vec3;
    fn xzw(self) -> Vec3;
    fn xwz(self) -> Vec3;
    fn zxw(self) -> Vec3;
    fn zwx(self) -> Vec3;
    fn wxz(self) -> Vec3;
    fn wzx(self) -> Vec3;
    fn yzw(self) -> Vec3;
    fn ywz(self) -> Vec3;
    fn zyw(self) -> Vec3;
    fn zwy(self) -> Vec3;
    fn wyz(self) -> Vec3;
    fn wzy(self) -> Vec3;
    fn xyzw(self) -> Vec4;
    fn xywz(self) -> Vec4;
    fn xzyw(self) -> Vec4;
    fn xzwy(self) -> Vec4;
    fn xwyz(self) -> Vec4;
    fn xwzy(self) -> Vec4;
    fn yxzw(self) -> Vec4;
    fn yxwz(self) -> Vec4;
    fn yzxw(self) -> Vec4;
    fn yzwx(self) -> Vec4;
    fn ywxz(self) -> Vec4;
    fn ywzx(self) -> Vec4;
    fn zxyw(self) -> Vec4;
    fn zxwy(self) -> Vec4;
    fn zyxw(self) -> Vec4;
    fn zywx(self) -> Vec4;
    fn zwxy(self) -> Vec4;
    fn zwyx(self) -> Vec4;
    fn wxyz(self) -> Vec4;
    fn wxzy(self) -> Vec4;
    fn wyxz(self) -> Vec4;
    fn wyzx(self) -> Vec4;
    fn wzxy(self) -> Vec4;
    fn wzyx(self) -> Vec4;
}

impl Vec4Swizzles for Vec4 {
    fn x(self) -> f32 {
        return self.x;
    }
    fn y(self) -> f32 {
        return self.y;
    }
    fn z(self) -> f32 {
        return self.z;
    }
    fn w(self) -> f32 {
        return self.w;
    }
    fn xx(self) -> Vec2 {
        return Vec2::new(self.x, self.x);
    }
    fn xy(self) -> Vec2 {
        return Vec2::new(self.x, self.y);
    }
    fn xz(self) -> Vec2 {
        return Vec2::new(self.x, self.z);
    }
    fn xw(self) -> Vec2 {
        return Vec2::new(self.x, self.w);
    }
    fn yx(self) -> Vec2 {
        return Vec2::new(self.y, self.x);
    }
    fn yy(self) -> Vec2 {
        return Vec2::new(self.y, self.y);
    }
    fn yz(self) -> Vec2 {
        return Vec2::new(self.y, self.z);
    }
    fn yw(self) -> Vec2 {
        return Vec2::new(self.y, self.w);
    }
    fn zx(self) -> Vec2 {
        return Vec2::new(self.z, self.x);
    }
    fn zy(self) -> Vec2 {
        return Vec2::new(self.z, self.y);
    }
    fn zz(self) -> Vec2 {
        return Vec2::new(self.z, self.z);
    }
    fn zw(self) -> Vec2 {
        return Vec2::new(self.z, self.w);
    }
    fn wx(self) -> Vec2 {
        return Vec2::new(self.w, self.x);
    }
    fn wy(self) -> Vec2 {
        return Vec2::new(self.w, self.y);
    }
    fn wz(self) -> Vec2 {
        return Vec2::new(self.w, self.z);
    }
    fn ww(self) -> Vec2 {
        return Vec2::new(self.w, self.w);
    }
    fn xyz(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.z);
    }
    fn xzy(self) -> Vec3 {
        return Vec3::new(self.x, self.z, self.y);
    }
    fn yxz(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.z);
    }
    fn yzx(self) -> Vec3 {
        return Vec3::new(self.y, self.z, self.x);
    }
    fn zxy(self) -> Vec3 {
        return Vec3::new(self.z, self.x, self.y);
    }
    fn zyx(self) -> Vec3 {
        return Vec3::new(self.z, self.y, self.x);
    }
    fn xyw(self) -> Vec3 {
        return Vec3::new(self.x, self.y, self.w);
    }
    fn xwy(self) -> Vec3 {
        return Vec3::new(self.x, self.w, self.y);
    }
    fn yxw(self) -> Vec3 {
        return Vec3::new(self.y, self.x, self.w);
    }
    fn ywx(self) -> Vec3 {
        return Vec3::new(self.y, self.w, self.x);
    }
    fn wxy(self) -> Vec3 {
        return Vec3::new(self.w, self.x, self.y);
    }
    fn wyx(self) -> Vec3 {
        return Vec3::new(self.w, self.y, self.x);
    }
    fn xzw(self) -> Vec3 {
        return Vec3::new(self.x, self.z, self.w);
    }
    fn xwz(self) -> Vec3 {
        return Vec3::new(self.x, self.w, self.z);
    }
    fn zxw(self) -> Vec3 {
        return Vec3::new(self.z, self.x, self.w);
    }
    fn zwx(self) -> Vec3 {
        return Vec3::new(self.z, self.w, self.x);
    }
    fn wxz(self) -> Vec3 {
        return Vec3::new(self.w, self.x, self.z);
    }
    fn wzx(self) -> Vec3 {
        return Vec3::new(self.w, self.z, self.x);
    }
    fn yzw(self) -> Vec3 {
        return Vec3::new(self.y, self.z, self.w);
    }
    fn ywz(self) -> Vec3 {
        return Vec3::new(self.y, self.w, self.z);
    }
    fn zyw(self) -> Vec3 {
        return Vec3::new(self.z, self.y, self.w);
    }
    fn zwy(self) -> Vec3 {
        return Vec3::new(self.z, self.w, self.y);
    }
    fn wyz(self) -> Vec3 {
        return Vec3::new(self.w, self.y, self.z);
    }
    fn wzy(self) -> Vec3 {
        return Vec3::new(self.w, self.z, self.y);
    }
    fn xyzw(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.z, self.w);
    }
    fn xywz(self) -> Vec4 {
        return Vec4::new(self.x, self.y, self.w, self.z);
    }
    fn xzyw(self) -> Vec4 {
        return Vec4::new(self.x, self.z, self.y, self.w);
    }
    fn xzwy(self) -> Vec4 {
        return Vec4::new(self.x, self.z, self.w, self.y);
    }
    fn xwyz(self) -> Vec4 {
        return Vec4::new(self.x, self.w, self.y, self.z);
    }
    fn xwzy(self) -> Vec4 {
        return Vec4::new(self.x, self.w, self.z, self.y);
    }
    fn yxzw(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.z, self.w);
    }
    fn yxwz(self) -> Vec4 {
        return Vec4::new(self.y, self.x, self.w, self.z);
    }
    fn yzxw(self) -> Vec4 {
        return Vec4::new(self.y, self.z, self.x, self.w);
    }
    fn yzwx(self) -> Vec4 {
        return Vec4::new(self.y, self.z, self.w, self.x);
    }
    fn ywxz(self) -> Vec4 {
        return Vec4::new(self.y, self.w, self.x, self.z);
    }
    fn ywzx(self) -> Vec4 {
        return Vec4::new(self.y, self.w, self.z, self.x);
    }
    fn zxyw(self) -> Vec4 {
        return Vec4::new(self.z, self.x, self.y, self.w);
    }
    fn zxwy(self) -> Vec4 {
        return Vec4::new(self.z, self.x, self.w, self.y);
    }
    fn zyxw(self) -> Vec4 {
        return Vec4::new(self.z, self.y, self.x, self.w);
    }
    fn zywx(self) -> Vec4 {
        return Vec4::new(self.z, self.y, self.w, self.x);
    }
    fn zwxy(self) -> Vec4 {
        return Vec4::new(self.z, self.w, self.x, self.y);
    }
    fn zwyx(self) -> Vec4 {
        return Vec4::new(self.z, self.w, self.y, self.x);
    }
    fn wxyz(self) -> Vec4 {
        return Vec4::new(self.w, self.x, self.y, self.z);
    }
    fn wxzy(self) -> Vec4 {
        return Vec4::new(self.w, self.x, self.z, self.y);
    }
    fn wyxz(self) -> Vec4 {
        return Vec4::new(self.w, self.y, self.x, self.z);
    }
    fn wyzx(self) -> Vec4 {
        return Vec4::new(self.w, self.y, self.z, self.x);
    }
    fn wzxy(self) -> Vec4 {
        return Vec4::new(self.w, self.z, self.x, self.y);
    }
    fn wzyx(self) -> Vec4 {
        return Vec4::new(self.w, self.z, self.y, self.x);
    }
}

/// Column-major 3x3 `f32` matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mat3 {
    /// First column.
    pub x_axis: Vec3,
    /// Second column.
    pub y_axis: Vec3,
    /// Third column.
    pub z_axis: Vec3,
}

impl Mat3 {
    /// All zeroes.
    pub const ZERO: Mat3 = Mat3 {
        x_axis: Vec3::ZERO,
        y_axis: Vec3::ZERO,
        z_axis: Vec3::ZERO,
    };
    /// Identity matrix.
    pub const IDENTITY: Mat3 = Mat3 {
        x_axis: Vec3::X,
        y_axis: Vec3::Y,
        z_axis: Vec3::Z,
    };

    /// Builds a matrix from three column vectors.
    pub const fn from_cols(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Mat3 {
        return Mat3 {
            x_axis,
            y_axis,
            z_axis,
        };
    }

    /// Builds a matrix from a column-major array.
    pub const fn from_cols_array(m: &[f32; 9]) -> Mat3 {
        return Mat3::from_cols(
            Vec3::new(m[0], m[1], m[2]),
            Vec3::new(m[3], m[4], m[5]),
            Vec3::new(m[6], m[7], m[8]),
        );
    }

    /// Builds a matrix from a column-major 2D array.
    pub const fn from_cols_array_2d(m: &[[f32; 3]; 3]) -> Mat3 {
        return Mat3::from_cols(
            Vec3::from_array(m[0]),
            Vec3::from_array(m[1]),
            Vec3::from_array(m[2]),
        );
    }

    /// Returns the matrix as a column-major array.
    pub fn to_cols_array(self) -> [f32; 9] {
        return [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
        ];
    }

    /// Returns the matrix as a column-major 2D array.
    pub fn to_cols_array_2d(self) -> [[f32; 3]; 3] {
        return [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
        ];
    }

    /// Builds a matrix from three row vectors.
    pub const fn from_rows(r0: Vec3, r1: Vec3, r2: Vec3) -> Mat3 {
        return Mat3::from_cols(
            Vec3::new(r0.x, r1.x, r2.x),
            Vec3::new(r0.y, r1.y, r2.y),
            Vec3::new(r0.z, r1.z, r2.z),
        );
    }

    /// Builds a diagonal matrix.
    pub const fn from_diagonal(v: Vec3) -> Mat3 {
        return Mat3::from_cols(
            Vec3::new(v.x, 0.0, 0.0),
            Vec3::new(0.0, v.y, 0.0),
            Vec3::new(0.0, 0.0, v.z),
        );
    }

    /// Builds a scale matrix.
    pub const fn from_scale(scale: Vec3) -> Mat3 {
        return Mat3::from_diagonal(scale);
    }

    /// Builds a rotation matrix around the X axis.
    pub fn from_rotation_x(angle: f32) -> Mat3 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat3::from_cols(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, c, s),
            Vec3::new(0.0, -s, c),
        );
    }

    /// Builds a rotation matrix around the Y axis.
    pub fn from_rotation_y(angle: f32) -> Mat3 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat3::from_cols(
            Vec3::new(c, 0.0, -s),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(s, 0.0, c),
        );
    }

    /// Builds a rotation matrix around the Z axis.
    pub fn from_rotation_z(angle: f32) -> Mat3 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat3::from_cols(
            Vec3::new(c, s, 0.0),
            Vec3::new(-s, c, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
    }

    /// Builds a rotation matrix around an axis.
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Mat3 {
        return Mat3::from_quat(Quat::from_axis_angle(axis, angle));
    }

    /// Builds a matrix from the upper-left 3x3 part of a 4x4 matrix.
    pub fn from_mat4(m: Mat4) -> Mat3 {
        return Mat3::from_cols(
            m.x_axis.truncate(),
            m.y_axis.truncate(),
            m.z_axis.truncate(),
        );
    }

    /// Builds a matrix from an Euler rotation sequence.
    pub fn from_euler(order: EulerRot, a: f32, b: f32, c: f32) -> Mat3 {
        return Mat3::from_quat(Quat::from_euler(order, a, b, c));
    }

    /// Builds a rotation matrix from a unit quaternion.
    pub fn from_quat(q: Quat) -> Mat3 {
        let x2 = q.x + q.x;
        let y2 = q.y + q.y;
        let z2 = q.z + q.z;
        let xx = q.x * x2;
        let xy = q.x * y2;
        let xz = q.x * z2;
        let yy = q.y * y2;
        let yz = q.y * z2;
        let zz = q.z * z2;
        let wx = q.w * x2;
        let wy = q.w * y2;
        let wz = q.w * z2;
        return Mat3::from_cols(
            Vec3::new(1.0 - (yy + zz), xy + wz, xz - wy),
            Vec3::new(xy - wz, 1.0 - (xx + zz), yz + wx),
            Vec3::new(xz + wy, yz - wx, 1.0 - (xx + yy)),
        );
    }

    /// Returns the column at `index`.
    pub fn col(self, index: usize) -> Vec3 {
        match index {
            0 => return self.x_axis,
            1 => return self.y_axis,
            2 => return self.z_axis,
            _ => panic!("Mat3 column index out of bounds"),
        }
    }

    /// Returns the row at `index`.
    pub fn row(self, index: usize) -> Vec3 {
        match index {
            0 => return Vec3::new(self.x_axis.x, self.y_axis.x, self.z_axis.x),
            1 => return Vec3::new(self.x_axis.y, self.y_axis.y, self.z_axis.y),
            2 => return Vec3::new(self.x_axis.z, self.y_axis.z, self.z_axis.z),
            _ => panic!("Mat3 row index out of bounds"),
        }
    }

    /// Returns the transpose.
    pub fn transpose(self) -> Mat3 {
        return Mat3::from_cols(
            Vec3::new(self.x_axis.x, self.y_axis.x, self.z_axis.x),
            Vec3::new(self.x_axis.y, self.y_axis.y, self.z_axis.y),
            Vec3::new(self.x_axis.z, self.y_axis.z, self.z_axis.z),
        );
    }

    /// Returns the determinant.
    pub fn determinant(self) -> f32 {
        return self.x_axis.dot(self.y_axis.cross(self.z_axis));
    }

    /// Returns the inverse, or `Mat3::ZERO` when singular.
    pub fn inverse(self) -> Mat3 {
        let det = self.determinant();
        if det == 0.0 {
            return Mat3::ZERO;
        }
        let inv_det = 1.0 / det;
        let a = self.x_axis;
        let b = self.y_axis;
        let c = self.z_axis;
        let b_cross_c = b.cross(c);
        let c_cross_a = c.cross(a);
        let a_cross_b = a.cross(b);
        return Mat3::from_cols(
            Vec3::new(b_cross_c.x, c_cross_a.x, a_cross_b.x) * inv_det,
            Vec3::new(b_cross_c.y, c_cross_a.y, a_cross_b.y) * inv_det,
            Vec3::new(b_cross_c.z, c_cross_a.z, a_cross_b.z) * inv_det,
        );
    }

    /// Multiplies this matrix by a 3-vector.
    pub fn mul_vec3(self, rhs: Vec3) -> Vec3 {
        return self.x_axis * rhs.x + self.y_axis * rhs.y + self.z_axis * rhs.z;
    }

    /// Transforms a vector by this matrix.
    pub fn transform_vector3(self, rhs: Vec3) -> Vec3 {
        return self.mul_vec3(rhs);
    }

    /// Multiplies this matrix by another 3x3 matrix.
    pub fn mul_mat3(self, rhs: Mat3) -> Mat3 {
        return self * rhs;
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x_axis.is_finite() && self.y_axis.is_finite() && self.z_axis.is_finite();
    }
}

impl Default for Mat3 {
    fn default() -> Mat3 {
        return Mat3::IDENTITY;
    }
}

impl Index<usize> for Mat3 {
    type Output = Vec3;
    fn index(&self, index: usize) -> &Vec3 {
        match index {
            0 => return &self.x_axis,
            1 => return &self.y_axis,
            2 => return &self.z_axis,
            _ => panic!("Mat3 column index out of bounds"),
        }
    }
}

impl IndexMut<usize> for Mat3 {
    fn index_mut(&mut self, index: usize) -> &mut Vec3 {
        match index {
            0 => return &mut self.x_axis,
            1 => return &mut self.y_axis,
            2 => return &mut self.z_axis,
            _ => panic!("Mat3 column index out of bounds"),
        }
    }
}

impl Index<(usize, usize)> for Mat3 {
    type Output = f32;
    fn index(&self, index: (usize, usize)) -> &f32 {
        let axis: &Vec3 = match index.1 {
            0 => &self.x_axis,
            1 => &self.y_axis,
            2 => &self.z_axis,
            _ => panic!("Mat3 column index out of bounds"),
        };
        match index.0 {
            0 => return &axis.x,
            1 => return &axis.y,
            2 => return &axis.z,
            _ => panic!("Mat3 row index out of bounds"),
        }
    }
}

impl IndexMut<(usize, usize)> for Mat3 {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut f32 {
        let axis: &mut Vec3 = match index.1 {
            0 => &mut self.x_axis,
            1 => &mut self.y_axis,
            2 => &mut self.z_axis,
            _ => panic!("Mat3 column index out of bounds"),
        };
        match index.0 {
            0 => return &mut axis.x,
            1 => return &mut axis.y,
            2 => return &mut axis.z,
            _ => panic!("Mat3 row index out of bounds"),
        }
    }
}

impl Add for Mat3 {
    type Output = Mat3;
    fn add(self, rhs: Mat3) -> Mat3 {
        return Mat3::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
        );
    }
}

impl Sub for Mat3 {
    type Output = Mat3;
    fn sub(self, rhs: Mat3) -> Mat3 {
        return Mat3::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
        );
    }
}

impl Neg for Mat3 {
    type Output = Mat3;
    fn neg(self) -> Mat3 {
        return Mat3::from_cols(-self.x_axis, -self.y_axis, -self.z_axis);
    }
}

impl Mul<Mat3> for Mat3 {
    type Output = Mat3;
    fn mul(self, rhs: Mat3) -> Mat3 {
        return Mat3::from_cols(
            self.mul_vec3(rhs.x_axis),
            self.mul_vec3(rhs.y_axis),
            self.mul_vec3(rhs.z_axis),
        );
    }
}

impl Mul<Vec3> for Mat3 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Vec3 {
        return self.mul_vec3(rhs);
    }
}

impl Mul<f32> for Mat3 {
    type Output = Mat3;
    fn mul(self, rhs: f32) -> Mat3 {
        return Mat3::from_cols(self.x_axis * rhs, self.y_axis * rhs, self.z_axis * rhs);
    }
}

impl Mul<Mat3> for f32 {
    type Output = Mat3;
    fn mul(self, rhs: Mat3) -> Mat3 {
        return Mat3::from_cols(rhs.x_axis * self, rhs.y_axis * self, rhs.z_axis * self);
    }
}

impl Div<f32> for Mat3 {
    type Output = Mat3;
    fn div(self, rhs: f32) -> Mat3 {
        return Mat3::from_cols(self.x_axis / rhs, self.y_axis / rhs, self.z_axis / rhs);
    }
}

fn decompose_scale_rotation(m: Mat3) -> (Vec3, Quat) {
    let sx_len = m.x_axis.length();
    let sy_len = m.y_axis.length();
    let sz_len = m.z_axis.length();
    if sx_len == 0.0 || sy_len == 0.0 || sz_len == 0.0 {
        return (Vec3::ZERO, Quat::IDENTITY);
    }
    let mut sx = sx_len;
    let sy = sy_len;
    let sz = sz_len;
    let mut nx = m.x_axis / sx_len;
    let ny = m.y_axis / sy_len;
    let nz = m.z_axis / sz_len;
    if nx.dot(ny.cross(nz)) < 0.0 {
        sx = -sx;
        nx = -nx;
    }
    let rotation = Mat3::from_cols(nx, ny, nz);
    return (Vec3::new(sx, sy, sz), Quat::from_mat3(&rotation));
}

/// Column-major 4x4 `f32` matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mat4 {
    /// First column.
    pub x_axis: Vec4,
    /// Second column.
    pub y_axis: Vec4,
    /// Third column.
    pub z_axis: Vec4,
    /// Fourth column.
    pub w_axis: Vec4,
}

impl Mat4 {
    /// All zeroes.
    pub const ZERO: Mat4 = Mat4 {
        x_axis: Vec4::ZERO,
        y_axis: Vec4::ZERO,
        z_axis: Vec4::ZERO,
        w_axis: Vec4::ZERO,
    };
    /// Identity matrix.
    pub const IDENTITY: Mat4 = Mat4 {
        x_axis: Vec4::X,
        y_axis: Vec4::Y,
        z_axis: Vec4::Z,
        w_axis: Vec4::W,
    };

    /// Builds a matrix from four column vectors.
    pub const fn from_cols(x_axis: Vec4, y_axis: Vec4, z_axis: Vec4, w_axis: Vec4) -> Mat4 {
        return Mat4 {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        };
    }

    /// Builds a matrix from a column-major array.
    pub const fn from_cols_array(m: &[f32; 16]) -> Mat4 {
        return Mat4::from_cols(
            Vec4::new(m[0], m[1], m[2], m[3]),
            Vec4::new(m[4], m[5], m[6], m[7]),
            Vec4::new(m[8], m[9], m[10], m[11]),
            Vec4::new(m[12], m[13], m[14], m[15]),
        );
    }

    /// Builds a matrix from a column-major 2D array.
    pub const fn from_cols_array_2d(m: &[[f32; 4]; 4]) -> Mat4 {
        return Mat4::from_cols(
            Vec4::from_array(m[0]),
            Vec4::from_array(m[1]),
            Vec4::from_array(m[2]),
            Vec4::from_array(m[3]),
        );
    }

    /// Returns the matrix as a column-major array.
    pub fn to_cols_array(self) -> [f32; 16] {
        return [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.x_axis.w,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.y_axis.w,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
            self.z_axis.w,
            self.w_axis.x,
            self.w_axis.y,
            self.w_axis.z,
            self.w_axis.w,
        ];
    }

    /// Returns the matrix as a column-major 2D array.
    pub fn to_cols_array_2d(self) -> [[f32; 4]; 4] {
        return [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
            self.w_axis.to_array(),
        ];
    }

    /// Builds a matrix from four row vectors.
    pub const fn from_rows(r0: Vec4, r1: Vec4, r2: Vec4, r3: Vec4) -> Mat4 {
        return Mat4::from_cols(
            Vec4::new(r0.x, r1.x, r2.x, r3.x),
            Vec4::new(r0.y, r1.y, r2.y, r3.y),
            Vec4::new(r0.z, r1.z, r2.z, r3.z),
            Vec4::new(r0.w, r1.w, r2.w, r3.w),
        );
    }

    /// Builds a translation matrix.
    pub const fn from_translation(translation: Vec3) -> Mat4 {
        return Mat4::from_cols(
            Vec4::X,
            Vec4::Y,
            Vec4::Z,
            Vec4::new(translation.x, translation.y, translation.z, 1.0),
        );
    }

    /// Builds a scale matrix.
    pub const fn from_scale(scale: Vec3) -> Mat4 {
        return Mat4::from_cols(
            Vec4::new(scale.x, 0.0, 0.0, 0.0),
            Vec4::new(0.0, scale.y, 0.0, 0.0),
            Vec4::new(0.0, 0.0, scale.z, 0.0),
            Vec4::W,
        );
    }

    /// Builds a rotation matrix around the X axis.
    pub fn from_rotation_x(angle: f32) -> Mat4 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat4::from_cols(
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, c, s, 0.0),
            Vec4::new(0.0, -s, c, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
    }

    /// Builds a rotation matrix around the Y axis.
    pub fn from_rotation_y(angle: f32) -> Mat4 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat4::from_cols(
            Vec4::new(c, 0.0, -s, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
            Vec4::new(s, 0.0, c, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
    }

    /// Builds a rotation matrix around the Z axis.
    pub fn from_rotation_z(angle: f32) -> Mat4 {
        let s = angle.sin();
        let c = angle.cos();
        return Mat4::from_cols(
            Vec4::new(c, s, 0.0, 0.0),
            Vec4::new(-s, c, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
    }

    /// Builds a rotation matrix around an axis.
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Mat4 {
        return Mat4::from_quat(Quat::from_axis_angle(axis, angle));
    }

    /// Builds a rotation matrix from a unit quaternion.
    pub fn from_quat(q: Quat) -> Mat4 {
        let m = Mat3::from_quat(q);
        return Mat4::from_cols(
            m.x_axis.extend(0.0),
            m.y_axis.extend(0.0),
            m.z_axis.extend(0.0),
            Vec4::W,
        );
    }

    /// Builds a matrix with the given upper-left 3x3 matrix.
    pub fn from_mat3(m: Mat3) -> Mat4 {
        return Mat4::from_cols(
            m.x_axis.extend(0.0),
            m.y_axis.extend(0.0),
            m.z_axis.extend(0.0),
            Vec4::W,
        );
    }

    /// Builds a rotation matrix from an Euler rotation sequence.
    pub fn from_euler(order: EulerRot, a: f32, b: f32, c: f32) -> Mat4 {
        return Mat4::from_mat3(Mat3::from_euler(order, a, b, c));
    }

    /// Builds a matrix with the given linear matrix and translation.
    pub fn from_mat3_translation(mat3: Mat3, translation: Vec3) -> Mat4 {
        return Mat4::from_cols(
            mat3.x_axis.extend(0.0),
            mat3.y_axis.extend(0.0),
            mat3.z_axis.extend(0.0),
            Vec4::new(translation.x, translation.y, translation.z, 1.0),
        );
    }

    /// Builds a transform from rotation and translation.
    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Mat4 {
        let rotation_matrix = Mat3::from_quat(rotation);
        return Mat4::from_cols(
            rotation_matrix.x_axis.extend(0.0),
            rotation_matrix.y_axis.extend(0.0),
            rotation_matrix.z_axis.extend(0.0),
            Vec4::new(translation.x, translation.y, translation.z, 1.0),
        );
    }

    /// Builds a transform from scale, rotation and translation.
    pub fn from_scale_rotation_translation(scale: Vec3, rotation: Quat, translation: Vec3) -> Mat4 {
        let rotation_matrix = Mat3::from_quat(rotation);
        return Mat4::from_cols(
            (rotation_matrix.x_axis * scale.x).extend(0.0),
            (rotation_matrix.y_axis * scale.y).extend(0.0),
            (rotation_matrix.z_axis * scale.z).extend(0.0),
            Vec4::new(translation.x, translation.y, translation.z, 1.0),
        );
    }

    /// Returns the column at `index`.
    pub fn col(self, index: usize) -> Vec4 {
        match index {
            0 => return self.x_axis,
            1 => return self.y_axis,
            2 => return self.z_axis,
            3 => return self.w_axis,
            _ => panic!("Mat4 column index out of bounds"),
        }
    }

    /// Returns the row at `index`.
    pub fn row(self, index: usize) -> Vec4 {
        match index {
            0 => return Vec4::new(self.x_axis.x, self.y_axis.x, self.z_axis.x, self.w_axis.x),
            1 => return Vec4::new(self.x_axis.y, self.y_axis.y, self.z_axis.y, self.w_axis.y),
            2 => return Vec4::new(self.x_axis.z, self.y_axis.z, self.z_axis.z, self.w_axis.z),
            3 => return Vec4::new(self.x_axis.w, self.y_axis.w, self.z_axis.w, self.w_axis.w),
            _ => panic!("Mat4 row index out of bounds"),
        }
    }

    /// Returns the transpose.
    pub fn transpose(self) -> Mat4 {
        return Mat4::from_rows(self.col(0), self.col(1), self.col(2), self.col(3));
    }

    /// Returns the determinant.
    pub fn determinant(self) -> f32 {
        let a = self.row(0);
        let b = self.row(1);
        let c = self.row(2);
        let d = self.row(3);
        let m0 = determinant3(b.x, b.y, b.z, c.x, c.y, c.z, d.x, d.y, d.z);
        let m1 = determinant3(a.x, a.y, a.z, c.x, c.y, c.z, d.x, d.y, d.z);
        let m2 = determinant3(a.x, a.y, a.z, b.x, b.y, b.z, d.x, d.y, d.z);
        let m3 = determinant3(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z);
        return -a.w * m0 + b.w * m1 - c.w * m2 + d.w * m3;
    }

    /// Returns the inverse, or `Mat4::ZERO` when singular.
    pub fn inverse(self) -> Mat4 {
        let mut a: [[f32; 4]; 4] = [[0.0; 4]; 4];
        let mut b: [[f32; 4]; 4] = [[0.0; 4]; 4];
        for r in 0..4 {
            let row = self.row(r);
            for c in 0..4 {
                a[r][c] = row[c];
                if r == c {
                    b[r][c] = 1.0;
                } else {
                    b[r][c] = 0.0;
                }
            }
        }
        for col in 0..4 {
            let mut pivot = col;
            let mut max_abs = a[col][col].abs();
            for r in (col + 1)..4 {
                let v = a[r][col].abs();
                if v > max_abs {
                    max_abs = v;
                    pivot = r;
                }
            }
            if max_abs == 0.0 {
                return Mat4::ZERO;
            }
            if pivot != col {
                for c in 0..4 {
                    let tmp = a[col][c];
                    a[col][c] = a[pivot][c];
                    a[pivot][c] = tmp;
                    let tmp2 = b[col][c];
                    b[col][c] = b[pivot][c];
                    b[pivot][c] = tmp2;
                }
            }
            let div = a[col][col];
            for c in 0..4 {
                a[col][c] = a[col][c] / div;
                b[col][c] = b[col][c] / div;
            }
            for r in 0..4 {
                if r == col {
                    continue;
                }
                let factor = a[r][col];
                if factor != 0.0 {
                    for c in 0..4 {
                        a[r][c] = a[r][c] - factor * a[col][c];
                        b[r][c] = b[r][c] - factor * b[col][c];
                    }
                }
            }
        }
        return Mat4::from_cols(
            Vec4::new(b[0][0], b[1][0], b[2][0], b[3][0]),
            Vec4::new(b[0][1], b[1][1], b[2][1], b[3][1]),
            Vec4::new(b[0][2], b[1][2], b[2][2], b[3][2]),
            Vec4::new(b[0][3], b[1][3], b[2][3], b[3][3]),
        );
    }

    /// Multiplies this matrix by a 4-vector.
    pub fn mul_vec4(self, rhs: Vec4) -> Vec4 {
        return self.x_axis * rhs.x
            + self.y_axis * rhs.y
            + self.z_axis * rhs.z
            + self.w_axis * rhs.w;
    }

    /// Transforms a 3D point, assuming an affine matrix.
    pub fn transform_point3(self, rhs: Vec3) -> Vec3 {
        return self.mul_vec4(rhs.extend(1.0)).truncate();
    }

    /// Transforms a 3D direction vector, ignoring translation.
    pub fn transform_vector3(self, rhs: Vec3) -> Vec3 {
        return self.mul_vec4(rhs.extend(0.0)).truncate();
    }

    /// Transforms a 3D point and divides by the resulting `w`.
    pub fn project_point3(self, rhs: Vec3) -> Vec3 {
        let result = self.mul_vec4(rhs.extend(1.0));
        return Vec3::new(
            result.x / result.w,
            result.y / result.w,
            result.z / result.w,
        );
    }

    /// Extracts scale, rotation and translation from an affine transform.
    pub fn to_scale_rotation_translation(self) -> (Vec3, Quat, Vec3) {
        let upper = Mat3::from_cols(
            self.x_axis.truncate(),
            self.y_axis.truncate(),
            self.z_axis.truncate(),
        );
        let sr = decompose_scale_rotation(upper);
        return (sr.0, sr.1, self.w_axis.truncate());
    }

    /// Multiplies this matrix by another 4x4 matrix.
    pub fn mul_mat4(self, rhs: Mat4) -> Mat4 {
        return self * rhs;
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x_axis.is_finite()
            && self.y_axis.is_finite()
            && self.z_axis.is_finite()
            && self.w_axis.is_finite();
    }
}

impl Default for Mat4 {
    fn default() -> Mat4 {
        return Mat4::IDENTITY;
    }
}

impl Index<usize> for Mat4 {
    type Output = Vec4;
    fn index(&self, index: usize) -> &Vec4 {
        match index {
            0 => return &self.x_axis,
            1 => return &self.y_axis,
            2 => return &self.z_axis,
            3 => return &self.w_axis,
            _ => panic!("Mat4 column index out of bounds"),
        }
    }
}

impl IndexMut<usize> for Mat4 {
    fn index_mut(&mut self, index: usize) -> &mut Vec4 {
        match index {
            0 => return &mut self.x_axis,
            1 => return &mut self.y_axis,
            2 => return &mut self.z_axis,
            3 => return &mut self.w_axis,
            _ => panic!("Mat4 column index out of bounds"),
        }
    }
}

impl Index<(usize, usize)> for Mat4 {
    type Output = f32;
    fn index(&self, index: (usize, usize)) -> &f32 {
        let axis: &Vec4 = match index.1 {
            0 => &self.x_axis,
            1 => &self.y_axis,
            2 => &self.z_axis,
            3 => &self.w_axis,
            _ => panic!("Mat4 column index out of bounds"),
        };
        match index.0 {
            0 => return &axis.x,
            1 => return &axis.y,
            2 => return &axis.z,
            3 => return &axis.w,
            _ => panic!("Mat4 row index out of bounds"),
        }
    }
}

impl IndexMut<(usize, usize)> for Mat4 {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut f32 {
        let axis: &mut Vec4 = match index.1 {
            0 => &mut self.x_axis,
            1 => &mut self.y_axis,
            2 => &mut self.z_axis,
            3 => &mut self.w_axis,
            _ => panic!("Mat4 column index out of bounds"),
        };
        match index.0 {
            0 => return &mut axis.x,
            1 => return &mut axis.y,
            2 => return &mut axis.z,
            3 => return &mut axis.w,
            _ => panic!("Mat4 row index out of bounds"),
        }
    }
}

impl Add for Mat4 {
    type Output = Mat4;
    fn add(self, rhs: Mat4) -> Mat4 {
        return Mat4::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        );
    }
}

impl Sub for Mat4 {
    type Output = Mat4;
    fn sub(self, rhs: Mat4) -> Mat4 {
        return Mat4::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        );
    }
}

impl Neg for Mat4 {
    type Output = Mat4;
    fn neg(self) -> Mat4 {
        return Mat4::from_cols(-self.x_axis, -self.y_axis, -self.z_axis, -self.w_axis);
    }
}

impl Mul<Mat4> for Mat4 {
    type Output = Mat4;
    fn mul(self, rhs: Mat4) -> Mat4 {
        return Mat4::from_cols(
            self.mul_vec4(rhs.x_axis),
            self.mul_vec4(rhs.y_axis),
            self.mul_vec4(rhs.z_axis),
            self.mul_vec4(rhs.w_axis),
        );
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;
    fn mul(self, rhs: Vec4) -> Vec4 {
        return self.mul_vec4(rhs);
    }
}

impl Mul<f32> for Mat4 {
    type Output = Mat4;
    fn mul(self, rhs: f32) -> Mat4 {
        return Mat4::from_cols(
            self.x_axis * rhs,
            self.y_axis * rhs,
            self.z_axis * rhs,
            self.w_axis * rhs,
        );
    }
}

impl Mul<Mat4> for f32 {
    type Output = Mat4;
    fn mul(self, rhs: Mat4) -> Mat4 {
        return Mat4::from_cols(
            rhs.x_axis * self,
            rhs.y_axis * self,
            rhs.z_axis * self,
            rhs.w_axis * self,
        );
    }
}

impl Div<f32> for Mat4 {
    type Output = Mat4;
    fn div(self, rhs: f32) -> Mat4 {
        return Mat4::from_cols(
            self.x_axis / rhs,
            self.y_axis / rhs,
            self.z_axis / rhs,
            self.w_axis / rhs,
        );
    }
}

/// Euler rotation sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EulerRot {
    /// Rotate around Z, then Y, then X.
    ZYX,
    /// Rotate around Z, then X, then Y.
    ZXY,
    /// Rotate around Y, then X, then Z.
    YXZ,
    /// Rotate around Y, then Z, then X.
    YZX,
    /// Rotate around X, then Y, then Z.
    XYZ,
    /// Rotate around X, then Z, then Y.
    XZY,
}

/// Unit quaternion with `x`, `y`, `z` vector part and `w` scalar part.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Quat {
    /// First imaginary component.
    pub x: f32,
    /// Second imaginary component.
    pub y: f32,
    /// Third imaginary component.
    pub z: f32,
    /// Real scalar component.
    pub w: f32,
}

impl Quat {
    /// Identity quaternion.
    pub const IDENTITY: Quat = Quat::from_xyzw(0.0, 0.0, 0.0, 1.0);
    /// Zero quaternion.
    pub const ZERO: Quat = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    /// NaN quaternion.
    pub const NAN: Quat = Quat::from_xyzw(f32::NAN, f32::NAN, f32::NAN, f32::NAN);

    /// Builds a quaternion from `x`, `y`, `z` and `w`.
    pub const fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Quat {
        return Quat { x, y, z, w };
    }

    /// Builds a quaternion with all components set to `v`.
    pub const fn splat(v: f32) -> Quat {
        return Quat {
            x: v,
            y: v,
            z: v,
            w: v,
        };
    }

    /// Builds a quaternion from an `[x, y, z, w]` array.
    pub const fn from_array(a: [f32; 4]) -> Quat {
        return Quat::from_xyzw(a[0], a[1], a[2], a[3]);
    }

    /// Returns components as `[x, y, z, w]`.
    pub fn to_array(self) -> [f32; 4] {
        return [self.x, self.y, self.z, self.w];
    }

    /// Builds a rotation around `axis` by `angle` radians.
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Quat {
        let normalized = axis.normalize_or_zero();
        let half = angle * 0.5;
        let s = half.sin();
        return Quat::from_xyzw(
            normalized.x * s,
            normalized.y * s,
            normalized.z * s,
            half.cos(),
        );
    }

    /// Builds a rotation around the X axis.
    pub fn from_rotation_x(angle: f32) -> Quat {
        let half = angle * 0.5;
        return Quat::from_xyzw(half.sin(), 0.0, 0.0, half.cos());
    }

    /// Builds a rotation around the Y axis.
    pub fn from_rotation_y(angle: f32) -> Quat {
        let half = angle * 0.5;
        return Quat::from_xyzw(0.0, half.sin(), 0.0, half.cos());
    }

    /// Builds a rotation around the Z axis.
    pub fn from_rotation_z(angle: f32) -> Quat {
        let half = angle * 0.5;
        return Quat::from_xyzw(0.0, 0.0, half.sin(), half.cos());
    }

    /// Builds a rotation from an Euler sequence and three angles in radians.
    pub fn from_euler(euler: EulerRot, a: f32, b: f32, c: f32) -> Quat {
        let q = match euler {
            EulerRot::ZYX => {
                Quat::from_rotation_z(a) * Quat::from_rotation_y(b) * Quat::from_rotation_x(c)
            }
            EulerRot::ZXY => {
                Quat::from_rotation_z(a) * Quat::from_rotation_x(b) * Quat::from_rotation_y(c)
            }
            EulerRot::YXZ => {
                Quat::from_rotation_y(a) * Quat::from_rotation_x(b) * Quat::from_rotation_z(c)
            }
            EulerRot::YZX => {
                Quat::from_rotation_y(a) * Quat::from_rotation_z(b) * Quat::from_rotation_x(c)
            }
            EulerRot::XYZ => {
                Quat::from_rotation_x(a) * Quat::from_rotation_y(b) * Quat::from_rotation_z(c)
            }
            EulerRot::XZY => {
                Quat::from_rotation_x(a) * Quat::from_rotation_z(b) * Quat::from_rotation_y(c)
            }
        };
        return q;
    }

    /// Builds the shortest-arc rotation from `from` to `to`.
    pub fn from_rotation_arc(from: Vec3, to: Vec3) -> Quat {
        let a = from.normalize_or_zero();
        let b = to.normalize_or_zero();
        let dot = a.dot(b);
        if dot >= 1.0 - 1e-6 {
            return Quat::IDENTITY;
        }
        if dot <= -1.0 + 1e-6 {
            let mut axis = a.cross(Vec3::X);
            if axis.length_squared() < 1e-6 {
                axis = a.cross(Vec3::Y);
            }
            return Quat::from_axis_angle(axis.normalize_or_zero(), std::f32::consts::PI);
        }
        let axis = a.cross(b);
        return Quat::from_xyzw(axis.x, axis.y, axis.z, 1.0 + dot).normalize();
    }

    /// Builds a quaternion from a pure rotation matrix.
    pub fn from_mat3(mat: &Mat3) -> Quat {
        let m00 = mat.x_axis.x;
        let m01 = mat.y_axis.x;
        let m02 = mat.z_axis.x;
        let m10 = mat.x_axis.y;
        let m11 = mat.y_axis.y;
        let m12 = mat.z_axis.y;
        let m20 = mat.x_axis.z;
        let m21 = mat.y_axis.z;
        let m22 = mat.z_axis.z;
        let trace = m00 + m11 + m22;
        let mut q = Quat::IDENTITY;
        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            q.w = 0.25 * s;
            q.x = (m21 - m12) / s;
            q.y = (m02 - m20) / s;
            q.z = (m10 - m01) / s;
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            q.w = (m21 - m12) / s;
            q.x = 0.25 * s;
            q.y = (m01 + m10) / s;
            q.z = (m02 + m20) / s;
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            q.w = (m02 - m20) / s;
            q.x = (m01 + m10) / s;
            q.y = 0.25 * s;
            q.z = (m12 + m21) / s;
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            q.w = (m10 - m01) / s;
            q.x = (m02 + m20) / s;
            q.y = (m12 + m21) / s;
            q.z = 0.25 * s;
        }
        return q.normalize();
    }

    /// Builds a quaternion from the upper-left 3x3 part of a 4x4 matrix.
    pub fn from_mat4(mat: &Mat4) -> Quat {
        let m = Mat3::from_cols(
            mat.x_axis.truncate(),
            mat.y_axis.truncate(),
            mat.z_axis.truncate(),
        );
        return Quat::from_mat3(&m);
    }

    /// Returns the conjugate.
    pub fn conjugate(self) -> Quat {
        return Quat::from_xyzw(-self.x, -self.y, -self.z, self.w);
    }

    /// Squared quaternion length.
    pub fn length_squared(self) -> f32 {
        return self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
    }

    /// Quaternion length.
    pub fn length(self) -> f32 {
        return self.length_squared().sqrt();
    }

    /// Returns the inverse.
    pub fn inverse(self) -> Quat {
        let len_sq = self.length_squared();
        return self.conjugate() / len_sq;
    }

    /// Returns a normalized quaternion.
    pub fn normalize(self) -> Quat {
        return self / self.length();
    }

    /// Returns a normalized quaternion, or identity when length is zero.
    pub fn normalize_or_zero(self) -> Quat {
        let len = self.length();
        if len > 0.0 {
            return self / len;
        }
        return Quat::IDENTITY;
    }

    /// Returns a normalized quaternion, or `None` when length is zero.
    pub fn try_normalize(self) -> Option<Quat> {
        let len = self.length();
        if len > 0.0 {
            return Some(self / len);
        }
        return None;
    }

    /// Dot product.
    pub fn dot(self, rhs: Quat) -> f32 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w;
    }

    /// Normalized linear interpolation, taking the shortest path.
    pub fn lerp(self, end: Quat, s: f32) -> Quat {
        let dot = self.dot(end);
        let mut target = end;
        if dot < 0.0 {
            target = -target;
        }
        return (self * (1.0 - s) + target * s).normalize();
    }

    /// Spherical linear interpolation, taking the shortest path.
    pub fn slerp(self, end: Quat, s: f32) -> Quat {
        let mut target = end;
        let mut dot = self.dot(target);
        if dot < 0.0 {
            target = -target;
            dot = -dot;
        }
        dot = clamp_f32(dot, -1.0, 1.0);
        if dot > 0.9995 {
            return self.lerp(target, s);
        }
        let theta_0 = dot.acos();
        let sin_theta_0 = theta_0.sin();
        let theta = theta_0 * s;
        let sin_theta = theta.sin();
        let sin_theta_1 = (theta_0 - theta).sin();
        let w1 = sin_theta_1 / sin_theta_0;
        let w2 = sin_theta / sin_theta_0;
        return (self * w1 + target * w2).normalize();
    }

    /// Angle between two rotations in radians, in `[0, PI]`.
    pub fn angle_between(self, rhs: Quat) -> f32 {
        let dot = clamp_f32(self.dot(rhs).abs(), -1.0, 1.0);
        return 2.0 * dot.acos();
    }

    /// Rotates a vector by this quaternion.
    pub fn mul_vec3(self, rhs: Vec3) -> Vec3 {
        let pure = Quat::from_xyzw(rhs.x, rhs.y, rhs.z, 0.0);
        let result = self * pure * self.conjugate();
        return Vec3::new(result.x, result.y, result.z);
    }

    /// Returns the rotation axis and angle in radians.
    pub fn to_axis_angle(self) -> (Vec3, f32) {
        let q = self.normalize();
        let angle = 2.0 * clamp_f32(q.w, -1.0, 1.0).acos();
        let s = (angle * 0.5).sin();
        if s.abs() < 1e-6 {
            return (Vec3::X, 0.0);
        }
        return (Vec3::new(q.x / s, q.y / s, q.z / s), angle);
    }

    /// Returns true when all components are finite.
    pub fn is_finite(self) -> bool {
        return self.x.is_finite()
            && self.y.is_finite()
            && self.z.is_finite()
            && self.w.is_finite();
    }

    /// Component-wise approximate equality.
    pub fn abs_diff_eq(self, rhs: Quat, max_abs_diff: f32) -> bool {
        return (self.x - rhs.x).abs() <= max_abs_diff
            && (self.y - rhs.y).abs() <= max_abs_diff
            && (self.z - rhs.z).abs() <= max_abs_diff
            && (self.w - rhs.w).abs() <= max_abs_diff;
    }

    /// Component-wise approximate inequality.
    pub fn abs_diff_ne(self, rhs: Quat, max_abs_diff: f32) -> bool {
        return !self.abs_diff_eq(rhs, max_abs_diff);
    }
}

impl Default for Quat {
    fn default() -> Quat {
        return Quat::IDENTITY;
    }
}

impl From<[f32; 4]> for Quat {
    fn from(a: [f32; 4]) -> Quat {
        return Quat::from_xyzw(a[0], a[1], a[2], a[3]);
    }
}

impl From<Quat> for [f32; 4] {
    fn from(q: Quat) -> [f32; 4] {
        return q.to_array();
    }
}

impl Add for Quat {
    type Output = Quat;
    fn add(self, rhs: Quat) -> Quat {
        return Quat::from_xyzw(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        );
    }
}

impl Sub for Quat {
    type Output = Quat;
    fn sub(self, rhs: Quat) -> Quat {
        return Quat::from_xyzw(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        );
    }
}

impl Neg for Quat {
    type Output = Quat;
    fn neg(self) -> Quat {
        return Quat::from_xyzw(-self.x, -self.y, -self.z, -self.w);
    }
}

impl Mul for Quat {
    type Output = Quat;
    fn mul(self, rhs: Quat) -> Quat {
        return Quat::from_xyzw(
            self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            self.w * rhs.y + self.y * rhs.w + self.z * rhs.x - self.x * rhs.z,
            self.w * rhs.z + self.z * rhs.w + self.x * rhs.y - self.y * rhs.x,
            self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        );
    }
}

impl Mul<Vec3> for Quat {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Vec3 {
        return self.mul_vec3(rhs);
    }
}

impl Mul<f32> for Quat {
    type Output = Quat;
    fn mul(self, rhs: f32) -> Quat {
        return Quat::from_xyzw(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs);
    }
}

impl Mul<Quat> for f32 {
    type Output = Quat;
    fn mul(self, rhs: Quat) -> Quat {
        return Quat::from_xyzw(self * rhs.x, self * rhs.y, self * rhs.z, self * rhs.w);
    }
}

impl Div<f32> for Quat {
    type Output = Quat;
    fn div(self, rhs: f32) -> Quat {
        return Quat::from_xyzw(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs);
    }
}

impl AddAssign for Quat {
    fn add_assign(&mut self, rhs: Quat) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
        self.z = self.z + rhs.z;
        self.w = self.w + rhs.w;
        return;
    }
}

impl SubAssign for Quat {
    fn sub_assign(&mut self, rhs: Quat) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
        self.z = self.z - rhs.z;
        self.w = self.w - rhs.w;
        return;
    }
}

impl MulAssign for Quat {
    fn mul_assign(&mut self, rhs: Quat) {
        let result = *self * rhs;
        *self = result;
        return;
    }
}

impl MulAssign<f32> for Quat {
    fn mul_assign(&mut self, rhs: f32) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
        self.z = self.z * rhs;
        self.w = self.w * rhs;
        return;
    }
}

impl DivAssign<f32> for Quat {
    fn div_assign(&mut self, rhs: f32) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
        self.z = self.z / rhs;
        self.w = self.w / rhs;
        return;
    }
}

/// Affine 3D transform with a 3x3 linear part and translation.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Affine3A {
    /// Linear part (scale, shear and rotation).
    pub matrix3: Mat3,
    /// Translation part.
    pub translation: Vec3,
}

impl Affine3A {
    /// Identity transform.
    pub const IDENTITY: Affine3A = Affine3A {
        matrix3: Mat3::IDENTITY,
        translation: Vec3::ZERO,
    };

    /// Builds an affine transform from three columns and a translation column.
    pub const fn from_cols(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3, w_axis: Vec3) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_cols(x_axis, y_axis, z_axis),
            translation: w_axis,
        };
    }

    /// Builds an affine transform from a column-major `[f32; 12]` array.
    pub fn from_cols_array(m: &[f32; 12]) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_cols_array(&[m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]]),
            translation: Vec3::new(m[9], m[10], m[11]),
        };
    }

    /// Returns the affine transform as a column-major `[f32; 12]` array.
    pub fn to_cols_array(self) -> [f32; 12] {
        return [
            self.matrix3.x_axis.x,
            self.matrix3.x_axis.y,
            self.matrix3.x_axis.z,
            self.matrix3.y_axis.x,
            self.matrix3.y_axis.y,
            self.matrix3.y_axis.z,
            self.matrix3.z_axis.x,
            self.matrix3.z_axis.y,
            self.matrix3.z_axis.z,
            self.translation.x,
            self.translation.y,
            self.translation.z,
        ];
    }

    /// Builds an affine transform from a column-major `[[f32; 3]; 4]` array.
    pub fn from_cols_array_2d(m: &[[f32; 3]; 4]) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_cols(
                Vec3::from_array(m[0]),
                Vec3::from_array(m[1]),
                Vec3::from_array(m[2]),
            ),
            translation: Vec3::from_array(m[3]),
        };
    }

    /// Returns the affine transform as a column-major `[[f32; 3]; 4]` array.
    pub fn to_cols_array_2d(self) -> [[f32; 3]; 4] {
        return [
            self.matrix3.x_axis.to_array(),
            self.matrix3.y_axis.to_array(),
            self.matrix3.z_axis.to_array(),
            self.translation.to_array(),
        ];
    }

    /// Builds a scale transform.
    pub fn from_scale(scale: Vec3) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_scale(scale),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a pure rotation transform from a quaternion.
    pub fn from_quat(rotation: Quat) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_quat(rotation),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a rotation transform around an axis.
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_axis_angle(axis, angle),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a rotation transform around the X axis.
    pub fn from_rotation_x(angle: f32) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_rotation_x(angle),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a rotation transform around the Y axis.
    pub fn from_rotation_y(angle: f32) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_rotation_y(angle),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a rotation transform around the Z axis.
    pub fn from_rotation_z(angle: f32) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_rotation_z(angle),
            translation: Vec3::ZERO,
        };
    }

    /// Builds a translation transform.
    pub const fn from_translation(translation: Vec3) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::IDENTITY,
            translation,
        };
    }

    /// Builds an affine transform from a linear 3x3 matrix.
    pub const fn from_mat3(mat3: Mat3) -> Affine3A {
        return Affine3A {
            matrix3: mat3,
            translation: Vec3::ZERO,
        };
    }

    /// Builds an affine transform from a linear matrix and translation.
    pub const fn from_mat3_translation(mat3: Mat3, translation: Vec3) -> Affine3A {
        return Affine3A {
            matrix3: mat3,
            translation,
        };
    }

    /// Builds an affine transform from rotation and translation.
    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_quat(rotation),
            translation,
        };
    }

    /// Builds an affine transform from scale, rotation and translation.
    pub fn from_scale_rotation_translation(
        scale: Vec3,
        rotation: Quat,
        translation: Vec3,
    ) -> Affine3A {
        let rotation_matrix = Mat3::from_quat(rotation);
        return Affine3A {
            matrix3: Mat3::from_cols(
                rotation_matrix.x_axis * scale.x,
                rotation_matrix.y_axis * scale.y,
                rotation_matrix.z_axis * scale.z,
            ),
            translation,
        };
    }

    /// Builds an affine transform from an affine 4x4 matrix.
    pub fn from_mat4(m: Mat4) -> Affine3A {
        return Affine3A {
            matrix3: Mat3::from_cols(
                m.x_axis.truncate(),
                m.y_axis.truncate(),
                m.z_axis.truncate(),
            ),
            translation: m.w_axis.truncate(),
        };
    }

    /// Converts this affine transform to a 4x4 matrix.
    pub fn to_mat4(self) -> Mat4 {
        return Mat4::from_cols(
            self.matrix3.x_axis.extend(0.0),
            self.matrix3.y_axis.extend(0.0),
            self.matrix3.z_axis.extend(0.0),
            self.translation.extend(1.0),
        );
    }

    /// Extracts scale, rotation and translation from this transform.
    pub fn to_scale_rotation_translation(self) -> (Vec3, Quat, Vec3) {
        let det = self.matrix3.determinant();
        if det == 0.0 {
            return (Vec3::ZERO, Quat::IDENTITY, self.translation);
        }
        let scale = Vec3::new(
            self.matrix3.x_axis.length() * det.signum(),
            self.matrix3.y_axis.length(),
            self.matrix3.z_axis.length(),
        );
        if scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0 {
            return (Vec3::ZERO, Quat::IDENTITY, self.translation);
        }
        let inv_scale = Vec3::new(1.0 / scale.x, 1.0 / scale.y, 1.0 / scale.z);
        let rotation_matrix = Mat3::from_cols(
            self.matrix3.x_axis * inv_scale.x,
            self.matrix3.y_axis * inv_scale.y,
            self.matrix3.z_axis * inv_scale.z,
        );
        return (scale, Quat::from_mat3(&rotation_matrix), self.translation);
    }

    /// Transforms a 3D point.
    pub fn transform_point3(&self, rhs: Vec3) -> Vec3 {
        return self.matrix3 * rhs + self.translation;
    }

    /// Transforms a 3D direction vector, ignoring translation.
    pub fn transform_vector3(&self, rhs: Vec3) -> Vec3 {
        return self.matrix3 * rhs;
    }

    /// Returns the inverse affine transform.
    pub fn inverse(&self) -> Affine3A {
        let inv_m = self.matrix3.inverse();
        let inv_t = -(inv_m * self.translation);
        return Affine3A {
            matrix3: inv_m,
            translation: inv_t,
        };
    }

    /// Returns true when all components are finite.
    pub fn is_finite(&self) -> bool {
        return self.matrix3.is_finite() && self.translation.is_finite();
    }
}

impl Default for Affine3A {
    fn default() -> Affine3A {
        return Affine3A::IDENTITY;
    }
}

impl From<Affine3A> for Mat4 {
    fn from(a: Affine3A) -> Mat4 {
        return a.to_mat4();
    }
}

impl From<Mat4> for Affine3A {
    fn from(m: Mat4) -> Affine3A {
        return Affine3A::from_mat4(m);
    }
}

impl Mul<Affine3A> for Affine3A {
    type Output = Affine3A;
    fn mul(self, rhs: Affine3A) -> Affine3A {
        return Affine3A {
            matrix3: self.matrix3 * rhs.matrix3,
            translation: self.matrix3 * rhs.translation + self.translation,
        };
    }
}

impl Mul<Vec3> for Affine3A {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Vec3 {
        return self.transform_point3(rhs);
    }
}

impl Mul<Mat4> for Affine3A {
    type Output = Mat4;
    fn mul(self, rhs: Mat4) -> Mat4 {
        return self.to_mat4() * rhs;
    }
}

impl Mul<Affine3A> for Mat4 {
    type Output = Mat4;
    fn mul(self, rhs: Affine3A) -> Mat4 {
        return self * rhs.to_mat4();
    }
}

impl MulAssign<Affine3A> for Affine3A {
    fn mul_assign(&mut self, rhs: Affine3A) {
        let result = *self * rhs;
        *self = result;
        return;
    }
}

impl MulAssign<Affine3A> for Mat4 {
    fn mul_assign(&mut self, rhs: Affine3A) {
        let result = *self * rhs.to_mat4();
        *self = result;
        return;
    }
}
