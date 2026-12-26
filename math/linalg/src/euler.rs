//! Matrix4 variants embed the corresponding Matrix3 rotation in the upper-left block with a 1 in the bottom-right corner.

use crate::extended::*;
use crate::scalar::Scalar;
use crate::specific::*;
use crate::types::*;

/// Enumeration of Tait-Bryan and proper Euler angle orders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Euler_Angle_Order {
    /// Tait-Bryan X-Y-Z order.
    XYZ,
    /// Tait-Bryan X-Z-Y order.
    XZY,
    /// Tait-Bryan Y-X-Z order.
    YXZ,
    /// Tait-Bryan Y-Z-X order.
    YZX,
    /// Tait-Bryan Z-X-Y order.
    ZXY,
    /// Tait-Bryan Z-Y-X order.
    ZYX,
    /// Proper Euler X-Y-X order.
    XYX,
    /// Proper Euler X-Z-X order.
    XZX,
    /// Proper Euler Y-X-Y order.
    YXY,
    /// Proper Euler Y-Z-Y order.
    YZY,
    /// Proper Euler Z-X-Z order.
    ZXZ,
    /// Proper Euler Z-Y-Z order.
    ZYZ,
}

/// Builds the 3x3 rotation matrix for a single X rotation.
pub fn matrix3_from_euler_angle_x<T: Scalar>(angle_x: T) -> Matrix<T, 3, 3> {
    let c: T = angle_x.cos();
    let s: T = angle_x.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = T::ONE;
    m.m[1][1] = c;
    m.m[1][2] = s;
    m.m[2][1] = -s;
    m.m[2][2] = c;
    return m;
}

/// Builds the 3x3 rotation matrix for a single Y rotation.
pub fn matrix3_from_euler_angle_y<T: Scalar>(angle_y: T) -> Matrix<T, 3, 3> {
    let c: T = angle_y.cos();
    let s: T = angle_y.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c;
    m.m[0][2] = -s;
    m.m[1][1] = T::ONE;
    m.m[2][0] = s;
    m.m[2][2] = c;
    return m;
}

/// Builds the 3x3 rotation matrix for a single Z rotation.
pub fn matrix3_from_euler_angle_z<T: Scalar>(angle_z: T) -> Matrix<T, 3, 3> {
    let c: T = angle_z.cos();
    let s: T = angle_z.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c;
    m.m[0][1] = s;
    m.m[1][0] = -s;
    m.m[1][1] = c;
    m.m[2][2] = T::ONE;
    return m;
}

/// Builds the 3x3 derived X rotation with angular velocity scale.
pub fn matrix3_from_derived_euler_angle_x<T: Scalar>(
    angle_x: T,
    angular_velocity_x: T,
) -> Matrix<T, 3, 3> {
    let c: T = angle_x.cos() * angular_velocity_x;
    let s: T = angle_x.sin() * angular_velocity_x;
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = T::ONE;
    m.m[1][1] = c;
    m.m[1][2] = s;
    m.m[2][1] = -s;
    m.m[2][2] = c;
    return m;
}

/// Builds the 3x3 derived Y rotation with angular velocity scale.
pub fn matrix3_from_derived_euler_angle_y<T: Scalar>(
    angle_y: T,
    angular_velocity_y: T,
) -> Matrix<T, 3, 3> {
    let c: T = angle_y.cos() * angular_velocity_y;
    let s: T = angle_y.sin() * angular_velocity_y;
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c;
    m.m[0][2] = -s;
    m.m[1][1] = T::ONE;
    m.m[2][0] = s;
    m.m[2][2] = c;
    return m;
}

/// Builds the 3x3 derived Z rotation with angular velocity scale.
pub fn matrix3_from_derived_euler_angle_z<T: Scalar>(
    angle_z: T,
    angular_velocity_z: T,
) -> Matrix<T, 3, 3> {
    let c: T = angle_z.cos() * angular_velocity_z;
    let s: T = angle_z.sin() * angular_velocity_z;
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c;
    m.m[0][1] = s;
    m.m[1][0] = -s;
    m.m[1][1] = c;
    m.m[2][2] = T::ONE;
    return m;
}

/// Builds an XY two-axis rotation matrix.
pub fn matrix3_from_euler_angles_xy<T: Scalar>(angle_x: T, angle_y: T) -> Matrix<T, 3, 3> {
    let cx: T = angle_x.cos();
    let sx: T = angle_x.sin();
    let cy: T = angle_y.cos();
    let sy: T = angle_y.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = cy;
    m.m[0][1] = -sx * -sy;
    m.m[0][2] = -cx * -sy;
    m.m[1][1] = cx;
    m.m[1][2] = sx;
    m.m[2][0] = sy;
    m.m[2][1] = -sx * cy;
    m.m[2][2] = cx * cy;
    return m;
}

