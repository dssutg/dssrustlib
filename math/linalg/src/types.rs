//! Vector, matrix and quaternion data structures for `linalg`.

use crate::scalar::{f16, Scalar};
use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, Neg, Sub, SubAssign};

/// Fixed-length vector of scalar components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector<T, const N: usize> {
    /// Components in `x, y, z, w` order.
    pub data: [T; N],
}

impl<T, const N: usize> Vector<T, N> {
    /// Builds a vector from an array of components.
    pub fn from_array(data: [T; N]) -> Vector<T, N> {
        return Vector { data };
    }
}

impl<T: Scalar, const N: usize> Vector<T, N> {
    /// Builds a vector from an array of components.
    pub fn new(data: [T; N]) -> Vector<T, N> {
        return Vector { data };
    }

    /// Builds a vector whose components are all zero.
    pub fn zero() -> Vector<T, N> {
        return Vector { data: [T::ZERO; N] };
    }

    /// First component (`x`).
    pub fn x(self) -> T {
        return self.data[0];
    }

    /// Second component (`y`), when present.
    pub fn y(self) -> T {
        return self.data[1];
    }

    /// Third component (`z`), when present.
    pub fn z(self) -> T {
        return self.data[2];
    }

    /// Fourth component (`w`), when present.
    pub fn w(self) -> T {
        return self.data[3];
    }

    /// `(x, y)` swizzle.
    pub fn xy(self) -> Vector<T, 2> {
        return Vector::new([self.data[0], self.data[1]]);
    }

    /// `(x, z)` swizzle.
    pub fn xz(self) -> Vector<T, 2> {
        return Vector::new([self.data[0], self.data[2]]);
    }

    /// `(y, z)` swizzle.
    pub fn yz(self) -> Vector<T, 2> {
        return Vector::new([self.data[1], self.data[2]]);
    }

    /// `(z, w)` swizzle.
    pub fn zw(self) -> Vector<T, 2> {
        return Vector::new([self.data[2], self.data[3]]);
    }

    /// `(y, x)` swizzle.
    pub fn yx(self) -> Vector<T, 2> {
        return Vector::new([self.data[1], self.data[0]]);
    }

    /// `(z, y)` swizzle.
    pub fn zy(self) -> Vector<T, 2> {
        return Vector::new([self.data[2], self.data[1]]);
    }

    /// `(x, y, z)` swizzle.
    pub fn xyz(self) -> Vector<T, 3> {
        return Vector::new([self.data[0], self.data[1], self.data[2]]);
    }

    /// `(x, z, y)` swizzle.
    pub fn xzy(self) -> Vector<T, 3> {
        return Vector::new([self.data[0], self.data[2], self.data[1]]);
    }

    /// `(y, x, z)` swizzle.
    pub fn yxz(self) -> Vector<T, 3> {
        return Vector::new([self.data[1], self.data[0], self.data[2]]);
    }

    /// `(y, z, x)` swizzle.
    pub fn yzx(self) -> Vector<T, 3> {
        return Vector::new([self.data[1], self.data[2], self.data[0]]);
    }

    /// `(z, x, y)` swizzle.
    pub fn zxy(self) -> Vector<T, 3> {
        return Vector::new([self.data[2], self.data[0], self.data[1]]);
    }

    /// `(z, y, x)` swizzle.
    pub fn zyx(self) -> Vector<T, 3> {
        return Vector::new([self.data[2], self.data[1], self.data[0]]);
    }

    /// `(y, z, w)` swizzle.
    pub fn yzw(self) -> Vector<T, 3> {
        return Vector::new([self.data[1], self.data[2], self.data[3]]);
    }

    /// `(x, z, w)` swizzle.
    pub fn xzw(self) -> Vector<T, 3> {
        return Vector::new([self.data[0], self.data[2], self.data[3]]);
    }

    /// `(x, y, z, w)` swizzle.
    pub fn xyzw(self) -> Vector<T, 4> {
        return Vector::new([self.data[0], self.data[1], self.data[2], self.data[3]]);
    }
}

impl<T: Scalar, const N: usize> Index<usize> for Vector<T, N> {
    type Output = T;
    fn index(&self, index: usize) -> &T {
        return &self.data[index];
    }
}

impl<T: Scalar, const N: usize> IndexMut<usize> for Vector<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        return &mut self.data[index];
    }
}

impl<T: Scalar, const N: usize> Default for Vector<T, N> {
    fn default() -> Vector<T, N> {
        return Vector::zero();
    }
}

