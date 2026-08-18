// A simple 2D circle type and associated analytical geometry operations:
// containment and intersection tests against points, other circles,
// axis-aligned rectangles, and line segments.
package utils

import "core:fmt"
import "core:math"
import "core:math/linalg"

// Circle represents a circle defined by its center point and radius.
Circle :: struct {
	center: Vector2f,
	radius: f32,
}

// new_circle returns a new Circle with the given center and radius.
new_circle :: proc(center: Vector2f, radius: f32) -> Circle {
	return Circle{center, radius}
}

// circle_area returns the area of the circle.
circle_area :: proc(c: Circle) -> f32 {
	return math.PI * c.radius * c.radius
}

// circle_circumference returns the circumference of the circle.
circle_circumference :: proc(c: Circle) -> f32 {
	return math.TAU * c.radius
}

// circle_diameter returns the diameter of the circle.
circle_diameter :: proc(c: Circle) -> f32 {
	return 2 * c.radius
}

// circle_to_string returns a human-readable representation of the circle.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
circle_to_string :: proc(c: Circle, allocator := context.allocator) -> string {
	return fmt.aprintf("Circle{{center=%v, radius=%v}}", c.center, c.radius, allocator = allocator)
}

// circle_contains_point reports whether the given point lies inside or on the
// boundary of the circle.
circle_contains_point :: proc(c: Circle, point: Vector2f) -> bool {
	return linalg.vector_length2(point - c.center) <= c.radius * c.radius
}

// circle_contains reports whether the other circle is fully contained in c,
// boundaries inclusive.
circle_contains :: proc(c, other: Circle) -> bool {
	if c.radius < other.radius {
		return false
	}
	max_distance := c.radius - other.radius
	return linalg.vector_length2(other.center - c.center) <= max_distance * max_distance
}

// circle_intersects reports whether the two circles overlap, boundaries
// inclusive.
circle_intersects :: proc(a, b: Circle) -> bool {
	radius_sum := a.radius + b.radius
	return linalg.vector_length2(b.center - a.center) <= radius_sum * radius_sum
}

// circle_contains_rectangle reports whether the axis-aligned rectangle is fully
// contained in the circle, boundaries inclusive.
circle_contains_rectangle :: proc(c: Circle, r: Rectangle($T)) -> bool {
	return(
		circle_contains_point(c, {r.x, r.y}) &&
		circle_contains_point(c, {r.x + r.w, r.y}) &&
		circle_contains_point(c, {r.x, r.y + r.h}) &&
		circle_contains_point(c, {r.x + r.w, r.y + r.h}) \
	)
}

// circle_intersects_rectangle reports whether the circle overlaps the
// axis-aligned rectangle, boundaries inclusive. This is tested by checking
// whether the closest point of the rectangle to the circle center lies within
// the circle radius.
circle_intersects_rectangle :: proc(c: Circle, r: Rectangle($T)) -> bool {
	closest := Vector2f{clamp(c.center.x, r.x, r.x + r.w), clamp(c.center.y, r.y, r.y + r.h)}
	return linalg.vector_length2(c.center - closest) <= c.radius * c.radius
}

// circle_intersects_segment reports whether the line segment from a to b
// intersects the circle, boundaries inclusive. The test uses the perpendicular
// distance from the segment to the circle center, clamped to the segment
// endpoints.
circle_intersects_segment :: proc(c: Circle, a, b: Vector2f) -> bool {
	ab := b - a
	ac := c.center - a

	length_squared := linalg.vector_length2(ab)
	t := f32(0.0)
	if length_squared > 0 {
		t = clamp(linalg.dot(ac, ab) / length_squared, 0, 1)
	}

	closest := a + ab * t
	return linalg.length2(c.center - closest) <= c.radius * c.radius
}
