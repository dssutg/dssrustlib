//!

use crate::extended::*;
use crate::general::*;
use crate::scalar::{f16, Scalar};
use crate::types::*;

/// Small epsilon used by the f16-specific helpers.
pub const F16_EPSILON: f64 = 1e-3;
/// Small epsilon used by the f32-specific helpers.
pub const F32_EPSILON: f64 = 1e-7;
/// Small epsilon used by the f64-specific helpers.
pub const F64_EPSILON: f64 = 1e-15;

const X_AXIS_3: [f64; 3] = [1.0, 0.0, 0.0];
const Y_AXIS_3: [f64; 3] = [0.0, 1.0, 0.0];
const Z_AXIS_3: [f64; 3] = [0.0, 0.0, 1.0];

/// Rotates a 2D vector 90 degrees to produce an orthogonal vector.
pub fn vector2_orthogonal<T: Scalar>(v: Vector<T, 2>) -> Vector<T, 2> {
    return Vector::new([-v.data[1], v.data[0]]);
}

/// Returns a unit vector perpendicular to `v`.
pub fn vector3_orthogonal<T: Scalar>(v: Vector<T, 3>) -> Vector<T, 3> {
    let x: T = v.data[0].abs();
    let y: T = v.data[1].abs();
    let z: T = v.data[2].abs();
    let other: Vector<T, 3>;
    if x < y {
        if x < z {
            other = Vector::new([
                T::from_f64(X_AXIS_3[0]),
                T::from_f64(X_AXIS_3[1]),
                T::from_f64(X_AXIS_3[2]),
            ]);
        } else {
            other = Vector::new([
                T::from_f64(Z_AXIS_3[0]),
                T::from_f64(Z_AXIS_3[1]),
                T::from_f64(Z_AXIS_3[2]),
            ]);
        }
    } else if y < z {
        other = Vector::new([
            T::from_f64(Y_AXIS_3[0]),
            T::from_f64(Y_AXIS_3[1]),
            T::from_f64(Y_AXIS_3[2]),
        ]);
    } else {
        other = Vector::new([
            T::from_f64(Z_AXIS_3[0]),
            T::from_f64(Z_AXIS_3[1]),
            T::from_f64(Z_AXIS_3[2]),
        ]);
    }
    return normalize(vector_cross3(v, other));
}

fn srgb_channel_to_linear<T: Scalar>(x: T) -> T {
    if x > T::from_f64(0.04045) {
        return ((x + T::from_f64(0.055)) / T::from_f64(1.055)).powf(T::from_f64(2.4));
    }
    return x / T::from_f64(12.92);
}

/// Converts sRGB RGBA to linear RGBA.
pub fn vector4_srgb_to_linear<T: Scalar>(col: Vector<T, 4>) -> Vector<T, 4> {
    return Vector::new([
        srgb_channel_to_linear(col.data[0]),
        srgb_channel_to_linear(col.data[1]),
        srgb_channel_to_linear(col.data[2]),
        col.data[3],
    ]);
}

/// Converts sRGB RGB to linear RGB.
pub fn vector3_srgb_to_linear<T: Scalar>(col: Vector<T, 3>) -> Vector<T, 3> {
    return Vector::new([
        srgb_channel_to_linear(col.data[0]),
        srgb_channel_to_linear(col.data[1]),
        srgb_channel_to_linear(col.data[2]),
    ]);
}

fn linear_channel_to_srgb<T: Scalar>(x: T) -> T {
    if x > T::from_f64(0.0031308) {
        return T::from_f64(1.055) * x.powf(T::from_f64(1.0 / 2.4)) - T::from_f64(0.055);
    }
    return T::from_f64(12.92) * x;
}

/// Converts linear RGBA to sRGB RGBA.
pub fn vector4_linear_to_srgb<T: Scalar>(col: Vector<T, 4>) -> Vector<T, 4> {
    return Vector::new([
        linear_channel_to_srgb(col.data[0]),
        linear_channel_to_srgb(col.data[1]),
        linear_channel_to_srgb(col.data[2]),
        col.data[3],
    ]);
}

/// Converts linear RGB to sRGB RGB.
pub fn vector3_linear_to_srgb<T: Scalar>(col: Vector<T, 3>) -> Vector<T, 3> {
    return Vector::new([
        linear_channel_to_srgb(col.data[0]),
        linear_channel_to_srgb(col.data[1]),
        linear_channel_to_srgb(col.data[2]),
    ]);
}

fn hue_to_rgb<T: Scalar>(p: T, q: T, t: T) -> T {
    let mut tt: T = t;
    if tt < T::ZERO {
        tt = tt + T::ONE;
    }
    if tt > T::ONE {
        tt = tt - T::ONE;
    }
    let sixth: T = T::from_f64(1.0 / 6.0);
    let half: T = T::from_f64(0.5);
    let two_thirds: T = T::from_f64(2.0 / 3.0);
    if tt < sixth {
        return p + (q - p) * T::from_f64(6.0) * tt;
    }
    if tt < half {
        return q;
    }
    if tt < two_thirds {
        return p + (q - p) * T::from_f64(6.0) * (two_thirds - tt);
    }
    return p;
}

