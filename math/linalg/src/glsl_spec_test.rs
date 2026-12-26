// Vector fract, floored modulo, grazing refraction and degree/radian range checks are preserved; `mod` is spelled `modulo` in Rust.

use crate::glsl::*;

struct ModDatum {
    x: f64,
    y: f64,
    e: f64,
}

fn within_1ulp_f32(got: f32, want: f32) -> bool {
    return got == want || got == want.next_up() || got == want.next_down();
}

fn within_1ulp_f64(got: f64, want: f64) -> bool {
    return got == want || got == want.next_up() || got == want.next_down();
}

#[test]
fn test_fract_vector() {
    let x: dvec4 = dvec4::new([-0.25, 1.75, -2.5, 3.0]);
    let e: dvec4 = dvec4::new([0.75, 0.75, 0.5, 0.0]);
    assert!(fract_vector(x) == e);
    assert!(fract_vector(x.xyz()) == e.xyz());
    assert!(fract_vector(x.xy()) == e.xy());
    assert!(fract_vector(vec4_from_dvec4(x)) == vec4_from_dvec4(e));
    assert!(fract_vector(vec3_from_dvec3(x.xyz())) == vec3_from_dvec3(e.xyz()));
    assert!(fract_vector(vec2_from_dvec2(x.xy())) == vec2_from_dvec2(e.xy()));
    return;
}

#[test]
fn test_mod() {
    let data: [ModDatum; 9] = [
        ModDatum {
            x: -1.0,
            y: 3.0,
            e: 2.0,
        },
        ModDatum {
            x: 1.0,
            y: -3.0,
            e: -2.0,
        },
        ModDatum {
            x: -1.0,
            y: -3.0,
            e: -1.0,
        },
        ModDatum {
            x: 5.5,
            y: 2.0,
            e: 1.5,
        },
        ModDatum {
            x: -7.5,
            y: 2.0,
            e: 0.5,
        },
        ModDatum {
            x: 7.5,
            y: -2.0,
            e: -0.5,
        },
        ModDatum {
            x: 6.0,
            y: 3.0,
            e: 0.0,
        },
        ModDatum {
            x: -6.0,
            y: 3.0,
            e: 0.0,
        },
        ModDatum {
            x: 0.75,
            y: 0.25,
            e: 0.0,
        },
    ];
    for i in 0..data.len() {
        let d = &data[i];
        let r: f64 = modulo(d.x, d.y);
        assert!(r == d.e, "mod({}, {}) = {}, want {}", d.x, d.y, r, d.e);
        let f: f32 = modulo(d.x as f32, d.y as f32);
        assert!(
            f == d.e as f32,
            "mod(f32({}), f32({})) = {}, want {}",
            d.x,
            d.y,
            f,
            d.e as f32
        );
    }

    let x: dvec4 = dvec4::new([-1.0, -7.5, 7.5, 5.5]);
    let y: dvec4 = dvec4::new([3.0, 2.0, -2.0, 2.0]);
    let e: dvec4 = dvec4::new([2.0, 0.5, -0.5, 1.5]);
    assert!(modulo_vector(x, y) == e);
    assert!(modulo_vector(x.xyz(), y.xyz()) == e.xyz());
    assert!(modulo_vector(x.xy(), y.xy()) == e.xy());
    assert!(modulo_vector(vec4_from_dvec4(x), vec4_from_dvec4(y)) == vec4_from_dvec4(e));
    assert!(
        modulo_vector(vec3_from_dvec3(x.xyz()), vec3_from_dvec3(y.xyz()))
            == vec3_from_dvec3(e.xyz())
    );
    assert!(
        modulo_vector(vec2_from_dvec2(x.xy()), vec2_from_dvec2(y.xy())) == vec2_from_dvec2(e.xy())
    );

    let es: dvec4 = dvec4::new([2.0, 1.5, 1.5, 2.5]);
    assert!(modulo_vector_scalar(x, 3.0) == es);
    assert!(modulo_vector_scalar(x.xyz(), 3.0) == es.xyz());
    assert!(modulo_vector_scalar(x.xy(), 3.0) == es.xy());
    assert!(modulo_vector_scalar(vec4_from_dvec4(x), 3.0) == vec4_from_dvec4(es));
    assert!(modulo_vector_scalar(vec3_from_dvec3(x.xyz()), 3.0) == vec3_from_dvec3(es.xyz()));
    assert!(modulo_vector_scalar(vec2_from_dvec2(x.xy()), 3.0) == vec2_from_dvec2(es.xy()));
    return;
}

#[test]
fn test_refract_grazing() {
    let i: dvec4 = dvec4::new([1.0, 0.0, 0.0, 0.0]);
    let n: dvec4 = dvec4::new([0.0, 1.0, 0.0, 0.0]);
    assert!(refract(i, n, 1.0) == i);
    assert!(refract(i.xyz(), n.xyz(), 1.0) == i.xyz());
    assert!(refract(i.xy(), n.xy(), 1.0) == i.xy());
    assert!(refract(vec4_from_dvec4(i), vec4_from_dvec4(n), 1.0) == vec4_from_dvec4(i));
    assert!(
        refract(vec3_from_dvec3(i.xyz()), vec3_from_dvec3(n.xyz()), 1.0)
            == vec3_from_dvec3(i.xyz())
    );
    assert!(
        refract(vec2_from_dvec2(i.xy()), vec2_from_dvec2(n.xy()), 1.0) == vec2_from_dvec2(i.xy())
    );
    return;
}

#[test]
fn test_radians_degrees_range() {
    let dg: f32 = degrees_from_radians(1e36f32);
    let want_dg: f32 = f32::from_bits(0x7e2c6b10);
    assert!(
        within_1ulp_f32(dg, want_dg),
        "degrees(f32(1e36)) = {}, want {}",
        dg,
        want_dg
    );
    let rd: f32 = degrees_to_radians(3e38f32);
    let want_rd: f32 = f32::from_bits(0x7c7c1a88);
    assert!(
        within_1ulp_f32(rd, want_rd),
        "radians(f32(3e38)) = {}, want {}",
        rd,
        want_rd
    );
    let ddg: f64 = degrees_from_radians(1e306f64);
    let want_ddg: f64 = f64::from_bits(0x7fd465e1a9af758f);
    assert!(
        within_1ulp_f64(ddg, want_ddg),
        "degrees(1e306) = {}, want {}",
        ddg,
        want_ddg
    );
    let drd: f64 = degrees_to_radians(1.7e308f64);
    let want_drd: f64 = f64::from_bits(0x7f90e6a38f33136d);
    assert!(
        within_1ulp_f64(drd, want_drd),
        "radians(1.7e308) = {}, want {}",
        drd,
        want_drd
    );

    assert!(degrees_from_radians(1.0f32) == (360.0 / TAU) as f32);
    assert!(degrees_to_radians(1.0f32) == (TAU / 360.0) as f32);
    let v: vec4 = vec4::new([1e36, 1.0, -1e36, 0.0]);
    let want: vec4 = vec4::new([
        degrees_from_radians(1e36f32),
        degrees_from_radians(1.0f32),
        degrees_from_radians(-1e36f32),
        0.0,
    ]);
    assert!(degrees_vector(v) == want);
    return;
}
