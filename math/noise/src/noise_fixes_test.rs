// Upstream comparison vectors and the 4D continuity sweep are preserved.

use crate::opensimplex2::*;

fn check_2d(seed: i64, coord: Vec2, expected: f32, got: f32, name: &str) {
    assert!(
        expected == got,
        "{}: seed {}, coord {:?}, expect {}, got {}",
        name,
        seed,
        coord,
        expected,
        got
    );
    return;
}

fn check_4d(seed: i64, coord: Vec4, expected: f32, got: f32, name: &str) {
    assert!(
        expected == got,
        "{}: seed {}, coord {:?}, expect {}, got {}",
        name,
        seed,
        coord,
        expected,
        got
    );
    return;
}

#[test]
fn test_noise_2d_matches_upstream() {
    check_2d(
        596,
        [-76.29, -84.55],
        -0.75474787,
        noise_2d(596, [-76.29, -84.55]),
        "noise_2d",
    );
    check_2d(
        801,
        [6.11, -88.96],
        0.88714814,
        noise_2d(801, [6.11, -88.96]),
        "noise_2d",
    );
    check_2d(
        5354405683121439014,
        [-41.97, -44.71],
        0.9502458,
        noise_2d_improve_x(5354405683121439014, [-41.97, -44.71]),
        "noise_2d_improve_x",
    );
    check_2d(
        -4871170550622980298,
        [36.73, 91.23],
        -0.9258302,
        noise_2d_improve_x(-4871170550622980298, [36.73, 91.23]),
        "noise_2d_improve_x",
    );
    return;
}

#[test]
fn test_noise_4d_matches_upstream() {
    check_4d(
        6334433406424127541,
        [71.0, 30.59, -14.93, 84.18],
        -0.77621,
        noise_4d_improve_xyz_improve_xy(6334433406424127541, [71.0, 30.59, -14.93, 84.18]),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        789,
        [98.06, -4.33, 71.94, -82.14],
        -0.688594,
        noise_4d_improve_xyz_improve_xy(789, [98.06, -4.33, 71.94, -82.14]),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        4325520139877777767,
        [-30.67, -49.76, 77.23, -14.32],
        -0.794448,
        noise_4d_improve_xyz_improve_xz(4325520139877777767, [-30.67, -49.76, 77.23, -14.32]),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        1035610539402611534,
        [17.63, -48.75, -97.5, -9.33],
        0.8166532,
        noise_4d_improve_xyz_improve_xz(1035610539402611534, [17.63, -48.75, -97.5, -9.33]),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        -8477476643051326091,
        [-7.76, -51.07, 95.01, 79.49],
        -0.82100093,
        noise_4d_improve_xyz(-8477476643051326091, [-7.76, -51.07, 95.01, 79.49]),
        "noise_4d_improve_xyz",
    );
    check_4d(
        -5671156733750256315,
        [-6.54, 37.06, -27.8, 47.47],
        -0.7446295,
        noise_4d_improve_xyz(-5671156733750256315, [-6.54, 37.06, -27.8, 47.47]),
        "noise_4d_improve_xyz",
    );
    check_4d(
        401,
        [48.18, 84.81, 66.94, 97.9],
        0.9336834,
        noise_4d_fallback(401, [48.18, 84.81, 66.94, 97.9]),
        "noise_4d_fallback",
    );
    check_4d(
        9185295860997024408,
        [-47.73, 25.87, -20.98, 52.09],
        0.8793749,
        noise_4d_fallback(9185295860997024408, [-47.73, 25.87, -20.98, 52.09]),
        "noise_4d_fallback",
    );
    return;
}

#[test]
fn test_noise_4d_improve_xy_improve_zw() {
    check_4d(
        4639160407840221765,
        [55.53, 3.67, -42.46, -31.12],
        0.9086987,
        noise_4d_improve_xy_improve_zw(4639160407840221765, [55.53, 3.67, -42.46, -31.12]),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        -3807046123034797143,
        [81.28, -85.91, -61.85, -57.71],
        -0.90476674,
        noise_4d_improve_xy_improve_zw(-3807046123034797143, [81.28, -85.91, -61.85, -57.71]),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        -1194215371726667042,
        [-35.08, -36.33, 68.67, 8.41],
        -0.9000999,
        noise_4d_improve_xy_improve_zw(-1194215371726667042, [-35.08, -36.33, 68.67, 8.41]),
        "noise_4d_improve_xy_improve_zw",
    );
    return;
}

#[test]
fn test_noise_4d_continuity() {
    let step: f64 = 1e-3;
    let procs: [fn(i64, Vec4) -> f32; 5] = [
        noise_4d_improve_xyz_improve_xy,
        noise_4d_improve_xyz_improve_xz,
        noise_4d_improve_xyz,
        noise_4d_improve_xy_improve_zw,
        noise_4d_fallback,
    ];
    let starts: [Vec4; 4] = [
        [12.5, -3.25, 7.75, 0.5],
        [-40.1, 22.7, -5.3, 13.9],
        [0.3, 0.6, 0.9, -1.2],
        [88.8, -61.4, 35.2, -17.6],
    ];
    let dirs: [Vec4; 4] = [
        [0.5, 0.25, -0.125, 0.125],
        [-0.25, 0.5, 0.125, 0.125],
        [0.125, 0.125, 0.5, -0.25],
        [0.25, -0.25, 0.25, 0.25],
    ];
    for p_idx in 0..procs.len() {
        for j in 0..starts.len() {
            let mut c: Vec4 = starts[j];
            let mut prev: f32 = procs[p_idx](7, c);
            let mut worst: f32 = 0.0;
            for _ in 0..20000 {
                c = [
                    c[0] + dirs[j][0] * step,
                    c[1] + dirs[j][1] * step,
                    c[2] + dirs[j][2] * step,
                    c[3] + dirs[j][3] * step,
                ];
                let v: f32 = procs[p_idx](7, c);
                let diff: f32 = if v - prev < 0.0 { prev - v } else { v - prev };
                if diff > worst {
                    worst = diff;
                }
                prev = v;
            }
            assert!(
                worst < 0.01,
                "4D proc {}, line {}: a step of {} changed the noise by {}",
                p_idx,
                j,
                step,
                worst
            );
        }
    }
    return;
}
