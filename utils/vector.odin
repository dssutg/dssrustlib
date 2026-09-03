// 2D/3D float-based vector type and associated operations not covered by
// core:math/linalg.  Vector2f and Vector3f are plain [2]f32 / [3]f32 arrays,
// so Odin's built-in operator overloading (+, -, *, /) and swizzling (.xy,
// .yx, .zyx, etc.) work out of the box.  For length, normalize, dot, cross,
// lerp, abs, sign, round, floor, ceil, clamp_length, projection, reflect,
// distance, angle_between and min/max component reduction, use linalg.*
// directly.
package utils

import "core:fmt"
import "core:math"
import "core:math/linalg"
import "core:math/rand"
import "core:strings"

Vector2f :: [2]f32
Vector2f_North :: Vector2f{0, 1}
Vector2f_North_West :: Vector2f{-1, 1}
Vector2f_North_East :: Vector2f{1, 1}
Vector2f_South :: Vector2f{0, -1}
Vector2f_South_West :: Vector2f{-1, -1}
Vector2f_South_East :: Vector2f{1, -1}
Vector2f_West :: Vector2f{-1, 0}
Vector2f_East :: Vector2f{1, 0}

Vector3f :: [3]f32
Vector3f_North :: Vector3f{0, 1, 0}
Vector3f_North_West :: Vector3f{-1, 1, 0}
Vector3f_North_East :: Vector3f{1, 1, 0}
Vector3f_South :: Vector3f{0, -1, 0}
Vector3f_South_West :: Vector3f{-1, -1, 0}
Vector3f_South_East :: Vector3f{1, -1, 0}
Vector3f_West :: Vector3f{-1, 0, 0}
Vector3f_East :: Vector3f{1, 0, 0}
Vector3f_Up :: Vector3f{0, 0, 1}
Vector3f_Down :: Vector3f{0, 0, -1}

// Vector3f_Axis identifies one of the three spatial axes.
Vector3f_Axis :: enum {
	x,
	y,
	z,
}

// new_nan_vector2f returns a Vector2f with both components set to NaN.
new_nan_vector2f :: proc() -> Vector2f {return {math.nan_f32(), math.nan_f32()}}

// new_nan_vector3f returns a Vector3f with all components set to NaN.
new_nan_vector3f :: proc() -> Vector3f {return {math.nan_f32(), math.nan_f32(), math.nan_f32()}}

// vector2f_from_radians returns a unit vector pointing in the given direction
// specified by radians from the positive x-axis.
vector2f_from_radians :: proc(radians: f32) -> Vector2f {
	s, c := math.sincos(radians)
	return {c, s}
}
// vector2f_from_polar returns a vector from the given polar coordinates.
vector2f_from_polar :: proc(angle, radius: f32) -> Vector2f {
	return vector2f_from_radians(angle) * radius
}

// vector_is_nan reports whether any component of a is NaN.
vector_is_nan :: proc(a: $T/[$N]$E) -> bool {
	return vector_is_any_of(a, proc(x: E) -> bool {return math.is_nan(x)})
}

vector_is_any_of :: proc(a: $T/[$N]$E, f: proc(_: E) -> bool) -> bool {
	for x in a {
		if f(x) {
			return true
		}
	}
	return false
}

// vector_to_string returns a human-readable representation of the vector.
// The returned string is allocated with allocator, so the caller must delete it.
vector_to_string :: proc(a: $T/[$N]$E, allocator := context.allocator) -> string {
	sb := strings.builder_make(allocator)

	strings.write_string(&sb, "Vector{")
	for x, i in a {
		if i > 0 {
			strings.write_string(&sb, ", ")
		}
		fmt.sbprint(&sb, x)
	}
	strings.write_byte(&sb, '}')

	return strings.to_string(sb)
}

// vector_equals reports whether a and b are equal within the given tolerance.
vector_equals :: proc "contextless" (
	a, b: $T/[$N]$E,
	tolerance: f32 = Default_Equality_Tolerance,
) -> bool {
	for i in 0 ..< N {
		if math.abs(a[i] - b[i]) >= tolerance {
			return false
		}
	}
	return true
}

// vector_is_zero reports whether a is the zero vector within the default tolerance.
vector_is_zero :: proc(a: $T/[$N]$E) -> bool {
	return linalg.vector_length2(a) < Default_Equality_Tolerance
}

// vector_is_zero_with_tolerance reports whether a is the zero vector within the
// given tolerance.
vector_is_zero_with_tolerance :: proc(
	a: $T/[$N]$E,
	tolerance: f32 = Default_Equality_Tolerance,
) -> bool {
	return linalg.vector_length2(a) < tolerance
}
// vector_is_unit reports whether a is a unit vector within the given tolerance.
vector_is_unit :: proc(a: $T/[$N]$E, tolerance: f32 = Default_Equality_Tolerance) -> bool {
	return math.abs(linalg.vector_length(a) - 1) < tolerance
}

// vector_scale_to returns a in the direction of a scaled to the given length.
vector_scale_to :: proc(a: $T/[$N]$E, length: f32) -> Vector2f {
	return linalg.normalize(a) * length
}

// vector_inside_radius reports whether the length of a is less than or equal to
// radius.
vector_inside_radius :: proc(a: $T/[$N]$E, radius: f32) -> bool {
	return linalg.vector_length(a) <= radius
}

// vector_snapped_round snaps each component of a to the nearest multiple of the
// corresponding component in b.
vector_snapped_round :: proc(a, b: $T/[$N]$E) -> T {return linalg.round(a / b) * b}

// vector_snapped_floor snaps each component of a down to the nearest multiple of
// the corresponding component in b.
vector_snapped_floor :: proc(a, b: $T/[$N]$E) -> T {return linalg.floor(a / b) * b}