/// Builds a YX two-axis rotation matrix.
pub fn matrix3_from_euler_angles_yx<T: Scalar>(angle_y: T, angle_x: T) -> Matrix<T, 3, 3> {
    let cx: T = angle_x.cos();
    let sx: T = angle_x.sin();
    let cy: T = angle_y.cos();
    let sy: T = angle_y.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = cy;
    m.m[0][2] = -sy;
    m.m[1][0] = sy * sx;
    m.m[1][1] = cx;
    m.m[1][2] = cy * sx;
    m.m[2][0] = sy * cx;
    m.m[2][1] = -sx;
    m.m[2][2] = cy * cx;
    return m;
}

/// Builds an XZ two-axis rotation matrix.
pub fn matrix3_from_euler_angles_xz<T: Scalar>(angle_x: T, angle_z: T) -> Matrix<T, 3, 3> {
    return matrix3_from_euler_angle_x(angle_x) * matrix3_from_euler_angle_z(angle_z);
}

/// Builds a ZX two-axis rotation matrix.
pub fn matrix3_from_euler_angles_zx<T: Scalar>(angle_z: T, angle_x: T) -> Matrix<T, 3, 3> {
    return matrix3_from_euler_angle_z(angle_z) * matrix3_from_euler_angle_x(angle_x);
}

/// Builds a YZ two-axis rotation matrix.
pub fn matrix3_from_euler_angles_yz<T: Scalar>(angle_y: T, angle_z: T) -> Matrix<T, 3, 3> {
    return matrix3_from_euler_angle_y(angle_y) * matrix3_from_euler_angle_z(angle_z);
}

/// Builds a ZY two-axis rotation matrix.
pub fn matrix3_from_euler_angles_zy<T: Scalar>(angle_z: T, angle_y: T) -> Matrix<T, 3, 3> {
    return matrix3_from_euler_angle_z(angle_z) * matrix3_from_euler_angle_y(angle_y);
}

/// Builds an XYZ Euler rotation matrix.
pub fn matrix3_from_euler_angles_xyz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = (-t1).cos();
    let c2: T = (-t2).cos();
    let c3: T = (-t3).cos();
    let s1: T = (-t1).sin();
    let s2: T = (-t2).sin();
    let s3: T = (-t3).sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c2 * c3;
    m.m[1][0] = -c1 * s3 + s1 * s2 * c3;
    m.m[2][0] = s1 * s3 + c1 * s2 * c3;
    m.m[0][1] = c2 * s3;
    m.m[1][1] = c1 * c3 + s1 * s2 * s3;
    m.m[2][1] = -s1 * c3 + c1 * s2 * s3;
    m.m[0][2] = -s2;
    m.m[1][2] = s1 * c2;
    m.m[2][2] = c1 * c2;
    return m;
}

/// Builds a YXZ Euler rotation matrix (yaw, pitch, roll).
pub fn matrix3_from_euler_angles_yxz<T: Scalar>(yaw: T, pitch: T, roll: T) -> Matrix<T, 3, 3> {
    let ch: T = yaw.cos();
    let sh: T = yaw.sin();
    let cp: T = pitch.cos();
    let sp: T = pitch.sin();
    let cb: T = roll.cos();
    let sb: T = roll.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = ch * cb + sh * sp * sb;
    m.m[1][0] = sb * cp;
    m.m[2][0] = -sh * cb + ch * sp * sb;
    m.m[0][1] = -ch * sb + sh * sp * cb;
    m.m[1][1] = cb * cp;
    m.m[2][1] = sb * sh + ch * sp * cb;
    m.m[0][2] = sh * cp;
    m.m[1][2] = -sp;
    m.m[2][2] = ch * cp;
    return m;
}

/// Builds an XZX Euler rotation matrix.
pub fn matrix3_from_euler_angles_xzx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c2;
    m.m[1][0] = c1 * s2;
    m.m[2][0] = s1 * s2;
    m.m[0][1] = -c3 * s2;
    m.m[1][1] = c1 * c2 * c3 - s1 * s3;
    m.m[2][1] = c1 * s3 + c2 * c3 * s1;
    m.m[0][2] = s2 * s3;
    m.m[1][2] = -c3 * s1 - c1 * c2 * s3;
    m.m[2][2] = c1 * c3 - c2 * s1 * s3;
    return m;
}

/// Builds an XYX Euler rotation matrix.
pub fn matrix3_from_euler_angles_xyx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c2;
    m.m[1][0] = s1 * s2;
    m.m[2][0] = -c1 * s2;
    m.m[0][1] = s2 * s3;
    m.m[1][1] = c1 * c3 - c2 * s1 * s3;
    m.m[2][1] = c3 * s1 + c1 * c2 * s3;
    m.m[0][2] = c3 * s2;
    m.m[1][2] = -c1 * s3 - c2 * c3 * s1;
    m.m[2][2] = c1 * c2 * c3 - s1 * s3;
    return m;
}

