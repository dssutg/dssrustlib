//!

use crate::types::*;

/// Runtime scalar component selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar_Components {
    /// The scalar component (`x`).
    x,
    /// Alias of `x` (`r`).
    r,
}

/// Runtime 2-vector component selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vector2_Components {
    /// First component (`x`).
    x,
    /// Second component (`y`).
    y,
    /// Alias of first component (`r`).
    r,
    /// Alias of second component (`g`).
    g,
}

/// Runtime 3-vector component selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vector3_Components {
    /// First component (`x`).
    x,
    /// Second component (`y`).
    y,
    /// Third component (`z`).
    z,
    /// Alias of first component (`r`).
    r,
    /// Alias of second component (`g`).
    g,
    /// Alias of third component (`b`).
    b,
}

/// Runtime 4-vector component selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vector4_Components {
    /// First component (`x`).
    x,
    /// Second component (`y`).
    y,
    /// Third component (`z`).
    z,
    /// Fourth component (`w`).
    w,
    /// Alias of first component (`r`).
    r,
    /// Alias of second component (`g`).
    g,
    /// Alias of third component (`b`).
    b,
    /// Alias of fourth component (`a`).
    a,
}
fn vector2_component_index(c: Vector2_Components) -> usize {
    match c {
        Vector2_Components::x => 0,
        Vector2_Components::y => 1,
        Vector2_Components::r => 0,
        Vector2_Components::g => 1,
    }
}

fn vector3_component_index(c: Vector3_Components) -> usize {
    match c {
        Vector3_Components::x => 0,
        Vector3_Components::y => 1,
        Vector3_Components::z => 2,
        Vector3_Components::r => 0,
        Vector3_Components::g => 1,
        Vector3_Components::b => 2,
    }
}

fn vector4_component_index(c: Vector4_Components) -> usize {
    match c {
        Vector4_Components::x => 0,
        Vector4_Components::y => 1,
        Vector4_Components::z => 2,
        Vector4_Components::w => 3,
        Vector4_Components::r => 0,
        Vector4_Components::g => 1,
        Vector4_Components::b => 2,
        Vector4_Components::a => 3,
    }
}

/// Swizzles a scalar `f32` with 1 runtime component select(s).
pub fn scalar_f32_swizzle1(f: f32, _c0: Scalar_Components) -> f32 {
    return f;
}

/// Swizzles a scalar `f32` with 2 runtime component select(s).
pub fn scalar_f32_swizzle2(f: f32, _c0: Scalar_Components, _c1: Scalar_Components) -> Vector2f32 {
    return Vector2f32 { data: [f, f] };
}

/// Swizzles a scalar `f32` with 3 runtime component select(s).
pub fn scalar_f32_swizzle3(
    f: f32,
    _c0: Scalar_Components,
    _c1: Scalar_Components,
    _c2: Scalar_Components,
) -> Vector3f32 {
    return Vector3f32 { data: [f, f, f] };
}

/// Swizzles a scalar `f32` with 4 runtime component select(s).
pub fn scalar_f32_swizzle4(
    f: f32,
    _c0: Scalar_Components,
    _c1: Scalar_Components,
    _c2: Scalar_Components,
    _c3: Scalar_Components,
) -> Vector4f32 {
    return Vector4f32 { data: [f, f, f, f] };
}

/// Swizzles a scalar `f64` with 1 runtime component select(s).
pub fn scalar_f64_swizzle1(f: f64, _c0: Scalar_Components) -> f64 {
    return f;
}

/// Swizzles a scalar `f64` with 2 runtime component select(s).
pub fn scalar_f64_swizzle2(f: f64, _c0: Scalar_Components, _c1: Scalar_Components) -> Vector2f64 {
    return Vector2f64 { data: [f, f] };
}

/// Swizzles a scalar `f64` with 3 runtime component select(s).
pub fn scalar_f64_swizzle3(
    f: f64,
    _c0: Scalar_Components,
    _c1: Scalar_Components,
    _c2: Scalar_Components,
) -> Vector3f64 {
    return Vector3f64 { data: [f, f, f] };
}

