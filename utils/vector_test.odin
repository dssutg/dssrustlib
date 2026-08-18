package utils

import "core:fmt"
import "core:math"
import "core:math/linalg"
import "core:testing"

// math_is_nan reports whether the value is NaN.
math_is_nan :: proc(x: f32) -> bool {
	return x != x
}

@(test)
test_vector2f_basic :: proc(t: ^testing.T) {
	a := Vector2f{1, 2}
	b := Vector2f{3, 4}

	testing.expect(t, vector2f_is_nan(new_nan_vector2f()), "NaN vector")
	testing.expect(t, !vector2f_is_nan(a), "not NaN")

	testing.expect(t, nearly_equal((a + b).x, 4, 1e-9) && nearly_equal((a + b).y, 6, 1e-9), "add")
	testing.expect(
		t,
		nearly_equal((a - b).x, -2, 1e-9) && nearly_equal((a - b).y, -2, 1e-9),
		"sub",
	)
	testing.expect(t, nearly_equal((a * b).x, 3, 1e-9) && nearly_equal((a * b).y, 8, 1e-9), "mul")
	testing.expect(
		t,
		nearly_equal((a * 3).x, 3, 1e-9) && nearly_equal((a * 3).y, 6, 1e-9),
		"mul_n",
	)
	neg_a := -a
	testing.expect(t, nearly_equal(neg_a.x, -1, 1e-9) && nearly_equal(neg_a.y, -2, 1e-9), "neg")

	testing.expect(t, nearly_equal(linalg.vector_length(Vector2f{3, 4}), 5, 1e-9), "length")
	testing.expect(t, nearly_equal(linalg.vector_length2(Vector2f{3, 4}), 25, 1e-9), "sqrlen")
	testing.expect(t, nearly_equal(linalg.dot(a, b), 11, 1e-9), "dot")
	testing.expect(
		t,
		nearly_equal(linalg.vector_cross2(Vector2f{1, 0}, Vector2f{0, 1}), 1, 1e-9),
		"cross",
	)

	unit := linalg.normalize(Vector2f{3, 0})
	testing.expect(t, nearly_equal(unit.x, 1, 1e-9) && nearly_equal(unit.y, 0, 1e-9), "unit")
	testing.expect(t, vector2f_is_nan(linalg.normalize(Vector2f{})), "unit of zero is NaN")

	testing.expect(
		t,
		nearly_equal(linalg.distance(Vector2f{}, Vector2f{3, 4}), 5, 1e-9),
		"distance",
	)
	testing.expect(t, nearly_equal(vector2f_polar_angle(Vector2f{1, 0}), 0, 1e-9), "polar angle")

	radius, radians := vector2f_polar(Vector2f{3, 4})
	testing.expect(
		t,
		nearly_equal(radius, 5, 1e-9) && nearly_equal(radians, 0.9272952180016123, 1e-9),
		"polar",
	)

	testing.expect(
		t,
		nearly_equal(linalg.angle_between(Vector2f{1, 0}, Vector2f{0, 1}), math.PI / 2, 1e-9),
		"angle between",
	)
	testing.expect(
		t,
		math_is_nan(linalg.angle_between(Vector2f{}, Vector2f{1, 0})),
		"angle between zero -> NaN",
	)
}