/// Builds a YXY Euler rotation matrix.
pub fn matrix3_from_euler_angles_yxy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c3 - c2 * s1 * s3;
    m.m[1][0] = s2 * s3;
    m.m[2][0] = -c3 * s1 - c1 * c2 * s3;
    m.m[0][1] = s1 * s2;
    m.m[1][1] = c2;
    m.m[2][1] = c1 * s2;
    m.m[0][2] = c1 * s3 + c2 * c3 * s1;
    m.m[1][2] = -c3 * s2;
    m.m[2][2] = c1 * c2 * c3 - s1 * s3;
    return m;
}

/// Builds a YZY Euler rotation matrix.
pub fn matrix3_from_euler_angles_yzy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c2 * c3 - s1 * s3;
    m.m[1][0] = c3 * s2;
    m.m[2][0] = -c1 * s3 - c2 * c3 * s1;
    m.m[0][1] = -c1 * s2;
    m.m[1][1] = c2;
    m.m[2][1] = s1 * s2;
    m.m[0][2] = c3 * s1 + c1 * c2 * s3;
    m.m[1][2] = s2 * s3;
    m.m[2][2] = c1 * c3 - c2 * s1 * s3;
    return m;
}

/// Builds a ZYZ Euler rotation matrix.
pub fn matrix3_from_euler_angles_zyz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c2 * c3 - s1 * s3;
    m.m[1][0] = c1 * s3 + c2 * c3 * s1;
    m.m[2][0] = -c3 * s2;
    m.m[0][1] = -c3 * s1 - c1 * c2 * s3;
    m.m[1][1] = c1 * c3 - c2 * s1 * s3;
    m.m[2][1] = s2 * s3;
    m.m[0][2] = c1 * s2;
    m.m[1][2] = s1 * s2;
    m.m[2][2] = c2;
    return m;
}

/// Builds a ZXZ Euler rotation matrix.
pub fn matrix3_from_euler_angles_zxz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c3 - c2 * s1 * s3;
    m.m[1][0] = c3 * s1 + c1 * c2 * s3;
    m.m[2][0] = s2 * s3;
    m.m[0][1] = -c1 * s3 - c2 * c3 * s1;
    m.m[1][1] = c1 * c2 * c3 - s1 * s3;
    m.m[2][1] = c3 * s2;
    m.m[0][2] = s1 * s2;
    m.m[1][2] = -c1 * s2;
    m.m[2][2] = c2;
    return m;
}

/// Builds an XZY Euler rotation matrix.
pub fn matrix3_from_euler_angles_xzy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c2 * c3;
    m.m[1][0] = s1 * s3 + c1 * c3 * s2;
    m.m[2][0] = c3 * s1 * s2 - c1 * s3;
    m.m[0][1] = -s2;
    m.m[1][1] = c1 * c2;
    m.m[2][1] = c2 * s1;
    m.m[0][2] = c2 * s3;
    m.m[1][2] = c1 * s2 * s3 - c3 * s1;
    m.m[2][2] = c1 * c3 + s1 * s2 * s3;
    return m;
}

/// Builds a YZX Euler rotation matrix.
pub fn matrix3_from_euler_angles_yzx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c2;
    m.m[1][0] = s2;
    m.m[2][0] = -c2 * s1;
    m.m[0][1] = s1 * s3 - c1 * c3 * s2;
    m.m[1][1] = c2 * c3;
    m.m[2][1] = c1 * s3 + c3 * s1 * s2;
    m.m[0][2] = c3 * s1 + c1 * s2 * s3;
    m.m[1][2] = -c2 * s3;
    m.m[2][2] = c1 * c3 - s1 * s2 * s3;
    return m;
}

/// Builds a ZYX Euler rotation matrix.
pub fn matrix3_from_euler_angles_zyx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c2;
    m.m[1][0] = c2 * s1;
    m.m[2][0] = -s2;
    m.m[0][1] = c1 * s2 * s3 - c3 * s1;
    m.m[1][1] = c1 * c3 + s1 * s2 * s3;
    m.m[2][1] = c2 * s3;
    m.m[0][2] = s1 * s3 + c1 * c3 * s2;
    m.m[1][2] = c3 * s1 * s2 - c1 * s3;
    m.m[2][2] = c2 * c3;
    return m;
}

