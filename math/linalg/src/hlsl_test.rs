// Lerp, scalar normalize, isinf/isfinite, refraction and half/float/double coverage are preserved.

use crate::hlsl::*;
use crate::types::*;

fn float4_from_double4(v: double4) -> float4 {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}

fn half4_from_double4(v: double4) -> half4 {
    let mut out = [half::ZERO; 4];
    for i in 0..4 {
        out[i] = half_from_f64(v.data[i]);
    }
    return Vector::new(out);
}

fn float3_from_double3(v: double3) -> float3 {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}

fn half3_from_double3(v: double3) -> half3 {
    let mut out = [half::ZERO; 3];
    for i in 0..3 {
        out[i] = half_from_f64(v.data[i]);
    }
    return Vector::new(out);
}

fn float2_from_double2(v: double2) -> float2 {
    let mut out = [0.0f32; 2];
    for i in 0..2 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}

#[test]
fn test_lerp() {
    let x: double4 = double4::new([0.0, 0.0, 0.0, 0.0]);
    let y: double4 = double4::new([10.0, 20.0, 30.0, 40.0]);
    let w: double4 = double4::new([0.5, 0.25, 0.75, 1.0]);
    let e: double4 = double4::new([5.0, 5.0, 22.5, 40.0]);

    let r2: double2 = lerp(x.xy(), y.xy(), w.xy());
    assert!(r2 == e.xy(), "lerp2 = {:?}, want {:?}", r2, e.xy());
    let r3: double3 = lerp(x.xyz(), y.xyz(), w.xyz());
    assert!(r3 == e.xyz(), "lerp3 = {:?}, want {:?}", r3, e.xyz());
    let r4: double4 = lerp(x, y, w);
    assert!(r4 == e, "lerp4 = {:?}, want {:?}", r4, e);

    let f4: float4 = lerp(
        float4_from_double4(x),
        float4_from_double4(y),
        float4_from_double4(w),
    );
    assert!(
        f4 == float4_from_double4(e),
        "lerp float4 = {:?}, want {:?}",
        f4,
        float4_from_double4(e)
    );
    let h4: half4 = lerp(
        half4_from_double4(x),
        half4_from_double4(y),
        half4_from_double4(w),
    );
    assert!(
        h4 == half4_from_double4(e),
        "lerp half4 = {:?}, want {:?}",
        h4,
        half4_from_double4(e)
    );
    return;
}

#[test]
fn test_normalize_scalar() {
    let values: [double; 6] = [-1000.0, -10.0, -0.5, 0.5, 3.0, 1000.0];
    for i in 0..values.len() {
        let v: double = values[i];
        let e: double = if v > 0.0 { 1.0 } else { -1.0 };
        let d: double = normalize_scalar(v);
        assert!(d == e, "normalize({}) = {}, want {}", v, d, e);
        let f: float = normalize_scalar(v as float);
        assert!(
            f == e as float,
            "normalize(float({})) = {}, want {}",
            v,
            f,
            e
        );
        let h: half = normalize_scalar(half_from_f64(v));
        assert!(
            h == half_from_f64(e),
            "normalize(half({})) = {}, want {}",
            v,
            h,
            e
        );
    }
    return;
}

struct InfDatum {
    v: double,
    inf: bool,
    finite: bool,
}

