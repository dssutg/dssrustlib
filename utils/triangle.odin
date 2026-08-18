// A simple 2D triangle type and associated analytical geometry operations:
// area, point containment, and triangle-triangle intersection tests.
package utils

import "core:fmt"
import "core:math"
import "core:math/linalg"

// Triangle represents a triangle in 2D space defined by its three vertices.
Triangle :: struct {
	a, b, c: Vector2f,
}

// triangle_vertices returns the three vertices of the triangle as a fixed
// array for convenient iteration.
triangle_vertices :: proc(t: Triangle) -> [3]Vector2f {
	return [3]Vector2f{t.a, t.b, t.c}
}

// triangle_area returns the area of the triangle. The result is always
// non-negative.
triangle_area :: proc(t: Triangle) -> f32 {
	cross := (t.b.x - t.a.x) * (t.c.y - t.a.y) - (t.b.y - t.a.y) * (t.c.x - t.a.x)
	return math.abs(cross) / 2
}

// triangle_to_string returns a human-readable representation of the triangle.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
triangle_to_string :: proc(t: Triangle, allocator := context.allocator) -> string {
	return fmt.aprintf(
		"Triangle{{%v, %v, %v}}",
		t.a.x,
		t.a.y,
		t.b.x,
		t.b.y,
		t.c.x,
		t.c.y,
		allocator = allocator,
	)
}

// triangle_equals reports whether the two triangles have the same vertices in
// the same order.
triangle_equals :: proc(a, b: Triangle) -> bool {
	return a.a == b.a && a.b == b.b && a.c == b.c
}

// triangle_contains_point reports whether the point p lies inside or on the
// boundary of the triangle, regardless of the winding order of its vertices.
triangle_contains_point :: proc(t: Triangle, p: Vector2f) -> bool {
	s1 := linalg.cross(p - t.a, t.b - t.a)
	s2 := linalg.cross(p - t.b, t.c - t.b)
	s3 := linalg.cross(p - t.c, t.a - t.c)

	has_negative := s1 < 0 || s2 < 0 || s3 < 0
	has_positive := s1 > 0 || s2 > 0 || s3 > 0

	return !(has_negative && has_positive)
}

// triangle_intersects reports whether the two triangles overlap, including
// touching boundaries and full containment. The test uses the separating axis
// theorem: every edge of both triangles is tried as a separating axis, and the
// triangles are considered intersecting when no axis separates them.
triangle_intersects :: proc(a, b: Triangle) -> bool {
	vertices_a := triangle_vertices(a)
	vertices_b := triangle_vertices(b)

	// Project the given triangle onto the given axis and return its extent
	// along that axis.
	project :: proc(vertices: [3]Vector2f, axis: Vector2f) -> (min_proj, max_proj: f32) {
		min_proj = linalg.dot(vertices[0], axis)
		max_proj = min_proj
		for i in 1 ..< 3 {
			d := linalg.dot(vertices[i], axis)
			min_proj = min(min_proj, d)
			max_proj = max(max_proj, d)
		}
		return
	}

	// Each edge of both triangles is a candidate separating axis. The edge
	// normal is used as the projection axis.
	tris := [2][3]Vector2f{vertices_a, vertices_b}
	for t in tris {
		for i in 0 ..< 3 {
			edge := t[(i + 1) % 3] - t[i]
			axis := vector2f_normal(edge)

			min_a, max_a := project(vertices_a, axis)
			min_b, max_b := project(vertices_b, axis)

			if max_a < min_b || max_b < min_a {
				return false
			}
		}
	}

	return true
}