/// Swizzles a scalar `f64` with 4 runtime component select(s).
pub fn scalar_f64_swizzle4(
    f: f64,
    _c0: Scalar_Components,
    _c1: Scalar_Components,
    _c2: Scalar_Components,
    _c3: Scalar_Components,
) -> Vector4f64 {
    return Vector4f64 { data: [f, f, f, f] };
}

/// Swizzles a `Vector2f32` vector with 1 runtime component select(s).
pub fn vector2f32_swizzle1(v: Vector2f32, c0: Vector2_Components) -> f32 {
    return v.data[vector2_component_index(c0)];
}

/// Swizzles a `Vector2f32` vector with 2 runtime component select(s).
pub fn vector2f32_swizzle2(
    v: Vector2f32,
    c0: Vector2_Components,
    c1: Vector2_Components,
) -> Vector2f32 {
    return Vector2f32 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector2f32` vector with 3 runtime component select(s).
pub fn vector2f32_swizzle3(
    v: Vector2f32,
    c0: Vector2_Components,
    c1: Vector2_Components,
    c2: Vector2_Components,
) -> Vector3f32 {
    return Vector3f32 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
            v.data[vector2_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector2f32` vector with 4 runtime component select(s).
pub fn vector2f32_swizzle4(
    v: Vector2f32,
    c0: Vector2_Components,
    c1: Vector2_Components,
    c2: Vector2_Components,
    c3: Vector2_Components,
) -> Vector4f32 {
    return Vector4f32 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
            v.data[vector2_component_index(c2)],
            v.data[vector2_component_index(c3)],
        ],
    };
}

/// Swizzles a `Vector2f64` vector with 1 runtime component select(s).
pub fn vector2f64_swizzle1(v: Vector2f64, c0: Vector2_Components) -> f64 {
    return v.data[vector2_component_index(c0)];
}

/// Swizzles a `Vector2f64` vector with 2 runtime component select(s).
pub fn vector2f64_swizzle2(
    v: Vector2f64,
    c0: Vector2_Components,
    c1: Vector2_Components,
) -> Vector2f64 {
    return Vector2f64 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector2f64` vector with 3 runtime component select(s).
pub fn vector2f64_swizzle3(
    v: Vector2f64,
    c0: Vector2_Components,
    c1: Vector2_Components,
    c2: Vector2_Components,
) -> Vector3f64 {
    return Vector3f64 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
            v.data[vector2_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector2f64` vector with 4 runtime component select(s).
pub fn vector2f64_swizzle4(
    v: Vector2f64,
    c0: Vector2_Components,
    c1: Vector2_Components,
    c2: Vector2_Components,
    c3: Vector2_Components,
) -> Vector4f64 {
    return Vector4f64 {
        data: [
            v.data[vector2_component_index(c0)],
            v.data[vector2_component_index(c1)],
            v.data[vector2_component_index(c2)],
            v.data[vector2_component_index(c3)],
        ],
    };
}

/// Swizzles a `Vector3f32` vector with 1 runtime component select(s).
pub fn vector3f32_swizzle1(v: Vector3f32, c0: Vector3_Components) -> f32 {
    return v.data[vector3_component_index(c0)];
}

/// Swizzles a `Vector3f32` vector with 2 runtime component select(s).
pub fn vector3f32_swizzle2(
    v: Vector3f32,
    c0: Vector3_Components,
    c1: Vector3_Components,
) -> Vector2f32 {
    return Vector2f32 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector3f32` vector with 3 runtime component select(s).
pub fn vector3f32_swizzle3(
    v: Vector3f32,
    c0: Vector3_Components,
    c1: Vector3_Components,
    c2: Vector3_Components,
) -> Vector3f32 {
    return Vector3f32 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
            v.data[vector3_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector3f32` vector with 4 runtime component select(s).
pub fn vector3f32_swizzle4(
    v: Vector3f32,
    c0: Vector3_Components,
    c1: Vector3_Components,
    c2: Vector3_Components,
    c3: Vector3_Components,
) -> Vector4f32 {
    return Vector4f32 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
            v.data[vector3_component_index(c2)],
            v.data[vector3_component_index(c3)],
        ],
    };
}

