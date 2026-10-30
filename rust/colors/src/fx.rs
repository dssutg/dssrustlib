use crate::colors::{clamp_u8, RGBA};

// blend composites src over dst using source-over alpha blending.
pub fn blend(src: RGBA, dst: RGBA) -> RGBA {
    let sa = src.a as f32 / 255.0;
    let da = dst.a as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a == 0.0 {
        return RGBA {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        };
    }

    RGBA {
        r: clamp_u8((src.r as f32 * sa + dst.r as f32 * da * (1.0 - sa)) / out_a),
        g: clamp_u8((src.g as f32 * sa + dst.g as f32 * da * (1.0 - sa)) / out_a),
        b: clamp_u8((src.b as f32 * sa + dst.b as f32 * da * (1.0 - sa)) / out_a),
        a: clamp_u8(out_a * 255.0),
    }
}

// grayscale converts an RGBA color to its luminance equivalent, preserving
// the alpha channel.
pub fn grayscale(c: RGBA) -> RGBA {
    let lum = c.r as f32 * 0.2126 + c.g as f32 * 0.7152 + c.b as f32 * 0.0722;
    let g = clamp_u8(lum);
    RGBA {
        r: g,
        g,
        b: g,
        a: c.a,
    }
}

// black_white converts an RGBA color to pure black or white based on a
// luminance threshold, preserving the alpha channel.
pub fn black_white(c: RGBA) -> RGBA {
    black_white_with_threshold(c, 128)
}

// black_white_with_threshold is the explicit variant of the Odin proc
// `black_white :: proc(c: RGBA, threshold: u8 = 128)`.
pub fn black_white_with_threshold(c: RGBA, threshold: u8) -> RGBA {
    let lum = c.r as f32 * 0.2126 + c.g as f32 * 0.7152 + c.b as f32 * 0.0722;
    let g = if lum >= threshold as f32 { 255u8 } else { 0u8 };
    RGBA {
        r: g,
        g,
        b: g,
        a: c.a,
    }
}

// sepia applies the classic sepia tone matrix, preserving the alpha channel.
pub fn sepia(c: RGBA) -> RGBA {
    let r = c.r as f32;
    let g = c.g as f32;
    let b = c.b as f32;

    RGBA {
        r: clamp_u8(0.393 * r + 0.769 * g + 0.189 * b),
        g: clamp_u8(0.349 * r + 0.686 * g + 0.168 * b),
        b: clamp_u8(0.272 * r + 0.534 * g + 0.131 * b),
        a: c.a,
    }
}

// negative inverts an RGBA color, preserving the alpha channel.
pub fn negative(c: RGBA) -> RGBA {
    RGBA {
        r: 255 - c.r,
        g: 255 - c.g,
        b: 255 - c.b,
        a: c.a,
    }
}
