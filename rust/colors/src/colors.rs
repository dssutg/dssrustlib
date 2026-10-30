// Package colors provides color types and routines for manipulating colors in
// the RGB, RGBA, CMYK and HSL/HSV color spaces, converting between them,
// blending RGBA colors, and applying basic photo-style filters.

// RGB represents an opaque color in the sRGB color space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RGB {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

// RGBA represents a color in the sRGB color space with an alpha channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RGBA {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

// CMYK represents a color using cyan, magenta, yellow and key (black)
// components, each in the range [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CMYK {
    pub c: f32,
    pub m: f32,
    pub y: f32,
    pub k: f32,
}

// HSL represents a color using a hue in degrees ([0, 360)) and a saturation
// and lightness, each in the range [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HSL {
    pub h: f32,
    pub s: f32,
    pub l: f32,
}

// HSV represents a color using a hue in degrees ([0, 360)) and a saturation
// and value, each in the range [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HSV {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

// rgba_from_rgb converts an RGB color to RGBA, defaulting to a fully opaque
// alpha channel unless overridden.
pub fn rgba_from_rgb(c: RGB) -> RGBA {
    rgba_from_rgb_with_alpha(c, 255)
}

// rgba_from_rgb_with_alpha is the explicit variant of the Odin proc
// `rgba_from_rgb(c: RGB, a: u8 = 255)`.
pub fn rgba_from_rgb_with_alpha(c: RGB, a: u8) -> RGBA {
    RGBA {
        r: c.r,
        g: c.g,
        b: c.b,
        a,
    }
}

// clamp_u8 clamps an f32 component into the valid u8 range.
pub(crate) fn clamp_u8(v: f32) -> u8 {
    let clamped = v.clamp(0.0, 255.0);
    // Odin: u8(math.round(math.clamp(v, 0, 255))) — round half away from zero.
    clamped.round() as u8
}