/// Swizzles a `Vector3f64` vector with 1 runtime component select(s).
pub fn vector3f64_swizzle1(v: Vector3f64, c0: Vector3_Components) -> f64 {
    return v.data[vector3_component_index(c0)];
}

/// Swizzles a `Vector3f64` vector with 2 runtime component select(s).
pub fn vector3f64_swizzle2(
    v: Vector3f64,
    c0: Vector3_Components,
    c1: Vector3_Components,
) -> Vector2f64 {
    return Vector2f64 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector3f64` vector with 3 runtime component select(s).
pub fn vector3f64_swizzle3(
    v: Vector3f64,
    c0: Vector3_Components,
    c1: Vector3_Components,
    c2: Vector3_Components,
) -> Vector3f64 {
    return Vector3f64 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
            v.data[vector3_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector3f64` vector with 4 runtime component select(s).
pub fn vector3f64_swizzle4(
    v: Vector3f64,
    c0: Vector3_Components,
    c1: Vector3_Components,
    c2: Vector3_Components,
    c3: Vector3_Components,
) -> Vector4f64 {
    return Vector4f64 {
        data: [
            v.data[vector3_component_index(c0)],
            v.data[vector3_component_index(c1)],
            v.data[vector3_component_index(c2)],
            v.data[vector3_component_index(c3)],
        ],
    };
}

/// Swizzles a `Vector4f32` vector with 1 runtime component select(s).
pub fn vector4f32_swizzle1(v: Vector4f32, c0: Vector4_Components) -> f32 {
    return v.data[vector4_component_index(c0)];
}

/// Swizzles a `Vector4f32` vector with 2 runtime component select(s).
pub fn vector4f32_swizzle2(
    v: Vector4f32,
    c0: Vector4_Components,
    c1: Vector4_Components,
) -> Vector2f32 {
    return Vector2f32 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector4f32` vector with 3 runtime component select(s).
pub fn vector4f32_swizzle3(
    v: Vector4f32,
    c0: Vector4_Components,
    c1: Vector4_Components,
    c2: Vector4_Components,
) -> Vector3f32 {
    return Vector3f32 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
            v.data[vector4_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector4f32` vector with 4 runtime component select(s).
pub fn vector4f32_swizzle4(
    v: Vector4f32,
    c0: Vector4_Components,
    c1: Vector4_Components,
    c2: Vector4_Components,
    c3: Vector4_Components,
) -> Vector4f32 {
    return Vector4f32 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
            v.data[vector4_component_index(c2)],
            v.data[vector4_component_index(c3)],
        ],
    };
}

/// Swizzles a `Vector4f64` vector with 1 runtime component select(s).
pub fn vector4f64_swizzle1(v: Vector4f64, c0: Vector4_Components) -> f64 {
    return v.data[vector4_component_index(c0)];
}

/// Swizzles a `Vector4f64` vector with 2 runtime component select(s).
pub fn vector4f64_swizzle2(
    v: Vector4f64,
    c0: Vector4_Components,
    c1: Vector4_Components,
) -> Vector2f64 {
    return Vector2f64 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
        ],
    };
}

/// Swizzles a `Vector4f64` vector with 3 runtime component select(s).
pub fn vector4f64_swizzle3(
    v: Vector4f64,
    c0: Vector4_Components,
    c1: Vector4_Components,
    c2: Vector4_Components,
) -> Vector3f64 {
    return Vector3f64 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
            v.data[vector4_component_index(c2)],
        ],
    };
}

/// Swizzles a `Vector4f64` vector with 4 runtime component select(s).
pub fn vector4f64_swizzle4(
    v: Vector4f64,
    c0: Vector4_Components,
    c1: Vector4_Components,
    c2: Vector4_Components,
    c3: Vector4_Components,
) -> Vector4f64 {
    return Vector4f64 {
        data: [
            v.data[vector4_component_index(c0)],
            v.data[vector4_component_index(c1)],
            v.data[vector4_component_index(c2)],
            v.data[vector4_component_index(c3)],
        ],
    };
}
