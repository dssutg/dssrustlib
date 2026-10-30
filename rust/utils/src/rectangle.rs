// A simple 2D axis-aligned rectangle type and associated geometry operations.
// This is a port of the Rectangle class from the original math.tsx.
//
// Port adaptations: Odin's Rectangle($T) becomes a generic Rectangle<T> over
// the math module's `Num` trait. Odin's %g float formatting (shortest digits,
// C-style e±xx exponent) is reproduced by the private `fmt_g` helper, since
// Rust's Display always prints the fixed form.

use crate::math::Num;
use crate::vector::Vector2f;

// Rectangle represents an axis-aligned rectangle defined by its top-left corner
// (x, y) and its width and height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rectangle<T> {
    pub x: T,
    pub y: T,
    pub w: T,
    pub h: T,
}

pub fn rectangle_identity<T: Num>() -> Rectangle<T> {
    Rectangle {
        x: T::ZERO,
        y: T::ZERO,
        w: T::ONE,
        h: T::ONE,
    }
}

pub fn rectangle_area<T: Num>(r: Rectangle<T>) -> T {
    r.w * r.h
}

pub fn rectangle_perimeter<T: Num>(r: Rectangle<T>) -> T {
    T::TWO * (r.w + r.h)
}

pub fn rectangle_get_start_point<T: Num>(r: Rectangle<T>) -> Vector2f {
    Vector2f {
        x: r.x.to_f32(),
        y: r.y.to_f32(),
    }
}

pub fn rectangle_get_start_point_excluding_start_boundary<T: Num>(r: Rectangle<T>) -> Vector2f {
    Vector2f {
        x: (r.x + T::ONE).to_f32(),
        y: (r.y + T::ONE).to_f32(),
    }
}

pub fn rectangle_get_end_point<T: Num>(r: Rectangle<T>) -> Vector2f {
    Vector2f {
        x: (r.x + r.w).to_f32(),
        y: (r.y + r.h).to_f32(),
    }
}

pub fn rectangle_get_end_point_excluding_end_boundary<T: Num>(r: Rectangle<T>) -> Vector2f {
    Vector2f {
        x: (r.x + r.w - T::ONE).to_f32(),
        y: (r.y + r.h - T::ONE).to_f32(),
    }
}

pub fn rectangle_center<T: Num>(r: Rectangle<T>) -> Vector2f {
    Vector2f {
        x: (r.x + r.w / T::TWO).to_f32(),
        y: (r.y + r.h / T::TWO).to_f32(),
    }
}

pub fn rectangle_hypot<T: crate::math::Float>(r: Rectangle<T>) -> T {
    r.w.hypot(r.h)
}

// rectangle_to_string returns a human-readable representation of the rectangle.
// The returned string is allocated with allocator, so the caller must delete it.
// Port adaptation: the Odin result string is caller-freed; the Rust String is
// owned and simply dropped.
pub fn rectangle_to_string<T: Num>(r: Rectangle<T>) -> String {
    // Odin: fmt.aprintf("Rectangle{{x=%g, y=%g, w=%g, h=%g}}", ...) — the
    // doubled braces are printf-escaped literal braces; %g renders each field
    // with its own type's shortest digits (Num::fmt_g_str).
    format!(
        "Rectangle{{x={}, y={}, w={}, h={}}}",
        r.x.fmt_g_str(),
        r.y.fmt_g_str(),
        r.w.fmt_g_str(),
        r.h.fmt_g_str(),
    )
}

pub fn rectangle_equals<T: Num>(a: Rectangle<T>, b: Rectangle<T>) -> bool {
    a.x == b.x && a.y == b.y && a.w == b.w && a.h == b.h
}

pub fn rectangle_contains_point<T: Num>(r: Rectangle<T>, p: Vector2f) -> bool {
    // Odin compares p.x (f32) against r.x (T); comparing through f64 is exact
    // for every T the tests instantiate.
    let (px, py) = (p.x as f64, p.y as f64);
    let (rx, rw) = (r.x.to_f64(), r.w.to_f64());
    let (ry, rh) = (r.y.to_f64(), r.h.to_f64());
    px >= rx && px < rx + rw && py >= ry && py < ry + rh
}

pub fn rectangle_contains_rect<T: Num>(r: Rectangle<T>, other: Rectangle<T>) -> bool {
    other.x >= r.x
        && other.x + other.w <= r.x + r.w
        && other.y >= r.y
        && other.y + other.h <= r.y + r.h
}

pub fn rectangle_intersects<T: Num>(r: Rectangle<T>, other: Rectangle<T>) -> bool {
    other.x <= r.x + r.w
        && other.x + other.w >= r.x
        && other.y <= r.y + r.h
        && other.y + other.h >= r.y
}
