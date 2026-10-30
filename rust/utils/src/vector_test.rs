// Rust port of utils/vector_test.odin: 3 tests with the same names, inputs,
// and expected values as the Odin originals.
//
// Odin's test borrows core:math/linalg procs that the Rust port intentionally
// did not wrap (distance, angle_between, clamp_length, projection, reflect,
// abs, sign, component min/max, trunc); they are mirrored below as private
// helpers implementing the exact core:math/linalg formulas, so the assertions
// exercise the same math. Rust ownership replaces the Odin `defer delete`
// string frees.

use crate::math::nearly_equal;
use crate::vector::*;
use std::f32::consts::FRAC_PI_2;

// math_is_nan reports whether the value is NaN.
// (Odin test-local helper: `return x != x`.)
fn math_is_nan(x: f32) -> bool {
    x != x
}

// The core:math/linalg helpers the Odin test calls, mirrored on Vector2f
// with the exact core formulas (f32 throughout, as in Odin).

// linalg.distance(p0, p1): length(p1 - p0).
fn linalg_distance(p0: Vector2f, p1: Vector2f) -> f32 {
    (p1 - p0).length()
}

// linalg.vector_angle_between: d = clamp(dot(normalize0(a), normalize0(b)),
// -1, +1); acos(d). (normalize0 maps a zero vector to zero.)
fn linalg_angle_between(a: Vector2f, b: Vector2f) -> f32 {
    let a0 = {
        let m = a.length();
        if m == 0.0 {
            Vector2f::default()
        } else {
            a / m
        }
    };
    let b0 = {
        let m = b.length();
        if m == 0.0 {
            Vector2f::default()
        } else {
            b / m
        }
    };
    let d = a0.dot(b0);
    // Odin builtin clamp(value, min, max): min first, then max.
    let clamped = if d < -1.0 {
        -1.0
    } else if d > 1.0 {
        1.0
    } else {
        d
    };
    clamped.acos()
}

// linalg.clamp_length(v, a): 0 if a <= 0, else v if length2(v) <= a*a, else
// (v / sqrt(length2(v))) * a.
fn linalg_clamp_length(v: Vector2f, a: f32) -> Vector2f {
    if a <= 0.0 {
        return Vector2f::default();
    }
    let m2 = v.length2();
    if m2 <= a * a {
        v
    } else {
        (v / m2.sqrt()) * a
    }
}

// linalg.projection(x, normal): dot(x, normal) / dot(normal, normal) * normal.
fn linalg_projection(x: Vector2f, normal: Vector2f) -> Vector2f {
    normal * (x.dot(normal) / normal.dot(normal))
}

// linalg.reflect(I, N): I - N * (2 * dot(N, I)).
fn linalg_reflect(i: Vector2f, n: Vector2f) -> Vector2f {
    i - n * (2.0 * n.dot(i))
}

// linalg.abs / linalg.sign: componentwise math.abs / math.sign
// (sign: (0 < x) - (x < 0)).
fn linalg_abs(a: Vector2f) -> Vector2f {
    Vector2f {
        x: a.x.abs(),
        y: a.y.abs(),
    }
}

fn linalg_sign(a: Vector2f) -> Vector2f {
    let sign = |x: f32| -> f32 {
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        }
    };
    Vector2f {
        x: sign(a.x),
        y: sign(a.y),
    }
}

// linalg.min(v) / linalg.max(v): smallest / largest component.
fn linalg_min(a: Vector2f) -> f32 {
    a.x.min(a.y)
}

fn linalg_max(a: Vector2f) -> f32 {
    a.x.max(a.y)
}