#[test]
fn test_isinf_isfinite() {
    let data: [InfDatum; 8] = [
        InfDatum {
            v: f64::from_bits(0x0000_0000_0000_0000),
            inf: false,
            finite: true,
        },
        InfDatum {
            v: f64::from_bits(0x8000_0000_0000_0000),
            inf: false,
            finite: true,
        },
        InfDatum {
            v: 1.0,
            inf: false,
            finite: true,
        },
        InfDatum {
            v: -1.0,
            inf: false,
            finite: true,
        },
        InfDatum {
            v: f64::from_bits(0x7ff0_0000_0000_0000),
            inf: true,
            finite: false,
        },
        InfDatum {
            v: f64::from_bits(0xfff0_0000_0000_0000),
            inf: true,
            finite: false,
        },
        InfDatum {
            v: f64::from_bits(0x7ff8_0000_0000_0000),
            inf: false,
            finite: false,
        },
        InfDatum {
            v: f64::from_bits(0xfff8_0000_0000_0000),
            inf: false,
            finite: false,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        assert!(
            isinf_scalar(d.v) == d.inf,
            "isinf({}) = {}, want {}",
            d.v,
            isinf_scalar(d.v),
            d.inf
        );
        assert!(
            isfinite_scalar(d.v) == d.finite,
            "isfinite({}) = {}, want {}",
            d.v,
            isfinite_scalar(d.v),
            d.finite
        );
        let f: float = d.v as float;
        assert!(
            isinf_scalar(f) == d.inf,
            "isinf(float({})) = {}, want {}",
            d.v,
            isinf_scalar(f),
            d.inf
        );
        assert!(
            isfinite_scalar(f) == d.finite,
            "isfinite(float({})) = {}, want {}",
            d.v,
            isfinite_scalar(f),
            d.finite
        );
        let h: half = half_from_f64(d.v);
        assert!(
            isinf_scalar(h) == d.inf,
            "isinf(half({})) = {}, want {}",
            d.v,
            isinf_scalar(h),
            d.inf
        );
        assert!(
            isfinite_scalar(h) == d.finite,
            "isfinite(half({})) = {}, want {}",
            d.v,
            isfinite_scalar(h),
            d.finite
        );
    }

    let finite_d: [double; 3] = [
        f64::from_bits(0x0000_0000_0000_0001),
        f64::from_bits(0x8000_0000_0000_0001),
        f64::from_bits(0x7fef_ffff_ffff_ffff),
    ];
    for i in 0..finite_d.len() {
        let v: double = finite_d[i];
        assert!(!isinf_scalar(v));
        assert!(isfinite_scalar(v));
    }
    let finite_f: [float; 3] = [
        f32::from_bits(0x0000_0001),
        f32::from_bits(0x8000_0001),
        f32::from_bits(0x7f7f_ffff),
    ];
    for i in 0..finite_f.len() {
        let v: float = finite_f[i];
        assert!(!isinf_scalar(v));
        assert!(isfinite_scalar(v));
    }
    let finite_h: [half; 3] = [
        half::from_bits(0x0001),
        half::from_bits(0x8001),
        half::from_bits(0x7bff),
    ];
    for i in 0..finite_h.len() {
        let v: half = finite_h[i];
        assert!(!isinf_scalar(v));
        assert!(isfinite_scalar(v));
    }

    let v4: float4 = float4::new([
        0.0,
        f32::from_bits(0x7f80_0000),
        f32::from_bits(0x7fc0_0000),
        1.0,
    ]);
    let want_inf: bool4 = [false, true, false, false];
    let want_fin: bool4 = [true, false, false, true];
    assert!(isinf_vector(v4) == want_inf);
    assert!(isfinite_vector(v4) == want_fin);
    return;
}

#[test]
fn test_refract() {
    let i: double4 = normalize_vector(double4::new([1.0, -1.0, 0.5, 0.25]));
    let n: double4 = double4::new([0.0, 1.0, 0.0, 0.0]);
    let ni: double = dot(n, i);

    let etas: [double; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
    for idx in 0..etas.len() {
        let eta: double = etas[idx];
        let k: double = 1.0 - eta * eta * (1.0 - ni * ni);
        let mut e: double4 = double4::zero();
        if k >= 0.0 {
            e = i * eta - n * (eta * ni + k.sqrt());
        }
        let d4: double4 = refract(i, n, eta);
        assert!(
            length(d4 - e) < 1e-12,
            "refract4({}, {}) = {:?}, want {:?}",
            eta,
            k,
            d4,
            e
        );
        let d3: double3 = refract(i.xyz(), n.xyz(), eta);
        assert!(length(d3 - e.xyz()) < 1e-12);
        let d2: double2 = refract(i.xy(), n.xy(), eta);
        assert!(length(d2 - e.xy()) < 1e-12);

        let f4: float4 = refract(float4_from_double4(i), float4_from_double4(n), eta as float);
        assert!(length(f4 - float4_from_double4(e)) < 1e-6);
        let f3: float3 = refract(
            float3_from_double3(i.xyz()),
            float3_from_double3(n.xyz()),
            eta as float,
        );
        assert!(length(f3 - float3_from_double3(e.xyz())) < 1e-6);
        let f2: float2 = refract(
            float2_from_double2(i.xy()),
            float2_from_double2(n.xy()),
            eta as float,
        );
        assert!(length(f2 - float2_from_double2(e.xy())) < 1e-6);

        let h3: half3 = refract(
            half3_from_double3(i.xyz()),
            half3_from_double3(n.xyz()),
            half_from_f64(eta),
        );
        assert!(
            length(h3 - half3_from_double3(e.xyz())).to_f64() < 0.01,
            "refract half3 = {:?}",
            h3
        );
    }
    return;
}
