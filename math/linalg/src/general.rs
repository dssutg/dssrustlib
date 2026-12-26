//!

use crate::scalar::Scalar;
use crate::types::*;

/// Circle constant `tau` (`2 * pi`).
pub const TAU: f64 = std::f64::consts::TAU;
/// Circle constant `pi`.
pub const PI: f64 = std::f64::consts::PI;
/// Euler's number.
pub const E: f64 = std::f64::consts::E;
/// Square root of two.
pub const SQRT_TWO: f64 = std::f64::consts::SQRT_2;
/// Square root of three.
pub const SQRT_THREE: f64 = 1.73205080756887729352744634150587236;
/// Square root of five.
pub const SQRT_FIVE: f64 = 2.23606797749978969640917366873127623;
/// Natural logarithm of two.
pub const LN2: f64 = std::f64::consts::LN_2;
/// Natural logarithm of ten.
pub const LN10: f64 = std::f64::consts::LN_10;
/// Maximum meaningful decimal digits for `f64` nudging helpers.
pub const MAX_F64_PRECISION: i32 = 16;
/// Maximum meaningful decimal digits for `f32` nudging helpers.
pub const MAX_F32_PRECISION: i32 = 8;
/// Radians per degree, `tau / 360`.
pub const RAD_PER_DEG: f64 = TAU / 360.0;
/// Degrees per radian, `360 / tau`.
pub const DEG_PER_RAD: f64 = 360.0 / TAU;

/// Dot product of two scalar floats.
pub fn scalar_dot<T: Scalar>(a: T, b: T) -> T {
    return a * b;
}

/// Dot product of two same-length vectors.
pub fn vector_dot<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T {
    let mut sum: T = T::ZERO;
    for i in 0..N {
        sum = sum + a.data[i] * b.data[i];
    }
    return sum;
}

/// Dot product of two vectors (the usual `dot` overload).
pub fn dot<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T {
    return vector_dot(a, b);
}

/// Dot product of two quaternions.
pub fn quaternion_dot<T: Scalar>(a: Quaternion<T>, b: Quaternion<T>) -> T {
    return a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z;
}

/// Scalar cross product is ordinary multiplication.
pub fn scalar_cross<T: Scalar>(a: T, b: T) -> T {
    return a * b;
}

/// 2D cross product returning the signed area scalar.
pub fn vector_cross2<T: Scalar>(a: Vector<T, 2>, b: Vector<T, 2>) -> T {
    return a.data[0] * b.data[1] - b.data[0] * a.data[1];
}

/// 3D vector cross product.
pub fn vector_cross3<T: Scalar>(a: Vector<T, 3>, b: Vector<T, 3>) -> Vector<T, 3> {
    return Vector::new([
        a.data[1] * b.data[2] - a.data[2] * b.data[1],
        a.data[2] * b.data[0] - a.data[0] * b.data[2],
        a.data[0] * b.data[1] - a.data[1] * b.data[0],
    ]);
}

/// 3D vector cross product (the usual `cross` overload).
pub fn cross<T: Scalar>(a: Vector<T, 3>, b: Vector<T, 3>) -> Vector<T, 3> {
    return vector_cross3(a, b);
}

/// Quaternion product's vector part.
pub fn quaternion_cross<T: Scalar>(q1: Quaternion<T>, q2: Quaternion<T>) -> Quaternion<T> {
    return Quaternion::new(
        q1.w * q2.w - q1.x * q2.x - q1.y * q2.y - q1.z * q2.z,
        q1.w * q2.x + q1.x * q2.w + q1.y * q2.z - q1.z * q2.y,
        q1.w * q2.y + q1.y * q2.w + q1.z * q2.x - q1.x * q2.z,
        q1.w * q2.z + q1.z * q2.w + q1.x * q2.y - q1.y * q2.x,
    );
}

/// Conjugate of a quaternion `(w, -x, -y, -z)`.
pub fn quaternion_conj<T: Scalar>(q: Quaternion<T>) -> Quaternion<T> {
    return Quaternion::new(q.w, -q.x, -q.y, -q.z);
}