/// Converts HSL (hue, saturation, lightness) plus alpha into RGBA.
pub fn vector4_hsl_to_rgb<T: Scalar>(h: T, s: T, l: T, a: T) -> Vector<T, 4> {
    let r: T;
    let g: T;
    let b: T;
    if s == T::ZERO {
        r = l;
        g = l;
        b = l;
    } else {
        let q: T = if l < T::from_f64(0.5) {
            l * (T::ONE + s)
        } else {
            l + s - l * s
        };
        let p: T = T::from_f64(2.0) * l - q;
        let third: T = T::from_f64(1.0 / 3.0);
        r = hue_to_rgb(p, q, h + third);
        g = hue_to_rgb(p, q, h);
        b = hue_to_rgb(p, q, h - third);
    }
    return Vector::new([r, g, b, a]);
}

/// Converts RGBA to HSL plus alpha.
pub fn vector4_rgb_to_hsl<T: Scalar>(col: Vector<T, 4>) -> Vector<T, 4> {
    let r: T = col.data[0];
    let g: T = col.data[1];
    let b: T = col.data[2];
    let a: T = col.data[3];
    let v_min: T = min_triple(r, g, b);
    let v_max: T = max_triple(r, g, b);
    let mut h: T = T::ZERO;
    let mut s: T = T::ZERO;
    let l: T = (v_min + v_max) * T::from_f64(0.5);

    if v_max != v_min {
        let d: T = v_max - v_min;
        if l > T::from_f64(0.5) {
            s = d / (T::from_f64(2.0) - v_max - v_min);
        } else {
            s = d / (v_max + v_min);
        }
        if v_max == r {
            let bump: T = if g < b { T::from_f64(6.0) } else { T::ZERO };
            h = (g - b) / d + bump;
        } else if v_max == g {
            h = (b - r) / d + T::from_f64(2.0);
        } else if v_max == b {
            h = (r - g) / d + T::from_f64(4.0);
        }
        h = h * T::from_f64(1.0 / 6.0);
    }
    return Vector::new([h, s, l, a]);
}

/// Builds a rotation quaternion from an angle in radians and an axis.
pub fn quaternion_angle_axis<T: Scalar>(angle_radians: T, axis: Vector<T, 3>) -> Quaternion<T> {
    let t: T = angle_radians * T::from_f64(0.5);
    let v: Vector<T, 3> = normalize(axis) * t.sin();
    return Quaternion::new(t.cos(), v.data[0], v.data[1], v.data[2]);
}

/// Extracts the rotation angle of a quaternion in radians.
pub fn angle_from_quaternion<T: Scalar>(q: Quaternion<T>) -> T {
    let abs_w: T = if q.w < T::ZERO { -q.w } else { q.w };
    if abs_w > T::from_f64(0.8660254037844386) {
        let imag: T = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
        let angle: T = imag.asin() * T::from_f64(2.0);
        if q.w < T::ZERO {
            return T::from_f64(TAU) - angle;
        }
        return angle;
    }
    return q.w.acos() * T::from_f64(2.0);
}

/// Extracts the normalized rotation axis of a quaternion.
pub fn axis_from_quaternion<T: Scalar>(q: Quaternion<T>) -> Vector<T, 3> {
    let t1: T = T::ONE - q.w * q.w;
    if t1 <= T::ZERO {
        return Vector::new([T::ZERO, T::ZERO, T::ONE]);
    }
    let t2: T = T::ONE / t1.sqrt();
    return Vector::new([q.x * t2, q.y * t2, q.z * t2]);
}

/// Extracts the angle and axis of a quaternion as a tuple.
pub fn angle_axis_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, Vector<T, 3>) {
    return (angle_from_quaternion(q), axis_from_quaternion(q));
}

fn quaternion_from_basis_matrix3<T: Scalar>(
    s: Vector<T, 3>,
    u: Vector<T, 3>,
    f: Vector<T, 3>,
) -> Quaternion<T> {
    let m: Matrix<T, 3, 3> = Matrix::new([
        [s.data[0], s.data[1], s.data[2]],
        [u.data[0], u.data[1], u.data[2]],
        [-f.data[0], -f.data[1], -f.data[2]],
    ]);
    let tr: T = trace(m);
    let mut q: Quaternion<T> = Quaternion::zero();
    if tr > T::ZERO {
        let sval: T = T::from_f64(2.0) * (T::ONE + tr).sqrt();
        q.w = T::from_f64(0.25) * sval;
        q.x = (m.m[1][2] - m.m[2][1]) / sval;
        q.y = (m.m[2][0] - m.m[0][2]) / sval;
        q.z = (m.m[0][1] - m.m[1][0]) / sval;
    } else if m.m[0][0] > m.m[1][1] && m.m[0][0] > m.m[2][2] {
        let sval: T = T::from_f64(2.0) * (T::ONE + m.m[0][0] - m.m[1][1] - m.m[2][2]).sqrt();
        q.w = (m.m[1][2] - m.m[2][1]) / sval;
        q.x = T::from_f64(0.25) * sval;
        q.y = (m.m[1][0] + m.m[0][1]) / sval;
        q.z = (m.m[2][0] + m.m[0][2]) / sval;
    } else if m.m[1][1] > m.m[2][2] {
        let sval: T = T::from_f64(2.0) * (T::ONE + m.m[1][1] - m.m[0][0] - m.m[2][2]).sqrt();
        q.w = (m.m[2][0] - m.m[0][2]) / sval;
        q.x = (m.m[1][0] + m.m[0][1]) / sval;
        q.y = T::from_f64(0.25) * sval;
        q.z = (m.m[2][1] + m.m[1][2]) / sval;
    } else {
        let sval: T = T::from_f64(2.0) * (T::ONE + m.m[2][2] - m.m[0][0] - m.m[1][1]).sqrt();
        q.w = (m.m[0][1] - m.m[1][0]) / sval;
        q.x = (m.m[2][0] + m.m[0][2]) / sval;
        q.y = (m.m[2][1] + m.m[1][2]) / sval;
        q.z = T::from_f64(0.25) * sval;
    }
    return quaternion_normalize(q);
}

