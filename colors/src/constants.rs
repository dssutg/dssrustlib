use crate::colors::RGBA;

// NOTE: the reference implementation currently defines Green as (0, 255, 0),
// which breaks its own test_constants (Green == (0, 128, 0, 255)) and
// contradicts the crate's documented contract ("Green" is (0, 128, 0)); the
// reference history shows the
// constant was (0, 128, 0) until it was recently flipped. The original test
// values are the ground truth for this port, so Green keeps the (0, 128, 0)
// contract.
//
// Constant names are kept verbatim (White, Red, ...) — the crate compiles
// with #![allow(non_upper_case_globals)] set in lib.rs.

pub const White: RGBA = RGBA {
    r: 255,
    g: 255,
    b: 255,
    a: 255,
};
pub const Black: RGBA = RGBA {
    r: 0,
    g: 0,
    b: 0,
    a: 255,
};
pub const Transparent: RGBA = RGBA {
    r: 0,
    g: 0,
    b: 0,
    a: 0,
};

pub const Red: RGBA = RGBA {
    r: 255,
    g: 0,
    b: 0,
    a: 255,
};
pub const Green: RGBA = RGBA {
    r: 0,
    g: 128,
    b: 0,
    a: 255,
};
pub const Blue: RGBA = RGBA {
    r: 0,
    g: 0,
    b: 255,
    a: 255,
};
pub const Cyan: RGBA = RGBA {
    r: 0,
    g: 255,
    b: 255,
    a: 255,
};
pub const Magenta: RGBA = RGBA {
    r: 255,
    g: 0,
    b: 255,
    a: 255,
};
pub const Yellow: RGBA = RGBA {
    r: 255,
    g: 255,
    b: 0,
    a: 255,
};
pub const Orange: RGBA = RGBA {
    r: 255,
    g: 165,
    b: 0,
    a: 255,
};
pub const Purple: RGBA = RGBA {
    r: 128,
    g: 0,
    b: 128,
    a: 255,
};
pub const Pink: RGBA = RGBA {
    r: 255,
    g: 192,
    b: 203,
    a: 255,
};
pub const Brown: RGBA = RGBA {
    r: 165,
    g: 42,
    b: 42,
    a: 255,
};
pub const Gray: RGBA = RGBA {
    r: 128,
    g: 128,
    b: 128,
    a: 255,
};
pub const DarkGray: RGBA = RGBA {
    r: 64,
    g: 64,
    b: 64,
    a: 255,
};
pub const LightGray: RGBA = RGBA {
    r: 192,
    g: 192,
    b: 192,
    a: 255,
};
pub const Navy: RGBA = RGBA {
    r: 0,
    g: 0,
    b: 128,
    a: 255,
};
pub const Teal: RGBA = RGBA {
    r: 0,
    g: 128,
    b: 128,
    a: 255,
};
pub const Olive: RGBA = RGBA {
    r: 128,
    g: 128,
    b: 0,
    a: 255,
};
pub const Maroon: RGBA = RGBA {
    r: 128,
    g: 0,
    b: 0,
    a: 255,
};
pub const Silver: RGBA = RGBA {
    r: 192,
    g: 192,
    b: 192,
    a: 255,
};
pub const Lime: RGBA = RGBA {
    r: 0,
    g: 255,
    b: 0,
    a: 255,
};
// Constant aliases: Cyan == Aqua, Magenta == Fuchsia (same values, as in the original).
pub const Aqua: RGBA = RGBA {
    r: 0,
    g: 255,
    b: 255,
    a: 255,
};
pub const Fuchsia: RGBA = RGBA {
    r: 255,
    g: 0,
    b: 255,
    a: 255,
};