impl<T: Scalar, const N: usize> Add for Vector<T, N> {
    type Output = Vector<T, N>;
    fn add(self, rhs: Vector<T, N>) -> Vector<T, N> {
        let mut out = [T::ZERO; N];
        for i in 0..N {
            out[i] = self.data[i] + rhs.data[i];
        }
        return Vector::new(out);
    }
}

impl<T: Scalar, const N: usize> Sub for Vector<T, N> {
    type Output = Vector<T, N>;
    fn sub(self, rhs: Vector<T, N>) -> Vector<T, N> {
        let mut out = [T::ZERO; N];
        for i in 0..N {
            out[i] = self.data[i] - rhs.data[i];
        }
        return Vector::new(out);
    }
}

impl<T: Scalar, const N: usize> AddAssign for Vector<T, N> {
    fn add_assign(&mut self, rhs: Vector<T, N>) {
        for i in 0..N {
            self.data[i] = self.data[i] + rhs.data[i];
        }
        return;
    }
}

impl<T: Scalar, const N: usize> SubAssign for Vector<T, N> {
    fn sub_assign(&mut self, rhs: Vector<T, N>) {
        for i in 0..N {
            self.data[i] = self.data[i] - rhs.data[i];
        }
        return;
    }
}

impl<T: Scalar, const N: usize> Neg for Vector<T, N> {
    type Output = Vector<T, N>;
    fn neg(self) -> Vector<T, N> {
        let mut out = [T::ZERO; N];
        for i in 0..N {
            out[i] = -self.data[i];
        }
        return Vector::new(out);
    }
}

impl<T: Scalar, const N: usize> Mul<T> for Vector<T, N> {
    type Output = Vector<T, N>;
    fn mul(self, rhs: T) -> Vector<T, N> {
        let mut out = [T::ZERO; N];
        for i in 0..N {
            out[i] = self.data[i] * rhs;
        }
        return Vector::new(out);
    }
}

impl<T: Scalar, const N: usize> Div<T> for Vector<T, N> {
    type Output = Vector<T, N>;
    fn div(self, rhs: T) -> Vector<T, N> {
        let mut out = [T::ZERO; N];
        for i in 0..N {
            out[i] = self.data[i] / rhs;
        }
        return Vector::new(out);
    }
}

impl<T: Scalar> Mul<Vector<T, 2>> for f32 {
    type Output = Vector<T, 2>;
    fn mul(self, rhs: Vector<T, 2>) -> Vector<T, 2> {
        return rhs * T::from_f64(self as f64);
    }
}

impl<T: Scalar> Mul<Vector<T, 2>> for f64 {
    type Output = Vector<T, 2>;
    fn mul(self, rhs: Vector<T, 2>) -> Vector<T, 2> {
        return rhs * T::from_f64(self);
    }
}

impl<T: Scalar> Mul<Vector<T, 2>> for f16 {
    type Output = Vector<T, 2>;
    fn mul(self, rhs: Vector<T, 2>) -> Vector<T, 2> {
        return rhs * T::from_f64(self.to_f64());
    }
}

impl<T: Scalar> Mul<Vector<T, 3>> for f32 {
    type Output = Vector<T, 3>;
    fn mul(self, rhs: Vector<T, 3>) -> Vector<T, 3> {
        return rhs * T::from_f64(self as f64);
    }
}

impl<T: Scalar> Mul<Vector<T, 3>> for f64 {
    type Output = Vector<T, 3>;
    fn mul(self, rhs: Vector<T, 3>) -> Vector<T, 3> {
        return rhs * T::from_f64(self);
    }
}

impl<T: Scalar> Mul<Vector<T, 3>> for f16 {
    type Output = Vector<T, 3>;
    fn mul(self, rhs: Vector<T, 3>) -> Vector<T, 3> {
        return rhs * T::from_f64(self.to_f64());
    }
}

impl<T: Scalar> Mul<Vector<T, 4>> for f32 {
    type Output = Vector<T, 4>;
    fn mul(self, rhs: Vector<T, 4>) -> Vector<T, 4> {
        return rhs * T::from_f64(self as f64);
    }
}

impl<T: Scalar> Mul<Vector<T, 4>> for f64 {
    type Output = Vector<T, 4>;
    fn mul(self, rhs: Vector<T, 4>) -> Vector<T, 4> {
        return rhs * T::from_f64(self);
    }
}

impl<T: Scalar> Mul<Vector<T, 4>> for f16 {
    type Output = Vector<T, 4>;
    fn mul(self, rhs: Vector<T, 4>) -> Vector<T, 4> {
        return rhs * T::from_f64(self.to_f64());
    }
}

/// Dense row-major matrix with `R` rows and `C` columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix<T, const R: usize, const C: usize> {
    /// Rows of components.
    pub m: [[T; C]; R],
}

impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Builds a matrix from row arrays.
    pub fn new(m: [[T; C]; R]) -> Matrix<T, R, C> {
        return Matrix { m };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Builds a zero-filled matrix.
    pub fn zero() -> Matrix<T, R, C> {
        return Matrix {
            m: [[T::ZERO; C]; R],
        };
    }

    /// Returns component at `(row, column)`.
    pub fn get(&self, row: usize, column: usize) -> T {
        return self.m[row][column];
    }

    /// Sets component at `(row, column)`.
    pub fn set(&mut self, row: usize, column: usize, value: T) {
        self.m[row][column] = value;
        return;
    }
}

impl<T: Scalar, const N: usize> Matrix<T, N, N> {
    /// Builds the `N x N` identity matrix.
    pub fn identity() -> Matrix<T, N, N> {
        let mut out = [[T::ZERO; N]; N];
        for i in 0..N {
            out[i][i] = T::ONE;
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
    type Output = T;
    fn index(&self, index: (usize, usize)) -> &T {
        return &self.m[index.0][index.1];
    }
}

impl<T: Scalar, const R: usize, const C: usize> IndexMut<(usize, usize)> for Matrix<T, R, C> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut T {
        return &mut self.m[index.0][index.1];
    }
}

impl<T: Scalar, const R: usize, const C: usize> Default for Matrix<T, R, C> {
    fn default() -> Matrix<T, R, C> {
        return Matrix::zero();
    }
}

impl<T: Scalar, const R: usize, const C: usize> Add for Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;
    fn add(self, rhs: Matrix<T, R, C>) -> Matrix<T, R, C> {
        let mut out = [[T::ZERO; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = self.m[r][c] + rhs.m[r][c];
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Sub for Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;
    fn sub(self, rhs: Matrix<T, R, C>) -> Matrix<T, R, C> {
        let mut out = [[T::ZERO; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = self.m[r][c] - rhs.m[r][c];
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Neg for Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;
    fn neg(self) -> Matrix<T, R, C> {
        let mut out = [[T::ZERO; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = -self.m[r][c];
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Mul<T> for Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;
    fn mul(self, rhs: T) -> Matrix<T, R, C> {
        let mut out = [[T::ZERO; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = self.m[r][c] * rhs;
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Div<T> for Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;
    fn div(self, rhs: T) -> Matrix<T, R, C> {
        let mut out = [[T::ZERO; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = self.m[r][c] / rhs;
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize, const K: usize> Mul<Matrix<T, C, K>>
    for Matrix<T, R, C>
{
    type Output = Matrix<T, R, K>;
    fn mul(self, rhs: Matrix<T, C, K>) -> Matrix<T, R, K> {
        let mut out = [[T::ZERO; K]; R];
        for r in 0..R {
            for c in 0..K {
                let mut sum: T = T::ZERO;
                for k in 0..C {
                    sum = sum + self.m[r][k] * rhs.m[k][c];
                }
                out[r][c] = sum;
            }
        }
        return Matrix { m: out };
    }
}

impl<T: Scalar, const R: usize, const C: usize> Mul<Vector<T, C>> for Matrix<T, R, C> {
    type Output = Vector<T, R>;
    fn mul(self, rhs: Vector<T, C>) -> Vector<T, R> {
        let mut out = [T::ZERO; R];
        for r in 0..R {
            let mut sum: T = T::ZERO;
            for c in 0..C {
                sum = sum + self.m[r][c] * rhs.data[c];
            }
            out[r] = sum;
        }
        return Vector::new(out);
    }
}

/// Quaternion with scalar `w` and vector parts `x`, `y`, `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion<T> {
    /// Real (scalar) component.
    pub w: T,
    /// First imaginary component.
    pub x: T,
    /// Second imaginary component.
    pub y: T,
    /// Third imaginary component.
    pub z: T,
}

impl<T: Scalar> Quaternion<T> {
    /// Builds a quaternion from `w, x, y, z`.
    pub fn new(w: T, x: T, y: T, z: T) -> Quaternion<T> {
        return Quaternion { w, x, y, z };
    }

    /// Builds the zero quaternion.
    pub fn zero() -> Quaternion<T> {
        return Quaternion {
            w: T::ZERO,
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
        };
    }

    /// Builds the identity quaternion `(1, 0, 0, 0)`.
    pub fn identity() -> Quaternion<T> {
        return Quaternion {
            w: T::ONE,
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
        };
    }

    /// Returns the `(x, y, z)` vector part.
    pub fn xyz(self) -> Vector<T, 3> {
        return Vector::new([self.x, self.y, self.z]);
    }
}

impl<T: Scalar> Add for Quaternion<T> {
    type Output = Quaternion<T>;
    fn add(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return Quaternion {
            w: self.w + rhs.w,
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        };
    }
}

impl<T: Scalar> Sub for Quaternion<T> {
    type Output = Quaternion<T>;
    fn sub(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return Quaternion {
            w: self.w - rhs.w,
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        };
    }
}

impl<T: Scalar> Neg for Quaternion<T> {
    type Output = Quaternion<T>;
    fn neg(self) -> Quaternion<T> {
        return Quaternion {
            w: -self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        };
    }
}

impl<T: Scalar> Mul<T> for Quaternion<T> {
    type Output = Quaternion<T>;
    fn mul(self, rhs: T) -> Quaternion<T> {
        return Quaternion {
            w: self.w * rhs,
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        };
    }
}

impl<T: Scalar> Div<T> for Quaternion<T> {
    type Output = Quaternion<T>;
    fn div(self, rhs: T) -> Quaternion<T> {
        return Quaternion {
            w: self.w / rhs,
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        };
    }
}

impl<T: Scalar> Mul<Quaternion<T>> for Quaternion<T> {
    type Output = Quaternion<T>;
    fn mul(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return Quaternion {
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y + self.y * rhs.w + self.z * rhs.x - self.x * rhs.z,
            z: self.w * rhs.z + self.z * rhs.w + self.x * rhs.y - self.y * rhs.x,
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        };
    }
}

impl<T: Scalar> Mul<Quaternion<T>> for f32 {
    type Output = Quaternion<T>;
    fn mul(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return rhs * T::from_f64(self as f64);
    }
}

impl<T: Scalar> Mul<Quaternion<T>> for f64 {
    type Output = Quaternion<T>;
    fn mul(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return rhs * T::from_f64(self);
    }
}

impl<T: Scalar> Mul<Quaternion<T>> for f16 {
    type Output = Quaternion<T>;
    fn mul(self, rhs: Quaternion<T>) -> Quaternion<T> {
        return rhs * T::from_f64(self.to_f64());
    }
}

/// 2-component vector of `T`.
pub type Vector2<T> = Vector<T, 2>;
/// 3-component vector of `T`.
pub type Vector3<T> = Vector<T, 3>;
/// 4-component vector of `T`.
pub type Vector4<T> = Vector<T, 4>;
/// 2-component `f32`-precision vector of `f16` components.
pub type Vector2f16 = Vector<f16, 2>;
/// 3-component `f32`-precision vector of `f16` components.
pub type Vector3f16 = Vector<f16, 3>;
/// 4-component `f32`-precision vector of `f16` components.
pub type Vector4f16 = Vector<f16, 4>;
/// 2-component vector of `f32` components.
pub type Vector2f32 = Vector<f32, 2>;
/// 3-component vector of `f32` components.
pub type Vector3f32 = Vector<f32, 3>;
/// 4-component vector of `f32` components.
pub type Vector4f32 = Vector<f32, 4>;
/// 2-component vector of `f64` components.
pub type Vector2f64 = Vector<f64, 2>;
/// 3-component vector of `f64` components.
pub type Vector3f64 = Vector<f64, 3>;
/// 4-component vector of `f64` components.
pub type Vector4f64 = Vector<f64, 4>;
/// Matrix with 1 rows and 1 columns of `T`.
pub type Matrix1x1<T> = Matrix<T, 1, 1>;
/// Matrix with 1 rows and 1 columns of `f16` components.
pub type Matrix1x1f16 = Matrix<f16, 1, 1>;
/// Matrix with 1 rows and 1 columns of `f32` components.
pub type Matrix1x1f32 = Matrix<f32, 1, 1>;
/// Matrix with 1 rows and 1 columns of `f64` components.
pub type Matrix1x1f64 = Matrix<f64, 1, 1>;
/// Matrix with 1 rows and 2 columns of `T`.
pub type Matrix1x2<T> = Matrix<T, 1, 2>;
/// Matrix with 1 rows and 2 columns of `f16` components.
pub type Matrix1x2f16 = Matrix<f16, 1, 2>;
/// Matrix with 1 rows and 2 columns of `f32` components.
pub type Matrix1x2f32 = Matrix<f32, 1, 2>;
/// Matrix with 1 rows and 2 columns of `f64` components.
pub type Matrix1x2f64 = Matrix<f64, 1, 2>;
/// Matrix with 1 rows and 3 columns of `T`.
pub type Matrix1x3<T> = Matrix<T, 1, 3>;
/// Matrix with 1 rows and 3 columns of `f16` components.
pub type Matrix1x3f16 = Matrix<f16, 1, 3>;
/// Matrix with 1 rows and 3 columns of `f32` components.
pub type Matrix1x3f32 = Matrix<f32, 1, 3>;
/// Matrix with 1 rows and 3 columns of `f64` components.
pub type Matrix1x3f64 = Matrix<f64, 1, 3>;
/// Matrix with 1 rows and 4 columns of `T`.
pub type Matrix1x4<T> = Matrix<T, 1, 4>;
/// Matrix with 1 rows and 4 columns of `f16` components.
pub type Matrix1x4f16 = Matrix<f16, 1, 4>;
/// Matrix with 1 rows and 4 columns of `f32` components.
pub type Matrix1x4f32 = Matrix<f32, 1, 4>;
/// Matrix with 1 rows and 4 columns of `f64` components.
pub type Matrix1x4f64 = Matrix<f64, 1, 4>;
/// Matrix with 2 rows and 1 columns of `T`.
pub type Matrix2x1<T> = Matrix<T, 2, 1>;
/// Matrix with 2 rows and 1 columns of `f16` components.
pub type Matrix2x1f16 = Matrix<f16, 2, 1>;
/// Matrix with 2 rows and 1 columns of `f32` components.
pub type Matrix2x1f32 = Matrix<f32, 2, 1>;
/// Matrix with 2 rows and 1 columns of `f64` components.
pub type Matrix2x1f64 = Matrix<f64, 2, 1>;
/// Matrix with 2 rows and 2 columns of `T`.
pub type Matrix2x2<T> = Matrix<T, 2, 2>;
/// Matrix with 2 rows and 2 columns of `f16` components.
pub type Matrix2x2f16 = Matrix<f16, 2, 2>;
/// Matrix with 2 rows and 2 columns of `f32` components.
pub type Matrix2x2f32 = Matrix<f32, 2, 2>;
/// Matrix with 2 rows and 2 columns of `f64` components.
pub type Matrix2x2f64 = Matrix<f64, 2, 2>;
/// Matrix with 2 rows and 3 columns of `T`.
pub type Matrix2x3<T> = Matrix<T, 2, 3>;
/// Matrix with 2 rows and 3 columns of `f16` components.
pub type Matrix2x3f16 = Matrix<f16, 2, 3>;
/// Matrix with 2 rows and 3 columns of `f32` components.
pub type Matrix2x3f32 = Matrix<f32, 2, 3>;
/// Matrix with 2 rows and 3 columns of `f64` components.
pub type Matrix2x3f64 = Matrix<f64, 2, 3>;
/// Matrix with 2 rows and 4 columns of `T`.
pub type Matrix2x4<T> = Matrix<T, 2, 4>;
/// Matrix with 2 rows and 4 columns of `f16` components.
pub type Matrix2x4f16 = Matrix<f16, 2, 4>;
/// Matrix with 2 rows and 4 columns of `f32` components.
pub type Matrix2x4f32 = Matrix<f32, 2, 4>;
/// Matrix with 2 rows and 4 columns of `f64` components.
pub type Matrix2x4f64 = Matrix<f64, 2, 4>;
/// Matrix with 3 rows and 1 columns of `T`.
pub type Matrix3x1<T> = Matrix<T, 3, 1>;
/// Matrix with 3 rows and 1 columns of `f16` components.
pub type Matrix3x1f16 = Matrix<f16, 3, 1>;
/// Matrix with 3 rows and 1 columns of `f32` components.
pub type Matrix3x1f32 = Matrix<f32, 3, 1>;
/// Matrix with 3 rows and 1 columns of `f64` components.
pub type Matrix3x1f64 = Matrix<f64, 3, 1>;
/// Matrix with 3 rows and 2 columns of `T`.
pub type Matrix3x2<T> = Matrix<T, 3, 2>;
/// Matrix with 3 rows and 2 columns of `f16` components.
pub type Matrix3x2f16 = Matrix<f16, 3, 2>;
/// Matrix with 3 rows and 2 columns of `f32` components.
pub type Matrix3x2f32 = Matrix<f32, 3, 2>;
/// Matrix with 3 rows and 2 columns of `f64` components.
pub type Matrix3x2f64 = Matrix<f64, 3, 2>;
/// Matrix with 3 rows and 3 columns of `T`.
pub type Matrix3x3<T> = Matrix<T, 3, 3>;
/// Matrix with 3 rows and 3 columns of `f16` components.
pub type Matrix3x3f16 = Matrix<f16, 3, 3>;
/// Matrix with 3 rows and 3 columns of `f32` components.
pub type Matrix3x3f32 = Matrix<f32, 3, 3>;
/// Matrix with 3 rows and 3 columns of `f64` components.
pub type Matrix3x3f64 = Matrix<f64, 3, 3>;
/// Matrix with 3 rows and 4 columns of `T`.
pub type Matrix3x4<T> = Matrix<T, 3, 4>;
/// Matrix with 3 rows and 4 columns of `f16` components.
pub type Matrix3x4f16 = Matrix<f16, 3, 4>;
/// Matrix with 3 rows and 4 columns of `f32` components.
pub type Matrix3x4f32 = Matrix<f32, 3, 4>;
/// Matrix with 3 rows and 4 columns of `f64` components.
pub type Matrix3x4f64 = Matrix<f64, 3, 4>;
/// Matrix with 4 rows and 1 columns of `T`.
pub type Matrix4x1<T> = Matrix<T, 4, 1>;
/// Matrix with 4 rows and 1 columns of `f16` components.
pub type Matrix4x1f16 = Matrix<f16, 4, 1>;
/// Matrix with 4 rows and 1 columns of `f32` components.
pub type Matrix4x1f32 = Matrix<f32, 4, 1>;
/// Matrix with 4 rows and 1 columns of `f64` components.
pub type Matrix4x1f64 = Matrix<f64, 4, 1>;
/// Matrix with 4 rows and 2 columns of `T`.
pub type Matrix4x2<T> = Matrix<T, 4, 2>;
/// Matrix with 4 rows and 2 columns of `f16` components.
pub type Matrix4x2f16 = Matrix<f16, 4, 2>;
/// Matrix with 4 rows and 2 columns of `f32` components.
pub type Matrix4x2f32 = Matrix<f32, 4, 2>;
/// Matrix with 4 rows and 2 columns of `f64` components.
pub type Matrix4x2f64 = Matrix<f64, 4, 2>;
/// Matrix with 4 rows and 3 columns of `T`.
pub type Matrix4x3<T> = Matrix<T, 4, 3>;
/// Matrix with 4 rows and 3 columns of `f16` components.
pub type Matrix4x3f16 = Matrix<f16, 4, 3>;
/// Matrix with 4 rows and 3 columns of `f32` components.
pub type Matrix4x3f32 = Matrix<f32, 4, 3>;
/// Matrix with 4 rows and 3 columns of `f64` components.
pub type Matrix4x3f64 = Matrix<f64, 4, 3>;
/// Matrix with 4 rows and 4 columns of `T`.
pub type Matrix4x4<T> = Matrix<T, 4, 4>;
/// Matrix with 4 rows and 4 columns of `f16` components.
pub type Matrix4x4f16 = Matrix<f16, 4, 4>;
/// Matrix with 4 rows and 4 columns of `f32` components.
pub type Matrix4x4f32 = Matrix<f32, 4, 4>;
/// Matrix with 4 rows and 4 columns of `f64` components.
pub type Matrix4x4f64 = Matrix<f64, 4, 4>;
/// Square 1x1 matrix of `T`.
pub type Matrix1<T> = Matrix<T, 1, 1>;
/// Square 1x1 matrix of `f16` components.
pub type Matrix1f16 = Matrix<f16, 1, 1>;
/// Square 1x1 matrix of `f32` components.
pub type Matrix1f32 = Matrix<f32, 1, 1>;
/// Square 1x1 matrix of `f64` components.
pub type Matrix1f64 = Matrix<f64, 1, 1>;
/// Square 2x2 matrix of `T`.
pub type Matrix2<T> = Matrix<T, 2, 2>;
/// Square 2x2 matrix of `f16` components.
pub type Matrix2f16 = Matrix<f16, 2, 2>;
/// Square 2x2 matrix of `f32` components.
pub type Matrix2f32 = Matrix<f32, 2, 2>;
/// Square 2x2 matrix of `f64` components.
pub type Matrix2f64 = Matrix<f64, 2, 2>;
/// Square 3x3 matrix of `T`.
pub type Matrix3<T> = Matrix<T, 3, 3>;
/// Square 3x3 matrix of `f16` components.
pub type Matrix3f16 = Matrix<f16, 3, 3>;
/// Square 3x3 matrix of `f32` components.
pub type Matrix3f32 = Matrix<f32, 3, 3>;
/// Square 3x3 matrix of `f64` components.
pub type Matrix3f64 = Matrix<f64, 3, 3>;
/// Square 4x4 matrix of `T`.
pub type Matrix4<T> = Matrix<T, 4, 4>;
/// Square 4x4 matrix of `f16` components.
pub type Matrix4f16 = Matrix<f16, 4, 4>;
/// Square 4x4 matrix of `f32` components.
pub type Matrix4f32 = Matrix<f32, 4, 4>;
/// Square 4x4 matrix of `f64` components.
pub type Matrix4f64 = Matrix<f64, 4, 4>;
/// Quaternion of `f16` components.
pub type Quaternionf16 = Quaternion<f16>;
/// Quaternion of `f32` components.
pub type Quaternionf32 = Quaternion<f32>;
/// Quaternion of `f64` components.
pub type Quaternionf64 = Quaternion<f64>;

/// 1x1 identity matrix of `f16`.
pub const MATRIX1F16_IDENTITY: Matrix1f16 = Matrix {
    m: [[f16::from_bits(0x3c00)]],
};
/// 2x2 identity matrix of `f16`.
pub const MATRIX2F16_IDENTITY: Matrix2f16 = Matrix {
    m: [
        [f16::from_bits(0x3c00), f16::ZERO],
        [f16::ZERO, f16::from_bits(0x3c00)],
    ],
};
/// 3x3 identity matrix of `f16`.
pub const MATRIX3F16_IDENTITY: Matrix3f16 = Matrix {
    m: [
        [f16::from_bits(0x3c00), f16::ZERO, f16::ZERO],
        [f16::ZERO, f16::from_bits(0x3c00), f16::ZERO],
        [f16::ZERO, f16::ZERO, f16::from_bits(0x3c00)],
    ],
};
/// 4x4 identity matrix of `f16`.
pub const MATRIX4F16_IDENTITY: Matrix4f16 = Matrix {
    m: [
        [f16::from_bits(0x3c00), f16::ZERO, f16::ZERO, f16::ZERO],
        [f16::ZERO, f16::from_bits(0x3c00), f16::ZERO, f16::ZERO],
        [f16::ZERO, f16::ZERO, f16::from_bits(0x3c00), f16::ZERO],
        [f16::ZERO, f16::ZERO, f16::ZERO, f16::from_bits(0x3c00)],
    ],
};
/// Identity quaternion of `f16`.
pub const QUATERNIONF16_IDENTITY: Quaternionf16 = Quaternion {
    w: f16::from_bits(0x3c00),
    x: f16::ZERO,
    y: f16::ZERO,
    z: f16::ZERO,
};
/// 1x1 identity matrix of `f32`.
pub const MATRIX1F32_IDENTITY: Matrix1f32 = Matrix { m: [[1.0]] };
/// 2x2 identity matrix of `f32`.
pub const MATRIX2F32_IDENTITY: Matrix2f32 = Matrix {
    m: [[1.0, 0.0], [0.0, 1.0]],
};
/// 3x3 identity matrix of `f32`.
pub const MATRIX3F32_IDENTITY: Matrix3f32 = Matrix {
    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
};
/// 4x4 identity matrix of `f32`.
pub const MATRIX4F32_IDENTITY: Matrix4f32 = Matrix {
    m: [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ],
};
/// Identity quaternion of `f32`.
pub const QUATERNIONF32_IDENTITY: Quaternionf32 = Quaternion {
    w: 1.0,
    x: 0.0,
    y: 0.0,
    z: 0.0,
};
/// 1x1 identity matrix of `f64`.
pub const MATRIX1F64_IDENTITY: Matrix1f64 = Matrix { m: [[1.0]] };
/// 2x2 identity matrix of `f64`.
pub const MATRIX2F64_IDENTITY: Matrix2f64 = Matrix {
    m: [[1.0, 0.0], [0.0, 1.0]],
};
/// 3x3 identity matrix of `f64`.
pub const MATRIX3F64_IDENTITY: Matrix3f64 = Matrix {
    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
};
/// 4x4 identity matrix of `f64`.
pub const MATRIX4F64_IDENTITY: Matrix4f64 = Matrix {
    m: [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ],
};
/// Identity quaternion of `f64`.
pub const QUATERNIONF64_IDENTITY: Quaternionf64 = Quaternion {
    w: 1.0,
    x: 0.0,
    y: 0.0,
    z: 0.0,
};
/// Positive X unit vector of `Vector2f16`.
pub const VECTOR2F16_X_AXIS: Vector2f16 = Vector2f16 {
    data: [f16::from_bits(0x3c00), f16::ZERO],
};
/// Positive Y unit vector of `Vector2f16`.
pub const VECTOR2F16_Y_AXIS: Vector2f16 = Vector2f16 {
    data: [f16::ZERO, f16::from_bits(0x3c00)],
};
/// Positive X unit vector of `Vector2f32`.
pub const VECTOR2F32_X_AXIS: Vector2f32 = Vector2f32 { data: [1.0, 0.0] };
/// Positive Y unit vector of `Vector2f32`.
pub const VECTOR2F32_Y_AXIS: Vector2f32 = Vector2f32 { data: [0.0, 1.0] };
/// Positive X unit vector of `Vector2f64`.
pub const VECTOR2F64_X_AXIS: Vector2f64 = Vector2f64 { data: [1.0, 0.0] };
/// Positive Y unit vector of `Vector2f64`.
pub const VECTOR2F64_Y_AXIS: Vector2f64 = Vector2f64 { data: [0.0, 1.0] };
/// Positive X unit vector of `Vector3f16`.
pub const VECTOR3F16_X_AXIS: Vector3f16 = Vector3f16 {
    data: [f16::from_bits(0x3c00), f16::ZERO, f16::ZERO],
};
/// Positive Y unit vector of `Vector3f16`.
pub const VECTOR3F16_Y_AXIS: Vector3f16 = Vector3f16 {
    data: [f16::ZERO, f16::from_bits(0x3c00), f16::ZERO],
};
/// Positive Z unit vector of `Vector3f16`.
pub const VECTOR3F16_Z_AXIS: Vector3f16 = Vector3f16 {
    data: [f16::ZERO, f16::ZERO, f16::from_bits(0x3c00)],
};
/// Positive X unit vector of `Vector3f32`.
pub const VECTOR3F32_X_AXIS: Vector3f32 = Vector3f32 {
    data: [1.0, 0.0, 0.0],
};
/// Positive Y unit vector of `Vector3f32`.
pub const VECTOR3F32_Y_AXIS: Vector3f32 = Vector3f32 {
    data: [0.0, 1.0, 0.0],
};
/// Positive Z unit vector of `Vector3f32`.
pub const VECTOR3F32_Z_AXIS: Vector3f32 = Vector3f32 {
    data: [0.0, 0.0, 1.0],
};
/// Positive X unit vector of `Vector3f64`.
pub const VECTOR3F64_X_AXIS: Vector3f64 = Vector3f64 {
    data: [1.0, 0.0, 0.0],
};
/// Positive Y unit vector of `Vector3f64`.
pub const VECTOR3F64_Y_AXIS: Vector3f64 = Vector3f64 {
    data: [0.0, 1.0, 0.0],
};
/// Positive Z unit vector of `Vector3f64`.
pub const VECTOR3F64_Z_AXIS: Vector3f64 = Vector3f64 {
    data: [0.0, 0.0, 1.0],
};
/// Positive X unit vector of `Vector4f16`.
pub const VECTOR4F16_X_AXIS: Vector4f16 = Vector4f16 {
    data: [f16::from_bits(0x3c00), f16::ZERO, f16::ZERO, f16::ZERO],
};
/// Positive Y unit vector of `Vector4f16`.
pub const VECTOR4F16_Y_AXIS: Vector4f16 = Vector4f16 {
    data: [f16::ZERO, f16::from_bits(0x3c00), f16::ZERO, f16::ZERO],
};
/// Positive Z unit vector of `Vector4f16`.
pub const VECTOR4F16_Z_AXIS: Vector4f16 = Vector4f16 {
    data: [f16::ZERO, f16::ZERO, f16::from_bits(0x3c00), f16::ZERO],
};
/// Positive X unit vector of `Vector4f32`.
pub const VECTOR4F32_X_AXIS: Vector4f32 = Vector4f32 {
    data: [1.0, 0.0, 0.0, 0.0],
};
/// Positive Y unit vector of `Vector4f32`.
pub const VECTOR4F32_Y_AXIS: Vector4f32 = Vector4f32 {
    data: [0.0, 1.0, 0.0, 0.0],
};
/// Positive Z unit vector of `Vector4f32`.
pub const VECTOR4F32_Z_AXIS: Vector4f32 = Vector4f32 {
    data: [0.0, 0.0, 1.0, 0.0],
};
/// Positive X unit vector of `Vector4f64`.
pub const VECTOR4F64_X_AXIS: Vector4f64 = Vector4f64 {
    data: [1.0, 0.0, 0.0, 0.0],
};
/// Positive Y unit vector of `Vector4f64`.
pub const VECTOR4F64_Y_AXIS: Vector4f64 = Vector4f64 {
    data: [0.0, 1.0, 0.0, 0.0],
};
/// Positive Z unit vector of `Vector4f64`.
pub const VECTOR4F64_Z_AXIS: Vector4f64 = Vector4f64 {
    data: [0.0, 0.0, 1.0, 0.0],
};