/// Builds a rotation quaternion that maps local -Z to `forward` and +Y toward `up`.
pub fn quaternion_from_forward_and_up<T: Scalar>(
    forward: Vector<T, 3>,
    up: Vector<T, 3>,
) -> Quaternion<T> {
    let f: Vector<T, 3> = normalize(forward);
    let s: Vector<T, 3> = normalize(vector_cross3(f, up));
    let u: Vector<T, 3> = vector_cross3(s, f);
    return quaternion_from_basis_matrix3(s, u, f);
}

/// Builds a look-at rotation quaternion from eye, centre and up.
pub fn quaternion_look_at<T: Scalar>(
    eye: Vector<T, 3>,
    centre: Vector<T, 3>,
    up: Vector<T, 3>,
) -> Quaternion<T> {
    return quaternion_from_matrix3(matrix3_look_at(eye, centre, up));
}

/// Normalized linear interpolation between quaternions along the shortest arc.
pub fn quaternion_nlerp<T: Scalar>(a: Quaternion<T>, mut b: Quaternion<T>, t: T) -> Quaternion<T> {
    if quaternion_dot(a, b) < T::ZERO {
        b = -b;
    }
    let c: Quaternion<T> = Quaternion::new(
        a.w + (b.w - a.w) * t,
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
    );
    return quaternion_normalize(c);
}

/// Spherical linear interpolation between quaternions.
pub fn quaternion_slerp<T: Scalar>(x: Quaternion<T>, y: Quaternion<T>, t: T) -> Quaternion<T> {
    let a: Quaternion<T> = x;
    let mut b: Quaternion<T> = y;
    let mut cos_angle: T = quaternion_dot(a, b);
    if cos_angle < T::ZERO {
        b = -b;
        cos_angle = -cos_angle;
    }
    if cos_angle > T::ONE - T::from_f64(T::tolerance_epsilon()) {
        return Quaternion::new(
            a.w + (b.w - a.w) * t,
            a.x + (b.x - a.x) * t,
            a.y + (b.y - a.y) * t,
            a.z + (b.z - a.z) * t,
        );
    }
    let angle: T = cos_angle.acos();
    let sin_angle: T = angle.sin();
    let factor_a: T = ((T::ONE - t) * angle).sin() / sin_angle;
    let factor_b: T = (t * angle).sin() / sin_angle;
    return Quaternion::new(
        factor_a * a.w + factor_b * b.w,
        factor_a * a.x + factor_b * b.x,
        factor_a * a.y + factor_b * b.y,
        factor_a * a.z + factor_b * b.z,
    );
}

/// Spherical quadratic interpolation between four quaternions.
pub fn quaternion_squad<T: Scalar>(
    q1: Quaternion<T>,
    q2: Quaternion<T>,
    s1: Quaternion<T>,
    s2: Quaternion<T>,
    h: T,
) -> Quaternion<T> {
    let a: Quaternion<T> = quaternion_slerp(q1, q2, h);
    let b: Quaternion<T> = quaternion_slerp(s1, s2, h);
    return quaternion_slerp(a, b, T::from_f64(2.0) * (T::ONE - h) * h);
}

/// Extracts a quaternion from the upper-left 3x3 block of a 4x4 matrix.
pub fn quaternion_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> Quaternion<T> {
    let m3: Matrix<T, 3, 3> = Matrix::new([
        [m.m[0][0], m.m[0][1], m.m[0][2]],
        [m.m[1][0], m.m[1][1], m.m[1][2]],
        [m.m[2][0], m.m[2][1], m.m[2][2]],
    ]);
    return quaternion_from_matrix3(m3);
}

