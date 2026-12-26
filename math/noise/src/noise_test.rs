// Every reference vector and expected f32 value is kept verbatim; the generic union-based helper became typed check helpers.

use crate::opensimplex2::*;

const SEED_1: i64 = 2324223232;
const SEED_2: i64 = 932466901;
const SEED_3: i64 = 9321;

const COORD_1: Vec4 = [242.0, 3433.0, 920.0, 222312.0];
const COORD_2: Vec4 = [590.0, 9411.0, 5201.0, 942124256.0];
const COORD_3: Vec4 = [12090.0, 19411.0, 81950901.0, 4224219.0];

const SEED_4: i64 = 0;
const SEED_5: i64 = -1;
const SEED_6: i64 = 1;
const SEED_7: i64 = i64::MAX;
const SEED_8: i64 = i64::MIN;
const SEED_9: i64 = 6022140857;

const COORD_4: Vec4 = [0.5, 0.5, 0.5, 0.5];
const COORD_5: Vec4 = [-0.25, 1.75, -3.5, 2.125];
const COORD_6: Vec4 = [-71.3, 15.62, -8.04, 33.9];
const COORD_7: Vec4 = [1234.5678, -9876.54321, 0.001, -0.001];
const COORD_8: Vec4 = [3.0, -7.0, 11.0, -13.0];
const COORD_9: Vec4 = [0.1, 0.2, 0.3, 0.4];

fn xy(c: Vec4) -> Vec2 {
    return [c[0], c[1]];
}

fn xyz(c: Vec4) -> Vec3 {
    return [c[0], c[1], c[2]];
}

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

