package colors

import "core:testing"

near :: proc(t: ^testing.T, got, want: int, tol: int = 1) {
	testing.expect(t, abs(got - want) <= tol, "value out of tolerance")
}

@(test)
test_rgb_hsv_roundtrip :: proc(t: ^testing.T) {
	cases := []RGB{
		{180, 34, 220},
		{255, 0, 0},
		{0, 255, 0},
		{0, 0, 255},
		{0, 0, 0},
		{255, 255, 255},
		{128, 128, 128},
		{255, 165, 0},
	}
	for c in cases {
		back := hsv_to_rgb(rgb_to_hsv(c))
		near(t, int(back.r), int(c.r))
		near(t, int(back.g), int(c.g))
		near(t, int(back.b), int(c.b))
	}
}

@(test)
test_rgb_hsl_roundtrip :: proc(t: ^testing.T) {
	cases := []RGB{
		{180, 34, 220},
		{255, 0, 0},
		{0, 255, 0},
		{0, 0, 255},
		{0, 0, 0},
		{255, 255, 255},
		{128, 128, 128},
		{255, 165, 0},
	}
	for c in cases {
		back := hsl_to_rgb(rgb_to_hsl(c))
		near(t, int(back.r), int(c.r))
		near(t, int(back.g), int(c.g))
		near(t, int(back.b), int(c.b))
	}
}

@(test)
test_rgb_cmyk_roundtrip :: proc(t: ^testing.T) {
	cases := []RGB{
		{180, 34, 220},
		{255, 0, 0},
		{0, 255, 0},
		{0, 0, 255},
		{0, 0, 0},
		{255, 255, 255},
		{128, 128, 128},
	}
	for c in cases {
		back := cmyk_to_rgb(rgb_to_cmyk(c))
		near(t, int(back.r), int(c.r))
		near(t, int(back.g), int(c.g))
		near(t, int(back.b), int(c.b))
	}
}

@(test)
test_hsv_hsl_roundtrip :: proc(t: ^testing.T) {
	cases := []HSV{
		{h = 0, s = 1.0, v = 1.0},
		{h = 120, s = 1.0, v = 1.0},
		{h = 240, s = 1.0, v = 1.0},
		{h = 45, s = 0.5, v = 0.5},
		{h = 300, s = 0.0, v = 1.0},
	}
	for c in cases {
		back := hsl_to_hsv(hsv_to_hsl(c))
		near(t, int(back.h), int(c.h), 2)
		near(t, int(back.s * 1000.0), int(c.s * 1000.0))
		near(t, int(back.v * 1000.0), int(c.v * 1000.0))
	}
}

@(test)
test_hsv_known_values :: proc(t: ^testing.T) {
	h := rgb_to_hsv(RGB{255, 0, 0})
	testing.expect(t, h.h == 0.0 && h.s == 1.0 && h.v == 1.0, "red HSV")

	h = rgb_to_hsv(RGB{0, 255, 0})
	testing.expect(t, h.h == 120.0 && h.s == 1.0 && h.v == 1.0, "green HSV")

	h = rgb_to_hsv(RGB{0, 0, 0})
	testing.expect(t, h.h == 0.0 && h.s == 0.0 && h.v == 0.0, "black HSV")
}

@(test)
test_hsl_known_values :: proc(t: ^testing.T) {
	h := rgb_to_hsl(RGB{0, 255, 0})
	testing.expect(t, h.h == 120.0 && h.s == 1.0 && h.l == 0.5, "green HSL")
}

@(test)
test_cmyk_known_values :: proc(t: ^testing.T) {
	c := rgb_to_cmyk(RGB{255, 255, 0})
	testing.expect(t, c.c == 0.0 && c.m == 0.0 && c.y == 1.0 && c.k == 0.0, "yellow CMYK")

	c = rgb_to_cmyk(RGB{0, 0, 0})
	testing.expect(t, c.c == 0.0 && c.m == 0.0 && c.y == 0.0 && c.k == 1.0, "black CMYK")
}

@(test)
test_blend_opaque :: proc(t: ^testing.T) {
	src := RGBA{255, 0, 0, 255}
	dst := RGBA{0, 255, 0, 255}
	out := blend(src, dst)
	testing.expect(t, out == src, "opaque source wins")
}

@(test)
test_blend_transparent :: proc(t: ^testing.T) {
	src := RGBA{255, 0, 0, 0}
	dst := RGBA{0, 255, 0, 128}
	out := blend(src, dst)
	testing.expect(t, out == dst, "transparent source keeps destination")
}

@(test)
test_blend_half_over_white :: proc(t: ^testing.T) {
	src := RGBA{255, 0, 0, 128}
	dst := RGBA{255, 255, 255, 255}
	out := blend(src, dst)
	testing.expect(t, out.r == 255, "half red over white red channel")
	near(t, int(out.g), 128)
	near(t, int(out.b), 128)
	testing.expect(t, out.a == 255, "opaque result")
}

@(test)
test_grayscale :: proc(t: ^testing.T) {
	testing.expect(t, grayscale(White) == White, "white stays white")
	testing.expect(t, grayscale(Black) == Black, "black stays black")

	g := grayscale(RGBA{255, 0, 0, 200})
	testing.expect(t, g.r == g.g && g.g == g.b, "gray channels equal")
	testing.expect(t, g.a == 200, "alpha preserved")
}

@(test)
test_black_white :: proc(t: ^testing.T) {
	testing.expect(t, black_white(White) == White, "white becomes white")
	testing.expect(t, black_white(Black) == Black, "black becomes black")

	g := black_white(RGBA{255, 200, 200, 200})
	testing.expect(t, g == RGBA{255, 255, 255, 200}, "bright color becomes white")

	g = black_white(RGBA{0, 50, 0, 200})
	testing.expect(t, g == RGBA{0, 0, 0, 200}, "dark color becomes black")
}

@(test)
test_sepia :: proc(t: ^testing.T) {
	testing.expect(t, sepia(Black) == Black, "black stays black")

	s := sepia(White)
	near(t, int(s.r), 255)
	near(t, int(s.g), 255)
	near(t, int(s.b), 239)

	s = sepia(RGBA{10, 20, 30, 100})
	testing.expect(t, s.r >= s.g && s.g >= s.b, "sepia warms the image")
	testing.expect(t, s.a == 100, "alpha preserved")
}

@(test)
test_negative :: proc(t: ^testing.T) {
	n := negative(RGBA{10, 20, 30, 200})
	testing.expect(t, n == RGBA{245, 235, 225, 200}, "channels inverted")
	testing.expect(t, negative(n) == RGBA{10, 20, 30, 200}, "double negative is identity")
}

@(test)
test_constants :: proc(t: ^testing.T) {
	testing.expect(t, Red == RGBA{255, 0, 0, 255}, "Red")
	testing.expect(t, Green == RGBA{0, 128, 0, 255}, "Green")
	testing.expect(t, Blue == RGBA{0, 0, 255, 255}, "Blue")
	testing.expect(t, White == RGBA{255, 255, 255, 255}, "White")
	testing.expect(t, Black == RGBA{0, 0, 0, 255}, "Black")
	testing.expect(t, Transparent == RGBA{0, 0, 0, 0}, "Transparent")
}