/// Normalizes a vector without guarding against zero length.
pub fn vector_normalize_unchecked<T: Scalar, const N: usize>(v: Vector<T, N>) -> Vector<T, N> {
    return v / vector_length(v);
}

/// Normalizes a vector, returning the zero vector when its length is zero.
pub fn vector_normalize<T: Scalar, const N: usize>(v: Vector<T, N>) -> Vector<T, N> {
    let m: T = vector_length(v);
    if m == T::ZERO {
        return Vector::zero();
    }
    return v / m;
}

/// Normalizes a vector (the usual `normalize` overload).
pub fn normalize<T: Scalar, const N: usize>(v: Vector<T, N>) -> Vector<T, N> {
    return vector_normalize(v);
}

/// Normalizes a quaternion without checking for zero length.
pub fn quaternion_normalize_unchecked<T: Scalar>(q: Quaternion<T>) -> Quaternion<T> {
    return q / quaternion_length(q);
}

/// Normalizes a quaternion, returning the zero quaternion when its length is zero.
pub fn quaternion_normalize<T: Scalar>(q: Quaternion<T>) -> Quaternion<T> {
    let m: T = quaternion_length(q);
    if m == T::ZERO {
        return Quaternion::zero();
    }
    return q / m;
}

/// Euclidean length of a vector.
pub fn vector_length<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return vector_dot(v, v).sqrt();
}

/// Squared Euclidean length of a vector.
pub fn vector_length2<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return vector_dot(v, v);
}

/// Euclidean length of a vector (the usual `length` overload).
pub fn length<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return vector_length(v);
}

/// Squared length of a vector (the usual `length2` overload).
pub fn length2<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return vector_length2(v);
}

/// Euclidean length of a quaternion.
pub fn quaternion_length<T: Scalar>(q: Quaternion<T>) -> T {
    return quaternion_dot(q, q).sqrt();
}

/// Squared length of a quaternion.
pub fn quaternion_length2<T: Scalar>(q: Quaternion<T>) -> T {
    return quaternion_dot(q, q);
}

/// Scalar triple product `a . (b x c)`.
pub fn scalar_triple_product<T: Scalar>(a: Vector<T, 3>, b: Vector<T, 3>, c: Vector<T, 3>) -> T {
    return vector_dot(a, vector_cross3(b, c));
}

/// Vector triple product `a x (b x c)`.
pub fn vector_triple_product<T: Scalar>(
    a: Vector<T, 3>,
    b: Vector<T, 3>,
    c: Vector<T, 3>,
) -> Vector<T, 3> {
    return vector_cross3(a, vector_cross3(b, c));
}

/// Clamps a vector's length to at most `max_length`.
pub fn clamp_length<T: Scalar, const N: usize>(v: Vector<T, N>, max_length: T) -> Vector<T, N> {
    if max_length <= T::ZERO {
        return Vector::zero();
    }
    let m2: T = vector_length2(v);
    if m2 <= max_length * max_length {
        return v;
    }
    return v / m2.sqrt() * max_length;
}

/// Projects vector `x` onto the line spanned by `normal`.
pub fn projection<T: Scalar, const N: usize>(
    x: Vector<T, N>,
    normal: Vector<T, N>,
) -> Vector<T, N> {
    let normal_length2: T = vector_length2(normal);
    if normal_length2 == T::ZERO {
        return Vector::zero();
    }
    return normal * (vector_dot(x, normal) / normal_length2);
}

/// Builds the `N x N` identity matrix.
pub fn identity_matrix<T: Scalar, const N: usize>() -> Matrix<T, N, N> {
    return Matrix::identity();
}

/// Builds the `N x N` identity matrix (the usual `identity` alias).
pub fn identity<T: Scalar, const N: usize>() -> Matrix<T, N, N> {
    return Matrix::identity();
}

