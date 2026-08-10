package colors

// blend composites src over dst using source-over alpha blending.
@(require_results)
blend :: proc(src, dst: RGBA) -> RGBA {
	sa := f32(src.a) / 255.0
	da := f32(dst.a) / 255.0
	out_a := sa + da * (1.0 - sa)
	if out_a == 0.0 {
		return {}
	}

	return {
		clamp_u8((f32(src.r) * sa + f32(dst.r) * da * (1.0 - sa)) / out_a),
		clamp_u8((f32(src.g) * sa + f32(dst.g) * da * (1.0 - sa)) / out_a),
		clamp_u8((f32(src.b) * sa + f32(dst.b) * da * (1.0 - sa)) / out_a),
		clamp_u8(out_a * 255.0),
	}
}

// grayscale converts an RGBA color to its luminance equivalent, preserving
// the alpha channel.
@(require_results)
grayscale :: proc(c: RGBA) -> RGBA {
	lum := f32(c.r) * 0.2126 + f32(c.g) * 0.7152 + f32(c.b) * 0.0722
	g := clamp_u8(lum)
	return {g, g, g, c.a}
}

// black_white converts an RGBA color to pure black or white based on a
// luminance threshold, preserving the alpha channel.
@(require_results)
black_white :: proc(c: RGBA, threshold: u8 = 128) -> RGBA {
	lum := f32(c.r) * 0.2126 + f32(c.g) * 0.7152 + f32(c.b) * 0.0722
	g := u8(255) if lum >= f32(threshold) else u8(0)
	return {g, g, g, c.a}
}

// sepia applies the classic sepia tone matrix, preserving the alpha channel.
@(require_results)
sepia :: proc(c: RGBA) -> RGBA {
	r := f32(c.r)
	g := f32(c.g)
	b := f32(c.b)

	return {
		clamp_u8(0.393 * r + 0.769 * g + 0.189 * b),
		clamp_u8(0.349 * r + 0.686 * g + 0.168 * b),
		clamp_u8(0.272 * r + 0.534 * g + 0.131 * b),
		c.a,
	}
}

// negative inverts an RGBA color, preserving the alpha channel.
@(require_results)
negative :: proc(c: RGBA) -> RGBA {
	return {255 - c.r, 255 - c.g, 255 - c.b, c.a}
}