#[test]
fn test_vector2f_basic() {
    let a = Vector2f { x: 1.0, y: 2.0 };
    let b = Vector2f { x: 3.0, y: 4.0 };

    assert!(vector_is_nan(new_nan_vector2f()), "NaN vector");
    assert!(!vector_is_nan(a), "not NaN");

    assert!(
        nearly_equal((a + b).x, 4.0, 1e-9) && nearly_equal((a + b).y, 6.0, 1e-9),
        "add"
    );
    assert!(
        nearly_equal((a - b).x, -2.0, 1e-9) && nearly_equal((a - b).y, -2.0, 1e-9),
        "sub"
    );
    assert!(
        nearly_equal((a * b).x, 3.0, 1e-9) && nearly_equal((a * b).y, 8.0, 1e-9),
        "mul"
    );
    assert!(
        nearly_equal((a * 3.0).x, 3.0, 1e-9) && nearly_equal((a * 3.0).y, 6.0, 1e-9),
        "mul_n"
    );
    let neg_a = -a;
    assert!(
        nearly_equal(neg_a.x, -1.0, 1e-9) && nearly_equal(neg_a.y, -2.0, 1e-9),
        "neg"
    );

    assert!(
        nearly_equal(Vector2f { x: 3.0, y: 4.0 }.length(), 5.0, 1e-9),
        "length"
    );
    assert!(
        nearly_equal(Vector2f { x: 3.0, y: 4.0 }.length2(), 25.0, 1e-9),
        "sqrlen"
    );
    assert!(nearly_equal(a.dot(b), 11.0, 1e-9), "dot");
    assert!(
        nearly_equal(
            vector_cross2(Vector2f { x: 1.0, y: 0.0 }, Vector2f { x: 0.0, y: 1.0 }),
            1.0,
            1e-9
        ),
        "cross"
    );

    let unit = Vector2f { x: 3.0, y: 0.0 }.normalize();
    assert!(
        nearly_equal(unit.x, 1.0, 1e-9) && nearly_equal(unit.y, 0.0, 1e-9),
        "unit"
    );
    assert!(
        vector_is_nan(Vector2f::default().normalize()),
        "unit of zero is NaN"
    );

    assert!(
        nearly_equal(
            linalg_distance(Vector2f::default(), Vector2f { x: 3.0, y: 4.0 }),
            5.0,
            1e-9
        ),
        "distance"
    );
    assert!(
        nearly_equal(vector2f_polar_angle(Vector2f { x: 1.0, y: 0.0 }), 0.0, 1e-9),
        "polar angle"
    );

    let (radius, radians) = vector2f_polar(Vector2f { x: 3.0, y: 4.0 });
    assert!(
        nearly_equal(radius, 5.0, 1e-9) && nearly_equal(radians, 0.9272952180016123, 1e-9),
        "polar"
    );

    assert!(
        nearly_equal(
            linalg_angle_between(Vector2f { x: 1.0, y: 0.0 }, Vector2f { x: 0.0, y: 1.0 }),
            FRAC_PI_2,
            1e-9
        ),
        "angle between"
    );
}

#[test]
fn test_vector2f_transforms() {
    let lerp = Vector2f::default().lerp(Vector2f { x: 10.0, y: 0.0 }, 0.5);
    assert!(
        nearly_equal(lerp.x, 5.0, 1e-9) && nearly_equal(lerp.y, 0.0, 1e-9),
        "lerp"
    );

    let rot = vector2f_rotate(Vector2f { x: 1.0, y: 0.0 }, FRAC_PI_2);
    assert!(
        nearly_equal(rot.x, 0.0, 1e-5) && nearly_equal(rot.y, 1.0, 1e-5),
        "rotate"
    );

    let rot_around =
        vector2f_rotate_around(Vector2f { x: 1.0, y: 0.0 }, Vector2f::default(), FRAC_PI_2);
    assert!(
        nearly_equal(rot_around.x, 0.0, 1e-5) && nearly_equal(rot_around.y, 1.0, 1e-5),
        "rotate around"
    );

    let clamped = linalg_clamp_length(Vector2f { x: 3.0, y: 4.0 }, 2.0);
    assert!(nearly_equal(clamped.length(), 2.0, 1e-9), "clamp length");

    let proj = linalg_projection(Vector2f { x: 1.0, y: 1.0 }, Vector2f { x: 1.0, y: 0.0 });
    assert!(
        nearly_equal(proj.x, 1.0, 1e-9) && nearly_equal(proj.y, 0.0, 1e-9),
        "project"
    );
    assert!(
        vector_is_nan(linalg_projection(
            Vector2f { x: 1.0, y: 1.0 },
            Vector2f::default()
        )),
        "project onto zero -> NaN"
    );

    let refl = linalg_reflect(Vector2f { x: 1.0, y: -1.0 }, Vector2f { x: 0.0, y: 1.0 });
    assert!(
        nearly_equal(refl.x, 1.0, 1e-9) && nearly_equal(refl.y, 1.0, 1e-9),
        "reflect"
    );

    let normal = vector2f_normal(Vector2f { x: 1.0, y: 2.0 });
    assert!(
        nearly_equal(normal.x, -2.0, 1e-9) && nearly_equal(normal.y, 1.0, 1e-9),
        "normal"
    );

    let abs = linalg_abs(Vector2f { x: -1.0, y: -2.0 });
    assert!(
        nearly_equal(abs.x, 1.0, 1e-9) && nearly_equal(abs.y, 2.0, 1e-9),
        "abs"
    );

    let sgn = linalg_sign(Vector2f { x: -3.0, y: 3.0 });
    assert!(
        nearly_equal(sgn.x, -1.0, 1e-9) && nearly_equal(sgn.y, 1.0, 1e-9),
        "sign"
    );

    assert!(
        nearly_equal(linalg_min(Vector2f { x: 2.0, y: 5.0 }), 2.0, 1e-9),
        "min component"
    );
    assert!(
        nearly_equal(linalg_max(Vector2f { x: 2.0, y: 5.0 }), 5.0, 1e-9),
        "max component"
    );
    assert!(
        nearly_equal(vector2f_aspect(Vector2f { x: 4.0, y: 2.0 }), 2.0, 1e-9),
        "aspect"
    );

    assert!(
        math_is_nan(vector2f_aspect(Vector2f::default())),
        "aspect of zero -> NaN"
    );

    let from_radians = vector2f_from_radians(0.0);
    assert!(
        nearly_equal(from_radians.x, 1.0, 1e-9) && nearly_equal(from_radians.y, 0.0, 1e-9),
        "from radians"
    );

    let s = vector_to_string(Vector2f { x: 1.5, y: -2.0 });
    assert!(s == "Vector{1.5, -2}", "got {:?}", s);
}