/// Builds a ZXY Euler rotation matrix.
pub fn matrix3_from_euler_angles_zxy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 3, 3> {
    let c1: T = t1.cos();
    let s1: T = t1.sin();
    let c2: T = t2.cos();
    let s2: T = t2.sin();
    let c3: T = t3.cos();
    let s3: T = t3.sin();
    let mut m: Matrix<T, 3, 3> = Matrix::zero();
    m.m[0][0] = c1 * c3 - s1 * s2 * s3;
    m.m[1][0] = c3 * s1 + c1 * s2 * s3;
    m.m[2][0] = -c2 * s3;
    m.m[0][1] = -c2 * s1;
    m.m[1][1] = c1 * c2;
    m.m[2][1] = s2;
    m.m[0][2] = c1 * s3 + c3 * s1 * s2;
    m.m[1][2] = s1 * s3 - c1 * c3 * s2;
    m.m[2][2] = c2 * c3;
    return m;
}

/// Builds a yaw-pitch-roll rotation matrix.
pub fn matrix3_from_yaw_pitch_roll<T: Scalar>(yaw: T, pitch: T, roll: T) -> Matrix<T, 3, 3> {
    return matrix3_from_euler_angles_yxz(yaw, pitch, roll);
}

/// Extracts XYZ Euler angles from a 3x3 matrix.
pub fn euler_angles_xyz_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[1][2].atan2(m.m[2][2]);
    let c2: T = (m.m[0][0] * m.m[0][0] + m.m[0][1] * m.m[0][1]).sqrt();
    let t2: T = (-m.m[0][2]).atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (s1 * m.m[2][0] - c1 * m.m[1][0]).atan2(c1 * m.m[1][1] - s1 * m.m[2][1]);
    return (-t1, -t2, -t3);
}

/// Extracts YXZ Euler angles from a 3x3 matrix.
pub fn euler_angles_yxz_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[0][2].atan2(m.m[2][2]);
    let c2: T = (m.m[1][0] * m.m[1][0] + m.m[1][1] * m.m[1][1]).sqrt();
    let t2: T = (-m.m[1][2]).atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (s1 * m.m[2][1] - c1 * m.m[0][1]).atan2(c1 * m.m[0][0] - s1 * m.m[2][0]);
    return (t1, t2, t3);
}

/// Extracts XZX Euler angles from a 3x3 matrix.
pub fn euler_angles_xzx_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[2][0].atan2(m.m[1][0]);
    let s2: T = (m.m[0][1] * m.m[0][1] + m.m[0][2] * m.m[0][2]).sqrt();
    let t2: T = s2.atan2(m.m[0][0]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (c1 * m.m[2][1] - s1 * m.m[1][1]).atan2(c1 * m.m[2][2] - s1 * m.m[1][2]);
    return (t1, t2, t3);
}

/// Extracts XYX Euler angles from a 3x3 matrix.
pub fn euler_angles_xyx_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[1][0].atan2(-m.m[2][0]);
    let s2: T = (m.m[0][1] * m.m[0][1] + m.m[0][2] * m.m[0][2]).sqrt();
    let t2: T = s2.atan2(m.m[0][0]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (-c1 * m.m[1][2] - s1 * m.m[2][2]).atan2(c1 * m.m[1][1] + s1 * m.m[2][1]);
    return (t1, t2, t3);
}

/// Extracts YXY Euler angles from a 3x3 matrix.
pub fn euler_angles_yxy_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[0][1].atan2(m.m[2][1]);
    let s2: T = (m.m[1][0] * m.m[1][0] + m.m[1][2] * m.m[1][2]).sqrt();
    let t2: T = s2.atan2(m.m[1][1]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (c1 * m.m[0][2] - s1 * m.m[2][2]).atan2(c1 * m.m[0][0] - s1 * m.m[2][0]);
    return (t1, t2, t3);
}

/// Extracts YZY Euler angles from a 3x3 matrix.
pub fn euler_angles_yzy_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[2][1].atan2(-m.m[0][1]);
    let s2: T = (m.m[1][0] * m.m[1][0] + m.m[1][2] * m.m[1][2]).sqrt();
    let t2: T = s2.atan2(m.m[1][1]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (-s1 * m.m[0][0] - c1 * m.m[2][0]).atan2(s1 * m.m[0][2] + c1 * m.m[2][2]);
    return (t1, t2, t3);
}

/// Extracts ZYZ Euler angles from a 3x3 matrix.
pub fn euler_angles_zyz_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[1][2].atan2(m.m[0][2]);
    let s2: T = (m.m[2][0] * m.m[2][0] + m.m[2][1] * m.m[2][1]).sqrt();
    let t2: T = s2.atan2(m.m[2][2]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (c1 * m.m[1][0] - s1 * m.m[0][0]).atan2(c1 * m.m[1][1] - s1 * m.m[0][1]);
    return (t1, t2, t3);
}

/// Extracts ZXZ Euler angles from a 3x3 matrix.
pub fn euler_angles_zxz_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[0][2].atan2(-m.m[1][2]);
    let s2: T = (m.m[2][0] * m.m[2][0] + m.m[2][1] * m.m[2][1]).sqrt();
    let t2: T = s2.atan2(m.m[2][2]);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (-c1 * m.m[0][1] - s1 * m.m[1][1]).atan2(c1 * m.m[0][0] + s1 * m.m[1][0]);
    return (t1, t2, t3);
}

