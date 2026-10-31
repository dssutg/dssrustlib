// 20 tests with the same names, inputs, and expected values as the original
// test suite. Adaptations:
// - `int` -> i64, `f32` -> f32; untyped floats -> f64 where the calls are
//   f64-typed.
// - The original's caller-freed results map onto owned Vec/String; the
//   nil-vs-empty assertions read `is_empty()`. The original package ships no
//   allocator-tracking tests, so none are dropped here.
// - `vector_random_direction(3, f32)` used a time-seeded default context
//   generator in the original, but the only assertion is a unit-length
//   property, so a deterministically seeded Random_Generator is used.

use crate::*;
use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
struct Item {
    name: String,
    group: String,
}

#[test]
fn test_chunk_slice() {
    let chunks = chunk_slice(&[1i64, 2, 3, 4, 5, 6, 7], 3);

    assert!(chunks.len() == 3, "len = {}, want 3", chunks.len());
    assert!(chunks[0] == [1, 2, 3], "chunk0 = {:?}", chunks[0]);
    assert!(chunks[1] == [4, 5, 6], "chunk1 = {:?}", chunks[1]);
    assert!(chunks[2] == [7], "chunk2 = {:?}", chunks[2]);

    // The original: chunk_slice of an empty slice yields an empty result.
    let empty: Vec<i64> = Vec::new();
    assert!(
        chunk_slice(&empty, 4).is_empty(),
        "empty slice should return nil"
    );

    // The original: chunk_slice with a non-positive size yields an empty result.
    assert!(
        chunk_slice(&[1i64, 2, 3], 0).is_empty(),
        "non-positive chunk size should return nil"
    );
}

#[test]
fn test_get_string_slice_as_column_lines() {
    let strings_arr: Vec<String> = vec!["a".to_string(), "bb".to_string()];
    let lines = get_string_slice_as_column_lines(&strings_arr, 1);

    assert!(lines.len() == 2, "len = {}, want 2", lines.len());
    assert!(lines[0] == "  a   ", "line0 = {:?}", lines[0]);
    assert!(lines[1] == "  bb  ", "line1 = {:?}", lines[1]);

    let empty: Vec<String> = Vec::new();
    let lines2 = get_string_slice_as_column_lines(&empty, 3);
    assert!(lines2.is_empty(), "empty slice should produce empty lines");
}

#[test]
fn test_group_slice_by_property() {
    let array = vec![
        Item {
            name: "a".to_string(),
            group: "x".to_string(),
        },
        Item {
            name: "b".to_string(),
            group: "y".to_string(),
        },
        Item {
            name: "c".to_string(),
            group: "x".to_string(),
        },
    ];

    let groups = group_slice_by_property(&array, |item: &Item| item.group.clone());

    assert!(groups.len() == 2, "len = {}, want 2", groups.len());
    let x_group = groups.get("x").expect("x group missing");
    let y_group = groups.get("y").expect("y group missing");
    assert!(
        x_group.len() == 2,
        "x group len = {}, want 2",
        x_group.len()
    );
    assert!(
        y_group.len() == 1,
        "y group len = {}, want 1",
        y_group.len()
    );
    assert!(
        x_group[0].name == "a" && x_group[1].name == "c",
        "x group order wrong"
    );
    assert!(y_group[0].name == "b", "y group order wrong");
}

#[test]
fn test_group_slice_by_property_unique() {
    let array = vec![
        Item {
            name: "a".to_string(),
            group: "x".to_string(),
        },
        Item {
            name: "b".to_string(),
            group: "y".to_string(),
        },
        Item {
            name: "c".to_string(),
            group: "x".to_string(),
        },
    ];

    let groups = group_slice_by_property_unique(&array, |item: &Item| item.group.clone());

    assert!(groups.len() == 2, "len = {}, want 2", groups.len());
    assert!(
        groups.get("x").expect("x group missing").name == "c",
        "{:?}, want c",
        groups.get("x")
    );
    assert!(
        groups.get("y").expect("y group missing").name == "b",
        "{:?}, want b",
        groups.get("y")
    );
}

