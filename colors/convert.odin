package colors

import "core:math"

// rgb_to_cmyk converts an RGB color to CMYK.
@(require_results)
rgb_to_cmyk :: proc(c: RGB) -> CMYK {
	r := f32(c.r) / 255.0
	g := f32(c.g) / 255.0
	b := f32(c.b) / 255.0

	k := 1.0 - max(r, g, b)
	if k >= 1.0 {
		return {k = 1.0}
	}

	return {
		c = (1.0 - r - k) / (1.0 - k),
		m = (1.0 - g - k) / (1.0 - k),
		y = (1.0 - b - k) / (1.0 - k),
		k = k,
	}
}

// cmyk_to_rgb converts a CMYK color to RGB.
@(require_results)
cmyk_to_rgb :: proc(c: CMYK) -> RGB {
	return {
		clamp_u8((1.0 - c.c) * (1.0 - c.k) * 255.0),
		clamp_u8((1.0 - c.m) * (1.0 - c.k) * 255.0),
		clamp_u8((1.0 - c.y) * (1.0 - c.k) * 255.0),
	}
}

// rgb_to_hsv converts an RGB color to HSV.
@(require_results)
rgb_to_hsv :: proc(c: RGB) -> HSV {
	r := f32(c.r) / 255.0
	g := f32(c.g) / 255.0
	b := f32(c.b) / 255.0

	max_c := max(r, g, b)
	min_c := min(r, g, b)
	d := max_c - min_c

	h: f32
	if d != 0.0 {
		switch {
		case max_c == r:
			h = 60.0 * ((g - b) / d + (6.0 if g < b else 0.0))
		case max_c == g:
			h = 60.0 * ((b - r) / d + 2.0)
		case max_c == b:
			h = 60.0 * ((r - g) / d + 4.0)
		}
	}
	s := d / max_c if max_c > 0.0 else 0.0

	return {h = h, s = s, v = max_c}
}

// hsv_to_rgb converts an HSV color to RGB.
@(require_results)
hsv_to_rgb :: proc(c: HSV) -> RGB {
	if c.s == 0.0 {
		l := clamp_u8(c.v * 255.0)
		return {l, l, l}
	}

	h := math.mod(c.h, 360.0)
	if h < 0.0 {
		h += 360.0
	}
	h /= 60.0
	i := int(h)
	f := h - f32(i)

	p := c.v * (1.0 - c.s)
	q := c.v * (1.0 - c.s * f)
	t := c.v * (1.0 - c.s * (1.0 - f))

	r, g, b: f32
	switch i {
	case 0:
		r, g, b = c.v, t, p
	case 1:
		r, g, b = q, c.v, p
	case 2:
		r, g, b = p, c.v, t
	case 3:
		r, g, b = p, q, c.v
	case 4:
		r, g, b = t, p, c.v
	case 5:
		r, g, b = c.v, p, q
	}

	return {clamp_u8(r * 255.0), clamp_u8(g * 255.0), clamp_u8(b * 255.0)}
}

// rgb_to_hsl converts an RGB color to HSL.
@(require_results)
rgb_to_hsl :: proc(c: RGB) -> HSL {
	r := f32(c.r) / 255.0
	g := f32(c.g) / 255.0
	b := f32(c.b) / 255.0

	max_c := max(r, g, b)
	min_c := min(r, g, b)
	d := max_c - min_c
	l := (max_c + min_c) / 2.0

	h: f32
	s: f32
	if d != 0.0 {
		switch {
		case max_c == r:
			h = 60.0 * ((g - b) / d + (6.0 if g < b else 0.0))
		case max_c == g:
			h = 60.0 * ((b - r) / d + 2.0)
		case max_c == b:
			h = 60.0 * ((r - g) / d + 4.0)
		}
		s = d / (1.0 - abs(2.0 * l - 1.0))
	}

	return {h = h, s = s, l = l}
}

// hsl_to_rgb converts an HSL color to RGB.
@(require_results)
hsl_to_rgb :: proc(c: HSL) -> RGB {
	hue2rgb :: proc(p, q, t: f32) -> f32 {
		h := math.mod(t, 1.0)
		if h < 0.0 {
			h += 1.0
		}
		if h < 1.0 / 6.0 {
			return p + (q - p) * 6.0 * h
		}
		if h < 1.0 / 2.0 {
			return q
		}
		if h < 2.0 / 3.0 {
			return p + (q - p) * (2.0 / 3.0 - h) * 6.0
		}
		return p
	}

	if c.s == 0.0 {
		l := clamp_u8(c.l * 255.0)
		return {l, l, l}
	}

	q := c.l * (1.0 + c.s) if c.l < 0.5 else c.l + c.s - c.l * c.s
	p := 2.0 * c.l - q
	h := c.h / 360.0

	return {
		clamp_u8(hue2rgb(p, q, h + 1.0 / 3.0) * 255.0),
		clamp_u8(hue2rgb(p, q, h) * 255.0),
		clamp_u8(hue2rgb(p, q, h - 1.0 / 3.0) * 255.0),
	}
}

// hsl_to_hsv converts an HSL color to HSV.
@(require_results)
hsl_to_hsv :: proc(c: HSL) -> HSV {
	v := c.l + c.s * min(c.l, 1.0 - c.l)
	s := 0.0 if v == 0.0 else 2.0 * (1.0 - c.l / v)
	return {h = c.h, s = s, v = v}
}

// hsv_to_hsl converts an HSV color to HSL.
@(require_results)
hsv_to_hsl :: proc(c: HSV) -> HSL {
	l := c.v * (1.0 - c.s / 2.0)
	s := 0.0 if (l == 0.0 || l == 1.0) else (c.v - l) / min(l, 1.0 - l)
	return {h = c.h, s = s, l = l}
}