/// Extracts a quaternion from a 3x3 rotation matrix.
pub fn quaternion_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> Quaternion<T> {
    let four_x_squared_minus_1: T = m.m[0][0] - m.m[1][1] - m.m[2][2];
    let four_y_squared_minus_1: T = m.m[1][1] - m.m[0][0] - m.m[2][2];
    let four_z_squared_minus_1: T = m.m[2][2] - m.m[0][0] - m.m[1][1];
    let four_w_squared_minus_1: T = m.m[0][0] + m.m[1][1] + m.m[2][2];

    let mut biggest_index: i32 = 0;
    let mut four_biggest_squared_minus_1: T = four_w_squared_minus_1;
    if four_x_squared_minus_1 > four_biggest_squared_minus_1 {
        four_biggest_squared_minus_1 = four_x_squared_minus_1;
        biggest_index = 1;
    }
    if four_y_squared_minus_1 > four_biggest_squared_minus_1 {
        four_biggest_squared_minus_1 = four_y_squared_minus_1;
        biggest_index = 2;
    }
    if four_z_squared_minus_1 > four_biggest_squared_minus_1 {
        four_biggest_squared_minus_1 = four_z_squared_minus_1;
        biggest_index = 3;
    }

    let biggest_val: T = (four_biggest_squared_minus_1 + T::ONE).sqrt() * T::from_f64(0.5);
    let mult: T = T::from_f64(0.25) / biggest_val;
    match biggest_index {
        0 => {
            return Quaternion::new(
                biggest_val,
                (m.m[2][1] - m.m[1][2]) * mult,
                (m.m[0][2] - m.m[2][0]) * mult,
                (m.m[1][0] - m.m[0][1]) * mult,
            );
        }
        1 => {
            return Quaternion::new(
                (m.m[2][1] - m.m[1][2]) * mult,
                biggest_val,
                (m.m[1][0] + m.m[0][1]) * mult,
                (m.m[0][2] + m.m[2][0]) * mult,
            );
        }
        2 => {
            return Quaternion::new(
                (m.m[0][2] - m.m[2][0]) * mult,
                (m.m[1][0] + m.m[0][1]) * mult,
                biggest_val,
                (m.m[2][1] + m.m[1][2]) * mult,
            );
        }
        _ => {
            return Quaternion::new(
                (m.m[1][0] - m.m[0][1]) * mult,
                (m.m[0][2] + m.m[2][0]) * mult,
                (m.m[2][1] + m.m[1][2]) * mult,
                biggest_val,
            );
        }
    }
}

/// Builds the shortest rotation quaternion taking `from` to `to`.
pub fn quaternion_between_two_vector3<T: Scalar>(
    from: Vector<T, 3>,
    to: Vector<T, 3>,
) -> Quaternion<T> {
    let x: Vector<T, 3> = normalize(from);
    let y: Vector<T, 3> = normalize(to);
    let cos_theta: T = dot(x, y);
    if (cos_theta + T::ONE).abs() < T::from_f64(2.0 * T::tolerance_epsilon()) {
        let v: Vector<T, 3> = vector3_orthogonal(x);
        return Quaternion::new(T::ZERO, v.data[0], v.data[1], v.data[2]);
    }
    let v: Vector<T, 3> = vector_cross3(x, y);
    let w: T = cos_theta + T::ONE;
    return quaternion_normalize(Quaternion::new(w, v.data[0], v.data[1], v.data[2]));
}

/// Inverse transpose of a 2x2 matrix.
pub fn matrix2_inverse_transpose<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 2, 2> {
    return inverse_transpose(m);
}

/// Determinant of a 2x2 matrix.
pub fn matrix2_determinant<T: Scalar>(m: Matrix<T, 2, 2>) -> T {
    return determinant(m);
}

/// Inverse of a 2x2 matrix.
pub fn matrix2_inverse<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 2, 2> {
    return inverse(m);
}

/// Adjugate of a 2x2 matrix.
pub fn matrix2_adjoint<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 2, 2> {
    return adjugate(m);
}

/// 2D rotation matrix for `angle_radians`.
pub fn matrix2_rotate<T: Scalar>(angle_radians: T) -> Matrix<T, 2, 2> {
    let c: T = angle_radians.cos();
    let s: T = angle_radians.sin();
    return Matrix::new([[c, -s], [s, c]]);
}

/// Converts a quaternion to a 3x3 rotation matrix.
pub fn matrix3_from_quaternion<T: Scalar>(q: Quaternion<T>) -> Matrix<T, 3, 3> {
    let qxx: T = q.x * q.x;
    let qyy: T = q.y * q.y;
    let qzz: T = q.z * q.z;
    let qxz: T = q.x * q.z;
    let qxy: T = q.x * q.y;
    let qyz: T = q.y * q.z;
    let qwx: T = q.w * q.x;
    let qwy: T = q.w * q.y;
    let qwz: T = q.w * q.z;
    let one: T = T::ONE;
    let two: T = T::from_f64(2.0);

    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = one - two * (qyy + qzz);
    m.m[1][0] = two * (qxy + qwz);
    m.m[2][0] = two * (qxz - qwy);
    m.m[0][1] = two * (qxy - qwz);
    m.m[1][1] = one - two * (qxx + qzz);
    m.m[2][1] = two * (qyz + qwx);
    m.m[0][2] = two * (qxz + qwy);
    m.m[1][2] = two * (qyz - qwx);
    m.m[2][2] = one - two * (qxx + qyy);
    return m;
}

/// Inverse of a 3x3 matrix (transpose of inverse-transpose).
pub fn matrix3_inverse<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 3, 3> {
    return transpose(matrix3_inverse_transpose(m));
}

/// Determinant of a 3x3 matrix.
pub fn matrix3_determinant<T: Scalar>(m: Matrix<T, 3, 3>) -> T {
    return determinant(m);
}

/// Adjugate of a 3x3 matrix.
pub fn matrix3_adjoint<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 3, 3> {
    return adjugate(m);
}

/// Inverse transpose of a 3x3 matrix.
pub fn matrix3_inverse_transpose<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 3, 3> {
    return inverse_transpose(m);
}

/// 3x3 scale matrix from a scale vector.
pub fn matrix3_scale<T: Scalar>(s: Vector<T, 3>) -> Matrix<T, 3, 3> {
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = s.data[0];
    m.m[1][1] = s.data[1];
    m.m[2][2] = s.data[2];
    return m;
}

