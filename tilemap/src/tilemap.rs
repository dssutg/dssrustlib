//! Package tilemap is the tile-map camera math that used to live inside a game:
//! projecting tile coordinates to screen rects, unprojecting screen positions
//! back to tiles, focusing/zooming a camera, and culling the exact set of tiles
//! the viewport sees.
//!
//! Two projections are supported, each in its own file with its own feature set:
//!
//!   - Isometric (`isometric.rs`, `iso_*` procs): a tile renders as a
//!     diamond, and the viewport cuts a parallelogram out of the grid. The
//!     culling math is the original half-plane window derivation, preserved in
//!     full in that file and visualized in docs/isometric_tile_map_culling.png.
//!
//!   - Top-down (`top_down.rs`, `top_down_*` procs): a tile is an axis-aligned
//!     square and the viewport is a rectangle, so culling degrades to closed
//!     ranges on each axis.
//!
//! The code is fully decoupled from the rendering host. There is no SDL, no
//! global state, and no level type here: the plain types (Point, FPoint, FRect)
//! replace the SDL equivalents, the tile pixel size is a parameter instead of a
//! module constant, and the culling iterators report tile grid positions and
//! screen rects to a callback instead of reading a `Level`.
//!
//! Tuning (Config, see below) is passed where it applies: zoom_at_cursor clamps
//! to the configured zoom range, and the culling padding is an explicit
//! argument of the culling procedures.

/// Camera is the camera state shared by both projections. pos is the screen-space
/// scroll offset of the viewport (a tile's projected screen position is shifted by
/// -pos), zoom scales the base tile size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub pos: FPoint,
    pub zoom: f32,
}

/// Config tunes camera behavior. The only knob today is the zoom range that
/// *_zoom_at_cursor clamps to; extend it as more tuning is needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub zoom_min: f32,
    pub zoom_max: f32,
}

/// default_config returns the reference tuning: one full zoom range of
/// [0.5, 5.0], the range the original game used.
pub fn default_config() -> Config {
    Config {
        zoom_min: 0.5,
        zoom_max: 5.0,
    }
}

/// Min_Camera_Zoom and Max_Camera_Zoom are the classic zoom bounds, kept so
/// callers can reproduce the original behavior without building a Config; they
/// are not read anywhere in this package.
pub const Min_Camera_Zoom: f32 = 0.5;
pub const Max_Camera_Zoom: f32 = 5.0;

/// Point is an integer pair: a tile grid position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

/// FPoint is a float pair: a screen position or a fractional tile position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FPoint {
    pub x: f32,
    pub y: f32,
}

/// FRect is a screen-space axis-aligned rect in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

// Port note: local mirrors of the core:math procs both projection modules use
// from core:math in the original; `clamp` reproduces builtin.clamp's conflict order —
// a value below `min` wins over one above `max` — and `floor_to_int` is
// `int(math.floor(v))` (floor as f32, truncate toward zero).
pub(crate) fn clamp<T: PartialOrd>(x: T, min: T, max: T) -> T {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub(crate) fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

pub(crate) fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

pub(crate) fn floor_to_int(v: f32) -> isize {
    v.floor() as isize
}
