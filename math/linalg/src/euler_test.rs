use crate::euler::*;
use crate::specific::*;
use crate::types::*;

const ORDERS: [Euler_Angle_Order; 12] = [
    Euler_Angle_Order::XYZ,
    Euler_Angle_Order::XZY,
    Euler_Angle_Order::YXZ,
    Euler_Angle_Order::YZX,
    Euler_Angle_Order::ZXY,
    Euler_Angle_Order::ZYX,
    Euler_Angle_Order::XYX,
    Euler_Angle_Order::XZX,
    Euler_Angle_Order::YXY,
    Euler_Angle_Order::YZY,
    Euler_Angle_Order::ZXZ,
    Euler_Angle_Order::ZYZ,
];

fn matrix_close(a: Matrix<f64, 3, 3>, b: Matrix<f64, 3, 3>, eps: f64) -> bool {
    for r in 0..3 {
        for c in 0..3 {
            if (a.m[r][c] - b.m[r][c]).abs() > eps {
                return false;
            }
        }
    }
    return true;
}

#[test]
fn test_euler_matrix_round_trip() {
    let t1: f64 = 0.37;
    let t2: f64 = 0.61;
    let t3: f64 = -0.28;
    for i in 0..ORDERS.len() {
        let order: Euler_Angle_Order = ORDERS[i];
        let m: Matrix<f64, 3, 3> = matrix3_from_euler_angles(t1, t2, t3, order);
        let angles = euler_angles_from_matrix3(m, order);
        let m2: Matrix<f64, 3, 3> = matrix3_from_euler_angles(angles.0, angles.1, angles.2, order);
        assert!(
            matrix_close(m, m2, 1e-12),
            "order {:?}: reconstructed matrix differs: {:?} vs {:?}",
            order,
            m,
            m2
        );
    }
    return;
}

#[test]
fn test_euler_quaternion_matches_matrix() {
    let t1: f64 = 0.37;
    let t2: f64 = 0.61;
    let t3: f64 = -0.28;
    for i in 0..ORDERS.len() {
        let order: Euler_Angle_Order = ORDERS[i];
        let m: Matrix<f64, 3, 3> = matrix3_from_euler_angles(t1, t2, t3, order);
        let q: Quaternion<f64> = quaternion_from_euler_angles(t1, t2, t3, order);
        let qm: Matrix<f64, 3, 3> = matrix3_from_quaternion(q);
        assert!(
            matrix_close(m, qm, 1e-12),
            "order {:?}: quaternion matrix differs: {:?} vs {:?}",
            order,
            m,
            qm
        );
    }
    return;
}

#[test]
fn test_euler_axis_conversions() {
    let x: Matrix<f64, 3, 3> = matrix3_from_euler_angles_xyz(0.4, 0.0, 0.0);
    let y: Matrix<f64, 3, 3> = matrix3_from_euler_angles_xyz(0.0, 0.4, 0.0);
    let z: Matrix<f64, 3, 3> = matrix3_from_euler_angles_xyz(0.0, 0.0, 0.4);
    let qx: Quaternion<f64> = quaternion_from_euler_angle_x(0.4);
    let qy: Quaternion<f64> = quaternion_from_euler_angle_y(0.4);
    let qz: Quaternion<f64> = quaternion_from_euler_angle_z(0.4);
    assert!(matrix_close(x, matrix3_from_quaternion(qx), 1e-12));
    assert!(matrix_close(y, matrix3_from_quaternion(qy), 1e-12));
    assert!(matrix_close(z, matrix3_from_quaternion(qz), 1e-12));
    return;
}
