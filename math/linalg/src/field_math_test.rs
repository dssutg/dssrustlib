use crate::field_math::*;
use std::f32::consts::PI;

const EPS: f32 = 1e-4;
const QUAT_EPS: f32 = 1e-3;

fn close_f32(got: f32, want: f32) {
    assert!((got - want).abs() <= EPS, "got {}, want {}", got, want);
    return;
}

fn close_vec2(got: Vec2, want: Vec2) {
    assert!(got.abs_diff_eq(want, EPS), "got {:?}, want {:?}", got, want);
    return;
}

fn close_vec3(got: Vec3, want: Vec3) {
    assert!(got.abs_diff_eq(want, EPS), "got {:?}, want {:?}", got, want);
    return;
}

fn close_vec4(got: Vec4, want: Vec4) {
    assert!(got.abs_diff_eq(want, EPS), "got {:?}, want {:?}", got, want);
    return;
}

fn close_mat3(got: Mat3, want: Mat3) {
    assert!(
        got.x_axis.abs_diff_eq(want.x_axis, EPS)
            && got.y_axis.abs_diff_eq(want.y_axis, EPS)
            && got.z_axis.abs_diff_eq(want.z_axis, EPS),
        "got {:?}, want {:?}",
        got,
        want
    );
    return;
}

fn close_mat4(got: Mat4, want: Mat4) {
    assert!(
        got.x_axis.abs_diff_eq(want.x_axis, EPS)
            && got.y_axis.abs_diff_eq(want.y_axis, EPS)
            && got.z_axis.abs_diff_eq(want.z_axis, EPS)
            && got.w_axis.abs_diff_eq(want.w_axis, EPS),
        "got {:?}, want {:?}",
        got,
        want
    );
    return;
}

fn close_quat(got: Quat, want: Quat) {
    assert!(got.abs_diff_eq(want, EPS), "got {:?}, want {:?}", got, want);
    return;
}

fn close_quat_rotation(got: Quat, want: Quat) {
    let dot = got.dot(want).abs();
    assert!(
        (1.0 - dot).abs() <= QUAT_EPS,
        "got {:?}, want rotation {:?}, dot {}",
        got,
        want,
        dot
    );
    return;
}

fn close_affine(got: Affine3A, want: Affine3A) {
    close_mat3(got.matrix3, want.matrix3);
    close_vec3(got.translation, want.translation);
    return;
}