/// Extracts XZY Euler angles from a 3x3 matrix.
pub fn euler_angles_xzy_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[2][1].atan2(m.m[1][1]);
    let c2: T = (m.m[0][0] * m.m[0][0] + m.m[0][2] * m.m[0][2]).sqrt();
    let t2: T = (-m.m[0][1]).atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (s1 * m.m[1][0] - c1 * m.m[2][0]).atan2(c1 * m.m[2][2] - s1 * m.m[1][2]);
    return (t1, t2, t3);
}

/// Extracts YZX Euler angles from a 3x3 matrix.
pub fn euler_angles_yzx_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = (-m.m[2][0]).atan2(m.m[0][0]);
    let c2: T = (m.m[1][1] * m.m[1][1] + m.m[1][2] * m.m[1][2]).sqrt();
    let t2: T = m.m[1][0].atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (s1 * m.m[0][1] + c1 * m.m[2][1]).atan2(s1 * m.m[0][2] + c1 * m.m[2][2]);
    return (t1, t2, t3);
}

/// Extracts ZYX Euler angles from a 3x3 matrix.
pub fn euler_angles_zyx_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = m.m[1][0].atan2(m.m[0][0]);
    let c2: T = (m.m[2][1] * m.m[2][1] + m.m[2][2] * m.m[2][2]).sqrt();
    let t2: T = (-m.m[2][0]).atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (s1 * m.m[0][2] - c1 * m.m[1][2]).atan2(c1 * m.m[1][1] - s1 * m.m[0][1]);
    return (t1, t2, t3);
}

/// Extracts ZXY Euler angles from a 3x3 matrix.
pub fn euler_angles_zxy_from_matrix3<T: Scalar>(m: Matrix<T, 3, 3>) -> (T, T, T) {
    let t1: T = (-m.m[0][1]).atan2(m.m[1][1]);
    let c2: T = (m.m[2][0] * m.m[2][0] + m.m[2][2] * m.m[2][2]).sqrt();
    let t2: T = m.m[2][1].atan2(c2);
    let s1: T = t1.sin();
    let c1: T = t1.cos();
    let t3: T = (c1 * m.m[0][2] + s1 * m.m[1][2]).atan2(c1 * m.m[0][0] + s1 * m.m[1][0]);
    return (t1, t2, t3);
}

/// Dispatches Matrix3 Euler extraction by order.
pub fn euler_angles_from_matrix3<T: Scalar>(
    m: Matrix<T, 3, 3>,
    order: Euler_Angle_Order,
) -> (T, T, T) {
    match order {
        Euler_Angle_Order::XYZ => return euler_angles_xyz_from_matrix3(m),
        Euler_Angle_Order::XZY => return euler_angles_xzy_from_matrix3(m),
        Euler_Angle_Order::YXZ => return euler_angles_yxz_from_matrix3(m),
        Euler_Angle_Order::YZX => return euler_angles_yzx_from_matrix3(m),
        Euler_Angle_Order::ZXY => return euler_angles_zxy_from_matrix3(m),
        Euler_Angle_Order::ZYX => return euler_angles_zyx_from_matrix3(m),
        Euler_Angle_Order::XYX => return euler_angles_xyx_from_matrix3(m),
        Euler_Angle_Order::XZX => return euler_angles_xzx_from_matrix3(m),
        Euler_Angle_Order::YXY => return euler_angles_yxy_from_matrix3(m),
        Euler_Angle_Order::YZY => return euler_angles_yzy_from_matrix3(m),
        Euler_Angle_Order::ZXZ => return euler_angles_zxz_from_matrix3(m),
        Euler_Angle_Order::ZYZ => return euler_angles_zyz_from_matrix3(m),
    }
}

fn matrix4_from_matrix3_rotation<T: Scalar>(m: Matrix<T, 3, 3>) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3(m);
}

/// Builds the 4x4 rotation matrix for a single X rotation.
pub fn matrix4_from_euler_angle_x<T: Scalar>(angle_x: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angle_x(angle_x));
}

/// Builds the 4x4 rotation matrix for a single Y rotation.
pub fn matrix4_from_euler_angle_y<T: Scalar>(angle_y: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angle_y(angle_y));
}

/// Builds the 4x4 rotation matrix for a single Z rotation.
pub fn matrix4_from_euler_angle_z<T: Scalar>(angle_z: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angle_z(angle_z));
}

/// Builds the 4x4 derived X rotation with angular velocity scale.
pub fn matrix4_from_derived_euler_angle_x<T: Scalar>(
    angle_x: T,
    angular_velocity_x: T,
) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_derived_euler_angle_x(
        angle_x,
        angular_velocity_x,
    ));
}