/// Transposes an `R x C` matrix to `C x R`.
pub fn transpose<T: Scalar, const R: usize, const C: usize>(m: Matrix<T, R, C>) -> Matrix<T, C, R> {
    let mut out = [[T::ZERO; R]; C];
    for r in 0..R {
        for c in 0..C {
            out[c][r] = m.m[r][c];
        }
    }
    return Matrix::new(out);
}

/// Multiplies two conforming matrices.
pub fn matrix_mul<T: Scalar, const R: usize, const C: usize, const K: usize>(
    a: Matrix<T, R, C>,
    b: Matrix<T, C, K>,
) -> Matrix<T, R, K> {
    return a * b;
}

/// Component-wise (Hadamard) product of two same-shaped matrices.
pub fn hadamard_product<T: Scalar, const R: usize, const C: usize>(
    a: Matrix<T, R, C>,
    b: Matrix<T, R, C>,
) -> Matrix<T, R, C> {
    let mut out = [[T::ZERO; C]; R];
    for r in 0..R {
        for c in 0..C {
            out[r][c] = a.m[r][c] * b.m[r][c];
        }
    }
    return Matrix::new(out);
}

/// Component-wise matrix product (alias of [`hadamard_product`]).
pub fn matrix_comp_mul<T: Scalar, const R: usize, const C: usize>(
    a: Matrix<T, R, C>,
    b: Matrix<T, R, C>,
) -> Matrix<T, R, C> {
    return hadamard_product(a, b);
}

/// Multiplies differently shaped matrices.
pub fn matrix_mul_differ<T: Scalar, const R: usize, const C: usize, const K: usize>(
    a: Matrix<T, R, C>,
    b: Matrix<T, C, K>,
) -> Matrix<T, R, K> {
    return a * b;
}

/// Multiplies an `R x C` matrix by a `C`-component vector.
pub fn matrix_mul_vector<T: Scalar, const R: usize, const C: usize>(
    a: Matrix<T, R, C>,
    b: Vector<T, C>,
) -> Vector<T, R> {
    return a * b;
}

/// Multiplicative inverse of a quaternion.
pub fn quaternion_inverse<T: Scalar>(q: Quaternion<T>) -> Quaternion<T> {
    let q_length2: T = quaternion_length2(q);
    if q_length2 == T::ZERO {
        return Quaternion::zero();
    }
    let inv: T = T::ONE / q_length2;
    return quaternion_conj(q) * Quaternion::new(inv, T::ZERO, T::ZERO, T::ZERO);
}

/// Quaternion product wrapper.
pub fn quaternion_mul_quaternion<T: Scalar>(q1: Quaternion<T>, q2: Quaternion<T>) -> Quaternion<T> {
    return q1 * q2;
}

/// Rotates a 3D vector by a unit quaternion.
pub fn quaternion_mul_vector3<T: Scalar>(q: Quaternion<T>, v: Vector<T, 3>) -> Vector<T, 3> {
    let doubled: Vector<T, 3> = q.xyz() * T::from_f64(2.0);
    let t: Vector<T, 3> = vector_cross3(doubled, v);
    return v + t * q.w + vector_cross3(q.xyz(), t);
}

/// Smallest angle between two vectors, in radians.
pub fn vector_angle_between<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T {
    let a0: Vector<T, N> = vector_normalize(a);
    let b0: Vector<T, N> = vector_normalize(b);
    let mut d: T = vector_dot(a0, b0);
    if d < -T::ONE {
        d = -T::ONE;
    }
    if d > T::ONE {
        d = T::ONE;
    }
    return d.acos();
}

/// Angle between two quaternions, in radians.
pub fn quaternion_angle_between<T: Scalar>(a: Quaternion<T>, b: Quaternion<T>) -> T {
    let c: Quaternion<T> = quaternion_conj(a) * b;
    let imag: T = (c.x * c.x + c.y * c.y + c.z * c.z).sqrt();
    let real: T = if c.w < T::ZERO { -c.w } else { c.w };
    return T::from_f64(2.0) * imag.atan2(real);
}