@(test)
test_vector2f_transforms :: proc(t: ^testing.T) {
	lerp := linalg.lerp(Vector2f{}, Vector2f{10, 0}, 0.5)
	testing.expect(t, nearly_equal(lerp.x, 5, 1e-9) && nearly_equal(lerp.y, 0, 1e-9), "lerp")

	rot := vector2f_rotate(Vector2f{1, 0}, math.PI / 2)
	testing.expect(t, nearly_equal(rot.x, 0, 1e-9) && nearly_equal(rot.y, 1, 1e-9), "rotate")

	rot_around := vector2f_rotate_around(Vector2f{1, 0}, Vector2f{}, math.PI / 2)
	testing.expect(
		t,
		nearly_equal(rot_around.x, 0, 1e-9) && nearly_equal(rot_around.y, 1, 1e-9),
		"rotate around",
	)

	clamped := linalg.clamp_length(Vector2f{3, 4}, 2)
	testing.expect(t, nearly_equal(linalg.vector_length(clamped), 2, 1e-9), "clamp length")

	proj := linalg.projection(Vector2f{1, 1}, Vector2f{1, 0})
	testing.expect(t, nearly_equal(proj.x, 1, 1e-9) && nearly_equal(proj.y, 0, 1e-9), "project")
	testing.expect(
		t,
		vector2f_is_nan(linalg.projection(Vector2f{1, 1}, Vector2f{})),
		"project onto zero -> NaN",
	)

	refl := linalg.reflect(Vector2f{1, -1}, Vector2f{0, 1})
	testing.expect(t, nearly_equal(refl.x, 1, 1e-9) && nearly_equal(refl.y, 1, 1e-9), "reflect")

	normal := vector2f_normal(Vector2f{1, 2})
	testing.expect(
		t,
		nearly_equal(normal.x, -2, 1e-9) && nearly_equal(normal.y, 1, 1e-9),
		"normal",
	)

	abs := linalg.abs(Vector2f{-1, -2})
	testing.expect(t, nearly_equal(abs.x, 1, 1e-9) && nearly_equal(abs.y, 2, 1e-9), "abs")

	sgn := linalg.sign(Vector2f{-3, 3})
	testing.expect(t, nearly_equal(sgn.x, -1, 1e-9) && nearly_equal(sgn.y, 1, 1e-9), "sign")

	testing.expect(t, nearly_equal(linalg.min(Vector2f{2, 5}), 2, 1e-9), "min component")
	testing.expect(t, nearly_equal(linalg.max(Vector2f{2, 5}), 5, 1e-9), "max component")
	testing.expect(t, nearly_equal(vector2f_aspect(Vector2f{4, 2}), 2, 1e-9), "aspect")

	testing.expect(t, math_is_nan(vector2f_aspect(Vector2f{1, 0})), "aspect of zero -> NaN")

	from_radians := vector2f_from_radians(0)
	testing.expect(
		t,
		nearly_equal(from_radians.x, 1, 1e-9) && nearly_equal(from_radians.y, 0, 1e-9),
		"from radians",
	)

	s := vector_to_string(Vector2f{1.5, -2})
	defer delete(s)
	testing.expect(t, s == "Vector2f{1.5, -2}", fmt.tprintf("got %q", s))
}

@(test)
test_vector2f_rounding :: proc(t: ^testing.T) {
	tr := linalg.trunc(Vector2f{1.7, -1.7})
	testing.expect(t, nearly_equal(tr.x, 1, 1e-9) && nearly_equal(tr.y, -1, 1e-9), "trunc")

	fl := linalg.floor(Vector2f{1.7, -1.7})
	testing.expect(t, nearly_equal(fl.x, 1, 1e-9) && nearly_equal(fl.y, -2, 1e-9), "floor")

	rd := linalg.round(Vector2f{1.5, -1.5})
	testing.expect(t, nearly_equal(rd.x, 2, 1e-9) && nearly_equal(rd.y, -2, 1e-9), "round")

	ce := linalg.ceil(Vector2f{1.2, -1.2})
	testing.expect(t, nearly_equal(ce.x, 2, 1e-9) && nearly_equal(ce.y, -1, 1e-9), "ceil")

	sn := vector_snapped_round(Vector2f{2.3, 1.9}, Vector2f{0.5, 0.5})
	testing.expect(
		t,
		nearly_equal(sn.x, 2.5, 1e-9) && nearly_equal(sn.y, 2.0, 1e-9),
		"snapped round",
	)

	sf := vector_snapped_floor(Vector2f{2.3, 1.9}, Vector2f{0.5, 0.5})
	testing.expect(
		t,
		nearly_equal(sf.x, 2.0, 1e-9) && nearly_equal(sf.y, 1.5, 1e-9),
		"snapped floor",
	)

	sc := vector_snapped_ceil(Vector2f{2.3, 1.9}, Vector2f{0.5, 0.5})
	testing.expect(
		t,
		nearly_equal(sc.x, 2.5, 1e-9) && nearly_equal(sc.y, 2.0, 1e-9),
		"snapped ceil",
	)

	testing.expect(
		t,
		vector2f_is_nan(vector_snapped_round(Vector2f{1, 1}, Vector2f{0, 1})),
		"snapped with zero -> NaN",
	)
}