/// 3x3 rotation matrix around an arbitrary axis.
pub fn matrix3_rotate<T: Scalar>(angle_radians: T, v: Vector<T, 3>) -> Matrix<T, 3, 3> {
    let c: T = angle_radians.cos();
    let s: T = angle_radians.sin();
    let a: Vector<T, 3> = normalize(v);
    let t: Vector<T, 3> = a * (T::ONE - c);
    let mut rot: Matrix<T, 3, 3> = Matrix::zero();

    rot.m[0][0] = c + t.data[0] * a.data[0];
    rot.m[1][0] = t.data[0] * a.data[1] + s * a.data[2];
    rot.m[2][0] = t.data[0] * a.data[2] - s * a.data[1];

    rot.m[0][1] = t.data[1] * a.data[0] - s * a.data[2];
    rot.m[1][1] = c + t.data[1] * a.data[1];
    rot.m[2][1] = t.data[1] * a.data[2] + s * a.data[0];

    rot.m[0][2] = t.data[2] * a.data[0] + s * a.data[1];
    rot.m[1][2] = t.data[2] * a.data[1] - s * a.data[0];
    rot.m[2][2] = c + t.data[2] * a.data[2];
    return rot;
}

/// 3x3 look-at basis matrix from eye, centre and up.
pub fn matrix3_look_at<T: Scalar>(
    eye: Vector<T, 3>,
    centre: Vector<T, 3>,
    up: Vector<T, 3>,
) -> Matrix<T, 3, 3> {
    let f: Vector<T, 3> = normalize(centre - eye);
    let s: Vector<T, 3> = normalize(vector_cross3(f, up));
    let u: Vector<T, 3> = vector_cross3(s, f);
    return Matrix::new([
        [s.data[0], s.data[1], s.data[2]],
        [u.data[0], u.data[1], u.data[2]],
        [-f.data[0], -f.data[1], -f.data[2]],
    ]);
}

/// Converts a quaternion to a 4x4 rotation matrix.
pub fn matrix4_from_quaternion<T: Scalar>(q: Quaternion<T>) -> Matrix<T, 4, 4> {
    let m3: Matrix<T, 3, 3> = matrix3_from_quaternion(q);
    let mut m: Matrix<T, 4, 4> = Matrix::zero();
    for r in 0..3 {
        for c in 0..3 {
            m.m[r][c] = m3.m[r][c];
        }
    }
    m.m[3][3] = T::ONE;
    return m;
}

/// Builds a translation * rotation * scale matrix.
pub fn matrix4_from_trs<T: Scalar>(
    t: Vector<T, 3>,
    r: Quaternion<T>,
    s: Vector<T, 3>,
) -> Matrix<T, 4, 4> {
    let translation: Matrix<T, 4, 4> = matrix4_translate(t);
    let rotation: Matrix<T, 4, 4> = matrix4_from_quaternion(r);
    let scale: Matrix<T, 4, 4> = matrix4_scale(s);
    return translation * (rotation * scale);
}

/// Inverse of a 4x4 matrix.
pub fn matrix4_inverse<T: Scalar>(m: Matrix<T, 4, 4>) -> Matrix<T, 4, 4> {
    return transpose(matrix4_inverse_transpose(m));
}

/// Minor determinant of a 4x4 matrix, excluding column `c` and row `r`.
pub fn matrix4_minor<T: Scalar>(m: Matrix<T, 4, 4>, c: usize, r: usize) -> T {
    return matrix_minor(m, r, c);
}

/// Cofactor of a 4x4 matrix at column `c` and row `r`.
pub fn matrix4_cofactor<T: Scalar>(m: Matrix<T, 4, 4>, c: usize, r: usize) -> T {
    let sign: T = if (c + r).is_multiple_of(2) {
        T::ONE
    } else {
        -T::ONE
    };
    return sign * matrix4_minor(m, c, r);
}

/// Adjugate of a 4x4 matrix.
pub fn matrix4_adjoint<T: Scalar>(m: Matrix<T, 4, 4>) -> Matrix<T, 4, 4> {
    let mut adjoint: Matrix<T, 4, 4> = Matrix::zero();
    for i in 0..4 {
        for j in 0..4 {
            adjoint.m[i][j] = matrix4_cofactor(m, i, j);
        }
    }
    return adjoint;
}

