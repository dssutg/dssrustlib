// A simple 2D circle type and associated analytical geometry operations:
// containment and intersection tests against points, other circles,
// axis-aligned rectangles, and line segments.
//
// Port adaptation: Odin's `Rectangle($T)` argument becomes a generic T over
// the math module's `Num` trait; the `%v` verbs map onto the Display impls of
// Vector2f/f32, and Rust's owned String replaces the caller-freed Odin string.

use crate::math::Num;
use crate::rectangle::Rectangle;
use crate::vector::{Vector, Vector2f};

// Circle represents a circle defined by its center point and radius.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Circle {
    pub center: Vector2f,
    pub radius: f32,
}

pub fn circle_area(c: Circle) -> f32 {
    std::f32::consts::PI * c.radius * c.radius
}

pub fn circle_circumference(c: Circle) -> f32 {
    std::f32::consts::TAU * c.radius
}

pub fn circle_diameter(c: Circle) -> f32 {
    2.0 * c.radius
}

// circle_to_string returns a human-readable representation of the circle.
// The returned string is allocated with allocator, so the caller must delete
// it with delete().
// Port adaptation: the Odin result string is caller-freed; the Rust String is
// owned and simply dropped.
pub fn circle_to_string(c: Circle) -> String {
    format!("Circle{{center={}, radius={}}}", c.center, c.radius)
}

// circle_contains_point reports whether the given point lies inside or on the
// boundary of the circle.
pub fn circle_contains_point(c: Circle, point: Vector2f) -> bool {
    (point - c.center).length2() <= c.radius * c.radius
}

// circle_contains reports whether the other circle is fully contained in c,
// boundaries inclusive.
pub fn circle_contains(c: Circle, other: Circle) -> bool {
    if c.radius < other.radius {
        return false;
    }
    let max_distance = c.radius - other.radius;
    (other.center - c.center).length2() <= max_distance * max_distance
}

// circle_intersects reports whether the two circles overlap, boundaries
// inclusive.
pub fn circle_intersects(a: Circle, b: Circle) -> bool {
    let radius_sum = a.radius + b.radius;
    (b.center - a.center).length2() <= radius_sum * radius_sum
}

// circle_contains_rectangle reports whether the axis-aligned rectangle is fully
// contained in the circle, boundaries inclusive.
pub fn circle_contains_rectangle<T: Num>(c: Circle, r: Rectangle<T>) -> bool {
    circle_contains_point(
        c,
        Vector2f {
            x: r.x.to_f32(),
            y: r.y.to_f32(),
        },
    ) && circle_contains_point(
        c,
        Vector2f {
            x: (r.x + r.w).to_f32(),
            y: r.y.to_f32(),
        },
    ) && circle_contains_point(
        c,
        Vector2f {
            x: r.x.to_f32(),
            y: (r.y + r.h).to_f32(),
        },
    ) && circle_contains_point(
        c,
        Vector2f {
            x: (r.x + r.w).to_f32(),
            y: (r.y + r.h).to_f32(),
        },
    )
}

// circle_intersects_rectangle reports whether the circle overlaps the
// axis-aligned rectangle, boundaries inclusive. This is tested by checking
// whether the closest point of the rectangle to the circle center lies within
// the circle radius.
pub fn circle_intersects_rectangle<T: Num>(c: Circle, r: Rectangle<T>) -> bool {
    // Odin: clamp(c.center.x, r.x, r.x + r.w) with built-in numeric clamp.
    let closest = Vector2f {
        x: clamp_f64(c.center.x as f64, r.x.to_f64(), (r.x + r.w).to_f64()) as f32,
        y: clamp_f64(c.center.y as f64, r.y.to_f64(), (r.y + r.h).to_f64()) as f32,
    };
    (c.center - closest).length2() <= c.radius * c.radius
}

// clamp_f64 mirrors Odin's built-in clamp(value, min, max) for f64 (min is
// checked first, then max; no panicking on min > max like std's clamp).
fn clamp_f64(value: f64, min: f64, max: f64) -> f64 {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    value
}

// circle_intersects_segment reports whether the line segment from a to b
// intersects the circle, boundaries inclusive. The test uses the perpendicular
// distance from the segment to the circle center, clamped to the segment
// endpoints.
pub fn circle_intersects_segment(c: Circle, a: Vector2f, b: Vector2f) -> bool {
    let ab = b - a;
    let ac = c.center - a;

    let length_squared = ab.length2();
    let mut t: f32 = 0.0;
    if length_squared > 0.0 {
        t = clamp_f64((ac.dot(ab) / length_squared) as f64, 0.0, 1.0) as f32;
    }

    let closest = a + ab * t;
    (c.center - closest).length2() <= c.radius * c.radius
}