#[test]
fn test_max_min_in_slice_mapped() {
    let array: Vec<String> = vec!["aa".to_string(), "bbbb".to_string(), "ccc".to_string()];

    let got_max = max_in_slice_mapped(&array, |elem: &String, _i: usize| elem.len() as f64);
    assert!(got_max.is_some(), "mapped max of slice should be ok");
    let (max, max_elem, max_idx) = got_max.clone().unwrap();
    assert!(
        max == 4.0 && max_elem == "bbbb" && max_idx == 1,
        "got {} {:?} {} {}",
        max,
        max_elem,
        max_idx,
        got_max.is_some()
    );

    let got_min = min_in_slice_mapped(&array, |elem: &String, _i: usize| elem.len() as f64);
    assert!(got_min.is_some(), "mapped min of slice should be ok");
    let (min, min_elem, min_idx) = got_min.clone().unwrap();
    assert!(
        min == 2.0 && min_elem == "aa" && min_idx == 0,
        "got {} {:?} {} {}",
        min,
        min_elem,
        min_idx,
        got_min.is_some()
    );

    let empty: Vec<String> = Vec::new();
    let empty_res = max_in_slice_mapped(&empty, |_elem: &String, _i: usize| 0.0);
    assert!(
        empty_res.is_none(),
        "mapped max of empty slice should be not ok"
    );
}

#[test]
fn test_sum_average_median() {
    let sum = sum_slice(&[1i64, 2, 3, 4]);
    assert!(sum == 10, "sum = {}, want 10", sum);

    let avg = average_slice(&[1i64, 2, 3, 4]);
    assert!(avg == 2.5, "avg = {}, want 2.5", avg);

    let empty: Vec<i64> = Vec::new();
    assert!(
        average_slice(&empty) == 0.0,
        "avg of empty slice should be 0"
    );

    let median = median_in_sorted_slice(&[1i64, 2, 3]);
    assert!(median == 2.0, "median = {}", median);

    let median2 = median_in_sorted_slice(&[1i64, 2, 3, 4]);
    assert!(median2 == 2.5, "median2 = {}", median2);
}

#[test]
fn test_mode_in_slice() {
    let modes = mode_in_slice(&[1i64, 2, 2, 3, 3, 4]);

    assert!(modes.len() == 2, "len = {}, want 2", modes.len());
    assert!(
        modes[0] == 2 && modes[1] == 3,
        "modes = {:?}, want [2 3]",
        modes
    );

    let empty = mode_in_slice(&Vec::<i64>::new());
    assert!(empty.is_empty(), "mode of empty slice should be nil");

    let unique = mode_in_slice(&[5i64, 6, 7]);
    assert!(
        unique.len() == 3,
        "all-unique len = {}, want 3",
        unique.len()
    );
}

#[test]
fn test_remove_duplicates_from_slice() {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    struct Item {
        x: i64,
        y: String,
    }

    let array: Vec<Item> = vec![
        Item {
            x: 1,
            y: "a".to_string(),
        },
        Item {
            x: 2,
            y: "b".to_string(),
        },
        Item {
            x: 1,
            y: "a".to_string(),
        },
        Item {
            x: 3,
            y: "c".to_string(),
        },
    ];

    let unique = remove_duplicates_from_slice(&array);

    assert!(unique.len() == 3, "len = {}, want 3", unique.len());
    assert!(
        unique[0].x == 1 && unique[1].x == 2 && unique[2].x == 3,
        "unique = {:?}",
        unique
    );
}

#[test]
fn test_normalize_radians() {
    assert!(
        nearly_equal(normalize_radians(3.0 * PI), PI, 1e-12),
        "normalize 3PI"
    );
    assert!(
        nearly_equal(normalize_radians(-PI / 2.0), 3.0 * PI / 2.0, 1e-12),
        "normalize -PI/2"
    );
    assert!(
        nearly_equal(normalize_radians(0.0), 0.0, 1e-12),
        "normalize 0"
    );
    assert!(
        normalize_radians(std::f64::consts::TAU) == 0.0,
        "normalize TAU"
    );
}

#[test]
fn test_get_min_distance_between_radians() {
    assert!(
        nearly_equal(get_min_distance_between_radians(0.0, PI), PI, 1e-12),
        "dist 0..PI"
    );
    assert!(
        nearly_equal(
            get_min_distance_between_radians(0.0, 3.0 * PI / 2.0),
            PI / 2.0,
            1e-12
        ),
        "dist 0..3PI/2"
    );
    assert!(
        get_min_distance_between_radians(0.0, 0.0) == 0.0,
        "dist 0..0"
    );
    assert!(
        nearly_equal(get_min_distance_between_radians(-PI, PI), 0.0, 1e-12),
        "dist -PI..PI"
    );
}