/// Determinant of a 4x4 matrix.
pub fn matrix4_determinant<T: Scalar>(m: Matrix<T, 4, 4>) -> T {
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

/// Inverse transpose of a 4x4 matrix.
pub fn matrix4_inverse_transpose<T: Scalar>(m: Matrix<T, 4, 4>) -> Matrix<T, 4, 4> {
    return inverse_transpose(m);
}

/// 4x4 translation matrix from a 3D offset.
pub fn matrix4_translate<T: Scalar>(v: Vector<T, 3>) -> Matrix<T, 4, 4> {
    let mut m: Matrix<T, 4, 4> = Matrix::identity();
    m.m[0][3] = v.data[0];
    m.m[1][3] = v.data[1];
    m.m[2][3] = v.data[2];
    return m;
}

/// 4x4 rotation matrix around an arbitrary axis.
pub fn matrix4_rotate<T: Scalar>(angle_radians: T, v: Vector<T, 3>) -> Matrix<T, 4, 4> {
    let r3: Matrix<T, 3, 3> = matrix3_rotate(angle_radians, v);
    let mut rot: Matrix<T, 4, 4> = Matrix::identity();
    for r in 0..3 {
        for c in 0..3 {
            rot.m[r][c] = r3.m[r][c];
        }
    }
    return rot;
}

/// 4x4 scale matrix from a 3D scale vector.
pub fn matrix4_scale<T: Scalar>(v: Vector<T, 3>) -> Matrix<T, 4, 4> {
    let mut m: Matrix<T, 4, 4> = Matrix::zero();
    m.m[0][0] = v.data[0];
    m.m[1][1] = v.data[1];
    m.m[2][2] = v.data[2];
    m.m[3][3] = T::ONE;
    return m;
}

/// 4x4 look-at view matrix.
pub fn matrix4_look_at<T: Scalar>(
    eye: Vector<T, 3>,
    centre: Vector<T, 3>,
    up: Vector<T, 3>,
    flip_z_axis: bool,
) -> Matrix<T, 4, 4> {
    let f: Vector<T, 3> = normalize(centre - eye);
    let s: Vector<T, 3> = normalize(vector_cross3(f, up));
    let u: Vector<T, 3> = vector_cross3(s, f);
    let fe: T = dot(f, eye);
    let z: T = if flip_z_axis { fe } else { -fe };
    return Matrix::new([
        [s.data[0], s.data[1], s.data[2], -dot(s, eye)],
        [u.data[0], u.data[1], u.data[2], -dot(u, eye)],
        [-f.data[0], -f.data[1], -f.data[2], z],
        [T::ZERO, T::ZERO, T::ZERO, T::ONE],
    ]);
}

/// 4x4 look-at view matrix from explicit forward, right and up vectors.
pub fn matrix4_look_at_from_fru<T: Scalar>(
    eye: Vector<T, 3>,
    f_in: Vector<T, 3>,
    r_in: Vector<T, 3>,
    u_in: Vector<T, 3>,
    flip_z_axis: bool,
) -> Matrix<T, 4, 4> {
    let f: Vector<T, 3> = normalize(f_in);
    let s: Vector<T, 3> = normalize(r_in);
    let u: Vector<T, 3> = normalize(u_in);
    let fe: T = dot(f, eye);
    let z: T = if flip_z_axis { fe } else { -fe };
    return Matrix::new([
        [s.data[0], s.data[1], s.data[2], -dot(s, eye)],
        [u.data[0], u.data[1], u.data[2], -dot(u, eye)],
        [-f.data[0], -f.data[1], -f.data[2], z],
        [T::ZERO, T::ZERO, T::ZERO, T::ONE],
    ]);
}

/// 4x4 perspective projection matrix.
pub fn matrix4_perspective<T: Scalar>(
    fovy: T,
    aspect: T,
    near: T,
    far: T,
    flip_z_axis: bool,
) -> Matrix<T, 4, 4> {
    let eps: T = T::from_f64(1e-7);
    let fovy_clamped: T = clamp(fovy, eps, T::from_f64(PI) - eps);
    let tan_half: T = (fovy_clamped * T::from_f64(0.5)).tan();
    let mut m: Matrix<T, 4, 4> = Matrix::zero();
    m.m[0][0] = T::ONE / (aspect * tan_half);
    m.m[1][1] = T::ONE / tan_half;
    m.m[2][2] = (far + near) / (far - near);
    m.m[3][2] = T::ONE;
    m.m[2][3] = -T::from_f64(2.0) * far * near / (far - near);
    if flip_z_axis {
        for row in 0..4 {
            m.m[row][2] = -m.m[row][2];
        }
    }
    return m;
}

/// 4x4 orthographic projection matrix.
pub fn matrix_ortho3d<T: Scalar>(
    left: T,
    right: T,
    bottom: T,
    top: T,
    near: T,
    far: T,
    flip_z_axis: bool,
) -> Matrix<T, 4, 4> {
    let mut m: Matrix<T, 4, 4> = Matrix::zero();
    let two: T = T::from_f64(2.0);
    m.m[0][0] = two / (right - left);
    m.m[1][1] = two / (top - bottom);
    m.m[2][2] = two / (far - near);
    m.m[0][3] = -(right + left) / (right - left);
    m.m[1][3] = -(top + bottom) / (top - bottom);
    m.m[2][3] = -(far + near) / (far - near);
    m.m[3][3] = T::ONE;
    if flip_z_axis {
        for row in 0..4 {
            m.m[row][2] = -m.m[row][2];
        }
    }
    return m;
}

/// 4x4 infinite-far-plane perspective matrix.
pub fn matrix4_infinite_perspective<T: Scalar>(
    fovy: T,
    aspect: T,
    near: T,
    flip_z_axis: bool,
) -> Matrix<T, 4, 4> {
    let tan_half: T = (fovy * T::from_f64(0.5)).tan();
    let mut m: Matrix<T, 4, 4> = Matrix::zero();
    m.m[0][0] = T::ONE / (aspect * tan_half);
    m.m[1][1] = T::ONE / tan_half;
    m.m[2][2] = T::ONE;
    m.m[3][2] = T::ONE;
    m.m[2][3] = -T::from_f64(2.0) * near;
    if flip_z_axis {
        for row in 0..4 {
            m.m[row][2] = -m.m[row][2];
        }
    }
    return m;
}

/// Builds a 2x2 matrix with `f` on the diagonal.
pub fn matrix2_from_scalar<T: Scalar>(f: T) -> Matrix<T, 2, 2> {
    return Matrix::<T, 2, 2>::identity() * f;
}

/// Builds a 3x3 matrix with `f` on the diagonal.
pub fn matrix3_from_scalar<T: Scalar>(f: T) -> Matrix<T, 3, 3> {
    return Matrix::<T, 3, 3>::identity() * f;
}

/// Builds a 4x4 matrix with `f` on the diagonal.
pub fn matrix4_from_scalar<T: Scalar>(f: T) -> Matrix<T, 4, 4> {
    return Matrix::<T, 4, 4>::identity() * f;
}

/// Takes the upper-left 2x2 block of a 3x3 matrix.
pub fn matrix2_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 2, 2> {
    return Matrix::new([[m.m[0][0], m.m[0][1]], [m.m[1][0], m.m[1][1]]]);
}

/// Takes the upper-left 2x2 block of a 4x4 matrix.
pub fn matrix2_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> Matrix<T, 2, 2> {
    return Matrix::new([[m.m[0][0], m.m[0][1]], [m.m[1][0], m.m[1][1]]]);
}

/// Embeds a 2x2 matrix in a 3x3 identity.
pub fn matrix3_from_matrix2<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 3, 3> {
    let mut out: Matrix<T, 3, 3> = Matrix::identity();
    out.m[0][0] = m.m[0][0];
    out.m[0][1] = m.m[0][1];
    out.m[1][0] = m.m[1][0];
    out.m[1][1] = m.m[1][1];
    return out;
}

/// Takes the upper-left 3x3 block of a 4x4 matrix.
pub fn matrix3_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> Matrix<T, 3, 3> {
    return Matrix::new([
        [m.m[0][0], m.m[0][1], m.m[0][2]],
        [m.m[1][0], m.m[1][1], m.m[1][2]],
        [m.m[2][0], m.m[2][1], m.m[2][2]],
    ]);
}

/// Embeds a 2x2 matrix in a 4x4 identity.
pub fn matrix4_from_matrix2<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 4, 4> {
    let mut out: Matrix<T, 4, 4> = Matrix::identity();
    out.m[0][0] = m.m[0][0];
    out.m[0][1] = m.m[0][1];
    out.m[1][0] = m.m[1][0];
    out.m[1][1] = m.m[1][1];
    return out;
}

/// Embeds a 3x3 matrix in a 4x4 identity.
pub fn matrix4_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 4, 4> {
    let mut out: Matrix<T, 4, 4> = Matrix::identity();
    for r in 0..3 {
        for c in 0..3 {
            out.m[r][c] = m.m[r][c];
        }
    }
    return out;
}

/// Builds a quaternion with only its real part set.
pub fn quaternion_from_scalar<T: Scalar>(f: T) -> Quaternion<T> {
    return Quaternion::new(f, T::ZERO, T::ZERO, T::ZERO);
}

fn matrix_column<T: Scalar, const R: usize, const C: usize>(
    m: Matrix<T, R, C>,
    column: usize,
) -> Vector<T, R> {
    let mut data = [T::ZERO; R];
    for r in 0..R {
        data[r] = m.m[r][column];
    }
    return Vector::new(data);
}

fn set_matrix_column<T: Scalar, const R: usize, const C: usize>(
    m: &mut Matrix<T, R, C>,
    column: usize,
    v: Vector<T, R>,
) {
    for r in 0..R {
        m.m[r][column] = v.data[r];
    }
    return;
}

/// Gram-Schmidt orthonormalization of columns `a`, `b`, `c` of a 3x3 matrix.
pub fn matrix3_gram_schmidt<T: Scalar>(
    m: Matrix<T, 3, 3>,
    a: usize,
    b: usize,
    c: usize,
) -> Matrix<T, 3, 3> {
    let mut r: Matrix<T, 3, 3> = m;
    let va: Vector<T, 3> = normalize(matrix_column(m, a));
    set_matrix_column(&mut r, a, va);
    let vb0: Vector<T, 3> = matrix_column(r, b);
    let d0: T = dot(va, vb0);
    let vb: Vector<T, 3> = normalize(vb0 - va * d0);
    set_matrix_column(&mut r, b, vb);
    let vc0: Vector<T, 3> = matrix_column(r, c);
    let d1: T = dot(vb, vc0);
    let d2: T = dot(va, vc0);
    let vc: Vector<T, 3> = normalize(vc0 - va * d2 - vb * d1);
    set_matrix_column(&mut r, c, vc);
    return r;
}

/// Orthonormalizes the columns of a 2x2 matrix.
pub fn matrix2_orthonormalize<T: Scalar>(m: Matrix<T, 2, 2>) -> Matrix<T, 2, 2> {
    let mut r: Matrix<T, 2, 2> = m;
    let c0: Vector<T, 2> = normalize(matrix_column(m, 0));
    set_matrix_column(&mut r, 0, c0);
    let c1: Vector<T, 2> = matrix_column(r, 1);
    let d0: T = dot(c0, c1);
    let c1n: Vector<T, 2> = normalize(c1 - c0 * d0);
    set_matrix_column(&mut r, 1, c1n);
    return r;
}

/// Orthonormalizes the columns of a 3x3 matrix.
pub fn matrix3_orthonormalize<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 3, 3> {
    return matrix3_gram_schmidt(m, 0, 1, 2);
}

/// Orthonormalizes `x` against `y` returning a unit vector.
pub fn vector3_orthonormalize<T: Scalar>(x: Vector<T, 3>, y: Vector<T, 3>) -> Vector<T, 3> {
    return normalize(x - y * dot(y, x));
}

/// 4x4 orientation matrix rotating `up` onto `normal`.
pub fn matrix4_orientation<T: Scalar>(normal: Vector<T, 3>, up: Vector<T, 3>) -> Matrix<T, 4, 4> {
    if normal == up {
        return Matrix::identity();
    }
    let rotation_axis: Vector<T, 3> = vector_cross3(up, normal);
    let angle: T = dot(normal, up).acos();
    return matrix4_rotate(angle, rotation_axis);
}

/// Converts spherical polar `(latitude, longitude)` to unit Cartesian direction.
pub fn euclidean_from_polar<T: Scalar>(polar: Vector<T, 2>) -> Vector<T, 3> {
    let latitude: T = polar.data[0];
    let longitude: T = polar.data[1];
    let cx: T = latitude.cos();
    let sx: T = latitude.sin();
    let cy: T = longitude.cos();
    let sy: T = longitude.sin();
    return Vector::new([cx * sy, sx, cx * cy]);
}

/// Converts a Cartesian direction to `(latitude, longitude, radius)`.
pub fn polar_from_euclidean<T: Scalar>(euclidean: Vector<T, 3>) -> Vector<T, 3> {
    let n: T = length(euclidean);
    let tmp: Vector<T, 3> = euclidean / n;
    return Vector::new([tmp.data[1].asin(), tmp.data[0].atan2(tmp.data[2]), n]);
}

/// Converts `f16` pixels' sRGB values to linear using f16 precision.
pub fn vector4_srgb_to_linear_f16(col: Vector4f16) -> Vector4f16 {
    return vector4_srgb_to_linear(col);
}

/// Converts `f32` pixels' sRGB values to linear using f32 precision.
pub fn vector4_srgb_to_linear_f32(col: Vector4f32) -> Vector4f32 {
    return vector4_srgb_to_linear(col);
}

/// Converts `f64` pixels' sRGB values to linear using f64 precision.
pub fn vector4_srgb_to_linear_f64(col: Vector4f64) -> Vector4f64 {
    return vector4_srgb_to_linear(col);
}

/// Converts `f16` RGB values from sRGB to linear.
pub fn vector3_srgb_to_linear_f16(col: Vector3f16) -> Vector3f16 {
    return vector3_srgb_to_linear(col);
}

/// Converts `f32` RGB values from sRGB to linear.
pub fn vector3_srgb_to_linear_f32(col: Vector3f32) -> Vector3f32 {
    return vector3_srgb_to_linear(col);
}

/// Converts `f64` RGB values from sRGB to linear.
pub fn vector3_srgb_to_linear_f64(col: Vector3f64) -> Vector3f64 {
    return vector3_srgb_to_linear(col);
}

/// Converts `f16` linear RGBA to sRGB.
pub fn vector4_linear_to_srgb_f16(col: Vector4f16) -> Vector4f16 {
    return vector4_linear_to_srgb(col);
}

/// Converts `f32` linear RGBA to sRGB.
pub fn vector4_linear_to_srgb_f32(col: Vector4f32) -> Vector4f32 {
    return vector4_linear_to_srgb(col);
}

/// Converts `f64` linear RGBA to sRGB.
pub fn vector4_linear_to_srgb_f64(col: Vector4f64) -> Vector4f64 {
    return vector4_linear_to_srgb(col);
}

/// Converts `f16` linear RGB to sRGB.
pub fn vector3_linear_to_srgb_f16(col: Vector3f16) -> Vector3f16 {
    return vector3_linear_to_srgb(col);
}

/// Converts `f32` linear RGB to sRGB.
pub fn vector3_linear_to_srgb_f32(col: Vector3f32) -> Vector3f32 {
    return vector3_linear_to_srgb(col);
}

/// Converts `f64` linear RGB to sRGB.
pub fn vector3_linear_to_srgb_f64(col: Vector3f64) -> Vector3f64 {
    return vector3_linear_to_srgb(col);
}

/// f16 HSL-to-RGBA overload wrapper.
pub fn vector4_hsl_to_rgb_f16(h: f16, s: f16, l: f16, a: f16) -> Vector4f16 {
    return vector4_hsl_to_rgb(h, s, l, a);
}

/// f32 HSL-to-RGBA overload wrapper.
pub fn vector4_hsl_to_rgb_f32(h: f32, s: f32, l: f32, a: f32) -> Vector4f32 {
    return vector4_hsl_to_rgb(h, s, l, a);
}

/// f64 HSL-to-RGBA overload wrapper.
pub fn vector4_hsl_to_rgb_f64(h: f64, s: f64, l: f64, a: f64) -> Vector4f64 {
    return vector4_hsl_to_rgb(h, s, l, a);
}

/// f16 RGBA-to-HSL overload wrapper.
pub fn vector4_rgb_to_hsl_f16(col: Vector4f16) -> Vector4f16 {
    return vector4_rgb_to_hsl(col);
}

/// f32 RGBA-to-HSL overload wrapper.
pub fn vector4_rgb_to_hsl_f32(col: Vector4f32) -> Vector4f32 {
    return vector4_rgb_to_hsl(col);
}

/// f64 RGBA-to-HSL overload wrapper.
pub fn vector4_rgb_to_hsl_f64(col: Vector4f64) -> Vector4f64 {
    return vector4_rgb_to_hsl(col);
}
