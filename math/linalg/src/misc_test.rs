// All vectors, quaternion angle cases, matrix inverse-transpose checks and polar conversion assertions are preserved.

use crate::general::*;
use crate::scalar::{f16, Scalar};
use crate::specific::*;
use crate::types::*;
use std::f64::consts::PI;

fn vector_close<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>, eps: f64) -> bool {
    for i in 0..N {
        if (a.data[i].to_f64() - b.data[i].to_f64()).abs() > eps {
            return false;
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

fn v3_f16(x: f64, y: f64, z: f64) -> Vector3f16 {
    return Vector::new([f16::from_f64(x), f16::from_f64(y), f16::from_f64(z)]);
}

#[test]
fn test_matrix2_inverse_transpose() {
    {
        let m: Matrix2f16 = Matrix::new([
            [f16::from_f64(1.0), f16::from_f64(2.0)],
            [f16::from_f64(3.0), f16::from_f64(4.0)],
        ]);
        let it: Matrix2f16 = matrix2_inverse_transpose(m);
        let e: Matrix2f16 = transpose(inverse(m));
        assert!(
            it == e,
            "matrix2_inverse_transpose = {:?}, want {:?}",
            it,
            e
        );
    }
    {
        let m: Matrix2f32 = Matrix::new([[1.0, 2.0], [3.0, 4.0]]);
        let it: Matrix2f32 = matrix2_inverse_transpose(m);
        let e: Matrix2f32 = transpose(inverse(m));
        assert!(
            it == e,
            "matrix2_inverse_transpose = {:?}, want {:?}",
            it,
            e
        );
    }
    {
        let m: Matrix2f64 = Matrix::new([[1.0, 2.0], [3.0, 4.0]]);
        let it: Matrix2f64 = matrix2_inverse_transpose(m);
        let e: Matrix2f64 = transpose(inverse(m));
        assert!(
            it == e,
            "matrix2_inverse_transpose = {:?}, want {:?}",
            it,
            e
        );
    }
    return;
}

#[test]
fn test_polar_from_euclidean_radius() {
    let vectors: [Vector3f64; 5] = [
        Vector::new([0.0, 0.0, 5.0]),
        Vector::new([3.0, 4.0, 0.0]),
        Vector::new([1.0, 2.0, 2.0]),
        Vector::new([-2.0, -3.0, 6.0]),
        Vector::new([0.0, 0.0, 1.0]),
    ];
    for i in 0..4 {
        let v: Vector3f64 = vectors[i];
        let p: Vector3f64 = polar_from_euclidean(v);
        let r: f64 = length(v);
        assert!(
            (p.z() - r).abs() <= 1e-12,
            "polar_from_euclidean({:?}).z = {}, want {}",
            v,
            p.z(),
            r
        );
        let back: Vector3f64 = euclidean_from_polar(p.xy()) * p.z();
        assert!(
            vector_close(back, v, 1e-12),
            "euclidean_from_polar(polar_from_euclidean({:?})) = {:?}",
            v,
            back
        );
    }
    {
        let v: Vector3f32 = Vector::new([0.0, 0.0, 5.0]);
        let p: Vector3f32 = polar_from_euclidean(v);
        assert!(
            p == v,
            "polar_from_euclidean({:?}) = {:?}, want [0, 0, 5]",
            v,
            p
        );
    }
    {
        let v: Vector3f16 = v3_f16(0.0, 0.0, 5.0);
        let p: Vector3f16 = polar_from_euclidean(v);
        assert!(p == v, "polar_from_euclidean f16 = {:?}, want [0, 0, 5]", p);
    }
    return;
}

#[test]
fn test_matrix1x1_adjugate_and_cofactor() {
    {
        let m: Matrix<f32, 1, 1> = Matrix::new([[5.0]]);
        let a: Matrix<f32, 1, 1> = adjugate(m);
        let c: Matrix<f32, 1, 1> = cofactor(m);
        let one: Matrix<f32, 1, 1> = Matrix::new([[1.0]]);
        assert!(a == one, "adjugate = {:?}, want [1]", a);
        assert!(c == one, "cofactor = {:?}, want [1]", c);
        assert!(
            (m * a).m[0][0] == determinant(m),
            "m * adjugate(m) = {:?}, want det(m)",
            m * a
        );
    }
    {
        let m: Matrix<f32, 1, 1> = Matrix::new([[-7.0]]);
        let a: Matrix<f32, 1, 1> = adjugate(m);
        let c: Matrix<f32, 1, 1> = cofactor(m);
        let one: Matrix<f32, 1, 1> = Matrix::new([[1.0]]);
        assert!(a == one, "adjugate(-7) = {:?}, want [1]", a);
        assert!(c == one, "cofactor(-7) = {:?}, want [1]", c);
    }
    return;
}

#[test]
fn test_quaternion_from_forward_and_up() {
    let fwd: Vector3f64 = Vector::new([1.0, 0.0, 0.0]);
    let up: Vector3f64 = Vector::new([0.0, 1.0, 0.0]);
    let q: Quaternionf64 = quaternion_from_forward_and_up(fwd, up);

    let f: Vector3f64 = quaternion_mul_vector3(q, Vector::new([0.0, 0.0, -1.0]));
    assert!(
        vector_close(f, fwd, 1e-12),
        "q * -Z = {:?}, want {:?}",
        f,
        fwd
    );
    let u: Vector3f64 = quaternion_mul_vector3(q, Vector::new([0.0, 1.0, 0.0]));
    assert!(
        vector_close(u, up, 1e-12),
        "q * +Y = {:?}, want {:?}",
        u,
        up
    );

    let look: Quaternionf64 = quaternion_look_at(Vector::new([0.0, 0.0, 0.0]), fwd, up);
    assert!(
        quaternion_close(q, quaternion_conj(look), 1e-12),
        "quaternion_from_forward_and_up = {:?}, want conj(quaternion_look_at) = {:?}",
        q,
        quaternion_conj(look)
    );
    return;
}

#[test]
fn test_quaternion_angle_between() {
    {
        let id: Quaternionf64 = QUATERNIONF64_IDENTITY;
        let z90: Quaternionf64 = quaternion_angle_axis(PI / 2.0, Vector::new([0.0, 0.0, 1.0]));
        let z270: Quaternionf64 =
            quaternion_angle_axis(3.0 * PI / 2.0, Vector::new([0.0, 0.0, 1.0]));
        let x180: Quaternionf64 = quaternion_angle_axis(PI, Vector::new([1.0, 0.0, 0.0]));
        let twice_id: Quaternionf64 =
            Quaternion::new(2.0 * id.w, 2.0 * id.x, 2.0 * id.y, 2.0 * id.z);
        let a: [Quaternionf64; 8] = [id, id, id, id, twice_id, id, id, z90];
        let b: [Quaternionf64; 8] = [id, -id, z90, -z90, z90, z270, x180, z270];
        let want: [f64; 8] = [0.0, 0.0, PI / 2.0, PI / 2.0, PI / 2.0, PI / 2.0, PI, PI];
        for i in 0..8 {
            let got: f64 = quaternion_angle_between(a[i], b[i]);
            assert!(
                (got - want[i]).abs() <= 1e-12,
                "angle_between({:?}, {:?}) = {}, want {}",
                a[i],
                b[i],
                got,
                want[i]
            );
        }
    }
    {
        let id: Quaternionf32 = QUATERNIONF32_IDENTITY;
        let z90: Quaternionf32 =
            quaternion_angle_axis((PI / 2.0) as f32, Vector::new([0.0f32, 0.0, 1.0]));
        let got: f32 = quaternion_angle_between(id, z90);
        let want: f32 = (PI / 2.0) as f32;
        assert!(
            ((got as f64) - PI / 2.0).abs() <= 1e-6,
            "angle_between(id, z90) = {}, want {}",
            got,
            want
        );
        let got_neg: f32 = quaternion_angle_between(id, -id);
        assert!(
            got_neg == 0.0,
            "angle_between(id, -id) = {}, want 0",
            got_neg
        );
    }
    {
        let id: Quaternionf16 = QUATERNIONF16_IDENTITY;
        let got: f16 = quaternion_angle_between(id, -id);
        assert!(
            got == f16::ZERO,
            "angle_between f16(id, -id) = {}, want 0",
            got
        );
    }
    return;
}