/// Spherical linear interpolation of two vectors, preserving length.
pub fn vector_slerp<T: Scalar, const N: usize>(
    x: Vector<T, N>,
    y: Vector<T, N>,
    a: T,
) -> Vector<T, N> {
    let x_length: T = vector_length(x);
    let y_length: T = vector_length(y);
    if x_length == T::ZERO || y_length == T::ZERO {
        return x * (T::ONE - a) + y * a;
    }
    let x_dir: Vector<T, N> = x / x_length;
    let y_dir: Vector<T, N> = y / y_length;
    let mut d: T = vector_dot(x_dir, y_dir);
    if d < -T::ONE {
        d = -T::ONE;
    }
    if d > T::ONE {
        d = T::ONE;
    }
    let alpha: T = d.acos();
    let sin_alpha: T = alpha.sin();
    if sin_alpha < T::from_f64(1e-4) {
        return x * (T::ONE - a) + y * a;
    }
    let t1: T = ((T::ONE - a) * alpha).sin() / sin_alpha;
    let t2: T = (a * alpha).sin() / sin_alpha;
    let len: T = x_length * (T::ONE - a) + y_length * a;
    return (x_dir * t1 + y_dir * t2) * len;
}

/// Catmull-Rom spline interpolation through four control points.
pub fn catmull_rom<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    v2: Vector<T, N>,
    v3: Vector<T, N>,
    v4: Vector<T, N>,
    s: T,
) -> Vector<T, N> {
    let s2: T = s * s;
    let s3: T = s2 * s;
    let f1: T = -s3 + T::from_f64(2.0) * s2 - s;
    let f2: T = T::from_f64(3.0) * s3 - T::from_f64(5.0) * s2 + T::from_f64(2.0);
    let f3: T = -T::from_f64(3.0) * s3 + T::from_f64(4.0) * s2 + s;
    let f4: T = s3 - s2;
    return (v1 * f1 + v2 * f2 + v3 * f3 + v4 * f4) * T::from_f64(0.5);
}

/// Cardinal spline with configurable tension `scale` (`0` is straight).
pub fn cardinal<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    v2: Vector<T, N>,
    v3: Vector<T, N>,
    v4: Vector<T, N>,
    s: T,
    scale: T,
) -> Vector<T, N> {
    let s2: T = s * s;
    let s3: T = s2 * s;
    let two: T = T::from_f64(2.0);
    let three: T = T::from_f64(3.0);
    let f1: T = -scale * s3 + two * scale * s2 - scale * s;
    let f2: T = (two - scale) * s3 + (scale - three) * s2 + T::ONE;
    let f3: T = (scale - two) * s3 + (three - two * scale) * s2 + scale * s;
    let f4: T = scale * s3 - scale * s2;
    return v1 * f1 + v2 * f2 + v3 * f3 + v4 * f4;
}

/// Uniform cubic B-spline interpolation.
pub fn b_spline<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    v2: Vector<T, N>,
    v3: Vector<T, N>,
    v4: Vector<T, N>,
    s: T,
) -> Vector<T, N> {
    let s2: T = s * s;
    let s3: T = s2 * s;
    let one: T = T::ONE;
    let three: T = T::from_f64(3.0);
    let f1: T = -s3 + three * s2 - three * s + one;
    let f2: T = three * s3 - T::from_f64(6.0) * s2 + T::from_f64(4.0);
    let f3: T = -three * s3 + three * s2 + three * s + one;
    let f4: T = s3;
    return (v1 * f1 + v2 * f2 + v3 * f3 + v4 * f4) * (one / T::from_f64(6.0));
}