#[test]
fn test_binomial() {
    let cases: [(i64, i64, i64); 7] = [
        (5, 2, 10),
        (5, 0, 1),
        (5, 5, 1),
        (0, 0, 1),
        (6, 3, 20),
        (5, 6, 0),
        (5, -1, 0),
    ];

    for (n, k, want) in cases {
        let got = binomial(n, k);
        assert!(
            got == want,
            "binomial({}, {}) = {}, want {}",
            n,
            k,
            got,
            want
        );
    }
}

#[test]
fn test_calculate_square_size_fitting_container() {
    let size = calculate_square_size_fitting_container(100.0, 100.0, 4.0);
    assert!(size == 50.0, "100x100/4 = {}, want 50", size);

    let size2 = calculate_square_size_fitting_container(100.0, 50.0, 4.0);
    assert!(size2 == 25.0, "100x50/4 = {}, want 25", size2);

    let size3 = calculate_square_size_fitting_container(10.0, 10.0, 1.0);
    assert!(size3 == 10.0, "10x10/1 = {}, want 10", size3);
}

#[test]
fn test_round_to_power_of_two() {
    let cases: [(i64, i64); 6] = [(5, 8), (8, 8), (1, 1), (0, 0), (-3, 0), (1000, 1024)];

    for (n, want) in cases {
        let got = round_to_power_of_two(n);
        assert!(
            got == want,
            "round_to_power_of_two({}) = {}, want {}",
            n,
            got,
            want
        );
    }
}

#[test]
fn test_is_point_within_normalized_device_coordinates() {
    assert!(
        is_point_within_ndc(Vector3f {
            x: 0.5,
            y: 0.5,
            z: 0.5
        }),
        "inside NDC"
    );
    assert!(
        is_point_within_ndc(Vector3f {
            x: 1.0,
            y: 1.0,
            z: 1.0
        }),
        "on NDC boundary"
    );
    assert!(
        !is_point_within_ndc(Vector3f {
            x: 1.1,
            y: 0.0,
            z: 0.0
        }),
        "outside NDC x"
    );
    assert!(
        !is_point_within_ndc(Vector3f {
            x: 0.0,
            y: 0.0,
            z: -2.0
        }),
        "outside NDC z"
    );
}

#[test]
fn test_vector2f_missing_methods() {
    let a = Vector2f { x: 1.0, y: 1.0 };
    let b = Vector2f {
        x: 1.0,
        y: 1.0 + 1e-12,
    };
    assert!(
        vector_equals(a, b, Default_Equality_Tolerance),
        "equals within tolerance"
    );
    assert!(
        !vector_equals(a, Vector2f { x: 1.1, y: 1.0 }, Default_Equality_Tolerance),
        "not equals outside tolerance"
    );
    assert!(
        vector_is_zero_with_tolerance(Vector2f { x: 1e-12, y: 1e-12 }, Default_Equality_Tolerance),
        "is zero within tolerance"
    );
    assert!(
        !vector_is_zero_with_tolerance(Vector2f { x: 0.5, y: 0.0 }, Default_Equality_Tolerance),
        "not zero outside tolerance"
    );
    assert!(
        vector_is_unit(Vector2f { x: 0.0, y: 1.0 }, Default_Equality_Tolerance),
        "is unit"
    );
    assert!(
        !vector_is_unit(Vector2f { x: 2.0, y: 0.0 }, Default_Equality_Tolerance),
        "not unit"
    );

    let scaled = vector_scale_to(Vector2f { x: 0.0, y: 2.0 }, 1.0);
    assert!(
        vector_equals(
            scaled,
            Vector2f { x: 0.0, y: 1.0 },
            Default_Equality_Tolerance
        ),
        "scale_to = {}",
        scaled
    );

    assert!(
        vector_inside_radius(Vector2f { x: 1.0, y: 1.0 }, 2.0),
        "inside radius"
    );
    assert!(
        !vector_inside_radius(Vector2f { x: 3.0, y: 0.0 }, 2.0),
        "outside radius"
    );

    let polar = vector2f_from_polar(0.0, 2.0);
    assert!(
        vector_equals(
            polar,
            Vector2f { x: 2.0, y: 0.0 },
            Default_Equality_Tolerance
        ),
        "from_polar = {}",
        polar
    );

    let mut gen = Random_Generator::from_seed(0x9E37_79B9_7F4A_7C15);
    let dir: [f32; 3] = vector_random_direction(&mut gen);
    assert!(
        vector_is_unit(Vector3f::from_parts(dir), 1e-5),
        "random direction is unit"
    );
}