#[test]
fn test_vector2f_rounding() {
    // linalg.trunc / floor / round / ceil: componentwise math.* calls.
    let a = Vector2f { x: 1.7, y: -1.7 };

    let tr = Vector2f {
        x: a.x.trunc(),
        y: a.y.trunc(),
    };
    assert!(
        nearly_equal(tr.x, 1.0, 1e-9) && nearly_equal(tr.y, -1.0, 1e-9),
        "trunc"
    );

    let fl = Vector2f {
        x: a.x.floor(),
        y: a.y.floor(),
    };
    assert!(
        nearly_equal(fl.x, 1.0, 1e-9) && nearly_equal(fl.y, -2.0, 1e-9),
        "floor"
    );

    // math.round: to nearest, ties away from zero (Go math.Round).
    let rd = Vector2f {
        x: a.x.round(),
        y: a.y.round(),
    };
    assert!(
        nearly_equal(rd.x, 2.0, 1e-9) && nearly_equal(rd.y, -2.0, 1e-9),
        "round"
    );

    let ce = Vector2f {
        x: a.x.ceil(),
        y: a.y.ceil(),
    };
    assert!(
        nearly_equal(ce.x, 2.0, 1e-9) && nearly_equal(ce.y, -1.0, 1e-9),
        "ceil"
    );

    let sn = vector_snapped_round(Vector2f { x: 2.3, y: 1.9 }, Vector2f { x: 0.5, y: 0.5 });
    assert!(
        nearly_equal(sn.x, 2.5, 1e-9) && nearly_equal(sn.y, 2.0, 1e-9),
        "snapped round"
    );

    let sf = vector_snapped_floor(Vector2f { x: 2.3, y: 1.9 }, Vector2f { x: 0.5, y: 0.5 });
    assert!(
        nearly_equal(sf.x, 2.0, 1e-9) && nearly_equal(sf.y, 1.5, 1e-9),
        "snapped floor"
    );

    let sc = vector_snapped_ceil(Vector2f { x: 2.3, y: 1.9 }, Vector2f { x: 0.5, y: 0.5 });
    assert!(
        nearly_equal(sc.x, 2.5, 1e-9) && nearly_equal(sc.y, 2.0, 1e-9),
        "snapped ceil"
    );

    assert!(
        vector_is_nan(vector_snapped_round(
            Vector2f { x: 1.0, y: 1.0 },
            Vector2f { x: 0.0, y: 1.0 }
        )),
        "snapped with zero -> NaN"
    );
}