/// Builds the 4x4 derived Y rotation with angular velocity scale.
pub fn matrix4_from_derived_euler_angle_y<T: Scalar>(
    angle_y: T,
    angular_velocity_y: T,
) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_derived_euler_angle_y(
        angle_y,
        angular_velocity_y,
    ));
}

/// Builds the 4x4 derived Z rotation with angular velocity scale.
pub fn matrix4_from_derived_euler_angle_z<T: Scalar>(
    angle_z: T,
    angular_velocity_z: T,
) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_derived_euler_angle_z(
        angle_z,
        angular_velocity_z,
    ));
}

/// Builds a 4x4 XY two-axis rotation matrix.
pub fn matrix4_from_euler_angles_xy<T: Scalar>(x: T, y: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xy(x, y));
}

/// Builds a 4x4 YX two-axis rotation matrix.
pub fn matrix4_from_euler_angles_yx<T: Scalar>(y: T, x: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yx(y, x));
}

/// Builds a 4x4 XZ two-axis rotation matrix.
pub fn matrix4_from_euler_angles_xz<T: Scalar>(x: T, z: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xz(x, z));
}

/// Builds a 4x4 ZX two-axis rotation matrix.
pub fn matrix4_from_euler_angles_zx<T: Scalar>(z: T, x: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zx(z, x));
}

/// Builds a 4x4 YZ two-axis rotation matrix.
pub fn matrix4_from_euler_angles_yz<T: Scalar>(y: T, z: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yz(y, z));
}

/// Builds a 4x4 ZY two-axis rotation matrix.
pub fn matrix4_from_euler_angles_zy<T: Scalar>(z: T, y: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zy(z, y));
}

/// Builds a 4x4 XYZ Euler rotation matrix.
pub fn matrix4_from_euler_angles_xyz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xyz(t1, t2, t3));
}

/// Builds a 4x4 YXZ Euler rotation matrix.
pub fn matrix4_from_euler_angles_yxz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yxz(t1, t2, t3));
}

/// Builds a 4x4 XZX Euler rotation matrix.
pub fn matrix4_from_euler_angles_xzx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xzx(t1, t2, t3));
}

/// Builds a 4x4 XYX Euler rotation matrix.
pub fn matrix4_from_euler_angles_xyx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xyx(t1, t2, t3));
}

/// Builds a 4x4 YXY Euler rotation matrix.
pub fn matrix4_from_euler_angles_yxy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yxy(t1, t2, t3));
}

/// Builds a 4x4 YZY Euler rotation matrix.
pub fn matrix4_from_euler_angles_yzy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yzy(t1, t2, t3));
}

/// Builds a 4x4 ZYZ Euler rotation matrix.
pub fn matrix4_from_euler_angles_zyz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zyz(t1, t2, t3));
}

/// Builds a 4x4 ZXZ Euler rotation matrix.
pub fn matrix4_from_euler_angles_zxz<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zxz(t1, t2, t3));
}

/// Builds a 4x4 XZY Euler rotation matrix.
pub fn matrix4_from_euler_angles_xzy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_xzy(t1, t2, t3));
}

/// Builds a 4x4 YZX Euler rotation matrix.
pub fn matrix4_from_euler_angles_yzx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_yzx(t1, t2, t3));
}

/// Builds a 4x4 ZYX Euler rotation matrix.
pub fn matrix4_from_euler_angles_zyx<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zyx(t1, t2, t3));
}

/// Builds a 4x4 ZXY Euler rotation matrix.
pub fn matrix4_from_euler_angles_zxy<T: Scalar>(t1: T, t2: T, t3: T) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles_zxy(t1, t2, t3));
}

/// Builds a 4x4 yaw-pitch-roll rotation matrix.
pub fn matrix4_from_yaw_pitch_roll<T: Scalar>(yaw: T, pitch: T, roll: T) -> Matrix<T, 4, 4> {
    return matrix4_from_euler_angles_yxz(yaw, pitch, roll);
}

/// Dispatches Matrix4 Euler extraction by order.
pub fn euler_angles_from_matrix4<T: Scalar>(
    m: Matrix<T, 4, 4>,
    order: Euler_Angle_Order,
) -> (T, T, T) {
    return euler_angles_from_matrix3(matrix3_from_matrix4(m), order);
}

/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_xyz_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_xyz_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_yxz_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_yxz_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_xzx_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_xzx_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_xyx_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_xyx_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_yxy_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_yxy_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_yzy_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_yzy_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_zyz_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_zyz_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_zxz_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_zxz_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_xzy_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_xzy_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_yzx_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_yzx_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_zyx_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_zyx_from_matrix3(matrix3_from_matrix4(m));
}
/// Extracts Euler angles from a Matrix4; see the Matrix3 counterpart.
pub fn euler_angles_zxy_from_matrix4<T: Scalar>(m: Matrix<T, 4, 4>) -> (T, T, T) {
    return euler_angles_zxy_from_matrix3(matrix3_from_matrix4(m));
}

