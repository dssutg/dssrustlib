// All frac/round vectors, bit casts, half range checks, matrix round trips and sign return-type checks are preserved. Rust has no overloaded casts, so the converted vector helpers are local to this test module.

use crate::hlsl::*;
use crate::types::*;

const MATH_F16_EPSILON: f64 = 1.0 / 1024.0;
const MATH_F32_EPSILON: f64 = 1.0 / 8388608.0;
const MATH_F64_EPSILON: f64 = f64::EPSILON;

struct FracDatum {
    x: double,
    want: double,
}

struct RoundDatum {
    x: double,
    want: double,
}

fn double4_to_float4(v: double4) -> float4 {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}

fn double4_to_half4(v: double4) -> half4 {
    let mut out = [half::ZERO; 4];
    for i in 0..4 {
        out[i] = half_from_f64(v.data[i]);
    }
    return Vector::new(out);
}

fn double2_to_half2(v: double2) -> half2 {
    let mut out = [half::ZERO; 2];
    for i in 0..2 {
        out[i] = half_from_f64(v.data[i]);
    }
    return Vector::new(out);
}

fn double3_to_float3(v: double3) -> float3 {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}

#[test]
fn test_frac() {
    let data: [FracDatum; 8] = [
        FracDatum {
            x: -1.25,
            want: 0.75,
        },
        FracDatum {
            x: -0.75,
            want: 0.25,
        },
        FracDatum { x: -2.0, want: 0.0 },
        FracDatum { x: -0.5, want: 0.5 },
        FracDatum {
            x: 1.25,
            want: 0.25,
        },
        FracDatum { x: 0.5, want: 0.5 },
        FracDatum { x: 3.0, want: 0.0 },
        FracDatum {
            x: -511.75,
            want: 0.25,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        let r: double = frac(d.x);
        assert!(r == d.want, "frac({}) = {}, want {}", d.x, r, d.want);
        let f: float = frac(d.x as float);
        assert!(
            f == d.want as float,
            "frac(float({})) = {}, want {}",
            d.x,
            f,
            d.want as float
        );
        let h: half = frac(half_from_f64(d.x));
        assert!(
            h == half_from_f64(d.want),
            "frac(half({})) = {}, want {}",
            d.x,
            h,
            half_from_f64(d.want)
        );
    }

    let x: double4 = double4::new([-1.25, -0.75, 1.25, -0.5]);
    let e: double4 = double4::new([0.75, 0.25, 0.25, 0.5]);
    assert!(frac_vector(x.xy()) == e.xy());
    assert!(frac_vector(x.xyz()) == e.xyz());
    assert!(frac_vector(x) == e);
    assert!(frac_vector(double4_to_float4(x)) == double4_to_float4(e));
    assert!(frac_vector(double4_to_half4(x)) == double4_to_half4(e));
    assert!(frac_vector(double2_to_half2(x.zw())) == double2_to_half2(e.zw()));
    assert!(frac_vector(double3_to_float3(x.yzw())) == double3_to_float3(e.yzw()));
    return;
}

#[test]
fn test_frac_below_one() {
    let d: double = frac(-1e-300);
    let want_d: double = 1.0 - 0.5 * MATH_F64_EPSILON;
    assert!(d == want_d, "frac(-1e-300) = {}, want {}", d, want_d);
    let f: float = frac(-1e-20f32);
    let want_f: float = (1.0 - 0.5 * MATH_F32_EPSILON) as float;
    assert!(f == want_f, "frac(f32) = {}, want {}", f, want_f);
    let h: half = frac(half_from_f64(-1e-4));
    let want_h: half = half_from_f64(1.0 - 0.5 * MATH_F16_EPSILON);
    assert!(h == want_h, "frac(half) = {}, want {}", h, want_h);

    assert!(d < 1.0 && f < 1.0 && h.to_f64() < 1.0);
    let v: float3 = float3::new([-1e-20f32, -0.25, 0.0]);
    let want_v: float3 = float3::new([(1.0 - 0.5 * MATH_F32_EPSILON) as f32, 0.75, 0.0]);
    assert!(frac_vector(v) == want_v);

    assert!(frac(f64::NAN).is_nan());
    assert!(frac(f32::NAN).is_nan());
    assert!(frac(f64::INFINITY).is_nan());
    assert!(frac(f32::NEG_INFINITY).is_nan());
    return;
}

#[test]
fn test_round_half_to_even() {
    let data: [RoundDatum; 12] = [
        RoundDatum { x: 0.5, want: 0.0 },
        RoundDatum { x: 1.5, want: 2.0 },
        RoundDatum { x: 2.5, want: 2.0 },
        RoundDatum { x: 3.5, want: 4.0 },
        RoundDatum { x: -0.5, want: 0.0 },
        RoundDatum {
            x: -1.5,
            want: -2.0,
        },
        RoundDatum {
            x: -2.5,
            want: -2.0,
        },
        RoundDatum { x: 2.25, want: 2.0 },
        RoundDatum { x: 2.75, want: 3.0 },
        RoundDatum {
            x: -2.75,
            want: -3.0,
        },
        RoundDatum {
            x: 1022.5,
            want: 1022.0,
        },
        RoundDatum {
            x: 1023.5,
            want: 1024.0,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        let r: double = round(d.x);
        assert!(r == d.want, "round({}) = {}, want {}", d.x, r, d.want);
        let f: float = round(d.x as float);
        assert!(f == d.want as float);
        let h: half = round(half_from_f64(d.x));
        assert!(h == half_from_f64(d.want));
    }

    assert!(round(-0.5f64).is_sign_negative(), "round(-0.5) must be -0");
    assert!(round(0.49999999999999994f64) == 0.0);
    assert!(round(4503599627370495.5f64) == 4503599627370496.0);
    assert!(round(8388607.5f32) == 8388608.0f32);

    let x: double4 = double4::new([0.5, 1.5, 2.5, -2.5]);
    let e: double4 = double4::new([0.0, 2.0, 2.0, -2.0]);
    assert!(round_vector(x.xy()) == e.xy());
    assert!(round_vector(x.xyz()) == e.xyz());
    assert!(round_vector(x) == e);
    assert!(round_vector(double4_to_float4(x)) == double4_to_float4(e));
    assert!(round_vector(double4_to_half4(x)) == double4_to_half4(e));
    return;
}

#[test]
fn test_bitcasts() {
    assert!(asint_f32(1.0f32) == 0x3f80_0000);
    assert!(asint_f32(-2.0f32) == -0x4000_0000);
    assert!(asuint_f32(-1.0f32) == 0xbf80_0000);
    assert!(asuint_i32(-1) == 0xffff_ffff);
    assert!(asint_u32(0xffff_ffff) == -1);
    assert!(asfloat_i32(0x3f80_0000) == 1.0f32);
    assert!(asfloat_u32(0x4049_0fdb) == std::f32::consts::PI);
    assert!(asfloat_u32(0x7f80_0000).is_infinite());
    assert!(asfloat_u32(0x7fc0_0000).is_nan());

    let f4: float4 = float4::new([1.0, -2.0, 0.5, 0.0]);
    let want_i4: int4 = Vector::from_array([0x3f80_0000, -0x4000_0000, 0x3f00_0000, 0]);
    assert!(asint_vec_f32(f4) == want_i4);
    let f3: float3 = float3::new([1.0, -2.0, 0.5]);
    let want_u3: uint3 = Vector::from_array([0x3f80_0000, 0xc000_0000, 0x3f00_0000]);
    assert!(asuint_vec_f32(f3) == want_u3);
    let i2: int2 = Vector::from_array([0x3f80_0000, -0x4000_0000]);
    let want_f2: float2 = float2::new([1.0, -2.0]);
    assert!(asfloat_vec_i32(i2) == want_f2);
    let u4: uint4 = Vector::from_array([0x3f80_0000, 0xc000_0000, 0x3f00_0000, 0]);
    let want_f4: float4 = float4::new([1.0, -2.0, 0.5, 0.0]);
    assert!(asfloat_vec_u32(u4) == want_f4);

    let m: float2x2 = Matrix::new([[1.0, -2.0], [0.5, 0.0]]);
    let want_m: int2x2 = Matrix::new([[0x3f80_0000, -0x4000_0000], [0x3f00_0000, 0]]);
    assert!(asint_mat_f32(m) == want_m);
    return;
}

#[test]
fn test_radians_degrees_half_range() {
    let d: half = degrees(half_from_f64(200.0));
    let want_d: half = half_from_f64(11459.155902616465);
    assert!(
        !isinf_scalar(d) && (d.to_f64() - want_d.to_f64()).abs() <= 8.0,
        "degrees(half(200)) = {}, want {}",
        d,
        want_d
    );
    let r: half = radians(half_from_f64(12000.0));
    let want_r: half = half_from_f64(209.43951023931953);
    assert!(
        !isinf_scalar(r) && (r.to_f64() - want_r.to_f64()).abs() <= 0.125,
        "radians(half(12000)) = {}, want {}",
        r,
        want_r
    );

    let d3: half3 = degrees_vector(half3::new([
        half_from_f64(1.0),
        half_from_f64(200.0),
        half_from_f64(-200.0),
    ]));
    assert!(all(isfinite_vector(d3)), "degrees half3 = {:?}", d3);
    let r4: half4 = radians_vector(half4::new([
        half_from_f64(90.0),
        half_from_f64(12000.0),
        half_from_f64(-12000.0),
        half_from_f64(180.0),
    ]));
    assert!(all(isfinite_vector(r4)), "radians half4 = {:?}", r4);

    assert!(radians(180.0f64) == std::f64::consts::PI);
    assert!(radians(45.0f64) == std::f64::consts::PI / 4.0);
    assert!(degrees(std::f64::consts::PI) == 180.0);
    assert!(radians(180.0f32) == std::f32::consts::PI);
    assert!(degrees(std::f32::consts::PI) == 180.0f32);
    return;
}

#[test]
fn test_refract_grazing() {
    assert!(
        refract(double2::new([1.0, 0.0]), double2::new([0.0, 1.0]), 1.0)
            == double2::new([1.0, 0.0])
    );
    assert!(
        refract(
            double3::new([0.0, 0.0, 1.0]),
            double3::new([0.0, 1.0, 0.0]),
            1.0
        ) == double3::new([0.0, 0.0, 1.0])
    );
    assert!(
        refract(
            double4::new([0.0, 0.0, 0.0, 1.0]),
            double4::new([0.0, 1.0, 0.0, 0.0]),
            1.0
        ) == double4::new([0.0, 0.0, 0.0, 1.0])
    );
    assert!(
        refract(
            float3::new([1.0, 0.0, 0.0]),
            float3::new([0.0, 1.0, 0.0]),
            1.0
        ) == float3::new([1.0, 0.0, 0.0])
    );
    assert!(
        refract(
            half2::new([half_from_f64(1.0), half_from_f64(0.0)]),
            half2::new([half_from_f64(0.0), half_from_f64(1.0)]),
            half_from_f64(1.0)
        ) == half2::new([half_from_f64(1.0), half_from_f64(0.0)])
    );
    return;
}

#[test]
fn test_asdouble_asuint_double() {
    let parts = asuint_f64(1.0);
    assert!(parts.0 == 0);
    assert!(parts.1 == 0x3ff0_0000);
    assert!(asdouble_u32(0, 0x3ff0_0000) == 1.0);
    assert!(asdouble_u32(0x5444_2d18, 0x4009_21fb) == std::f64::consts::PI);

    let parts2 = asuint_f64x2(double2::new([1.0, -2.0]));
    let want_lo: uint2 = Vector::from_array([0, 0]);
    let want_hi: uint2 = Vector::from_array([0x3ff0_0000, 0xc000_0000]);
    assert!(parts2.0 == want_lo);
    assert!(parts2.1 == want_hi);
    assert!(asdouble_u32x2(parts2.0, parts2.1) == double2::new([1.0, -2.0]));
    return;
}

#[test]
fn test_matrix_bitcast_round_trip() {
    let m: float2x2 = Matrix::new([[1.0, -2.0], [0.5, 0.0]]);
    assert!(asfloat_mat_i32(asint_mat_f32(m)) == m);
    let bits: int2x2 = Matrix::new([[0x3f80_0000, -0x4000_0000], [0x3f00_0000, 0]]);
    assert!(asfloat_mat_i32(bits) == m);
    return;
}

#[test]
fn test_sign_returns_int() {
    let _: int = sign_scalar(half_from_f64(1.0));
    let _: int = sign_scalar(1.0f32);
    let _: int = sign_scalar(1.0f64);
    let _: int3 = sign_vector(half3::zero());
    let _: int3 = sign_vector(float3::zero());
    let _: int4 = sign_vector(double4::zero());
    let _: int = sign_scalar(1.0f32);
    let _: int = sign_int_scalar(1);
    let _: int = sign_uint_scalar(1);
    let _: int3 = sign_uint_vector(uint3::from_array([0, 1, 7]));

    let data: [RoundDatum; 4] = [
        RoundDatum {
            x: -2.5,
            want: -1.0,
        },
        RoundDatum { x: -0.0, want: 0.0 },
        RoundDatum { x: 0.0, want: 0.0 },
        RoundDatum { x: 3.0, want: 1.0 },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        let want: int = d.want as int;
        assert!(
            sign_scalar(d.x) == want,
            "sign({}) = {}",
            d.x,
            sign_scalar(d.x)
        );
        assert!(sign_scalar(d.x as float) == want);
        assert!(sign_scalar(half_from_f64(d.x)) == want);
    }

    assert!(sign_scalar(f64::NAN) == 0);
    assert!(sign_scalar(f32::NAN) == 0);
    assert!(sign_scalar(half::NAN) == 0);
    assert!(sign_scalar(f64::NEG_INFINITY) == -1);
    assert!(sign_scalar(-1e-300f64) == -1);

    assert!(sign_vector(float3::new([-2.0, 0.0, 5.0])) == Vector::from_array([-1, 0, 1]));
    assert!(
        sign_vector(half4::new([
            half_from_f64(-2.0),
            half_from_f64(0.0),
            half_from_f64(5.0),
            half_from_f64(-0.5),
        ])) == Vector::from_array([-1, 0, 1, -1])
    );
    assert!(sign_vector(double2::new([f64::NAN, -1.0])) == Vector::from_array([0, -1]));
    assert!(sign_uint_vector(uint3::from_array([0, 1, 7])) == Vector::from_array([0, 1, 1]));
    return;
}
