// A simple 2D float-based vector type and associated operations such as
// creation, arithmetic, geometry, and transforms.
package utils

import "core:fmt"
import "core:math"
import "core:strings"

// Vector2f represents a point or direction in 2D space using float64
// coordinates.
Vector2f :: struct {
	x: f64,
	y: f64,
}

// new_vector2f returns a new Vector2f with the given X and Y components.
new_vector2f :: proc(x, y: f64) -> Vector2f {
	return Vector2f{x, y}
}

// new_zero_vector2f returns the zero vector (0,0).
new_zero_vector2f :: proc() -> Vector2f {
	return Vector2f{0, 0}
}

// new_nan_vector2f returns a vector whose components are both NaN.
new_nan_vector2f :: proc() -> Vector2f {
	return Vector2f{math.nan_f64(), math.nan_f64()}
}

// new_vector2f_from_radians constructs a unit vector from an angle in radians. The
// X component is cos(radians), the Y component is sin(radians).
new_vector2f_from_radians :: proc(radians: f64) -> Vector2f {
	s, c := math.sincos(radians)
	return Vector2f{c, s}
}

// vector2f_is_nan reports whether either component of the vector is NaN.
vector2f_is_nan :: proc(a: Vector2f) -> bool {
	return math.is_nan(a.x) || math.is_nan(a.y)
}

// vector2f_is_zero reports whether both X and Y components are exactly zero.
vector2f_is_zero :: proc(a: Vector2f) -> bool {
	return a.x == 0 && a.y == 0
}

// vector2f_copy returns a new Vector2f with the same components as a.
vector2f_copy :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{a.x, a.y}
}

// vector2f_to_string returns a human-readable representation of the vector.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
vector2f_to_string :: proc(a: Vector2f, allocator := context.allocator) -> string {
	return strings.clone(fmt.tprintf("Vector2f{{%g, %g}}", a.x, a.y), allocator)
}

// vector2f_add returns the component-wise sum of a and b.
vector2f_add :: proc(a, b: Vector2f) -> Vector2f {
	return Vector2f{a.x + b.x, a.y + b.y}
}

// vector2f_sub returns the component-wise difference a - b.
vector2f_sub :: proc(a, b: Vector2f) -> Vector2f {
	return Vector2f{a.x - b.x, a.y - b.y}
}

// vector2f_mul returns the component-wise product of a and b.
vector2f_mul :: proc(a, b: Vector2f) -> Vector2f {
	return Vector2f{a.x * b.x, a.y * b.y}
}

// vector2f_mul_n returns a vector whose components are a scaled by scalar n.
vector2f_mul_n :: proc(a: Vector2f, n: f64) -> Vector2f {
	return Vector2f{a.x * n, a.y * n}
}

// vector2f_neg returns the negation of the vector (-X, -Y).
vector2f_neg :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{-a.x, -a.y}
}

// vector2f_length returns the Euclidean norm (magnitude) of the vector.
vector2f_length :: proc(a: Vector2f) -> f64 {
	return math.hypot(a.x, a.y)
}

// vector2f_sqrlen returns the squared length X^2 + Y^2.
vector2f_sqrlen :: proc(a: Vector2f) -> f64 {
	return a.x * a.x + a.y * a.y
}

// vector2f_unit returns a unit vector in the same direction as a.
// If a has zero length, it returns a NaN vector.
vector2f_unit :: proc(a: Vector2f) -> Vector2f {
	length := math.hypot(a.x, a.y)
	if length == 0 {
		return new_nan_vector2f()
	}
	return Vector2f{a.x / length, a.y / length}
}

// vector2f_dot returns the dot (inner) product of a and b.
vector2f_dot :: proc(a, b: Vector2f) -> f64 {
	return a.x * b.x + a.y * b.y
}

// vector2f_cross returns the scalar 2D cross product a and b, which is X1*Y2 - Y1*X2.
vector2f_cross :: proc(a, b: Vector2f) -> f64 {
	return a.x * b.y - a.y * b.x
}

// vector2f_polar_angle returns the angle in radians from the +X axis to the vector.
vector2f_polar_angle :: proc(a: Vector2f) -> f64 {
	return math.atan2(a.y, a.x)
}

// vector2f_polar returns the polar coordinates (radius, radians) of the vector.
vector2f_polar :: proc(a: Vector2f) -> (radius: f64, radians: f64) {
	radius = math.hypot(a.y, a.x)
	radians = math.atan2(a.y, a.x)
	return
}

// vector2f_angle_between returns the angle in radians between a and b.
// If either vector has zero length, it returns NaN.
vector2f_angle_between :: proc(a, b: Vector2f) -> f64 {
	dot := a.x * b.x + a.y * b.y
	lengths := math.hypot(a.x, a.y) * math.hypot(b.x, b.y)
	if lengths == 0 {
		return math.nan_f64()
	}
	return math.acos(dot / lengths)
}

// vector2f_distance_to returns the Euclidean distance from a to b.
vector2f_distance_to :: proc(a, b: Vector2f) -> f64 {
	return math.hypot(b.x - a.x, b.y - a.y)
}

// vector2f_lerp returns the linear interpolation between a and b by t in [0,1].
vector2f_lerp :: proc(a, b: Vector2f, t: f64) -> Vector2f {
	return Vector2f{a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t}
}