/// Builds a rotation quaternion for a single X Euler angle.
pub fn quaternion_from_euler_angle_x<T: Scalar>(angle_x: T) -> Quaternion<T> {
    return quaternion_angle_axis(angle_x, Vector::new([T::ONE, T::ZERO, T::ZERO]));
}

/// Builds a rotation quaternion for a single Y Euler angle.
pub fn quaternion_from_euler_angle_y<T: Scalar>(angle_y: T) -> Quaternion<T> {
    return quaternion_angle_axis(angle_y, Vector::new([T::ZERO, T::ONE, T::ZERO]));
}

/// Builds a rotation quaternion for a single Z Euler angle.
pub fn quaternion_from_euler_angle_z<T: Scalar>(angle_z: T) -> Quaternion<T> {
    return quaternion_angle_axis(angle_z, Vector::new([T::ZERO, T::ZERO, T::ONE]));
}

/// Builds a yaw-pitch-roll quaternion.
pub fn quaternion_from_pitch_yaw_roll<T: Scalar>(pitch: T, yaw: T, roll: T) -> Quaternion<T> {
    let ca: T = (pitch * T::from_f64(0.5)).cos();
    let sa: T = (pitch * T::from_f64(0.5)).sin();
    let cb: T = (yaw * T::from_f64(0.5)).cos();
    let sb: T = (yaw * T::from_f64(0.5)).sin();
    let cc: T = (roll * T::from_f64(0.5)).cos();
    let sc: T = (roll * T::from_f64(0.5)).sin();
    return Quaternion::new(
        ca * cb * cc + sa * sb * sc,
        sa * cb * cc - ca * sb * sc,
        ca * sb * cc + sa * cb * sc,
        ca * cb * sc - sa * sb * cc,
    );
}

/// Rolls angle from a quaternion.
pub fn roll_from_quaternion<T: Scalar>(q: Quaternion<T>) -> T {
    let two: T = T::from_f64(2.0);
    return (two * q.x * q.y + q.w * q.z).atan2(q.w * q.w + q.x * q.x - q.y * q.y - q.z * q.z);
}

/// Pitch angle from a quaternion.
pub fn pitch_from_quaternion<T: Scalar>(q: Quaternion<T>) -> T {
    let two: T = T::from_f64(2.0);
    let y: T = two * (q.y * q.z + q.w * q.x);
    let x: T = q.w * q.w - q.x * q.x - q.y * q.y + q.z * q.z;
    let eps: T = T::from_f64(T::tolerance_epsilon());
    if x.abs() <= eps && y.abs() <= eps {
        return two * q.x.atan2(q.w);
    }
    return y.atan2(x);
}

/// Yaw angle from a quaternion.
pub fn yaw_from_quaternion<T: Scalar>(q: Quaternion<T>) -> T {
    let v: T = -T::from_f64(2.0) * (q.x * q.z - q.w * q.y);
    return clamp(v, -T::ONE, T::ONE).asin();
}

/// Extracts `(pitch, yaw, roll)` from a quaternion.
pub fn pitch_yaw_roll_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return (
        pitch_from_quaternion(q),
        yaw_from_quaternion(q),
        roll_from_quaternion(q),
    );
}

