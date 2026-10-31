// Tests carried over from the original test suite — package-internal tests.
use crate::colors::*;
use crate::constants::*;
use crate::convert::*;
use crate::fx::*;

fn near(got: i32, want: i32, tol: i32) {
    assert!((got - want).abs() <= tol, "value out of tolerance");
}

#[test]
fn test_rgb_hsv_roundtrip() {
    let cases = [
        RGB {
            r: 180,
            g: 34,
            b: 220,
        },
        RGB { r: 255, g: 0, b: 0 },
        RGB { r: 0, g: 255, b: 0 },
        RGB { r: 0, g: 0, b: 255 },
        RGB { r: 0, g: 0, b: 0 },
        RGB {
            r: 255,
            g: 255,
            b: 255,
        },
        RGB {
            r: 128,
            g: 128,
            b: 128,
        },
        RGB {
            r: 255,
            g: 165,
            b: 0,
        },
    ];
    for c in cases {
        let back = hsv_to_rgb(rgb_to_hsv(c));
        near(back.r as i32, c.r as i32, 1);
        near(back.g as i32, c.g as i32, 1);
        near(back.b as i32, c.b as i32, 1);
    }
}

#[test]
fn test_rgb_hsl_roundtrip() {
    let cases = [
        RGB {
            r: 180,
            g: 34,
            b: 220,
        },
        RGB { r: 255, g: 0, b: 0 },
        RGB { r: 0, g: 255, b: 0 },
        RGB { r: 0, g: 0, b: 255 },
        RGB { r: 0, g: 0, b: 0 },
        RGB {
            r: 255,
            g: 255,
            b: 255,
        },
        RGB {
            r: 128,
            g: 128,
            b: 128,
        },
        RGB {
            r: 255,
            g: 165,
            b: 0,
        },
    ];
    for c in cases {
        let back = hsl_to_rgb(rgb_to_hsl(c));
        near(back.r as i32, c.r as i32, 1);
        near(back.g as i32, c.g as i32, 1);
        near(back.b as i32, c.b as i32, 1);
    }
}

#[test]
fn test_rgb_cmyk_roundtrip() {
    let cases = [
        RGB {
            r: 180,
            g: 34,
            b: 220,
        },
        RGB { r: 255, g: 0, b: 0 },
        RGB { r: 0, g: 255, b: 0 },
        RGB { r: 0, g: 0, b: 255 },
        RGB { r: 0, g: 0, b: 0 },
        RGB {
            r: 255,
            g: 255,
            b: 255,
        },
        RGB {
            r: 128,
            g: 128,
            b: 128,
        },
    ];
    for c in cases {
        let back = cmyk_to_rgb(rgb_to_cmyk(c));
        near(back.r as i32, c.r as i32, 1);
        near(back.g as i32, c.g as i32, 1);
        near(back.b as i32, c.b as i32, 1);
    }
}

#[test]
fn test_hsv_hsl_roundtrip() {
    let cases = [
        HSV {
            h: 0.0,
            s: 1.0,
            v: 1.0,
        },
        HSV {
            h: 120.0,
            s: 1.0,
            v: 1.0,
        },
        HSV {
            h: 240.0,
            s: 1.0,
            v: 1.0,
        },
        HSV {
            h: 45.0,
            s: 0.5,
            v: 0.5,
        },
        HSV {
            h: 300.0,
            s: 0.0,
            v: 1.0,
        },
    ];
    for c in cases {
        let back = hsl_to_hsv(hsv_to_hsl(c));
        near(back.h as i32, c.h as i32, 2);
        near((back.s * 1000.0) as i32, (c.s * 1000.0) as i32, 1);
        near((back.v * 1000.0) as i32, (c.v * 1000.0) as i32, 1);
    }
}

#[test]
fn test_hsv_known_values() {
    let mut h = rgb_to_hsv(RGB { r: 255, g: 0, b: 0 });
    assert!(h.h == 0.0 && h.s == 1.0 && h.v == 1.0, "red HSV");

    h = rgb_to_hsv(RGB { r: 0, g: 255, b: 0 });
    assert!(h.h == 120.0 && h.s == 1.0 && h.v == 1.0, "green HSV");

    h = rgb_to_hsv(RGB { r: 0, g: 0, b: 0 });
    assert!(h.h == 0.0 && h.s == 0.0 && h.v == 0.0, "black HSV");
}

#[test]
fn test_hsl_known_values() {
    let h = rgb_to_hsl(RGB { r: 0, g: 255, b: 0 });
    assert!(h.h == 120.0 && h.s == 1.0 && h.l == 0.5, "green HSL");
}