/// Cubic Hermite spline interpolation.
pub fn hermite<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    t1: Vector<T, N>,
    v2: Vector<T, N>,
    t2: Vector<T, N>,
    s: T,
) -> Vector<T, N> {
    let s2: T = s * s;
    let s3: T = s2 * s;
    let two: T = T::from_f64(2.0);
    let three: T = T::from_f64(3.0);
    let f1: T = two * s3 - three * s2 + T::ONE;
    let f2: T = -two * s3 + three * s2;
    let f3: T = s3 - two * s2 + s;
    let f4: T = s3 - s2;
    return v1 * f1 + v2 * f2 + t1 * f3 + t2 * f4;
}

/// Cubic Bezier curve from four control points.
pub fn bezier<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    v2: Vector<T, N>,
    v3: Vector<T, N>,
    v4: Vector<T, N>,
    s: T,
) -> Vector<T, N> {
    let s2: T = s * s;
    let s3: T = s2 * s;
    let one: T = T::ONE;
    let three: T = T::from_f64(3.0);
    let f1: T = -s3 + three * s2 - three * s + one;
    let f2: T = three * s3 - T::from_f64(6.0) * s2 + three * s;
    let f3: T = -three * s3 + three * s2;
    let f4: T = s3;
    return v1 * f1 + v2 * f2 + v3 * f3 + v4 * f4;
}

/// Evaluates a cubic polynomial with coefficients `v1..v4`.
pub fn cubic<T: Scalar, const N: usize>(
    v1: Vector<T, N>,
    v2: Vector<T, N>,
    v3: Vector<T, N>,
    v4: Vector<T, N>,
    s: T,
) -> Vector<T, N> {
    return ((v1 * s + v2) * s + v3) * s + v4;
}

/// Sum of the diagonal entries of a square matrix.
pub fn trace<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> T {
    let mut sum: T = T::ZERO;
    for i in 0..N {
        sum = sum + m.m[i][i];
    }
    return sum;
}

// determinant_flat computes a determinant of an n x n row-major flat matrix with partial-pivoting Gaussian elimination. The matrix is modified in place.
fn determinant_flat<T: Scalar>(a: &mut [T], n: usize) -> T {
    if n == 0 {
        return T::ONE;
    }
    let mut det: T = T::ONE;
    for col in 0..n {
        let mut pivot_row: usize = col;
        let mut pivot_val: T = a[col * n + col].abs();
        for row in (col + 1)..n {
            let val: T = a[row * n + col].abs();
            if val > pivot_val {
                pivot_val = val;
                pivot_row = row;
            }
        }
        if pivot_val == T::ZERO {
            return T::ZERO;
        }
        if pivot_row != col {
            for k in 0..n {
                a.swap(col * n + k, pivot_row * n + k);
            }
            det = -det;
        }
        let pivot: T = a[col * n + col];
        det = det * pivot;
        let inv_pivot: T = T::ONE / pivot;
        for row in (col + 1)..n {
            let factor: T = a[row * n + col] * inv_pivot;
            for k in (col + 1)..n {
                let value: T = a[row * n + k] - factor * a[col * n + k];
                a[row * n + k] = value;
            }
        }
    }
    return det;
}

fn determinant_flat_small<T: Scalar>(a: &mut [T], n: usize) -> T {
    if n == 1 {
        return a[0];
    }
    if n == 2 {
        return a[0] * a[3] - a[1] * a[2];
    }
    if n == 3 {
        let x0: T = a[0] * (a[4] * a[8] - a[5] * a[7]);
        let x1: T = -a[1] * (a[3] * a[8] - a[5] * a[6]);
        let x2: T = a[2] * (a[3] * a[7] - a[4] * a[6]);
        return x0 + x1 + x2;
    }
    if n == 4 {
        let s0: T = a[0] * a[5] - a[4] * a[1];
        let s1: T = a[0] * a[6] - a[4] * a[2];
        let s2: T = a[0] * a[7] - a[4] * a[3];
        let s3: T = a[1] * a[6] - a[5] * a[2];
        let s4: T = a[1] * a[7] - a[5] * a[3];
        let s5: T = a[2] * a[7] - a[6] * a[3];
        let c5: T = a[10] * a[15] - a[14] * a[11];
        let c4: T = a[9] * a[15] - a[13] * a[11];
        let c3: T = a[9] * a[14] - a[13] * a[10];
        let c2: T = a[8] * a[15] - a[12] * a[11];
        let c1: T = a[8] * a[14] - a[12] * a[10];
        let c0: T = a[8] * a[13] - a[12] * a[9];
        return s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0;
    }
    return determinant_flat(a, n);
}

