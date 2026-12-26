// Every test vector and property assertion is preserved.

use crate::general::*;
use crate::scalar::{f16, Scalar};
use crate::specific::*;
use crate::types::*;
use std::f64::consts::PI;

fn matrix_close<T: Scalar, const R: usize, const C: usize>(
    a: Matrix<T, R, C>,
    b: Matrix<T, R, C>,
    eps: f64,
) -> bool {
    for i in 0..R {
        for j in 0..C {
            let diff: f64 = (a.m[i][j].to_f64() - b.m[i][j].to_f64()).abs();
            if diff > eps {
                return false;
            }
        }
    }
    return true;
}

fn quaternion_close<T: Scalar>(a: Quaternion<T>, b: Quaternion<T>, eps: f64) -> bool {
    return (a.w.to_f64() - b.w.to_f64()).abs() <= eps
        && (a.x.to_f64() - b.x.to_f64()).abs() <= eps
        && (a.y.to_f64() - b.y.to_f64()).abs() <= eps
        && (a.z.to_f64() - b.z.to_f64()).abs() <= eps;
}

fn check_adjoint<T: Scalar + std::fmt::Debug, const N: usize>(
    m: Matrix<T, N, N>,
    adjoint: Matrix<T, N, N>,
) {
    let e: Matrix<T, N, N> = adjugate(m);
    assert!(adjoint == e, "adjoint = {:?}, want {:?}", adjoint, e);
    let d: T = determinant(m);
    let p: Matrix<T, N, N> = m * adjoint;
    let want: Matrix<T, N, N> = Matrix::<T, N, N>::identity() * d;
    assert!(p == want, "m * adjoint = {:?}, want det * I", p);
}

fn m2_f16(a: f64, b: f64, c: f64, d: f64) -> Matrix2f16 {
    return Matrix::new([
        [f16::from_f64(a), f16::from_f64(b)],
        [f16::from_f64(c), f16::from_f64(d)],
    ]);
}

fn m3_f16() -> Matrix3f16 {
    return Matrix::new([
        [f16::from_f64(2.0), f16::from_f64(3.0), f16::from_f64(5.0)],
        [f16::from_f64(7.0), f16::from_f64(11.0), f16::from_f64(13.0)],
        [
            f16::from_f64(17.0),
            f16::from_f64(19.0),
            f16::from_f64(23.0),
        ],
    ]);
}

#[test]
fn test_quaternion_nlerp_shortest_path() {
    {
        let id: Quaternionf32 = QUATERNIONF32_IDENTITY;
        let q: Quaternionf32 = quaternion_nlerp(id, -id, 0.5);
        assert!(q == id, "nlerp(id, -id, 0.5) = {:?}, want {:?}", q, id);

        let z90: Quaternionf32 = quaternion_angle_axis(
            (std::f64::consts::PI / 2.0) as f32,
            Vector3f32::new([0.0, 0.0, 1.0]),
        );
        let z45: Quaternionf32 = quaternion_angle_axis(
            (std::f64::consts::PI / 4.0) as f32,
            Vector3f32::new([0.0, 0.0, 1.0]),
        );
        let n: Quaternionf32 = quaternion_nlerp(id, -z90, 0.5);
        assert!(
            quaternion_close(n, z45, 1e-6),
            "nlerp(id, -z90, 0.5) = {:?}, want {:?}",
            n,
            z45
        );
    }
    {
        let id: Quaternionf64 = QUATERNIONF64_IDENTITY;
        let q: Quaternionf64 = quaternion_nlerp(id, -id, 0.5);
        assert!(q == id, "nlerp(id, -id, 0.5) = {:?}, want {:?}", q, id);

        let z90: Quaternionf64 = quaternion_angle_axis(PI / 2.0, Vector3f64::new([0.0, 0.0, 1.0]));
        let z45: Quaternionf64 = quaternion_angle_axis(PI / 4.0, Vector3f64::new([0.0, 0.0, 1.0]));
        let n: Quaternionf64 = quaternion_nlerp(id, -z90, 0.5);
        assert!(
            quaternion_close(n, z45, 1e-12),
            "nlerp(id, -z90, 0.5) = {:?}, want {:?}",
            n,
            z45
        );
    }
    return;
}