// vector_snapped_ceil snaps each component of a up to the nearest multiple of the
// corresponding component in b.
vector_snapped_ceil :: proc(a, b: $T/[$N]$E) -> T {return linalg.ceil(a / b) * b}

// vector2f_polar_angle returns the angle in radians of a measured from the
// positive x-axis.
vector2f_polar_angle :: proc(a: Vector2f) -> f32 {return math.atan2(a.y, a.x)}

// vector2f_polar returns the polar coordinates (radius and angle in radians) of
// a.
vector2f_polar :: proc(a: Vector2f) -> (radius: f32, radians: f32) {
	radius = linalg.vector_length(a)
	radians = math.atan2(a.y, a.x)
	return
}

// vector2f_rotate returns a rotated by the given angle in radians.
vector2f_rotate :: proc(a: Vector2f, radians: f32) -> Vector2f {
	s, c := math.sincos(radians)
	return {a.x * c - a.y * s, a.x * s + a.y * c}
}

// vector2f_rotate_around returns a rotated around point p by the given angle in
// radians.
vector2f_rotate_around :: proc(a, p: Vector2f, radians: f32) -> Vector2f {
	return vector2f_rotate(a - p, radians) + p
}

// vector2f_normal returns a 90-degree counter-clockwise rotation of a (the
// perpendicular / outward normal).
vector2f_normal :: proc(a: Vector2f) -> Vector2f {return {-a.y, a.x}}

// vector2f_aspect returns the aspect ratio (x / y) of a.
vector2f_aspect :: proc(a: Vector2f) -> f32 {return a.x / a.y}

// vector2f_get_intersection returns the intersection point of the two line
// segments. Returns ok=false if the segments do not intersect.
vector2f_get_intersection :: proc(
	v1_start, v1_end, v2_start, v2_end: Vector2f,
) -> (
	intersection: Vector2f,
	ok: bool,
) {
	x1, y1 := v1_start.x, v1_start.y
	x2, y2 := v1_end.x, v1_end.y
	x3, y3 := v2_start.x, v2_start.y
	x4, y4 := v2_end.x, v2_end.y

	denominator := (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1)
	if denominator == 0 {return}

	t := ((x3 - x1) * (y4 - y3) - (y3 - y1) * (x4 - x3)) / denominator
	u := ((x3 - x1) * (y2 - y1) - (y3 - y1) * (x2 - x1)) / denominator
	if t < 0 || t > 1 || u < 0 || u > 1 {return}

	return linalg.lerp(v1_start, v1_end, t), true
}

// vector3f_rotate returns a rotated around the given axis by the specified angle
// in radians.
vector3f_rotate :: proc(a: Vector3f, radians: f32, axis: Vector3f_Axis) -> Vector3f {
	switch axis {
	case .x:
		s, c := math.sincos(radians)
		return {a.x, a.y * c - a.z * s, a.y * s + a.z * c}
	case .y:
		s, c := math.sincos(radians)
		return {a.x * c + a.z * s, a.y, -a.x * s + a.z * c}
	case .z:
		s, c := math.sincos(radians)
		return {a.x * c - a.y * s, a.x * s + a.y * c, a.z}
	case:
		return a
	}
}

// vector3f_normal returns the surface normal of the triangle defined by vertices
// a, b, and c.
vector3f_normal :: proc(a, b, c: Vector3f) -> Vector3f {return linalg.cross(b - a, c - a)}

// vector3f_get_intersection returns the intersection point of the two line
// segments projected onto the xy-plane. Returns ok=false if the segments do
// not intersect.
vector3f_get_intersection :: proc(
	v1_start, v1_end, v2_start, v2_end: Vector3f,
) -> (
	intersection: Vector3f,
	ok: bool,
) {
	x1, y1 := v1_start.x, v1_start.y
	x2, y2 := v1_end.x, v1_end.y
	x3, y3 := v2_start.x, v2_start.y
	x4, y4 := v2_end.x, v2_end.y

	d1 := Vector3f{x2 - x1, y2 - y1, v1_end.z - v1_start.z}
	d2 := Vector3f{x4 - x3, y4 - y3, v2_end.z - v2_start.z}

	denominator := d1.x * d2.y - d1.y * d2.x
	if denominator == 0 {
		return
	}

	t := ((x3 - x1) * d2.y - (y3 - y1) * d2.x) / denominator
	u := ((x3 - x1) * d1.y - (y3 - y1) * d1.x) / denominator
	if t < 0 || t > 1 || u < 0 || u > 1 {
		return
	}

	return linalg.lerp(v1_start, v1_end, t), true
}

// vector_random_direction returns a random unit vector of dimension N with
// element type E.
vector_random_direction :: proc(
	$N: int,
	$E: typeid,
	gen := context.random_generator,
) -> (
	out: [N]E,
) {
	for i in 0 ..< N {
		out[i] = rand.float32_range(-1, 1, gen)
	}
	return linalg.normalize(out)
}

// vector_bezier returns a current point that belongs to the Bezier curve
// defined by the pivot points. The curve is linearly interpolated by the provided
// parameter t, which is within [0,1] range. Time complexity is O(len(points)).
vector_bezier :: proc(points: []$T/[$N]$E, t: f64) -> [N]E {
	n := len(points) - 1
	acc: [N]f64
	for point, i in points {
		k := f64(binomial(n, i))
		term := k * math.pow(1 - t, f64(n - i)) * math.pow(t, f64(i))
		p: [N]f64
		for x, j in point {
			p[j] = f64(x)
		}
		acc += p * term
	}
	result: [N]E
	for x, i in acc {
		result[i] = E(x)
	}
	return result
}
