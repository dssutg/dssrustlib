// Every fract input/expected bit pattern and float value is preserved.

use crate::glsl;

const F32_EPSILON: f32 = 1.0 / 8388608.0;
const F64_EPSILON: f64 = f64::EPSILON;

struct DatumF32 {
    i: i32,
    v: f32,
    e: f32,
}

struct DatumF64 {
    i: i32,
    v: f64,
    e: f64,
}

#[test]
fn test_fract_f32() {
    let data: [DatumF32; 11] = [
        DatumF32 {
            i: 0,
            v: 10.5,
            e: 0.5,
        },
        DatumF32 {
            i: 1,
            v: -10.5,
            e: 0.5,
        },
        DatumF32 {
            i: 2,
            v: f32::MIN_POSITIVE,
            e: f32::MIN_POSITIVE,
        },
        DatumF32 {
            i: 3,
            v: -f32::MIN_POSITIVE,
            e: 1.0,
        },
        DatumF32 {
            i: 4,
            v: 0.0,
            e: 0.0,
        },
        DatumF32 {
            i: 5,
            v: -0.0,
            e: -0.0,
        },
        DatumF32 {
            i: 6,
            v: 1.0,
            e: 0.0,
        },
        DatumF32 {
            i: 7,
            v: -1.0,
            e: -0.0,
        },
        DatumF32 {
            i: 8,
            v: f32::from_bits(0x3f80_0001),
            e: f32::from_bits(0x3400_0000),
        },
        DatumF32 {
            i: 9,
            v: -f32::from_bits(0x3f80_0001),
            e: 1.0 - F32_EPSILON,
        },
        DatumF32 {
            i: 10,
            v: -0.25,
            e: 0.75,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        assert!(i as i32 == d.i);
        let r: f32 = glsl::fract(d.v);
        assert!(
            r == d.e,
            "{} ({:?}) -> {} ({:?}) != {}",
            d.v,
            d.v,
            r,
            r,
            d.e
        );
    }
    return;
}

#[test]
fn test_fract_f64() {
    let data: [DatumF64; 11] = [
        DatumF64 {
            i: 0,
            v: 10.5,
            e: 0.5,
        },
        DatumF64 {
            i: 1,
            v: -10.5,
            e: 0.5,
        },
        DatumF64 {
            i: 2,
            v: f64::MIN_POSITIVE,
            e: f64::MIN_POSITIVE,
        },
        DatumF64 {
            i: 3,
            v: -f64::MIN_POSITIVE,
            e: 1.0,
        },
        DatumF64 {
            i: 4,
            v: 0.0,
            e: 0.0,
        },
        DatumF64 {
            i: 5,
            v: -0.0,
            e: -0.0,
        },
        DatumF64 {
            i: 6,
            v: 1.0,
            e: 0.0,
        },
        DatumF64 {
            i: 7,
            v: -1.0,
            e: -0.0,
        },
        DatumF64 {
            i: 8,
            v: f64::from_bits(0x3ff0_0000_0000_0001),
            e: f64::from_bits(0x3cb0_0000_0000_0000),
        },
        DatumF64 {
            i: 9,
            v: -f64::from_bits(0x3ff0_0000_0000_0001),
            e: 1.0 - F64_EPSILON,
        },
        DatumF64 {
            i: 10,
            v: -0.25,
            e: 0.75,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        assert!(i as i32 == d.i);
        let r: f64 = glsl::fract(d.v);
        assert!(
            r == d.e,
            "{} ({:?}) -> {} ({:?}) != {}",
            d.v,
            d.v,
            r,
            r,
            d.e
        );
    }
    return;
}