#[test]
fn test_vector2f_get_intersection() {
    let (pt, ok) = vector2f_get_intersection(
        Vector2f { x: 0.0, y: 0.0 },
        Vector2f { x: 2.0, y: 2.0 },
        Vector2f { x: 0.0, y: 2.0 },
        Vector2f { x: 2.0, y: 0.0 },
    );
    assert!(ok, "intersection should be found");
    assert!(
        vector_equals(pt, Vector2f { x: 1.0, y: 1.0 }, Default_Equality_Tolerance),
        "intersection = {}, want (1,1)",
        pt
    );

    let (_pt, no_ok) = vector2f_get_intersection(
        Vector2f { x: 0.0, y: 0.0 },
        Vector2f { x: 1.0, y: 1.0 },
        Vector2f { x: 0.0, y: 1.0 },
        Vector2f { x: 1.0, y: 2.0 },
    );
    assert!(!no_ok, "parallel segments should not intersect");
}

#[test]
fn test_vector3f_basics() {
    let a = Vector3f {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let b = Vector3f {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };

    assert!(
        a + b
            == Vector3f {
                x: 1.0,
                y: 1.0,
                z: 0.0
            },
        "add"
    );
    assert!(
        a - b
            == Vector3f {
                x: 1.0,
                y: -1.0,
                z: 0.0
            },
        "sub"
    );
    assert!(
        a * 3.0
            == Vector3f {
                x: 3.0,
                y: 0.0,
                z: 0.0
            },
        "mul_n"
    );
    assert!(
        vector_cross3(a, b)
            == Vector3f {
                x: 0.0,
                y: 0.0,
                z: 1.0
            },
        "cross"
    );
    assert!(a.dot(b) == 0.0, "dot");
    assert!(
        Vector3f {
            x: 3.0,
            y: 4.0,
            z: 0.0
        }
        .length()
            == 5.0,
        "length"
    );
    assert!(
        Vector3f {
            x: 0.0,
            y: 2.0,
            z: 0.0
        }
        .normalize()
            == Vector3f {
                x: 0.0,
                y: 1.0,
                z: 0.0
            },
        "unit"
    );

    let rot = vector3f_rotate(a, std::f32::consts::PI / 2.0, Vector3f_Axis::z);
    assert!(
        vector_equals(
            rot,
            Vector3f {
                x: 0.0,
                y: 1.0,
                z: 0.0
            },
            1e-5
        ),
        "rotate z = {}",
        rot
    );

    let normal = vector3f_normal(
        Vector3f {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    );
    assert!(
        vector_equals(
            normal,
            Vector3f {
                x: 0.0,
                y: 0.0,
                z: 1.0
            },
            1e-12
        ),
        "normal = {}",
        normal
    );

    let deg = vector3f_normal(
        Vector3f {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    assert!(
        deg == Vector3f::default(),
        "degenerate triangle normal is zero"
    );

    assert!(
        vector_is_zero(Vector3f {
            x: 1e-12,
            y: 0.0,
            z: 0.0
        }),
        "is zero within tolerance"
    );
    assert!(
        vector_is_unit(
            Vector3f {
                x: 0.0,
                y: 1.0,
                z: 0.0
            },
            Default_Equality_Tolerance
        ),
        "is unit"
    );
}

#[test]
fn test_bezier() {
    let pts3 = [
        Vector3f {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vector3f {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    let mid = vector_bezier(&pts3, 0.5);
    assert!(
        vector_equals(
            mid,
            Vector3f {
                x: 1.0,
                y: 0.0,
                z: 0.0
            },
            1e-12
        ),
        "vector_bezier mid = {}",
        mid
    );

    let start = vector_bezier(&pts3, 0.0);
    assert!(
        vector_equals(
            start,
            Vector3f {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            1e-12
        ),
        "vector_bezier start"
    );
    let end = vector_bezier(&pts3, 1.0);
    assert!(
        vector_equals(
            end,
            Vector3f {
                x: 2.0,
                y: 0.0,
                z: 0.0
            },
            1e-12
        ),
        "vector_bezier end"
    );

    let pts2 = [Vector2f { x: 0.0, y: 0.0 }, Vector2f { x: 2.0, y: 2.0 }];
    let mid2 = vector_bezier(&pts2, 0.5);
    assert!(
        vector_equals(mid2, Vector2f { x: 1.0, y: 1.0 }, 1e-12),
        "bezier_2d mid = {}",
        mid2
    );
}

#[test]
fn test_circle() {
    let c = Circle {
        center: Vector2f { x: 0.0, y: 0.0 },
        radius: 5.0,
    };

    // Area, circumference, diameter.
    assert!(
        (circle_area(c) - 25.0 * std::f32::consts::PI).abs() < 1e-9,
        "area = {}",
        circle_area(c)
    );
    assert!(
        (circle_circumference(c) - 10.0 * std::f32::consts::PI).abs() < 1e-5,
        "circumference = {}",
        circle_circumference(c)
    );
    assert!(circle_diameter(c) == 10.0, "diameter should be 10");

    // Point containment (boundary inclusive).
    assert!(
        circle_contains_point(c, Vector2f { x: 0.0, y: 0.0 }),
        "center should be inside"
    );
    assert!(
        circle_contains_point(c, Vector2f { x: 5.0, y: 0.0 }),
        "boundary point should be inside"
    );
    assert!(
        circle_contains_point(c, Vector2f { x: 3.0, y: 4.0 }),
        "point on boundary should be inside"
    );
    assert!(
        !circle_contains_point(c, Vector2f { x: 5.1, y: 0.0 }),
        "point just outside should not be inside"
    );
    assert!(
        !circle_contains_point(c, Vector2f { x: 10.0, y: 10.0 }),
        "far point should not be inside"
    );

    // Circle-circle containment and intersection.
    let inner = Circle {
        center: Vector2f { x: 1.0, y: 0.0 },
        radius: 2.0,
    };
    let overlapping = Circle {
        center: Vector2f { x: 7.0, y: 0.0 },
        radius: 4.0,
    };
    let disjoint = Circle {
        center: Vector2f { x: 20.0, y: 0.0 },
        radius: 1.0,
    };
    assert!(
        circle_contains(c, inner),
        "inner circle should be contained"
    );
    assert!(
        !circle_contains(inner, c),
        "containment should not be symmetric here"
    );
    assert!(
        circle_intersects(c, overlapping),
        "overlapping circles should intersect"
    );
    assert!(
        !circle_intersects(c, disjoint),
        "disjoint circles should not intersect"
    );
    assert!(
        circle_intersects(c, inner),
        "contained circle should also intersect"
    );
    assert!(
        c == Circle {
            center: Vector2f { x: 0.0, y: 0.0 },
            radius: 5.0
        },
        "equal circles should compare equal"
    );

    // Circle vs rectangle.
    let r_inside = Rectangle {
        x: 0.0,
        y: 0.0,
        w: 2.0,
        h: 2.0,
    };
    let r_overlap = Rectangle {
        x: 4.0,
        y: 0.0,
        w: 2.0,
        h: 2.0,
    };
    let r_far = Rectangle {
        x: 20.0,
        y: 20.0,
        w: 1.0,
        h: 1.0,
    };
    assert!(
        circle_contains_rectangle(c, r_inside),
        "small rectangle near center should be contained"
    );
    assert!(
        circle_intersects_rectangle(c, r_inside),
        "contained rectangle should intersect"
    );
    assert!(
        circle_intersects_rectangle(c, r_overlap),
        "overlapping rectangle should intersect"
    );
    assert!(
        !circle_intersects_rectangle(c, r_far),
        "far rectangle should not intersect"
    );
    assert!(
        !circle_contains_rectangle(c, r_overlap),
        "partially overlapping rectangle should not be contained"
    );

    // Circle vs segment.
    assert!(
        circle_intersects_segment(
            c,
            Vector2f { x: -10.0, y: 0.0 },
            Vector2f { x: 10.0, y: 0.0 }
        ),
        "segment through the circle should intersect"
    );
    assert!(
        circle_intersects_segment(c, Vector2f { x: 5.0, y: 5.0 }, Vector2f { x: 5.0, y: -5.0 }),
        "tangent segment should intersect"
    );
    assert!(
        !circle_intersects_segment(
            c,
            Vector2f { x: 10.0, y: 0.0 },
            Vector2f { x: 20.0, y: 0.0 }
        ),
        "segment past the circle should not intersect"
    );
    assert!(
        !circle_intersects_segment(
            c,
            Vector2f { x: -10.0, y: 10.0 },
            Vector2f { x: 10.0, y: 10.0 }
        ),
        "segment above the circle should not intersect"
    );

    // to_string round trip sanity.
    let s = circle_to_string(c);
    assert!(
        !s.is_empty(),
        "circle_to_string should return a non-empty string"
    );
}

#[test]
fn test_triangle() {
    let tri: Triangle = [
        Vector2f { x: 0.0, y: 0.0 },
        Vector2f { x: 4.0, y: 0.0 },
        Vector2f { x: 0.0, y: 3.0 },
    ];

    // Area: right triangle with legs 4 and 3 -> 6.
    assert!(
        (triangle_area(tri) - 6.0).abs() < 1e-9,
        "area = {}",
        triangle_area(tri)
    );

    // Point containment (boundary inclusive), both winding orders.
    assert!(
        triangle_contains_point(tri, Vector2f { x: 1.0, y: 1.0 }),
        "interior point should be inside"
    );
    assert!(
        triangle_contains_point(tri, Vector2f { x: 0.0, y: 0.0 }),
        "vertex should be inside"
    );
    assert!(
        triangle_contains_point(tri, Vector2f { x: 2.0, y: 0.0 }),
        "edge point should be inside"
    );
    assert!(
        triangle_contains_point(tri, Vector2f { x: 0.0, y: 1.5 }),
        "edge point should be inside"
    );
    assert!(
        !triangle_contains_point(tri, Vector2f { x: 3.0, y: 3.0 }),
        "point outside should not be inside"
    );
    assert!(
        !triangle_contains_point(tri, Vector2f { x: -1.0, y: 0.0 }),
        "point outside should not be inside"
    );

    let reversed: Triangle = [
        Vector2f { x: 0.0, y: 0.0 },
        Vector2f { x: 0.0, y: 3.0 },
        Vector2f { x: 4.0, y: 0.0 },
    ];
    assert!(
        triangle_contains_point(reversed, Vector2f { x: 1.0, y: 1.0 }),
        "interior point should be inside regardless of winding"
    );

    // Triangle-triangle intersection.
    let t2_overlap: Triangle = [
        Vector2f { x: 2.0, y: 0.0 },
        Vector2f { x: 6.0, y: 0.0 },
        Vector2f { x: 2.0, y: 3.0 },
    ];
    assert!(
        triangle_intersects(tri, t2_overlap),
        "overlapping triangles should intersect"
    );

    let t2_edge: Triangle = [
        Vector2f { x: 0.0, y: 3.0 },
        Vector2f { x: 4.0, y: 0.0 },
        Vector2f { x: 4.0, y: 3.0 },
    ];
    assert!(
        triangle_intersects(tri, t2_edge),
        "triangles sharing an edge should intersect"
    );

    let t2_inside: Triangle = [
        Vector2f { x: 1.0, y: 0.5 },
        Vector2f { x: 1.5, y: 0.5 },
        Vector2f { x: 1.0, y: 1.0 },
    ];
    assert!(
        triangle_intersects(tri, t2_inside),
        "contained triangle should intersect"
    );

    let t2_disjoint: Triangle = [
        Vector2f { x: 10.0, y: 10.0 },
        Vector2f { x: 11.0, y: 10.0 },
        Vector2f { x: 10.0, y: 11.0 },
    ];
    assert!(
        !triangle_intersects(tri, t2_disjoint),
        "disjoint triangles should not intersect"
    );

    let t2_corner: Triangle = [
        Vector2f { x: 4.0, y: 0.0 },
        Vector2f { x: 8.0, y: 0.0 },
        Vector2f { x: 4.0, y: 4.0 },
    ];
    assert!(
        triangle_intersects(tri, t2_corner),
        "triangles touching at a vertex should intersect"
    );

    // to_string sanity.
    let s = triangle_to_string(tri);
    assert!(
        !s.is_empty(),
        "triangle_to_string should return a non-empty string"
    );
}
