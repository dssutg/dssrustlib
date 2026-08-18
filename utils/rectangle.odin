// A simple 2D axis-aligned rectangle type and associated geometry operations.
// This is a port of the Rectangle class from the original math.tsx.
package utils

import "core:fmt"
import "core:math"

// Rectangle represents an axis-aligned rectangle defined by its top-left corner
// (x, y) and its width and height.
Rectangle :: struct($T: typeid) {
	x, y, w, h: T,
}

// rectangle_get_identity returns the identity rectangle at (0,0) with size
// (1,1).
rectangle_get_identity :: proc($T: typeid) -> Rectangle(T) {
	return {0, 0, 1, 1}
}

// rectangle_area returns the area of the rectangle.
rectangle_area :: proc(r: Rectangle($T)) -> T {
	return r.w * r.h
}

// rectangle_perimeter returns the perimeter of the rectangle.
rectangle_perimeter :: proc(r: Rectangle($T)) -> T {
	return 2 * (r.w + r.h)
}

// rectangle_get_start_point returns the top-left corner of the rectangle.
rectangle_get_start_point :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x, r.y}
}

// rectangle_get_start_point_excluding_start_boundary returns the point one
// step inside the top-left corner, i.e. (x + 1, y + 1).
rectangle_get_start_point_excluding_start_boundary :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + 1, r.y + 1}
}

// rectangle_get_end_point returns the point at the bottom-right corner of the
// rectangle, i.e. (x + width, y + height).
rectangle_get_end_point :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w, r.y + r.h}
}

// rectangle_get_end_point_excluding_end_boundary returns the point one step
// inside the bottom-right corner, i.e. (x + width - 1, y + height - 1).
rectangle_get_end_point_excluding_end_boundary :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w - 1, r.y + r.h - 1}
}

// rectangle_center returns the center point of the rectangle.
rectangle_center :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w / 2, r.y + r.h / 2}
}

// rectangle_hypot returns the length of the rectangle diagonal.
rectangle_hypot :: proc(r: Rectangle($T)) -> T {
	return math.hypot(r.w, r.h)
}

// rectangle_to_string returns a human-readable representation of the rectangle.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
rectangle_to_string :: proc(r: Rectangle($T), allocator := context.allocator) -> string {
	return fmt.aprintf(
		"Rectangle{{x=%g, y=%g, w=%g, h=%g}}",
		r.x,
		r.y,
		r.w,
		r.h,
		allocator = allocator,
	)
}

// rectangle_equals reports whether the two rectangles are exactly equal.
rectangle_equals :: proc(a, b: Rectangle($T)) -> bool {
	return a.x == b.x && a.y == b.y && a.w == b.w && a.h == b.h
}

// rectangle_contains_point reports whether the given point is inside the
// rectangle. The left and top boundaries are inclusive, the right and bottom
// boundaries are exclusive.
rectangle_contains_point :: proc(r: Rectangle($T), p: Vector2f) -> bool {
	return p.x >= r.x && p.x < r.x + r.w && p.y >= r.y && p.y < r.y + r.h
}

// rectangle_contains_rect reports whether the other rectangle is fully contained in
// r, boundaries inclusive.
rectangle_contains_rect :: proc(r, other: Rectangle($T)) -> bool {
	return(
		other.x >= r.x &&
		other.x + other.w <= r.x + r.w &&
		other.y >= r.y &&
		other.y + other.h <= r.y + r.h \
	)
}

// rectangle_intersects reports whether the two rectangles overlap,
// boundaries inclusive.
rectangle_intersects :: proc(r, other: Rectangle($T)) -> bool {
	return(
		other.x <= r.x + r.w &&
		other.x + other.w >= r.x &&
		other.y <= r.y + r.h &&
		other.y + other.h >= r.y \
	)
}