// minor_determinant deletes `row` and `column` from an N x N matrix and returns the determinant of the remaining square matrix.
fn minor_determinant<T: Scalar, const N: usize>(
    m: Matrix<T, N, N>,
    row: usize,
    column: usize,
) -> T {
    if N <= 1 {
        return T::ONE;
    }
    let size: usize = N - 1;
    let mut flat: Vec<T> = Vec::with_capacity(size * size);
    for r in 0..N {
        if r == row {
            continue;
        }
        for c in 0..N {
            if c == column {
                continue;
            }
            flat.push(m.m[r][c]);
        }
    }
    return determinant_flat_small(&mut flat, size);
}

/// Determinant of a square matrix.
pub fn determinant<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> T {
    if N == 1 {
        return m.m[0][0];
    }
    if N == 2 {
        return m.m[0][0] * m.m[1][1] - m.m[0][1] * m.m[1][0];
    }
    if N == 3 {
        let a: T = m.m[0][0] * (m.m[1][1] * m.m[2][2] - m.m[1][2] * m.m[2][1]);
        let b: T = -m.m[0][1] * (m.m[1][0] * m.m[2][2] - m.m[1][2] * m.m[2][0]);
        let c: T = m.m[0][2] * (m.m[1][0] * m.m[2][1] - m.m[1][1] * m.m[2][0]);
        return a + b + c;
    }
    if N == 4 {
        let s0: T = m.m[0][0] * m.m[1][1] - m.m[1][0] * m.m[0][1];
        let s1: T = m.m[0][0] * m.m[1][2] - m.m[1][0] * m.m[0][2];
        let s2: T = m.m[0][0] * m.m[1][3] - m.m[1][0] * m.m[0][3];
        let s3: T = m.m[0][1] * m.m[1][2] - m.m[1][1] * m.m[0][2];
        let s4: T = m.m[0][1] * m.m[1][3] - m.m[1][1] * m.m[0][3];
        let s5: T = m.m[0][2] * m.m[1][3] - m.m[1][2] * m.m[0][3];

        let c5: T = m.m[2][2] * m.m[3][3] - m.m[3][2] * m.m[2][3];
        let c4: T = m.m[2][1] * m.m[3][3] - m.m[3][1] * m.m[2][3];
        let c3: T = m.m[2][1] * m.m[3][2] - m.m[3][1] * m.m[2][2];
        let c2: T = m.m[2][0] * m.m[3][3] - m.m[3][0] * m.m[2][3];
        let c1: T = m.m[2][0] * m.m[3][2] - m.m[3][0] * m.m[2][2];
        let c0: T = m.m[2][0] * m.m[3][1] - m.m[3][0] * m.m[2][1];
        return s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0;
    }
    let mut flat: Vec<T> = Vec::with_capacity(N * N);
    for r in 0..N {
        for c in 0..N {
            flat.push(m.m[r][c]);
        }
    }
    return determinant_flat(&mut flat, N);
}

///
pub fn matrix_determinant_generic<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> T {
    return determinant(m);
}

/// Determinant of the minor formed by removing `row` and `column`.
pub fn matrix_minor<T: Scalar, const N: usize>(m: Matrix<T, N, N>, row: usize, column: usize) -> T {
    return minor_determinant(m, row, column);
}