/// Builds a quaternion from Euler angles and an order.
pub fn quaternion_from_euler_angles<T: Scalar>(
    t1: T,
    t2: T,
    t3: T,
    order: Euler_Angle_Order,
) -> Quaternion<T> {
    let q1: Quaternion<T>;
    let q2: Quaternion<T>;
    let q3: Quaternion<T>;
    match order {
        Euler_Angle_Order::XYZ => {
            q1 = quaternion_from_euler_angle_x(t1);
            q2 = quaternion_from_euler_angle_y(t2);
            q3 = quaternion_from_euler_angle_z(t3);
        }
        Euler_Angle_Order::XZY => {
            q1 = quaternion_from_euler_angle_x(t1);
            q2 = quaternion_from_euler_angle_z(t2);
            q3 = quaternion_from_euler_angle_y(t3);
        }
        Euler_Angle_Order::YXZ => {
            q1 = quaternion_from_euler_angle_y(t1);
            q2 = quaternion_from_euler_angle_x(t2);
            q3 = quaternion_from_euler_angle_z(t3);
        }
        Euler_Angle_Order::YZX => {
            q1 = quaternion_from_euler_angle_y(t1);
            q2 = quaternion_from_euler_angle_z(t2);
            q3 = quaternion_from_euler_angle_x(t3);
        }
        Euler_Angle_Order::ZXY => {
            q1 = quaternion_from_euler_angle_z(t1);
            q2 = quaternion_from_euler_angle_x(t2);
            q3 = quaternion_from_euler_angle_y(t3);
        }
        Euler_Angle_Order::ZYX => {
            q1 = quaternion_from_euler_angle_z(t1);
            q2 = quaternion_from_euler_angle_y(t2);
            q3 = quaternion_from_euler_angle_x(t3);
        }
        Euler_Angle_Order::XYX => {
            q1 = quaternion_from_euler_angle_x(t1);
            q2 = quaternion_from_euler_angle_y(t2);
            q3 = quaternion_from_euler_angle_x(t3);
        }
        Euler_Angle_Order::XZX => {
            q1 = quaternion_from_euler_angle_x(t1);
            q2 = quaternion_from_euler_angle_z(t2);
            q3 = quaternion_from_euler_angle_x(t3);
        }
        Euler_Angle_Order::YXY => {
            q1 = quaternion_from_euler_angle_y(t1);
            q2 = quaternion_from_euler_angle_x(t2);
            q3 = quaternion_from_euler_angle_y(t3);
        }
        Euler_Angle_Order::YZY => {
            q1 = quaternion_from_euler_angle_y(t1);
            q2 = quaternion_from_euler_angle_z(t2);
            q3 = quaternion_from_euler_angle_y(t3);
        }
        Euler_Angle_Order::ZXZ => {
            q1 = quaternion_from_euler_angle_z(t1);
            q2 = quaternion_from_euler_angle_x(t2);
            q3 = quaternion_from_euler_angle_z(t3);
        }
        Euler_Angle_Order::ZYZ => {
            q1 = quaternion_from_euler_angle_z(t1);
            q2 = quaternion_from_euler_angle_y(t2);
            q3 = quaternion_from_euler_angle_z(t3);
        }
    }
    return q1 * (q2 * q3);
}

/// Builds a Matrix3 from Euler angles and an order.
pub fn matrix3_from_euler_angles<T: Scalar>(
    t1: T,
    t2: T,
    t3: T,
    order: Euler_Angle_Order,
) -> Matrix<T, 3, 3> {
    match order {
        Euler_Angle_Order::XYZ => return matrix3_from_euler_angles_xyz(t1, t2, t3),
        Euler_Angle_Order::XZY => return matrix3_from_euler_angles_xzy(t1, t2, t3),
        Euler_Angle_Order::YXZ => return matrix3_from_euler_angles_yxz(t1, t2, t3),
        Euler_Angle_Order::YZX => return matrix3_from_euler_angles_yzx(t1, t2, t3),
        Euler_Angle_Order::ZXY => return matrix3_from_euler_angles_zxy(t1, t2, t3),
        Euler_Angle_Order::ZYX => return matrix3_from_euler_angles_zyx(t1, t2, t3),
        Euler_Angle_Order::XYX => return matrix3_from_euler_angles_xyx(t1, t2, t3),
        Euler_Angle_Order::XZX => return matrix3_from_euler_angles_xzx(t1, t2, t3),
        Euler_Angle_Order::YXY => return matrix3_from_euler_angles_yxy(t1, t2, t3),
        Euler_Angle_Order::YZY => return matrix3_from_euler_angles_yzy(t1, t2, t3),
        Euler_Angle_Order::ZXZ => return matrix3_from_euler_angles_zxz(t1, t2, t3),
        Euler_Angle_Order::ZYZ => return matrix3_from_euler_angles_zyz(t1, t2, t3),
    }
}

/// Builds a Matrix4 from Euler angles and an order.
pub fn matrix4_from_euler_angles<T: Scalar>(
    t1: T,
    t2: T,
    t3: T,
    order: Euler_Angle_Order,
) -> Matrix<T, 4, 4> {
    return matrix4_from_matrix3_rotation(matrix3_from_euler_angles(t1, t2, t3, order));
}

/// Extracts Euler angles from a quaternion and an order.
pub fn euler_angles_from_quaternion<T: Scalar>(
    q: Quaternion<T>,
    order: Euler_Angle_Order,
) -> (T, T, T) {
    return euler_angles_from_matrix4(matrix4_from_quaternion(q), order);
}

/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_xyz_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_xyz_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_yxz_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_yxz_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_xzx_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_xzx_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_xyx_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_xyx_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_yxy_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_yxy_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_yzy_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_yzy_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_zyz_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_zyz_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_zxz_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_zxz_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_xzy_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_xzy_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_yzx_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_yzx_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_zyx_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_zyx_from_matrix3(matrix3_from_quaternion(q));
}
/// Extracts Euler angles from a quaternion; see the Matrix3 counterpart.
pub fn euler_angles_zxy_from_quaternion<T: Scalar>(q: Quaternion<T>) -> (T, T, T) {
    return euler_angles_zxy_from_matrix3(matrix3_from_quaternion(q));
}