#[test]
fn test_matrix_adjoint_is_adjugate() {
    let a2_f16: Matrix2f16 = m2_f16(1.0, 2.0, 3.0, 4.0);
    let a2_f32: Matrix2f32 = Matrix::new([[1.0, 2.0], [3.0, 4.0]]);
    let a2_f64: Matrix2f64 = Matrix::new([[1.0, 2.0], [3.0, 4.0]]);
    check_adjoint(a2_f16, matrix2_adjoint(a2_f16));
    check_adjoint(a2_f32, matrix2_adjoint(a2_f32));
    check_adjoint(a2_f64, matrix2_adjoint(a2_f64));

    let m3_16: Matrix3f16 = m3_f16();
    let m3_32: Matrix3f32 = Matrix::new([[2.0, 3.0, 5.0], [7.0, 11.0, 13.0], [17.0, 19.0, 23.0]]);
    let m3_64: Matrix3f64 = Matrix::new([[2.0, 3.0, 5.0], [7.0, 11.0, 13.0], [17.0, 19.0, 23.0]]);
    check_adjoint(m3_16, matrix3_adjoint(m3_16));
    check_adjoint(m3_32, matrix3_adjoint(m3_32));
    check_adjoint(m3_64, matrix3_adjoint(m3_64));

    let m4_32: Matrix4f32 = Matrix::new([
        [2.0, 3.0, 5.0, 7.0],
        [11.0, 13.0, 17.0, 19.0],
        [23.0, 29.0, 31.0, 37.0],
        [41.0, 43.0, 47.0, 53.0],
    ]);
    let m4_64: Matrix4f64 = Matrix::new([
        [2.0, 3.0, 5.0, 7.0],
        [11.0, 13.0, 17.0, 19.0],
        [23.0, 29.0, 31.0, 37.0],
        [41.0, 43.0, 47.0, 53.0],
    ]);
    check_adjoint(m4_32, matrix4_adjoint(m4_32));
    check_adjoint(m4_64, matrix4_adjoint(m4_64));
    return;
}

#[test]
fn test_matrix4_determinant_and_inverse() {
    {
        let m: Matrix4f32 = Matrix::new([
            [2.0, 3.0, 5.0, 7.0],
            [11.0, 13.0, 17.0, 19.0],
            [23.0, 29.0, 31.0, 37.0],
            [41.0, 43.0, 47.0, 53.0],
        ]);
        let d: f32 = matrix4_determinant(m);
        assert!(d == 880.0, "matrix4_determinant = {}, want 880", d);
        let inv: Matrix4f32 = matrix4_inverse(m);
        assert!(
            matrix_close(inv, inverse(m), 1e-6),
            "matrix4_inverse = {:?}, want {:?}",
            inv,
            inverse(m)
        );
        let want_identity: Matrix4f32 = MATRIX4F32_IDENTITY;
        assert!(
            matrix_close(m * inv, want_identity, 1e-5),
            "m * matrix4_inverse = {:?}, want I",
            m * inv
        );
        let it: Matrix4f32 = matrix4_inverse_transpose(m);
        assert!(it == transpose(inv), "matrix4_inverse_transpose = {:?}", it);
    }
    {
        let m: Matrix4f64 = Matrix::new([
            [2.0, 3.0, 5.0, 7.0],
            [11.0, 13.0, 17.0, 19.0],
            [23.0, 29.0, 31.0, 37.0],
            [41.0, 43.0, 47.0, 53.0],
        ]);
        let d: f64 = matrix4_determinant(m);
        assert!(d == 880.0, "matrix4_determinant = {}, want 880", d);
        let inv: Matrix4f64 = matrix4_inverse(m);
        let want_identity: Matrix4f64 = MATRIX4F64_IDENTITY;
        assert!(
            matrix_close(m * inv, want_identity, 1e-12),
            "m * matrix4_inverse = {:?}, want I",
            m * inv
        );
    }
    return;
}
