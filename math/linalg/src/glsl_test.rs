// Scalar normalization, refraction vectors, orientation matrices and shortest-path quaternion nlerp are preserved.

use crate::glsl::*;
use crate::types::*;

fn vec4_from_vec3_w0(v: vec3) -> vec4 {
    return Vector::new([v.x(), v.y(), v.z(), 0.0]);
}

#[test]
fn test_normalize_scalar() {
    let values: [f64; 6] = [-1000.0, -10.0, -0.5, 0.5, 3.0, 1000.0];
    for i in 0..values.len() {
        let v: f64 = values[i];
        let e: f64 = if v > 0.0 { 1.0 } else { -1.0 };
        let d: f64 = normalize_scalar(v);
        assert!(d == e, "normalize({}) = {}, want {}", v, d, e);
        let f: f32 = normalize_scalar(v as f32);
        assert!(f == e as f32, "normalize(f32({})) = {}, want {}", v, f, e);
    }
    return;
}

#[test]
fn test_refract() {
    let i: dvec4 = normalize_vector(dvec4::new([1.0, -1.0, 0.5, 0.25]));
    let n: dvec4 = dvec4::new([0.0, 1.0, 0.0, 0.0]);
    let ni: f64 = dot(n, i);

    let etas: [f64; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
    for idx in 0..etas.len() {
        let eta: f64 = etas[idx];
        let k: f64 = 1.0 - eta * eta * (1.0 - ni * ni);
        let mut e: dvec4 = dvec4::zero();
        if k > 0.0 {
            e = i * eta - n * (eta * ni + k.sqrt());
        }
        let d4: dvec4 = refract(i, n, eta);
        assert!(
            length(d4 - e) < 1e-12,
            "refract({:?}, {:?}, {}) = {:?}, want {:?}",
            i,
            n,
            eta,
            d4,
            e
        );
        let d3: dvec3 = refract(i.xyz(), n.xyz(), eta);
        assert!(
            length(d3 - e.xyz()) < 1e-12,
            "refract3 = {:?}, want {:?}",
            d3,
            e.xyz()
        );
        let d2: dvec2 = refract(i.xy(), n.xy(), eta);
        assert!(
            length(d2 - e.xy()) < 1e-12,
            "refract2 = {:?}, want {:?}",
            d2,
            e.xy()
        );

        let f4: vec4 = refract(vec4_from_dvec4(i), vec4_from_dvec4(n), eta as f32);
        assert!(
            length(f4 - vec4_from_dvec4(e)) < 1e-6,
            "refract f32x4 = {:?}, want {:?}",
            f4,
            vec4_from_dvec4(e)
        );
        let f3: vec3 = refract(
            vec3_from_dvec3(i.xyz()),
            vec3_from_dvec3(n.xyz()),
            eta as f32,
        );
        assert!(
            length(f3 - vec3_from_dvec3(e.xyz())) < 1e-6,
            "refract f32x3 = {:?}",
            f3
        );
        let f2: vec2 = refract(vec2_from_dvec2(i.xy()), vec2_from_dvec2(n.xy()), eta as f32);
        assert!(
            length(f2 - vec2_from_dvec2(e.xy())) < 1e-6,
            "refract f32x2 = {:?}",
            f2
        );
    }
    return;
}

#[test]
fn test_orientation() {
    let ups: [dvec3; 5] = [
        dvec3::new([0.0, 1.0, 0.0]),
        dvec3::new([1.0, 0.0, 0.0]),
        dvec3::new([0.0, 0.0, 1.0]),
        dvec3::new([0.0, -1.0, 0.0]),
        normalize_vector(dvec3::new([1.0, 2.0, 3.0])),
    ];
    for ui in 0..ups.len() {
        let up: dvec3 = ups[ui];
        let normals: [dvec3; 7] = [
            up,
            -up,
            normalize_vector(up + dvec3::new([1e-9, 0.0, 0.0])),
            normalize_vector(-up + dvec3::new([1e-9, 0.0, 0.0])),
            up + dvec3::new([1e-30, 0.0, 0.0]),
            -up + dvec3::new([1e-30, 0.0, 0.0]),
            normalize_vector(up + dvec3::new([0.5, -0.25, 1.0])),
        ];
        for ni in 0..normals.len() {
            let normal: dvec3 = normals[ni];
            let d: dmat4 = dmat4_orientation(normal, up);
            let r: dvec3 = (d * dvec4::new([up.x(), up.y(), up.z(), 0.0])).xyz();
            assert!(
                length(r - normal) < 1e-6,
                "dmat4Orientation({:?}, {:?}) * up = {:?}, want {:?}",
                normal,
                up,
                r,
                normal
            );

            let f: mat4 = mat4_orientation(vec3_from_dvec3(normal), vec3_from_dvec3(up));
            let rf: vec3 = (f * vec4_from_vec3_w0(vec3_from_dvec3(up))).xyz();
            assert!(
                length(rf - vec3_from_dvec3(normal)) < 1e-3,
                "mat4Orientation({:?}, {:?}) * up = {:?}",
                normal,
                up,
                rf
            );
        }
    }
    return;
}

#[test]
fn test_quat_nlerp_shortest_path() {
    let q: quat = QUATERNIONF32_IDENTITY;
    let n: quat = nlerp(q, -q, 0.5);
    assert!(n == q, "nlerp(q, -q, 0.5) = {:?}, want {:?}", n, q);
    let d: dquat = QUATERNIONF64_IDENTITY;
    let dn: dquat = nlerp(d, -d, 0.5);
    assert!(dn == d, "nlerp(d, -d, 0.5) = {:?}, want {:?}", dn, d);
    return;
}
