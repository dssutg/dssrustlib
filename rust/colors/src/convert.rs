use crate::colors::{clamp_u8, CMYK, HSL, HSV, RGB};

// rgb_to_cmyk converts an RGB color to CMYK.
pub fn rgb_to_cmyk(c: RGB) -> CMYK {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;

    let k = 1.0 - r.max(g).max(b);
    if k >= 1.0 {
        return CMYK {
            c: 0.0,
            m: 0.0,
            y: 0.0,
            k: 1.0,
        };
    }

    CMYK {
        c: (1.0 - r - k) / (1.0 - k),
        m: (1.0 - g - k) / (1.0 - k),
        y: (1.0 - b - k) / (1.0 - k),
        k,
    }
}

// cmyk_to_rgb converts a CMYK color to RGB.
pub fn cmyk_to_rgb(c: CMYK) -> RGB {
    RGB {
        r: clamp_u8((1.0 - c.c) * (1.0 - c.k) * 255.0),
        g: clamp_u8((1.0 - c.m) * (1.0 - c.k) * 255.0),
        b: clamp_u8((1.0 - c.y) * (1.0 - c.k) * 255.0),
    }
}

// rgb_to_hsv converts an RGB color to HSV.
pub fn rgb_to_hsv(c: RGB) -> HSV {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;

    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    let d = max_c - min_c;

    let mut h: f32 = 0.0;
    if d != 0.0 {
        if max_c == r {
            h = 60.0 * ((g - b) / d + if g < b { 6.0 } else { 0.0 });
        } else if max_c == g {
            h = 60.0 * ((b - r) / d + 2.0);
        } else if max_c == b {
            h = 60.0 * ((r - g) / d + 4.0);
        }
    }
    let s = if max_c > 0.0 { d / max_c } else { 0.0 };

    HSV { h, s, v: max_c }
}

// hsv_to_rgb converts an HSV color to RGB.
pub fn hsv_to_rgb(c: HSV) -> RGB {
    if c.s == 0.0 {
        let l = clamp_u8(c.v * 255.0);
        return RGB { r: l, g: l, b: l };
    }

    // Odin: math.mod(c.h, 360.0) — fmod semantics, result keeps the sign of x.
    let mut h = c.h % 360.0;
    if h < 0.0 {
        h += 360.0;
    }
    h /= 60.0;
    let i = h as i32;
    let f = h - i as f32;

    let p = c.v * (1.0 - c.s);
    let q = c.v * (1.0 - c.s * f);
    let t = c.v * (1.0 - c.s * (1.0 - f));

    // Odin leaves r, g, b zero-initialized when no switch case matches
    // (i > 5 cannot happen for a hue in [0, 360)).
    let (r, g, b) = match i {
        0 => (c.v, t, p),
        1 => (q, c.v, p),
        2 => (p, c.v, t),
        3 => (p, q, c.v),
        4 => (t, p, c.v),
        5 => (c.v, p, q),
        _ => (0.0, 0.0, 0.0),
    };

    RGB {
        r: clamp_u8(r * 255.0),
        g: clamp_u8(g * 255.0),
        b: clamp_u8(b * 255.0),
    }
}

// rgb_to_hsl converts an RGB color to HSL.
pub fn rgb_to_hsl(c: RGB) -> HSL {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;

    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    let d = max_c - min_c;
    let l = (max_c + min_c) / 2.0;

    let mut h: f32 = 0.0;
    let mut s: f32 = 0.0;
    if d != 0.0 {
        if max_c == r {
            h = 60.0 * ((g - b) / d + if g < b { 6.0 } else { 0.0 });
        } else if max_c == g {
            h = 60.0 * ((b - r) / d + 2.0);
        } else if max_c == b {
            h = 60.0 * ((r - g) / d + 4.0);
        }
        s = d / (1.0 - (2.0 * l - 1.0).abs());
    }

    HSL { h, s, l }
}

// hue2rgb is the nested helper proc of hsl_to_rgb in the Odin source.
fn hue2rgb(p: f32, q: f32, t: f32) -> f32 {
    // Odin: math.mod(t, 1.0) — fmod semantics, result keeps the sign of x.
    let h = t % 1.0;
    let h = if h < 0.0 { h + 1.0 } else { h };
    if h < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * h;
    }
    if h < 1.0 / 2.0 {
        return q;
    }
    if h < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - h) * 6.0;
    }
    p
}

// hsl_to_rgb converts an HSL color to RGB.
pub fn hsl_to_rgb(c: HSL) -> RGB {
    if c.s == 0.0 {
        let l = clamp_u8(c.l * 255.0);
        return RGB { r: l, g: l, b: l };
    }

    let q = if c.l < 0.5 {
        c.l * (1.0 + c.s)
    } else {
        c.l + c.s - c.l * c.s
    };
    let p = 2.0 * c.l - q;
    let h = c.h / 360.0;

    RGB {
        r: clamp_u8(hue2rgb(p, q, h + 1.0 / 3.0) * 255.0),
        g: clamp_u8(hue2rgb(p, q, h) * 255.0),
        b: clamp_u8(hue2rgb(p, q, h - 1.0 / 3.0) * 255.0),
    }
}

// hsl_to_hsv converts an HSL color to HSV.
pub fn hsl_to_hsv(c: HSL) -> HSV {
    let v = c.l + c.s * c.l.min(1.0 - c.l);
    let s = if v == 0.0 { 0.0 } else { 2.0 * (1.0 - c.l / v) };
    HSV { h: c.h, s, v }
}

// hsv_to_hsl converts an HSV color to HSL.
pub fn hsv_to_hsl(c: HSV) -> HSL {
    let l = c.v * (1.0 - c.s / 2.0);
    let s = if l == 0.0 || l == 1.0 {
        0.0
    } else {
        (c.v - l) / l.min(1.0 - l)
    };
    HSL { h: c.h, s, l }
}
