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

rectangle_identity :: proc($T: typeid) -> Rectangle(T) {return {0, 0, 1, 1}}
rectangle_area :: proc(r: Rectangle($T)) -> T {return r.w * r.h}
rectangle_perimeter :: proc(r: Rectangle($T)) -> T {return 2 * (r.w + r.h)}
rectangle_get_start_point :: proc(r: Rectangle($T)) -> Vector2f {return {r.x, r.y}}

rectangle_get_start_point_excluding_start_boundary :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + 1, r.y + 1}
}

rectangle_get_end_point :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w, r.y + r.h}
}

rectangle_get_end_point_excluding_end_boundary :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w - 1, r.y + r.h - 1}
}

rectangle_center :: proc(r: Rectangle($T)) -> Vector2f {
	return {r.x + r.w / 2, r.y + r.h / 2}
}

rectangle_hypot :: proc(r: Rectangle($T)) -> T {return math.hypot(r.w, r.h)}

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

rectangle_equals :: proc(a, b: Rectangle($T)) -> bool {
	return a.x == b.x && a.y == b.y && a.w == b.w && a.h == b.h
}

rectangle_contains_point :: proc(r: Rectangle($T), p: Vector2f) -> bool {
	return p.x >= r.x && p.x < r.x + r.w && p.y >= r.y && p.y < r.y + r.h
}

rectangle_contains_rect :: proc(r, other: Rectangle($T)) -> bool {
	return(
		other.x >= r.x &&
		other.x + other.w <= r.x + r.w &&
		other.y >= r.y &&
		other.y + other.h <= r.y + r.h \
	)
}

rectangle_intersects :: proc(r, other: Rectangle($T)) -> bool {
	return(
		other.x <= r.x + r.w &&
		other.x + other.w >= r.x &&
		other.y <= r.y + r.h &&
		other.y + other.h >= r.y \
	)
}
