// A simple 2D triangle type and associated analytical geometry operations:
// area, point containment, and triangle-triangle intersection tests.
//
// Port adaptation: the original's Triangle :: [3]Vector2f becomes a Rust type alias to
// [Vector2f; 3]; linalg.cross on 2D vectors is the vector_cross2 scalar.

use crate::vector::{vector2f_normal, vector_cross2, Vector, Vector2f};

// Triangle represents a triangle in 2D space defined by its three vertices.
pub type Triangle = [Vector2f; 3];

// triangle_area returns the area of the triangle. The result is always
// non-negative.
pub fn triangle_area(t: Triangle) -> f32 {
    let cross = (t[1].x - t[0].x) * (t[2].y - t[0].y) - (t[1].y - t[0].y) * (t[2].x - t[0].x);
    cross.abs() / 2.0
}

// triangle_to_string returns a human-readable representation of the triangle.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
// Port adaptation: the original result string is caller-freed; the Rust String is
// owned and simply dropped. The three %v verbs only consume t[0].x, t[0].y and
// t[1].x, and the original's fmt appends the %!(EXTRA …) tail for the remaining
// arguments — verified with the compiler, reproduced verbatim here.
pub fn triangle_to_string(t: Triangle) -> String {
    // The original: fmt.aprintf("Triangle{{%v, %v, %v}}", t[0].x, t[0].y, t[1].x,
    // t[1].y, t[2].x, t[2].y).
    format!(
        "Triangle{{{}, {}, {}}}%!(EXTRA {}, {}, {})",
        t[0].x, t[0].y, t[1].x, t[1].y, t[2].x, t[2].y,
    )
}

// triangle_equals reports whether the two triangles have the same vertices in
// the same order.
pub fn triangle_equals(a: Triangle, b: Triangle) -> bool {
    a[0] == b[0] && a[1] == b[1] && a[2] == b[2]
}

// triangle_contains_point reports whether the point p lies inside or on the
// boundary of the triangle, regardless of the winding order of its vertices.
pub fn triangle_contains_point(t: Triangle, p: Vector2f) -> bool {
    let s1 = vector_cross2(p - t[0], t[1] - t[0]);
    let s2 = vector_cross2(p - t[1], t[2] - t[1]);
    let s3 = vector_cross2(p - t[2], t[0] - t[2]);

    let has_negative = s1 < 0.0 || s2 < 0.0 || s3 < 0.0;
    let has_positive = s1 > 0.0 || s2 > 0.0 || s3 > 0.0;

    !(has_negative && has_positive)
}

// triangle_intersects reports whether the two triangles overlap, including
// touching boundaries and full containment. The test uses the separating axis
// theorem: every edge of both triangles is tried as a separating axis, and the
// triangles are considered intersecting when no axis separates them.
pub fn triangle_intersects(a: Triangle, b: Triangle) -> bool {
    // Each edge of both triangles is a candidate separating axis. The edge
    // normal is used as the projection axis.
    let tris = [a, b];
    for t in tris {
        for i in 0..3 {
            let edge = t[(i + 1) % 3] - t[i];
            let axis = vector2f_normal(edge);

            let (min_a, max_a) = project(a, axis);
            let (min_b, max_b) = project(b, axis);

            if max_a < min_b || max_b < min_a {
                return false;
            }
        }
    }

    true
}

// Each edge of both triangles is a candidate separating axis. The edge
// normal is used as the projection axis. Project the given triangle onto the
// given axis and return its extent along that axis.
fn project(vertices: Triangle, axis: Vector2f) -> (f32, f32) {
    let mut min_proj = vertices[0].dot(axis);
    let mut max_proj = min_proj;
    for i in 1..3 {
        let d = vertices[i].dot(axis);
        if d < min_proj {
            min_proj = d;
        }
        if d > max_proj {
            max_proj = d;
        }
    }
    (min_proj, max_proj)
}