/// Adjugate (transpose of the cofactor matrix) of a square matrix.
pub fn adjugate<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> Matrix<T, N, N> {
    if N == 1 {
        let mut out = Matrix::zero();
        out.m[0][0] = T::ONE;
        return out;
    }
    let mut out = Matrix::zero();
    for row in 0..N {
        for column in 0..N {
            let minor: T = minor_determinant(m, row, column);
            let sign: T = if (row + column).is_multiple_of(2) {
                T::ONE
            } else {
                -T::ONE
            };
            out.m[column][row] = sign * minor;
        }
    }
    return out;
}

/// Cofactor matrix of a square matrix.
pub fn cofactor<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> Matrix<T, N, N> {
    if N == 1 {
        let mut out = Matrix::zero();
        out.m[0][0] = T::ONE;
        return out;
    }
    let mut out = Matrix::zero();
    for row in 0..N {
        for column in 0..N {
            let minor: T = minor_determinant(m, row, column);
            let sign: T = if (row + column).is_multiple_of(2) {
                T::ONE
            } else {
                -T::ONE
            };
            out.m[row][column] = sign * minor;
        }
    }
    return out;
}

/// Transpose of the inverse of a square matrix.
pub fn inverse_transpose<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> Matrix<T, N, N> {
    let adj: Matrix<T, N, N> = adjugate(m);
    let det: T = determinant(m);
    if det == T::ZERO {
        return Matrix::zero();
    }
    return transpose(adj) / det;
}

/// Inverse of a square matrix, or the zero matrix if singular.
pub fn inverse<T: Scalar, const N: usize>(m: Matrix<T, N, N>) -> Matrix<T, N, N> {
    let adj: Matrix<T, N, N> = adjugate(m);
    let det: T = determinant(m);
    if det == T::ZERO {
        return Matrix::zero();
    }
    return adj / det;
}

/// Gauss-Jordan inverse returning `(inverse, non_singular)`.
pub fn matrix_inverse_gauss_jordan<T: Scalar, const N: usize>(
    m: Matrix<T, N, N>,
) -> (Matrix<T, N, N>, bool) {
    let mut a: [[T; N]; N] = m.m;
    let mut b: Matrix<T, N, N> = Matrix::identity();

    for col in 0..N {
        let mut pivot_row: usize = col;
        let mut pivot_val: T = a[col][col].abs();
        for row in (col + 1)..N {
            let val: T = a[row][col].abs();
            if val > pivot_val {
                pivot_val = val;
                pivot_row = row;
            }
        }
        if pivot_val == T::ZERO {
            return (Matrix::zero(), false);
        }
        if pivot_row != col {
            for k in 0..N {
                let tmp_a: T = a[col][k];
                a[col][k] = a[pivot_row][k];
                a[pivot_row][k] = tmp_a;
                let tmp_b: T = b.m[col][k];
                b.m[col][k] = b.m[pivot_row][k];
                b.m[pivot_row][k] = tmp_b;
            }
        }

        let inv_pivot: T = T::ONE / a[col][col];
        for k in 0..N {
            a[col][k] = a[col][k] * inv_pivot;
            b.m[col][k] = b.m[col][k] * inv_pivot;
        }

        for row in 0..N {
            if row == col {
                continue;
            }
            let factor: T = a[row][col];
            for k in 0..N {
                a[row][k] = a[row][k] - factor * a[col][k];
                b.m[row][k] = b.m[row][k] - factor * b.m[col][k];
            }
        }
    }
    return (b, true);
}

/// LU-decomposition inverse returning `(inverse, non_singular)`.
pub fn matrix_inverse_lu_decomposition<T: Scalar, const N: usize>(
    m: Matrix<T, N, N>,
) -> (Matrix<T, N, N>, bool) {
    return matrix_inverse_gauss_jordan(m);
}

/// Generalized inverse of a square matrix (same as [`inverse`]).
pub fn matrix_pseudo_inverse<T: Scalar, const N: usize>(
    m: Matrix<T, N, N>,
) -> (Matrix<T, N, N>, bool) {
    let det: T = determinant(m);
    if det == T::ZERO {
        return (Matrix::zero(), false);
    }
    return (inverse(m), true);
}