// vector2f_rotate returns the vector a rotated by the given radians about the origin.
vector2f_rotate :: proc(a: Vector2f, radians: f64) -> Vector2f {
	s, c := math.sincos(radians)
	return Vector2f{a.x * c - a.y * s, a.x * s + a.y * c}
}

// vector2f_rotate_around rotates a by radians about the given point.
vector2f_rotate_around :: proc(a, point: Vector2f, radians: f64) -> Vector2f {
	dx := a.x - point.x
	dy := a.y - point.y

	s, c := math.sincos(radians)

	rx := (dx * c - dy * s) + point.x
	ry := (dx * s + dy * c) + point.y

	return Vector2f{rx, ry}
}

// vector2f_clamp_length returns a vector in the same direction as a with length clamped
// to max_length. If |a| <= max_length, a is returned unchanged.
vector2f_clamp_length :: proc(a: Vector2f, max_length: f64) -> Vector2f {
	length := math.hypot(a.x, a.y)

	if length != 0 && length > max_length {
		ratio := max_length / length
		return Vector2f{a.x * ratio, a.y * ratio}
	}

	return Vector2f{a.x, a.y}
}

// vector2f_project returns the projection of a onto the vector 'onto'. If 'onto' has
// zero length, a NaN vector is returned.
vector2f_project :: proc(a, onto: Vector2f) -> Vector2f {
	onto_dot := onto.x * onto.x + onto.y * onto.y

	if onto_dot == 0 {
		return new_nan_vector2f()
	}

	dot_ratio := (a.x * onto.x + a.y * onto.y) / onto_dot

	return Vector2f{onto.x * dot_ratio, onto.y * dot_ratio}
}

// vector2f_reflect returns the reflection of a around the given normal vector. The
// normal is assumed to be normalized (unit length).
vector2f_reflect :: proc(a, normal: Vector2f) -> Vector2f {
	dot := a.x * normal.x + a.y * normal.y
	return Vector2f{a.x - normal.x * 2 * dot, a.y - normal.y * 2 * dot}
}

// vector2f_normal returns a vector perpendicular to a, rotated +90 degrees (-Y, X).
vector2f_normal :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{-a.y, a.x}
}

// vector2f_abs returns a vector whose components are the absolute values of a's components.
vector2f_abs :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{math.abs(a.x), math.abs(a.y)}
}

// vector2f_sign returns a vector of the signs of a's components: -1 for negative, +1 for
// positive, and 0 for zero.
vector2f_sign :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{sign(a.x), sign(a.y)}
}

// vector2f_min_component returns the smaller of the X and Y components.
vector2f_min_component :: proc(a: Vector2f) -> f64 {
	return math.min(a.x, a.y)
}

// vector2f_max_component returns the larger of the X and Y components.
vector2f_max_component :: proc(a: Vector2f) -> f64 {
	return math.max(a.x, a.y)
}

// vector2f_aspect returns the aspect ratio X / Y. If Y is zero, it returns NaN.
vector2f_aspect :: proc(a: Vector2f) -> f64 {
	if a.y == 0 {
		return math.nan_f64()
	}
	return a.x / a.y
}

// vector2f_trunc returns a vector whose components are truncated toward zero.
vector2f_trunc :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{math.trunc(a.x), math.trunc(a.y)}
}

// vector2f_floor returns a vector whose components are rounded down to the nearest
// integers.
vector2f_floor :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{math.floor(a.x), math.floor(a.y)}
}

// vector2f_round returns a vector whose components are rounded to the nearest integers.
vector2f_round :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{math.round(a.x), math.round(a.y)}
}

// vector2f_ceil returns a vector whose components are rounded up to the nearest integers.
vector2f_ceil :: proc(a: Vector2f) -> Vector2f {
	return Vector2f{math.ceil(a.x), math.ceil(a.y)}
}

// vector2f_snapped_round rounds each component of a to the nearest multiple of the
// corresponding component in by. If either component of by is zero, it returns
// a NaN vector.
vector2f_snapped_round :: proc(a, by: Vector2f) -> Vector2f {
	if by.x == 0 || by.y == 0 {
		return new_nan_vector2f()
	}
	return Vector2f{
		math.round(a.x / by.x) * by.x,
		math.round(a.y / by.y) * by.y,
	}
}

// vector2f_snapped_floor floors each component of a to the nearest multiple of the
// corresponding component in by. If either component of by is zero, it returns
// a NaN vector.
vector2f_snapped_floor :: proc(a, by: Vector2f) -> Vector2f {
	if by.x == 0 || by.y == 0 {
		return new_nan_vector2f()
	}
	return Vector2f{
		math.floor(a.x / by.x) * by.x,
		math.floor(a.y / by.y) * by.y,
	}
}

// vector2f_snapped_ceil ceils each component of a to the nearest multiple of the
// corresponding component in by. If either component of by is zero, it returns
// a NaN vector.
vector2f_snapped_ceil :: proc(a, by: Vector2f) -> Vector2f {
	if by.x == 0 || by.y == 0 {
		return new_nan_vector2f()
	}
	return Vector2f{
		math.ceil(a.x / by.x) * by.x,
		math.ceil(a.y / by.y) * by.y,
	}
}