#[test]
fn test_vector_constructors_and_constants() {
    let a = Vec2::new(1.0, 2.0);
    assert_eq!(a, Vec2 { x: 1.0, y: 2.0 });
    assert_eq!(a.x, 1.0);
    assert_eq!(a.y, 2.0);
    assert_eq!(Vec2::splat(3.0), Vec2::new(3.0, 3.0));
    assert_eq!(Vec2::from_array([4.0, 5.0]), Vec2::new(4.0, 5.0));
    assert_eq!(a.to_array(), [1.0, 2.0]);
    let from_arr: Vec2 = Vec2::from([6.0, 7.0]);
    assert_eq!(from_arr, Vec2::new(6.0, 7.0));
    let to_arr: [f32; 2] = <[f32; 2]>::from(from_arr);
    assert_eq!(to_arr, [6.0, 7.0]);
    assert_eq!(a.with_x(8.0), Vec2::new(8.0, 2.0));
    assert_eq!(a.with_y(9.0), Vec2::new(1.0, 9.0));

    let mut indexed = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(indexed[0], 1.0);
    assert_eq!(indexed[1], 2.0);
    assert_eq!(indexed[2], 3.0);
    indexed[1] = 20.0;
    assert_eq!(indexed.y, 20.0);
    assert_eq!(indexed.to_array(), [1.0, 20.0, 3.0]);
    let indexed4 = Vec4::from_array([1.0, 2.0, 3.0, 4.0]);
    assert_eq!(indexed4[3], 4.0);
    assert_eq!(indexed4.to_array(), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(indexed4.with_w(8.0), Vec4::new(1.0, 2.0, 3.0, 8.0));

    assert_eq!(Vec2::ZERO, Vec2::new(0.0, 0.0));
    assert_eq!(Vec2::ONE, Vec2::new(1.0, 1.0));
    assert_eq!(Vec2::NEG_ONE, Vec2::new(-1.0, -1.0));
    assert_eq!(Vec2::X, Vec2::new(1.0, 0.0));
    assert_eq!(Vec2::Y, Vec2::new(0.0, 1.0));
    assert_eq!(Vec2::NEG_X, Vec2::new(-1.0, 0.0));
    assert_eq!(Vec2::NEG_Y, Vec2::new(0.0, -1.0));
    assert_eq!(Vec2::MIN, Vec2::new(f32::MIN, f32::MIN));
    assert_eq!(Vec2::MAX, Vec2::new(f32::MAX, f32::MAX));
    assert!(Vec2::INFINITY.x.is_infinite());
    assert!(Vec2::NEG_INFINITY.y.is_infinite());
    assert!(Vec2::NAN.x.is_nan());
    assert_eq!(Vec2::default(), Vec2::ZERO);

    assert_eq!(Vec3::X, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(Vec3::Y, Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(Vec3::Z, Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(Vec3::NEG_X, Vec3::new(-1.0, 0.0, 0.0));
    assert_eq!(Vec3::NEG_Y, Vec3::new(0.0, -1.0, 0.0));
    assert_eq!(Vec3::NEG_Z, Vec3::new(0.0, 0.0, -1.0));
    assert_eq!(Vec3::ONE, Vec3::splat(1.0));
    assert_eq!(Vec3::ZERO, Vec3::splat(0.0));

    assert_eq!(Vec4::X, Vec4::new(1.0, 0.0, 0.0, 0.0));
    assert_eq!(Vec4::Y, Vec4::new(0.0, 1.0, 0.0, 0.0));
    assert_eq!(Vec4::Z, Vec4::new(0.0, 0.0, 1.0, 0.0));
    assert_eq!(Vec4::W, Vec4::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(Vec4::NEG_W, Vec4::new(0.0, 0.0, 0.0, -1.0));
    assert_eq!(Vec4::ONE, Vec4::splat(1.0));
    assert_eq!(Vec4::ZERO, Vec4::default());
    assert!(Vec4::MAX.x == f32::MAX);
    return;
}

#[test]
fn test_vector_arithmetic() {
    let a = Vec2::new(2.0, 4.0);
    let b = Vec2::new(1.0, 2.0);
    assert_eq!(a + b, Vec2::new(3.0, 6.0));
    assert_eq!(a - b, Vec2::new(1.0, 2.0));
    assert_eq!(a * b, Vec2::new(2.0, 8.0));
    assert_eq!(a / b, Vec2::new(2.0, 2.0));
    assert_eq!(a * 3.0, Vec2::new(6.0, 12.0));
    assert_eq!(3.0 * a, Vec2::new(6.0, 12.0));
    assert_eq!(a / 2.0, Vec2::new(1.0, 2.0));
    assert_eq!(8.0 / a, Vec2::new(4.0, 2.0));
    assert_eq!(-a, Vec2::new(-2.0, -4.0));

    let mut c = a;
    c += b;
    assert_eq!(c, Vec2::new(3.0, 6.0));
    c -= b;
    assert_eq!(c, Vec2::new(2.0, 4.0));
    c *= b;
    assert_eq!(c, Vec2::new(2.0, 8.0));
    c /= b;
    assert_eq!(c, Vec2::new(2.0, 4.0));
    c *= 2.0;
    assert_eq!(c, Vec2::new(4.0, 8.0));
    c /= 2.0;
    assert_eq!(c, Vec2::new(2.0, 4.0));

    let d = Vec3::new(1.0, 2.0, 3.0);
    let e = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(d + e, Vec3::new(5.0, 7.0, 9.0));
    assert_eq!(d - e, Vec3::new(-3.0, -3.0, -3.0));
    assert_eq!(d * e, Vec3::new(4.0, 10.0, 18.0));
    assert_eq!(e / d, Vec3::new(4.0, 2.5, 2.0));
    assert_eq!(2.0 * d, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(d / 2.0, Vec3::new(0.5, 1.0, 1.5));
    assert_eq!(6.0 / d, Vec3::new(6.0, 3.0, 2.0));
    assert_eq!(-d, Vec3::new(-1.0, -2.0, -3.0));

    let f = Vec4::new(2.0, 4.0, 6.0, 8.0);
    assert_eq!(f * 0.5, Vec4::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(0.5 * f, Vec4::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(f / 2.0, Vec4::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(8.0 / f, Vec4::new(4.0, 2.0, 4.0 / 3.0, 1.0));
    assert_eq!(f + Vec4::ONE, Vec4::new(3.0, 5.0, 7.0, 9.0));
    assert_eq!(f - Vec4::ONE, Vec4::new(1.0, 3.0, 5.0, 7.0));
    assert_eq!(f * Vec4::splat(2.0), Vec4::new(4.0, 8.0, 12.0, 16.0));
    assert_eq!(f / Vec4::splat(2.0), Vec4::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(-f, Vec4::new(-2.0, -4.0, -6.0, -8.0));
    return;
}

#[test]
fn test_vector_float_methods() {
    let a = Vec3::new(3.0, 4.0, 0.0);
    close_f32(a.dot(Vec3::X), 3.0);
    close_f32(a.length_squared(), 25.0);
    close_f32(a.length(), 5.0);
    close_f32(a.length_recip(), 0.2);
    close_vec3(a.normalize(), Vec3::new(0.6, 0.8, 0.0));
    close_vec3(Vec3::ZERO.normalize_or_zero(), Vec3::ZERO);
    assert!(Vec3::ZERO.try_normalize().is_none());
    let normalized = a.try_normalize();
    match normalized {
        Some(v) => close_vec3(v, Vec3::new(0.6, 0.8, 0.0)),
        None => panic!("expected normalized vector"),
    }
    close_f32(a.distance(Vec3::ZERO), 5.0);
    close_f32(a.distance_squared(Vec3::ZERO), 25.0);
    close_vec3(
        Vec3::new(0.0, 0.0, 0.0).lerp(Vec3::new(2.0, 4.0, 6.0), 0.25),
        Vec3::new(0.5, 1.0, 1.5),
    );
    close_vec3(
        Vec3::new(-2.0, 5.0, 0.5).clamp(Vec3::ZERO, Vec3::ONE),
        Vec3::new(0.0, 1.0, 0.5),
    );
    close_vec3(
        Vec3::new(3.0, -2.0, 5.0).min(Vec3::new(1.0, 2.0, 0.0)),
        Vec3::new(1.0, -2.0, 0.0),
    );
    close_vec3(
        Vec3::new(3.0, -2.0, 5.0).max(Vec3::new(1.0, 2.0, 0.0)),
        Vec3::new(3.0, 2.0, 5.0),
    );
    close_vec3(Vec3::new(-1.5, 2.5, -3.0).abs(), Vec3::new(1.5, 2.5, 3.0));
    close_vec3(
        Vec3::new(1.25, 2.75, -1.25).floor(),
        Vec3::new(1.0, 2.0, -2.0),
    );
    close_vec3(
        Vec3::new(1.25, 2.75, -1.25).ceil(),
        Vec3::new(2.0, 3.0, -1.0),
    );
    close_vec3(Vec3::new(1.4, 2.6, -1.4).round(), Vec3::new(1.0, 3.0, -1.0));
    close_vec3(Vec3::new(1.9, -2.9, 3.1).trunc(), Vec3::new(1.0, -2.0, 3.0));
    close_vec3(
        Vec3::new(1.25, 2.5, -1.25).fract(),
        Vec3::new(0.25, 0.5, -0.25),
    );
    close_vec3(Vec3::new(4.0, 9.0, 16.0).sqrt(), Vec3::new(2.0, 3.0, 4.0));
    close_vec3(
        Vec3::new(2.0, 3.0, 4.0).powf(2.0),
        Vec3::new(4.0, 9.0, 16.0),
    );
    close_f32(Vec3::new(1.5, 2.0, 3.0).max_element(), 3.0);
    close_f32(Vec3::new(1.5, 2.0, 3.0).min_element(), 1.5);
    close_f32(Vec3::new(1.5, 2.0, 3.0).element_sum(), 6.5);
    close_f32(Vec3::new(1.5, 2.0, 3.0).element_product(), 9.0);

    close_vec3(Vec3::X.cross(Vec3::Y), Vec3::Z);
    close_vec3(Vec3::Y.cross(Vec3::Z), Vec3::X);
    close_vec3(Vec3::Z.cross(Vec3::X), Vec3::Y);
    close_f32(Vec3::X.angle_between(Vec3::Y), PI * 0.5);
    close_f32(Vec3::X.any_orthogonal_vector().dot(Vec3::X), 0.0);

    let v2 = Vec2::new(3.0, 4.0);
    close_f32(v2.dot(Vec2::new(1.0, 2.0)), 11.0);
    close_f32(v2.length(), 5.0);
    close_vec2(v2.normalize(), Vec2::new(0.6, 0.8));
    close_vec2(Vec2::ZERO.normalize_or_zero(), Vec2::ZERO);
    close_f32(v2.distance(Vec2::new(0.0, 0.0)), 5.0);
    close_vec2(
        Vec2::new(1.0, 2.0).clamp(Vec2::new(2.0, 0.0), Vec2::new(3.0, 1.0)),
        Vec2::new(2.0, 1.0),
    );
    close_vec2(Vec2::new(-1.0, 2.0).abs(), Vec2::new(1.0, 2.0));
    close_vec3(Vec2::new(2.0, 3.0).extend(4.0), Vec3::new(2.0, 3.0, 4.0));
    close_vec2(Vec3::new(2.0, 3.0, 4.0).truncate(), Vec2::new(2.0, 3.0));
    close_vec3(
        Vec4::new(2.0, 3.0, 4.0, 5.0).truncate(),
        Vec3::new(2.0, 3.0, 4.0),
    );
    close_vec4(
        Vec3::new(2.0, 3.0, 4.0).extend(5.0),
        Vec4::new(2.0, 3.0, 4.0, 5.0),
    );

    let v4 = Vec4::new(1.0, 2.0, 2.0, 4.0);
    close_f32(v4.dot(Vec4::ONE), 9.0);
    close_f32(v4.length_squared(), 25.0);
    close_f32(v4.length(), 5.0);
    close_vec4(v4.normalize(), Vec4::new(0.2, 0.4, 0.4, 0.8));
    close_f32(v4.max_element(), 4.0);
    close_f32(v4.min_element(), 1.0);
    close_vec4(
        Vec4::new(-2.0, 0.5, 2.0, 4.0).clamp(Vec4::ZERO, Vec4::ONE),
        Vec4::new(0.0, 0.5, 1.0, 1.0),
    );
    close_vec2(Vec2::new(1.0, 0.0).rotate(PI * 0.5), Vec2::new(0.0, 1.0));
    close_f32(Vec2::X.perp_dot(Vec2::Y), 1.0);
    close_vec2(Vec2::X.perp(), Vec2::Y);
    assert!(Vec2::new(1.0, 2.0).abs_diff_eq(Vec2::new(1.00001, 2.0), EPS));
    assert!(Vec2::new(1.0, 2.0).abs_diff_ne(Vec2::new(1.1, 2.0), EPS));
    assert!(Vec3::new(1.0, 2.0, 3.0).is_finite());
    assert!(!Vec3::NAN.is_finite());
    assert!(Vec3::NAN.is_nan());
    return;
}

#[test]
fn test_swizzles() {
    let v2 = Vec2::new(1.0, 2.0);
    assert_eq!(v2.x(), 1.0);
    assert_eq!(v2.y(), 2.0);
    assert_eq!(v2.xy(), Vec2::new(1.0, 2.0));
    assert_eq!(v2.yx(), Vec2::new(2.0, 1.0));
    assert_eq!(v2.xx(), Vec2::new(1.0, 1.0));
    assert_eq!(v2.yy(), Vec2::new(2.0, 2.0));
    assert_eq!(v2.xxy(), Vec3::new(1.0, 1.0, 2.0));
    assert_eq!(v2.xyxy(), Vec4::new(1.0, 2.0, 1.0, 2.0));
    assert_eq!(v2.yyyx(), Vec4::new(2.0, 2.0, 2.0, 1.0));

    let v3 = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(v3.x(), 1.0);
    assert_eq!(v3.y(), 2.0);
    assert_eq!(v3.z(), 3.0);
    assert_eq!(v3.xy(), Vec2::new(1.0, 2.0));
    assert_eq!(v3.xz(), Vec2::new(1.0, 3.0));
    assert_eq!(v3.yz(), Vec2::new(2.0, 3.0));
    assert_eq!(v3.zx(), Vec2::new(3.0, 1.0));
    assert_eq!(v3.zy(), Vec2::new(3.0, 2.0));
    assert_eq!(v3.xyz(), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(v3.xzy(), Vec3::new(1.0, 3.0, 2.0));
    assert_eq!(v3.yzx(), Vec3::new(2.0, 3.0, 1.0));
    assert_eq!(v3.zxy(), Vec3::new(3.0, 1.0, 2.0));
    assert_eq!(v3.zzx(), Vec3::new(3.0, 3.0, 1.0));

    let v4 = Vec4::new(1.0, 2.0, 3.0, 4.0);
    assert_eq!(v4.x(), 1.0);
    assert_eq!(v4.y(), 2.0);
    assert_eq!(v4.z(), 3.0);
    assert_eq!(v4.w(), 4.0);
    assert_eq!(v4.xy(), Vec2::new(1.0, 2.0));
    assert_eq!(v4.xz(), Vec2::new(1.0, 3.0));
    assert_eq!(v4.yz(), Vec2::new(2.0, 3.0));
    assert_eq!(v4.zx(), Vec2::new(3.0, 1.0));
    assert_eq!(v4.zy(), Vec2::new(3.0, 2.0));
    assert_eq!(v4.zw(), Vec2::new(3.0, 4.0));
    assert_eq!(v4.xw(), Vec2::new(1.0, 4.0));
    assert_eq!(v4.xyz(), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(v4.xzy(), Vec3::new(1.0, 3.0, 2.0));
    assert_eq!(v4.yzx(), Vec3::new(2.0, 3.0, 1.0));
    assert_eq!(v4.yzw(), Vec3::new(2.0, 3.0, 4.0));
    assert_eq!(v4.xyzw(), Vec4::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(v4.wzyx(), Vec4::new(4.0, 3.0, 2.0, 1.0));
    assert_eq!(v4.zwxy(), Vec4::new(3.0, 4.0, 1.0, 2.0));
    return;
}

#[test]
fn test_integer_vectors() {
    let a = IVec2::new(6, 4);
    let b = IVec2::new(2, 3);
    assert_eq!(a + b, IVec2::new(8, 7));
    assert_eq!(a - b, IVec2::new(4, 1));
    assert_eq!(a * b, IVec2::new(12, 12));
    assert_eq!(a / b, IVec2::new(3, 1));
    assert_eq!(a * 2, IVec2::new(12, 8));
    assert_eq!(2 * a, IVec2::new(12, 8));
    assert_eq!(a / 2, IVec2::new(3, 2));
    assert_eq!(12 / b, IVec2::new(6, 4));
    assert_eq!(a + 1, IVec2::new(7, 5));
    assert_eq!(1 + a, IVec2::new(7, 5));
    assert_eq!(a - 1, IVec2::new(5, 3));
    assert_eq!(10 - b, IVec2::new(8, 7));
    assert_eq!(-a, IVec2::new(-6, -4));
    assert_eq!(IVec2::splat(3), IVec2::new(3, 3));
    assert_eq!(IVec2::from_array([1, 2]).to_array(), [1, 2]);
    assert_eq!(IVec2::X, IVec2::new(1, 0));
    assert_eq!(IVec2::NEG_Y, IVec2::new(0, -1));
    assert_eq!(IVec2::ONE, IVec2::splat(1));
    assert_eq!(IVec2::ZERO, IVec2::default());
    assert_eq!(a.dot(b), 24);
    assert_eq!(a.length_squared(), 52);
    assert_eq!(
        IVec2::new(-5, 7).clamp(IVec2::new(-2, -1), IVec2::new(3, 5)),
        IVec2::new(-2, 5)
    );
    assert_eq!(IVec2::new(-5, 7).min(b), IVec2::new(-5, 3));
    assert_eq!(IVec2::new(-5, 7).max(b), IVec2::new(2, 7));
    assert_eq!(IVec2::new(-5, 7).abs(), IVec2::new(5, 7));
    assert_eq!(IVec2::new(2, 3).as_vec2(), Vec2::new(2.0, 3.0));
    assert_eq!(IVec2::new(2, 3).as_uvec2(), UVec2::new(2, 3));
    assert_eq!(IVec2::new(1, 2).extend(3), IVec3::new(1, 2, 3));
    let mut c = IVec3::new(9, 8, 7);
    c += IVec3::new(1, 1, 1);
    c *= 2;
    c -= IVec3::new(0, 0, 2);
    assert_eq!(c, IVec3::new(20, 18, 14));
    assert_eq!(c.truncate(), IVec2::new(20, 18));
    assert_eq!(c.as_vec3(), Vec3::new(20.0, 18.0, 14.0));
    assert_eq!(IVec3::new(-1, 2, -3).abs(), IVec3::new(1, 2, 3));
    assert_eq!(IVec3::splat(4).dot(IVec3::new(1, 2, 3)), 24);

    let u = UVec2::new(8, 6);
    let v = UVec2::new(2, 3);
    assert_eq!(u + v, UVec2::new(10, 9));
    assert_eq!(u - v, UVec2::new(6, 3));
    assert_eq!(u * v, UVec2::new(16, 18));
    assert_eq!(u / v, UVec2::new(4, 2));
    assert_eq!(u * 2, UVec2::new(16, 12));
    assert_eq!(2 * u, UVec2::new(16, 12));
    assert_eq!(u / 2, UVec2::new(4, 3));
    assert_eq!(12 / v, UVec2::new(6, 4));
    assert_eq!(u + 1, UVec2::new(9, 7));
    assert_eq!(1 + u, UVec2::new(9, 7));
    assert_eq!(
        u.clamp(UVec2::new(0, 5), UVec2::new(7, 10)),
        UVec2::new(7, 6)
    );
    assert_eq!(u.as_vec2(), Vec2::new(8.0, 6.0));
    assert_eq!(u.as_ivec2(), IVec2::new(8, 6));
    assert_eq!(UVec2::MAX, UVec2::new(u32::MAX, u32::MAX));
    assert_eq!(UVec2::default(), UVec2::ZERO);
    return;
}

#[test]
fn test_mat3_operations() {
    let cols = Mat3::from_cols(
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(4.0, 5.0, 6.0),
        Vec3::new(7.0, 8.0, 9.0),
    );
    assert_eq!(cols.col(0), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(cols.col(1), Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(cols.row(0), Vec3::new(1.0, 4.0, 7.0));
    assert_eq!(cols.row(1), Vec3::new(2.0, 5.0, 8.0));
    assert_eq!(cols.row(2), Vec3::new(3.0, 6.0, 9.0));
    assert_eq!(cols[1], Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(cols[(0, 1)], 4.0);
    assert_eq!(cols[(2, 0)], 3.0);
    assert_eq!(
        cols.to_cols_array(),
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
    );
    let arr = cols.to_cols_array();
    assert_eq!(Mat3::from_cols_array(&arr), cols);
    let arr2d = cols.to_cols_array_2d();
    assert_eq!(Mat3::from_cols_array_2d(&arr2d), cols);
    assert_eq!(
        Mat3::from_rows(
            Vec3::new(1.0, 4.0, 7.0),
            Vec3::new(2.0, 5.0, 8.0),
            Vec3::new(3.0, 6.0, 9.0)
        ),
        cols
    );

    let mut mut_cols = cols;
    mut_cols[(1, 2)] = 10.0;
    assert_eq!(mut_cols.row(1), Vec3::new(2.0, 5.0, 10.0));
    mut_cols[0] = Vec3::new(11.0, 12.0, 13.0);
    assert_eq!(mut_cols.x_axis, Vec3::new(11.0, 12.0, 13.0));

    let id = Mat3::IDENTITY;
    let v = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(id * v, v);
    assert!(id.determinant() == 1.0);
    close_mat3(id.inverse(), id);
    close_mat3(id.transpose(), id);

    let rz = Mat3::from_rotation_z(PI * 0.5);
    close_vec3(rz * Vec3::X, Vec3::Y);
    close_vec3(rz * Vec3::Y, Vec3::NEG_X);
    close_mat3(rz.transpose(), rz.inverse());
    close_f32(rz.determinant(), 1.0);
    close_vec3(Mat3::from_rotation_x(PI * 0.5) * Vec3::Y, Vec3::Z);
    close_vec3(Mat3::from_rotation_y(PI * 0.5) * Vec3::Z, Vec3::X);
    close_mat3(
        Mat3::from_axis_angle(Vec3::Z, PI * 0.5),
        Mat3::from_rotation_z(PI * 0.5),
    );

    let scale = Mat3::from_scale(Vec3::new(2.0, 3.0, 4.0));
    close_f32(scale.determinant(), 24.0);
    close_vec3(scale * v, Vec3::new(2.0, 6.0, 12.0));
    let scale_inv = scale.inverse();
    close_mat3(scale * scale_inv, id);
    close_mat3(scale_inv * scale, id);

    let general = Mat3::from_cols(
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(1.0, 3.0, 0.0),
        Vec3::new(4.0, 5.0, 6.0),
    );
    close_f32(general.determinant(), 36.0);
    close_mat3(general * general.inverse(), id);
    close_mat3(general.inverse() * general, id);

    let a = Mat3::from_rotation_z(0.4);
    let b = Mat3::from_rotation_x(-0.7);
    let ab = a * b;
    let p = Vec3::new(0.3, -0.5, 1.2);
    close_vec3(ab * p, a * (b * p));
    close_mat3(a.transpose(), a.inverse());
    close_vec3(a.mul_vec3(p), a * p);
    close_vec3(a.transform_vector3(p), a * p);
    assert_eq!(Mat3::default(), Mat3::IDENTITY);
    assert_eq!(Mat3::ZERO * p, Vec3::ZERO);
    close_mat3(2.0 * id, Mat3::from_scale(Vec3::splat(2.0)));
    close_mat3(id / 2.0, Mat3::from_scale(Vec3::splat(0.5)));
    return;
}

#[test]
fn test_mat4_operations() {
    let cols = Mat4::from_cols(
        Vec4::new(1.0, 2.0, 3.0, 4.0),
        Vec4::new(5.0, 6.0, 7.0, 8.0),
        Vec4::new(9.0, 10.0, 11.0, 12.0),
        Vec4::new(13.0, 14.0, 15.0, 16.0),
    );
    assert_eq!(cols.col(2), Vec4::new(9.0, 10.0, 11.0, 12.0));
    assert_eq!(cols.row(0), Vec4::new(1.0, 5.0, 9.0, 13.0));
    assert_eq!(cols.row(3), Vec4::new(4.0, 8.0, 12.0, 16.0));
    assert_eq!(cols[3], Vec4::new(13.0, 14.0, 15.0, 16.0));
    assert_eq!(cols[(1, 2)], 10.0);
    let arr = cols.to_cols_array();
    assert_eq!(Mat4::from_cols_array(&arr), cols);
    let arr2d = cols.to_cols_array_2d();
    assert_eq!(Mat4::from_cols_array_2d(&arr2d), cols);
    assert_eq!(
        Mat4::from_rows(
            Vec4::new(1.0, 5.0, 9.0, 13.0),
            Vec4::new(2.0, 6.0, 10.0, 14.0),
            Vec4::new(3.0, 7.0, 11.0, 15.0),
            Vec4::new(4.0, 8.0, 12.0, 16.0)
        ),
        cols
    );

    let id = Mat4::IDENTITY;
    assert_eq!(
        id * Vec4::new(1.0, 2.0, 3.0, 1.0),
        Vec4::new(1.0, 2.0, 3.0, 1.0)
    );
    close_mat4(id.inverse(), id);
    close_mat4(id.transpose(), id);
    close_f32(id.determinant(), 1.0);
    assert_eq!(Mat4::default(), Mat4::IDENTITY);
    assert_eq!(Mat4::ZERO * Vec4::ONE, Vec4::ZERO);

    let translation = Mat4::from_translation(Vec3::new(10.0, 20.0, 30.0));
    let p = Vec3::new(1.0, 2.0, 3.0);
    close_vec3(translation.transform_point3(p), Vec3::new(11.0, 22.0, 33.0));
    close_vec3(translation.transform_vector3(p), p);
    close_vec4(
        translation * Vec4::new(1.0, 2.0, 3.0, 1.0),
        Vec4::new(11.0, 22.0, 33.0, 1.0),
    );
    close_mat4(
        translation.inverse(),
        Mat4::from_translation(Vec3::new(-10.0, -20.0, -30.0)),
    );

    let scale = Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0));
    close_f32(scale.determinant(), 24.0);
    close_vec3(scale.transform_point3(p), Vec3::new(2.0, 6.0, 12.0));

    let rot = Mat4::from_rotation_z(PI * 0.5);
    close_vec3(rot.transform_point3(Vec3::X), Vec3::Y);
    close_mat4(
        Mat4::from_axis_angle(Vec3::Z, PI * 0.5),
        Mat4::from_rotation_z(PI * 0.5),
    );
    close_vec3(
        Mat4::from_rotation_x(PI * 0.5).transform_vector3(Vec3::Y),
        Vec3::Z,
    );
    close_vec3(
        Mat4::from_rotation_y(PI * 0.5).transform_vector3(Vec3::Z),
        Vec3::X,
    );

    let srt = Mat4::from_scale_rotation_translation(
        Vec3::new(2.0, 3.0, 4.0),
        Quat::from_rotation_z(PI * 0.5),
        Vec3::new(10.0, 20.0, 30.0),
    );
    close_f32(srt.determinant(), 24.0);
    close_vec3(srt.transform_point3(Vec3::X), Vec3::new(10.0, 22.0, 30.0));
    close_vec3(srt.transform_vector3(Vec3::X), Vec3::new(0.0, 2.0, 0.0));
    close_mat4(srt * srt.inverse(), id);
    close_mat4(srt.inverse() * srt, id);
    let srt_p = Vec3::new(1.5, -2.5, 0.75);
    close_vec3(
        srt.inverse().transform_point3(srt.transform_point3(srt_p)),
        srt_p,
    );

    let sr = srt.to_scale_rotation_translation();
    close_vec3(sr.0, Vec3::new(2.0, 3.0, 4.0));
    close_quat_rotation(sr.1, Quat::from_rotation_z(PI * 0.5));
    close_vec3(sr.2, Vec3::new(10.0, 20.0, 30.0));

    let a = Mat4::from_scale_rotation_translation(
        Vec3::new(1.5, 0.5, 2.0),
        Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0), 0.7),
        Vec3::new(0.25, -0.5, 1.0),
    );
    let b = Mat4::from_rotation_y(-0.4) * Mat4::from_translation(Vec3::new(1.0, 2.0, -3.0));
    close_mat4(
        a * b,
        Mat4::from_cols(
            a.mul_vec4(b.x_axis),
            a.mul_vec4(b.y_axis),
            a.mul_vec4(b.z_axis),
            a.mul_vec4(b.w_axis),
        ),
    );
    close_vec3(
        (a * b).transform_point3(srt_p),
        a.transform_point3(b.transform_point3(srt_p)),
    );
    close_mat4((a * b).inverse(), b.inverse() * a.inverse());

    let perspective = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 0.0, 0.0, 0.0),
    );
    close_vec3(
        perspective.project_point3(Vec3::new(2.0, 4.0, 2.0)),
        Vec3::new(1.0, 2.0, 1.0),
    );
    close_vec3(
        perspective.transform_point3(Vec3::new(2.0, 4.0, 2.0)),
        Vec3::new(2.0, 4.0, 2.0),
    );

    close_mat4(Mat4::from_quat(Quat::from_rotation_z(PI * 0.5)), rot);
    assert_eq!((2.0 * id).x_axis, Vec4::new(2.0, 0.0, 0.0, 0.0));
    assert_eq!((2.0 * id).w_axis, Vec4::new(0.0, 0.0, 0.0, 2.0));
    assert_eq!((id / 2.0).x_axis, Vec4::new(0.5, 0.0, 0.0, 0.0));
    assert_eq!((id / 2.0).w_axis, Vec4::new(0.0, 0.0, 0.0, 0.5));
    return;
}

#[test]
fn test_quat_operations() {
    let id = Quat::IDENTITY;
    assert_eq!(id, Quat::from_xyzw(0.0, 0.0, 0.0, 1.0));
    assert_eq!(id.x, 0.0);
    assert_eq!(id.y, 0.0);
    assert_eq!(id.z, 0.0);
    assert_eq!(id.w, 1.0);
    assert_eq!(id.to_array(), [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        Quat::from_array([1.0, 2.0, 3.0, 4.0]),
        Quat::from_xyzw(1.0, 2.0, 3.0, 4.0)
    );
    assert_eq!(Quat::default(), Quat::IDENTITY);
    assert_eq!(Quat::from_rotation_x(0.0), id);
    close_f32(id.length(), 1.0);

    let qz = Quat::from_axis_angle(Vec3::Z, PI * 0.5);
    close_quat(qz, Quat::from_rotation_z(PI * 0.5));
    close_vec3(qz * Vec3::X, Vec3::Y);
    close_vec3(qz.mul_vec3(Vec3::X), Vec3::Y);
    close_vec3(Quat::from_rotation_x(PI * 0.5) * Vec3::Y, Vec3::Z);
    close_vec3(Quat::from_rotation_y(PI * 0.5) * Vec3::Z, Vec3::X);
    close_vec3(Quat::from_rotation_z(PI * 0.5) * Vec3::Y, Vec3::NEG_X);

    let qx = Quat::from_rotation_x(PI * 0.5);
    let combined = qz * qx;
    let v = Vec3::new(0.3, 0.7, 1.1);
    close_vec3(combined * v, qz * (qx * v));
    assert_eq!(id * qz, qz);
    assert_eq!(qz * id, qz);

    close_quat(qz.conjugate(), Quat::from_xyzw(0.0, 0.0, -qz.z, qz.w));
    close_quat(qz * qz.conjugate(), id);
    close_quat(qz * qz.inverse(), id);
    close_quat(
        Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize().normalize(),
        Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize(),
    );
    close_f32(
        Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize().length(),
        1.0,
    );
    close_quat(Quat::ZERO.normalize_or_zero(), id);
    assert!(Quat::ZERO.try_normalize().is_none());

    close_f32(id.dot(id), 1.0);
    close_f32(id.dot(qz), qz.w);
    close_f32(id.angle_between(qz), PI * 0.5);
    assert!(qz.angle_between(qz).abs() <= QUAT_EPS);
    assert!(qz.angle_between(-qz).abs() <= QUAT_EPS);

    let qz45 = Quat::from_rotation_z(PI * 0.25);
    close_quat_rotation(id.lerp(qz, 0.5), qz45);
    close_quat_rotation(qz.lerp(id, 0.5), qz45);
    close_quat_rotation(id.slerp(qz, 0.5), qz45);
    close_quat_rotation(id.slerp(qz, 0.0), id);
    close_quat_rotation(id.slerp(qz, 1.0), qz);
    close_quat_rotation(id.slerp(-qz, 0.5), qz45);
    close_quat_rotation(
        Quat::from_rotation_z(PI * 0.5).slerp(Quat::from_rotation_z(PI), 0.5),
        Quat::from_rotation_z(PI * 0.75),
    );

    let m = qz.to_axis_angle();
    close_vec3(m.0, Vec3::Z);
    close_f32(m.1, PI * 0.5);

    let rot = Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0), 0.7);
    let m3 = Mat3::from_quat(rot);
    let from_m3 = Quat::from_mat3(&m3);
    close_quat_rotation(from_m3, rot);
    let m4 = Mat4::from_quat(rot);
    let from_m4 = Quat::from_mat4(&m4);
    close_quat_rotation(from_m4, rot);
    close_vec3(from_m3 * v, rot * v);
    close_mat3(Mat3::from_quat(qz), Mat3::from_rotation_z(PI * 0.5));

    let arc = Quat::from_rotation_arc(Vec3::X, Vec3::Y);
    close_vec3(arc * Vec3::X, Vec3::Y);
    close_quat_rotation(Quat::from_rotation_arc(Vec3::X, Vec3::X), id);
    let arc_x = Quat::from_rotation_arc(Vec3::X, Vec3::NEG_X);
    close_vec3(arc_x * Vec3::X, Vec3::NEG_X);

    close_quat(
        Quat::from_euler(EulerRot::XYZ, 0.0, 0.0, PI * 0.5),
        Quat::from_rotation_z(PI * 0.5),
    );
    close_quat(
        Quat::from_euler(EulerRot::ZYX, PI * 0.5, 0.0, 0.0),
        Quat::from_rotation_z(PI * 0.5),
    );
    let euler_q = Quat::from_euler(EulerRot::XYZ, 0.3, -0.4, 0.5);
    let product =
        Quat::from_rotation_x(0.3) * Quat::from_rotation_y(-0.4) * Quat::from_rotation_z(0.5);
    close_quat_rotation(euler_q, product);

    let qc = qz * 2.0;
    close_quat(
        qc,
        Quat::from_xyzw(qz.x * 2.0, qz.y * 2.0, qz.z * 2.0, qz.w * 2.0),
    );
    close_quat(2.0 * qz, qz * 2.0);
    close_quat(qc / 2.0, qz);
    close_quat(qz + qz, qz * 2.0);
    close_quat(qz - qz, Quat::ZERO);
    close_quat(-qz, Quat::from_xyzw(-qz.x, -qz.y, -qz.z, -qz.w));
    let mut qm = qz;
    qm += qz;
    close_quat(qm, qz * 2.0);
    qm -= qz;
    close_quat(qm, qz);
    qm *= qz;
    close_quat(qm, qz * qz);
    return;
}

#[test]
fn test_affine_operations() {
    let id = Affine3A::IDENTITY;
    assert_eq!(id.matrix3, Mat3::IDENTITY);
    assert_eq!(id.translation, Vec3::ZERO);
    let p = Vec3::new(1.0, 2.0, 3.0);
    close_vec3(id.transform_point3(p), p);
    close_vec3(id.transform_vector3(p), p);
    close_vec3(id * p, p);
    close_affine(id.inverse(), id);
    assert_eq!(Affine3A::default(), Affine3A::IDENTITY);

    let scale = Vec3::new(2.0, 3.0, 4.0);
    let rotation = Quat::from_rotation_z(PI * 0.5);
    let translation = Vec3::new(10.0, 20.0, 30.0);
    let a = Affine3A::from_scale_rotation_translation(scale, rotation, translation);
    close_mat3(
        a.matrix3,
        Mat3::from_quat(rotation) * Mat3::from_scale(scale),
    );
    assert_eq!(a.translation, translation);
    close_vec3(a.transform_point3(Vec3::X), Vec3::new(10.0, 22.0, 30.0));
    close_vec3(a.transform_vector3(Vec3::X), Vec3::new(0.0, 2.0, 0.0));
    close_vec3(a * Vec3::X, Vec3::new(10.0, 22.0, 30.0));
    close_affine(a.inverse().inverse(), a);
    close_vec3(a.inverse().transform_point3(a.transform_point3(p)), p);
    close_affine(a * a.inverse(), id);
    close_affine(a.inverse() * a, id);

    let from_arr = a.to_cols_array();
    close_affine(Affine3A::from_cols_array(&from_arr), a);
    let from_arr2d = a.to_cols_array_2d();
    close_affine(Affine3A::from_cols_array_2d(&from_arr2d), a);
    let from_mat4 = Affine3A::from_mat4(a.to_mat4());
    close_affine(from_mat4, a);
    close_mat4(Mat4::from(a), a.to_mat4());
    close_affine(Affine3A::from(a.to_mat4()), a);
    close_affine(
        Affine3A::from_cols(
            a.matrix3.x_axis,
            a.matrix3.y_axis,
            a.matrix3.z_axis,
            a.translation,
        ),
        a,
    );

    let from_parts = Affine3A::from_rotation_translation(rotation, translation);
    close_affine(
        from_parts,
        Affine3A::from_translation(translation) * Affine3A::from_quat(rotation),
    );
    close_affine(
        Affine3A::from_scale(scale),
        Affine3A::from_mat3(Mat3::from_scale(scale)),
    );
    close_affine(
        Affine3A::from_translation(translation),
        Affine3A::from_mat3_translation(Mat3::IDENTITY, translation),
    );

    let b = Affine3A::from_rotation_x(-0.4) * Affine3A::from_translation(Vec3::new(1.0, 2.0, 3.0));
    let ab = a * b;
    close_vec3(
        ab.transform_point3(p),
        a.transform_point3(b.transform_point3(p)),
    );
    close_mat4(ab.to_mat4(), a.to_mat4() * b.to_mat4());

    let m = Mat4::from_rotation_y(0.6) * Mat4::from_translation(Vec3::new(-2.0, 1.0, 4.0));
    close_mat4(a * m, a.to_mat4() * m);
    close_mat4(m * b, m * b.to_mat4());

    let parts = a.to_scale_rotation_translation();
    close_vec3(parts.0, scale);
    close_quat_rotation(parts.1, rotation);
    close_vec3(parts.2, translation);
    let rebuilt = Affine3A::from_scale_rotation_translation(parts.0, parts.1, parts.2);
    close_affine(rebuilt, a);

    let neg = Affine3A::from_scale_rotation_translation(
        Vec3::new(-2.0, 3.0, 4.0),
        Quat::from_rotation_y(0.5),
        Vec3::new(1.0, 2.0, 3.0),
    );
    let neg_parts = neg.to_scale_rotation_translation();
    close_vec3(neg_parts.0, Vec3::new(-2.0, 3.0, 4.0));
    close_quat_rotation(neg_parts.1, Quat::from_rotation_y(0.5));
    close_affine(
        Affine3A::from_scale_rotation_translation(neg_parts.0, neg_parts.1, neg_parts.2),
        neg,
    );

    close_mat4(
        Mat4::from_scale_rotation_translation(scale, rotation, translation),
        a.to_mat4(),
    );
    assert!(a.is_finite());
    return;
}
