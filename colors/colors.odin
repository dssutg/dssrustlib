// Package colors provides color types and routines for manipulating colors in
// the RGB, RGBA, CMYK and HSL/HSV color spaces, converting between them,
// blending RGBA colors, and applying basic photo-style filters.
package colors

import "core:math"

// RGB represents an opaque color in the sRGB color space.
RGB :: distinct [3]u8

// RGBA represents a color in the sRGB color space with an alpha channel.
RGBA :: distinct [4]u8

// CMYK represents a color using cyan, magenta, yellow and key (black)
// components, each in the range [0, 1].
CMYK :: struct {
	c, m, y, k: f32,
}

// HSL represents a color using a hue in degrees ([0, 360)) and a saturation
// and lightness, each in the range [0, 1].
HSL :: struct {
	h, s, l: f32,
}

// HSV represents a color using a hue in degrees ([0, 360)) and a saturation
// and value, each in the range [0, 1].
HSV :: struct {
	h, s, v: f32,
}

// rgba_from_rgb converts an RGB color to RGBA, defaulting to a fully opaque
// alpha channel unless overridden.
rgba_from_rgb :: proc(c: RGB, a: u8 = 255) -> RGBA {
	return RGBA{c.r, c.g, c.b, a}
}

// clamp_u8 clamps an f32 component into the valid u8 range.
@(private)
clamp_u8 :: proc(v: f32) -> u8 {
	return u8(math.round(math.clamp(v, 0, 255)))
}