fn check_3d(seed: i64, coord: Vec3, expected: f32, got: f32, name: &str) {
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

fn bits(h: u32) -> f32 {
    return f32::from_bits(h);
}

#[test]
fn test_noise_2d() {
    check_2d(
        SEED_1,
        xy(COORD_1),
        0.25010583,
        noise_2d(SEED_1, xy(COORD_1)),
        "noise_2d",
    );
    check_2d(
        SEED_2,
        xy(COORD_2),
        -0.92513955,
        noise_2d(SEED_2, xy(COORD_2)),
        "noise_2d",
    );
    check_2d(
        SEED_3,
        xy(COORD_3),
        0.67327416,
        noise_2d(SEED_3, xy(COORD_3)),
        "noise_2d",
    );
    return;
}

#[test]
fn test_noise_2d_improve_x() {
    check_2d(
        SEED_1,
        xy(COORD_1),
        0.17074019,
        noise_2d_improve_x(SEED_1, xy(COORD_1)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_2,
        xy(COORD_2),
        0.72330487,
        noise_2d_improve_x(SEED_2, xy(COORD_2)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_3,
        xy(COORD_3),
        -0.032076947,
        noise_2d_improve_x(SEED_3, xy(COORD_3)),
        "noise_2d_improve_x",
    );
    return;
}

#[test]
fn test_noise_3d_improve_xy() {
    check_3d(
        SEED_1,
        xyz(COORD_1),
        0.14819577,
        noise_3d_improve_xy(SEED_1, xyz(COORD_1)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_2,
        xyz(COORD_2),
        -0.065345764,
        noise_3d_improve_xy(SEED_2, xyz(COORD_2)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_3,
        xyz(COORD_3),
        -0.37761918,
        noise_3d_improve_xy(SEED_3, xyz(COORD_3)),
        "noise_3d_improve_xy",
    );
    return;
}

#[test]
fn test_noise_3d_improve_xz() {
    check_3d(
        SEED_1,
        xyz(COORD_1),
        -0.50075006,
        noise_3d_improve_xz(SEED_1, xyz(COORD_1)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_2,
        xyz(COORD_2),
        -0.36039603,
        noise_3d_improve_xz(SEED_2, xyz(COORD_2)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_3,
        xyz(COORD_3),
        -0.3479203,
        noise_3d_improve_xz(SEED_3, xyz(COORD_3)),
        "noise_3d_improve_xz",
    );
    return;
}

#[test]
fn test_noise_3d_fallback() {
    check_3d(
        SEED_1,
        xyz(COORD_1),
        0.6557345,
        noise_3d_fallback(SEED_1, xyz(COORD_1)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_2,
        xyz(COORD_2),
        0.55452216,
        noise_3d_fallback(SEED_2, xyz(COORD_2)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_3,
        xyz(COORD_3),
        -0.26408964,
        noise_3d_fallback(SEED_3, xyz(COORD_3)),
        "noise_3d_fallback",
    );
    return;
}

#[test]
fn test_noise_4d_improve_xyz_improve_xy() {
    check_4d(
        SEED_1,
        COORD_1,
        0.44929826,
        noise_4d_improve_xyz_improve_xy(SEED_1, COORD_1),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_2,
        COORD_2,
        -0.13270882,
        noise_4d_improve_xyz_improve_xy(SEED_2, COORD_2),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_3,
        COORD_3,
        0.10298563,
        noise_4d_improve_xyz_improve_xy(SEED_3, COORD_3),
        "noise_4d_improve_xyz_improve_xy",
    );
    return;
}

#[test]
fn test_noise_4d_improve_xyz_improve_xz() {
    check_4d(
        SEED_1,
        COORD_1,
        -0.078514606,
        noise_4d_improve_xyz_improve_xz(SEED_1, COORD_1),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_2,
        COORD_2,
        -0.032157656,
        noise_4d_improve_xyz_improve_xz(SEED_2, COORD_2),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_3,
        COORD_3,
        -0.38607058,
        noise_4d_improve_xyz_improve_xz(SEED_3, COORD_3),
        "noise_4d_improve_xyz_improve_xz",
    );
    return;
}

#[test]
fn test_noise_4d_improve_xyz() {
    check_4d(
        SEED_1,
        COORD_1,
        -0.4442258,
        noise_4d_improve_xyz(SEED_1, COORD_1),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_2,
        COORD_2,
        0.36822623,
        noise_4d_improve_xyz(SEED_2, COORD_2),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_3,
        COORD_3,
        0.22628775,
        noise_4d_improve_xyz(SEED_3, COORD_3),
        "noise_4d_improve_xyz",
    );
    return;
}

#[test]
fn test_noise_4d_fallback() {
    check_4d(
        SEED_1,
        COORD_1,
        -0.14233987,
        noise_4d_fallback(SEED_1, COORD_1),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_2,
        COORD_2,
        0.1354035,
        noise_4d_fallback(SEED_2, COORD_2),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_3,
        COORD_3,
        0.14565045,
        noise_4d_fallback(SEED_3, COORD_3),
        "noise_4d_fallback",
    );
    return;
}

#[test]
fn test_noise_2d_reference() {
    check_2d(
        SEED_4,
        xy(COORD_4),
        bits(0x3da59d04),
        noise_2d(SEED_4, xy(COORD_4)),
        "noise_2d",
    );
    check_2d(
        SEED_5,
        xy(COORD_5),
        bits(0x3f65ab43),
        noise_2d(SEED_5, xy(COORD_5)),
        "noise_2d",
    );
    check_2d(
        SEED_6,
        xy(COORD_6),
        bits(0x3f6fda92),
        noise_2d(SEED_6, xy(COORD_6)),
        "noise_2d",
    );
    check_2d(
        SEED_7,
        xy(COORD_7),
        bits(0x3f32123e),
        noise_2d(SEED_7, xy(COORD_7)),
        "noise_2d",
    );
    check_2d(
        SEED_8,
        xy(COORD_8),
        bits(0xbe0754b9),
        noise_2d(SEED_8, xy(COORD_8)),
        "noise_2d",
    );
    check_2d(
        SEED_9,
        xy(COORD_9),
        bits(0x3f660ef3),
        noise_2d(SEED_9, xy(COORD_9)),
        "noise_2d",
    );

    check_2d(
        SEED_4,
        xy(COORD_4),
        bits(0xbf1aeb25),
        noise_2d_improve_x(SEED_4, xy(COORD_4)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_5,
        xy(COORD_5),
        bits(0x3d47600b),
        noise_2d_improve_x(SEED_5, xy(COORD_5)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_6,
        xy(COORD_6),
        bits(0xbf33ef98),
        noise_2d_improve_x(SEED_6, xy(COORD_6)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_7,
        xy(COORD_7),
        bits(0xbefb5d66),
        noise_2d_improve_x(SEED_7, xy(COORD_7)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_8,
        xy(COORD_8),
        bits(0x3e8c5c51),
        noise_2d_improve_x(SEED_8, xy(COORD_8)),
        "noise_2d_improve_x",
    );
    check_2d(
        SEED_9,
        xy(COORD_9),
        bits(0x3f42bedf),
        noise_2d_improve_x(SEED_9, xy(COORD_9)),
        "noise_2d_improve_x",
    );
    return;
}

#[test]
fn test_noise_3d_reference() {
    check_3d(
        SEED_4,
        xyz(COORD_4),
        bits(0x3f4d3add),
        noise_3d_improve_xy(SEED_4, xyz(COORD_4)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_5,
        xyz(COORD_5),
        bits(0xbf051c9e),
        noise_3d_improve_xy(SEED_5, xyz(COORD_5)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_6,
        xyz(COORD_6),
        bits(0xbe7fb768),
        noise_3d_improve_xy(SEED_6, xyz(COORD_6)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_7,
        xyz(COORD_7),
        bits(0xbeb91472),
        noise_3d_improve_xy(SEED_7, xyz(COORD_7)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_8,
        xyz(COORD_8),
        bits(0x3eae3601),
        noise_3d_improve_xy(SEED_8, xyz(COORD_8)),
        "noise_3d_improve_xy",
    );
    check_3d(
        SEED_9,
        xyz(COORD_9),
        bits(0xbddcc896),
        noise_3d_improve_xy(SEED_9, xyz(COORD_9)),
        "noise_3d_improve_xy",
    );

    check_3d(
        SEED_4,
        xyz(COORD_4),
        bits(0xbf19d613),
        noise_3d_improve_xz(SEED_4, xyz(COORD_4)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_5,
        xyz(COORD_5),
        bits(0x3eda6e0d),
        noise_3d_improve_xz(SEED_5, xyz(COORD_5)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_6,
        xyz(COORD_6),
        bits(0xbe688114),
        noise_3d_improve_xz(SEED_6, xyz(COORD_6)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_7,
        xyz(COORD_7),
        bits(0xbdef8722),
        noise_3d_improve_xz(SEED_7, xyz(COORD_7)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_8,
        xyz(COORD_8),
        bits(0x3ecf7f10),
        noise_3d_improve_xz(SEED_8, xyz(COORD_8)),
        "noise_3d_improve_xz",
    );
    check_3d(
        SEED_9,
        xyz(COORD_9),
        bits(0x3e4c4496),
        noise_3d_improve_xz(SEED_9, xyz(COORD_9)),
        "noise_3d_improve_xz",
    );

    check_3d(
        SEED_4,
        xyz(COORD_4),
        bits(0x00000000),
        noise_3d_fallback(SEED_4, xyz(COORD_4)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_5,
        xyz(COORD_5),
        bits(0x3d9225fe),
        noise_3d_fallback(SEED_5, xyz(COORD_5)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_6,
        xyz(COORD_6),
        bits(0x3e83d519),
        noise_3d_fallback(SEED_6, xyz(COORD_6)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_7,
        xyz(COORD_7),
        bits(0x3e9d70fc),
        noise_3d_fallback(SEED_7, xyz(COORD_7)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_8,
        xyz(COORD_8),
        bits(0xbe47dbf8),
        noise_3d_fallback(SEED_8, xyz(COORD_8)),
        "noise_3d_fallback",
    );
    check_3d(
        SEED_9,
        xyz(COORD_9),
        bits(0x3db1f09f),
        noise_3d_fallback(SEED_9, xyz(COORD_9)),
        "noise_3d_fallback",
    );
    return;
}

#[test]
fn test_noise_4d_reference() {
    check_4d(
        SEED_4,
        COORD_4,
        bits(0xbe3a6993),
        noise_4d_improve_xyz_improve_xy(SEED_4, COORD_4),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_5,
        COORD_5,
        bits(0x3d2090a9),
        noise_4d_improve_xyz_improve_xy(SEED_5, COORD_5),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_6,
        COORD_6,
        bits(0x3db303a0),
        noise_4d_improve_xyz_improve_xy(SEED_6, COORD_6),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_7,
        COORD_7,
        bits(0x3eb13d80),
        noise_4d_improve_xyz_improve_xy(SEED_7, COORD_7),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_8,
        COORD_8,
        bits(0xbdfbb33e),
        noise_4d_improve_xyz_improve_xy(SEED_8, COORD_8),
        "noise_4d_improve_xyz_improve_xy",
    );
    check_4d(
        SEED_9,
        COORD_9,
        bits(0xbdb924ef),
        noise_4d_improve_xyz_improve_xy(SEED_9, COORD_9),
        "noise_4d_improve_xyz_improve_xy",
    );

    check_4d(
        SEED_4,
        COORD_4,
        bits(0xbe0b81f5),
        noise_4d_improve_xyz_improve_xz(SEED_4, COORD_4),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_5,
        COORD_5,
        bits(0xbf000367),
        noise_4d_improve_xyz_improve_xz(SEED_5, COORD_5),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_6,
        COORD_6,
        bits(0xbe815a26),
        noise_4d_improve_xyz_improve_xz(SEED_6, COORD_6),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_7,
        COORD_7,
        bits(0x3c38fed3),
        noise_4d_improve_xyz_improve_xz(SEED_7, COORD_7),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_8,
        COORD_8,
        bits(0xbe9c0a5d),
        noise_4d_improve_xyz_improve_xz(SEED_8, COORD_8),
        "noise_4d_improve_xyz_improve_xz",
    );
    check_4d(
        SEED_9,
        COORD_9,
        bits(0xbdf5cfff),
        noise_4d_improve_xyz_improve_xz(SEED_9, COORD_9),
        "noise_4d_improve_xyz_improve_xz",
    );

    check_4d(
        SEED_4,
        COORD_4,
        bits(0xbf478cb9),
        noise_4d_improve_xyz(SEED_4, COORD_4),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_5,
        COORD_5,
        bits(0xbe14f5cf),
        noise_4d_improve_xyz(SEED_5, COORD_5),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_6,
        COORD_6,
        bits(0xbdfd913d),
        noise_4d_improve_xyz(SEED_6, COORD_6),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_7,
        COORD_7,
        bits(0xbe227f44),
        noise_4d_improve_xyz(SEED_7, COORD_7),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_8,
        COORD_8,
        bits(0xbe9f2016),
        noise_4d_improve_xyz(SEED_8, COORD_8),
        "noise_4d_improve_xyz",
    );
    check_4d(
        SEED_9,
        COORD_9,
        bits(0xbe3095c4),
        noise_4d_improve_xyz(SEED_9, COORD_9),
        "noise_4d_improve_xyz",
    );

    check_4d(
        SEED_4,
        COORD_4,
        bits(0xbd8f8f54),
        noise_4d_improve_xy_improve_zw(SEED_4, COORD_4),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        SEED_5,
        COORD_5,
        bits(0x3ead4cc9),
        noise_4d_improve_xy_improve_zw(SEED_5, COORD_5),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        SEED_6,
        COORD_6,
        bits(0xbed5cbd6),
        noise_4d_improve_xy_improve_zw(SEED_6, COORD_6),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        SEED_7,
        COORD_7,
        bits(0xbe3f74e4),
        noise_4d_improve_xy_improve_zw(SEED_7, COORD_7),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        SEED_8,
        COORD_8,
        bits(0xbcde5e2c),
        noise_4d_improve_xy_improve_zw(SEED_8, COORD_8),
        "noise_4d_improve_xy_improve_zw",
    );
    check_4d(
        SEED_9,
        COORD_9,
        bits(0xbd4bd2e7),
        noise_4d_improve_xy_improve_zw(SEED_9, COORD_9),
        "noise_4d_improve_xy_improve_zw",
    );

    check_4d(
        SEED_4,
        COORD_4,
        bits(0x3ea2640b),
        noise_4d_fallback(SEED_4, COORD_4),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_5,
        COORD_5,
        bits(0xbe11381b),
        noise_4d_fallback(SEED_5, COORD_5),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_6,
        COORD_6,
        bits(0x3d2abe85),
        noise_4d_fallback(SEED_6, COORD_6),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_7,
        COORD_7,
        bits(0x3e98b978),
        noise_4d_fallback(SEED_7, COORD_7),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_8,
        COORD_8,
        bits(0xbe2d9546),
        noise_4d_fallback(SEED_8, COORD_8),
        "noise_4d_fallback",
    );
    check_4d(
        SEED_9,
        COORD_9,
        bits(0x3e782e4e),
        noise_4d_fallback(SEED_9, COORD_9),
        "noise_4d_fallback",
    );
    return;
}