#[test]
fn test_cmyk_known_values() {
    let mut c = rgb_to_cmyk(RGB {
        r: 255,
        g: 255,
        b: 0,
    });
    assert!(
        c.c == 0.0 && c.m == 0.0 && c.y == 1.0 && c.k == 0.0,
        "yellow CMYK"
    );

    c = rgb_to_cmyk(RGB { r: 0, g: 0, b: 0 });
    assert!(
        c.c == 0.0 && c.m == 0.0 && c.y == 0.0 && c.k == 1.0,
        "black CMYK"
    );
}

#[test]
fn test_blend_opaque() {
    let src = RGBA {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    let dst = RGBA {
        r: 0,
        g: 255,
        b: 0,
        a: 255,
    };
    let out = blend(src, dst);
    assert!(out == src, "opaque source wins");
}

#[test]
fn test_blend_transparent() {
    let src = RGBA {
        r: 255,
        g: 0,
        b: 0,
        a: 0,
    };
    let dst = RGBA {
        r: 0,
        g: 255,
        b: 0,
        a: 128,
    };
    let out = blend(src, dst);
    assert!(out == dst, "transparent source keeps destination");
}

#[test]
fn test_blend_half_over_white() {
    let src = RGBA {
        r: 255,
        g: 0,
        b: 0,
        a: 128,
    };
    let dst = RGBA {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    let out = blend(src, dst);
    assert!(out.r == 255, "half red over white red channel");
    near(out.g as i32, 128, 1);
    near(out.b as i32, 128, 1);
    assert!(out.a == 255, "opaque result");
}

#[test]
fn test_grayscale() {
    assert!(grayscale(White) == White, "white stays white");
    assert!(grayscale(Black) == Black, "black stays black");

    let g = grayscale(RGBA {
        r: 255,
        g: 0,
        b: 0,
        a: 200,
    });
    assert!(g.r == g.g && g.g == g.b, "gray channels equal");
    assert!(g.a == 200, "alpha preserved");
}

#[test]
fn test_black_white() {
    assert!(black_white(White) == White, "white becomes white");
    assert!(black_white(Black) == Black, "black becomes black");

    let g = black_white(RGBA {
        r: 255,
        g: 200,
        b: 200,
        a: 200,
    });
    assert!(
        g == RGBA {
            r: 255,
            g: 255,
            b: 255,
            a: 200
        },
        "bright color becomes white"
    );

    let g = black_white(RGBA {
        r: 0,
        g: 50,
        b: 0,
        a: 200,
    });
    assert!(
        g == RGBA {
            r: 0,
            g: 0,
            b: 0,
            a: 200
        },
        "dark color becomes black"
    );
}

#[test]
fn test_sepia() {
    assert!(sepia(Black) == Black, "black stays black");

    let s = sepia(White);
    near(s.r as i32, 255, 1);
    near(s.g as i32, 255, 1);
    near(s.b as i32, 239, 1);

    let s = sepia(RGBA {
        r: 10,
        g: 20,
        b: 30,
        a: 100,
    });
    assert!(s.r >= s.g && s.g >= s.b, "sepia warms the image");
    assert!(s.a == 100, "alpha preserved");
}

#[test]
fn test_negative() {
    let n = negative(RGBA {
        r: 10,
        g: 20,
        b: 30,
        a: 200,
    });
    assert!(
        n == RGBA {
            r: 245,
            g: 235,
            b: 225,
            a: 200
        },
        "channels inverted"
    );
    assert!(
        negative(n)
            == RGBA {
                r: 10,
                g: 20,
                b: 30,
                a: 200
            },
        "double negative is identity"
    );
}

#[test]
fn test_constants() {
    assert!(
        Red == RGBA {
            r: 255,
            g: 0,
            b: 0,
            a: 255
        },
        "Red"
    );
    assert!(
        Green
            == RGBA {
                r: 0,
                g: 128,
                b: 0,
                a: 255
            },
        "Green"
    );
    assert!(
        Blue == RGBA {
            r: 0,
            g: 0,
            b: 255,
            a: 255
        },
        "Blue"
    );
    assert!(
        White
            == RGBA {
                r: 255,
                g: 255,
                b: 255,
                a: 255
            },
        "White"
    );
    assert!(
        Black
            == RGBA {
                r: 0,
                g: 0,
                b: 0,
                a: 255
            },
        "Black"
    );
    assert!(
        Transparent
            == RGBA {
                r: 0,
                g: 0,
                b: 0,
                a: 0
            },
        "Transparent"
    );
}
