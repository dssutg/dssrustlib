#![allow(non_snake_case)] // L, R, T, B keep their local names

//! Isometric projection and frustum culling for tile-maps.
//!
//! The original game code (level_render_tile_map) framed the problem like this,
//! and this package preserves both the math and the explanation:
//!
//!	Frustum culling: iterate exactly the visible parallelogram instead of
//!	the rectangle enclosing it, so off-screen corner tiles are never
//!	visited and no per-sprite screen intersection test is needed.
//!
//! An isometric tile renders as a diamond. The projection anchors the culling
//! math on the diamond's TOP VERTEX: a tile at grid position (x, y) projects to
//! a rect whose top vertex sits at
//!
//!	screen_x = (x - y) * step.x - camera.pos.x
//!	screen_y = (x + y) * step.y - camera.pos.y
//!
//! where step = {tile_size_px*zoom/2, tile_size_px*zoom/4} is half a projected
//! tile. iso_tile_to_screen_rect / iso_screen_pos_to_tile are exact inverses of
//! each other with respect to that vertex: unprojecting the top vertex of a
//! tile's rect returns the tile position.

use crate::tilemap::{clamp, floor_to_int, max, min, Camera, Config, FPoint, FRect, Point};

/// iso_projected_tile_size returns the on-screen size of one tile at the
/// camera's zoom. An isometric tile is drawn as a diamond twice as wide as its
/// top half is tall, so the returned y is half of the returned x for the same
/// integer pixel size.
pub fn iso_projected_tile_size(camera: Camera, tile_size_px: f32) -> FPoint {
    FPoint {
        x: tile_size_px * camera.zoom,
        y: tile_size_px / 2.0 * camera.zoom,
    }
}

/// iso_tile_to_screen_rect projects a tile grid position to the screen rect of
/// its diamond. The rect fully encloses the diamond: its left edge is the
/// western vertex, its top edge touches the northern vertex, and w/h equal the
/// projected tile size. iso_screen_pos_to_tile inverts this mapping at the
/// diamond's top vertex (rect.x + w/2, rect.y).
pub fn iso_tile_to_screen_rect(camera: Camera, tile_pos: Point, tile_size_px: f32) -> FRect {
    let ts = iso_projected_tile_size(camera, tile_size_px);
    let x = (tile_pos.x - tile_pos.y) as f32 * ts.x / 2.0 - ts.x / 2.0 - camera.pos.x;
    let y = (tile_pos.x + tile_pos.y) as f32 * ts.y / 2.0 - camera.pos.y;
    FRect {
        x,
        y,
        w: ts.x,
        h: ts.y * 2.0,
    }
}

/// iso_screen_pos_to_tile unprojects a screen position back to a fractional
/// tile grid position through the camera: the inverse of iso_tile_to_screen_rect
/// when sampled at a tile's top vertex.
pub fn iso_screen_pos_to_tile(camera: Camera, screen_pos: Point, tile_size_px: f32) -> FPoint {
    let ts = iso_projected_tile_size(camera, tile_size_px);
    let sx = screen_pos.x as f32 + camera.pos.x;
    let sy = screen_pos.y as f32 + camera.pos.y;
    FPoint {
        x: sx / ts.x + sy / ts.y,
        y: sy / ts.y - sx / ts.x,
    }
}

/// iso_focus_camera_on_tile moves the camera so the given tile's rect top-left
/// corner lands exactly at the screen center: after the call,
/// iso_tile_to_screen_rect returns {screen.x/2, screen.y/2, ...} for the tile.
pub fn iso_focus_camera_on_tile(
    camera: &mut Camera,
    tile_pos: Point,
    screen: Point,
    tile_size_px: f32,
) {
    let ts = iso_projected_tile_size(*camera, tile_size_px);
    camera.pos.x = (tile_pos.x - tile_pos.y) as f32 * ts.x / 2.0 - ts.x / 2.0;
    camera.pos.y = (tile_pos.x + tile_pos.y) as f32 * ts.y / 2.0;
    // Adjust by half the viewport to center the target tile.
    camera.pos.x -= screen.x as f32 / 2.0;
    camera.pos.y -= screen.y as f32 / 2.0;
}

/// iso_zoom_at_cursor changes the camera zoom to new_zoom (clamped to the
/// configured zoom range) while keeping the world point under the cursor fixed
/// on screen: unproject the cursor to a tile before the change, then recompute
/// the camera offset so the same tile lands back under the cursor after it.
pub fn iso_zoom_at_cursor(
    camera: &mut Camera,
    mouse_pos: Point,
    new_zoom: f32,
    tile_size_px: f32,
    config: Config,
) {
    let old_ts = iso_projected_tile_size(*camera, tile_size_px);
    // Tile under the cursor, relative to the pre-zoom projected size.
    let a = (mouse_pos.x as f32 + camera.pos.x + old_ts.x / 2.0) * 2.0 / old_ts.x;
    let b = (mouse_pos.y as f32 + camera.pos.y) * 2.0 / old_ts.y;
    let tile_pos = FPoint {
        x: (a + b) / 2.0,
        y: (b - a) / 2.0,
    };

    // Apply the new zoom.
    camera.zoom = clamp(new_zoom, config.zoom_min, config.zoom_max);

    // Reproject to adjust the camera position to keep the cursor tile fixed.
    let ts = iso_projected_tile_size(*camera, tile_size_px);
    camera.pos.x = (tile_pos.x - tile_pos.y) * ts.x / 2.0 - ts.x / 2.0 - mouse_pos.x as f32;
    camera.pos.y = (tile_pos.x + tile_pos.y) * ts.y / 2.0 - mouse_pos.y as f32;
}

/// iso_visible_y_range returns the inclusive [y_min, y_max] band of tile rows
/// that intersect the viewport, clamped to the level height.
///
///	Unproject four screen corners to the tile coordinate system.
///
///	Find the bounding box around the screen viewport projected to the tile
///	coordinate system. In the tile coordinate system, the rectangle has a
///	diamond shape, just like the projected tile map has a diamond shape on
///	the screen - it works in both ways. The bounding box around the
///	unprojected screen viewport has a perfect vertical range [y_min, y_max]
///	but we need to calculate the exact start and end of the row because it
///	shifts as tile Y coordinate changes.
pub fn iso_visible_y_range(
    camera: Camera,
    screen: Point,
    level_height: isize,
    tile_size_px: f32,
) -> (isize, isize) {
    let top_left = iso_screen_pos_to_tile(camera, Point { x: 0, y: 0 }, tile_size_px);
    let top_right = iso_screen_pos_to_tile(camera, Point { x: screen.x, y: 0 }, tile_size_px);
    let bottom_left = iso_screen_pos_to_tile(camera, Point { x: 0, y: screen.y }, tile_size_px);
    let bottom_right = iso_screen_pos_to_tile(
        camera,
        Point {
            x: screen.x,
            y: screen.y,
        },
        tile_size_px,
    );

    let y_min = clamp(
        floor_to_int(min(
            min(min(top_left.y, top_right.y), bottom_left.y),
            bottom_right.y,
        )),
        0,
        level_height - 1,
    );
    let y_max = clamp(
        floor_to_int(max(
            max(max(top_left.y, top_right.y), bottom_left.y),
            bottom_right.y,
        )),
        0,
        level_height - 1,
    );
    (y_min, y_max)
}

/// iso_visible_row_range returns the inclusive [x_min, x_max] of tile columns
/// visible in grid row `row`, clamped to the level width. ok reports whether
/// the row actually crosses the viewport; an empty window yields ok=false.
///
/// The window is derived exactly as in the original game code, reproduced here
/// in full (see also docs/isometric_tile_map_culling.png):
///
///	Step is a single half top tile (no sides) size. This is the step size
///	that is done by projecting flat tile coordinates to isometric, but
///	without the direction vector.
///	step := {tile_size.x / 2.0, tile_size.y / 2.0}
///
///	Mathematical Derivation of L, R, T, B Intersections:
///
///	The forward isometric projection maps world-space tile indices (x, y) to
///	screen-space pixels relative to the camera viewport using the formulas:
///	  screen_x = (x - y) * step.x - camera.pos.x
///	  screen_y = (x + y) * step.y - camera.pos.y
///
///	To perform row-by-row culling, we fix 'y' (since it's our outer loop index)
///	and find where the tile row line cuts through the screen boundaries. We
///	substitute the screen bounds into the equations and algebraically isolate
///	the unknown 'x':
///
///	1) Left screen edge boundary projected to the tile coordinate system (L):
///	   A tile enters the left side when screen_x >= (-padding)
///	     (x - y) * step.x - camera.pos.x >= -padding
///	     (x - y) * step.x                >= camera.pos.x - padding
///	     x - y                           >= (camera.pos.x - padding) / step.x
///	     x                               >= (camera.pos.x - padding) / step.x + y
///
///	2) Right screen edge boundary projected to the tile coordinate system (R):
///	   A tile exits the right side when screen_x <= (screen_width + padding)
///	     (x - y) * step.x - camera.pos.x <= screen_width + padding
///	     x                               <= (camera.pos.x + screen_width + padding) / step.x + y
///
///	3) Top screen edge projected to the tile coordinate system boundary (T):
///	   A tile enters the top side when screen_y >= (-padding)
///	     (x + y) * step.y - camera.pos.y >= -padding
///	     (x + y) * step.y                >= camera.pos.y - padding
///	     x + y                           >= (camera.pos.y - padding) / step.y
///	     x                               >= (camera.pos.y - padding) / step.y - y
///
///	4) Bottom edge boundary projected to the tile coordinate system (B):
///	   A tile exits the bottom side when screen_y <= (screen_height + padding)
///	     (x + y) * step.y - camera.pos.y <= screen_height + padding
///	      x                               <= (camera.pos.y + screen_height + padding) / step.y - y
///
///	L := floor((camera.pos.x - padding) / step.x + y)
///	R := floor((camera.pos.x + screen_width + padding) / step.x + y)
///	T := floor((camera.pos.y - padding) / step.y - y)
///	B := floor((camera.pos.y + screen_height + padding) / step.y - y)
///
///	Half-plane window intersection optimization:
///
///	The screen forms a convex bounding area composed of four half-planes. Along
///	any given row, the screen enforces two separate, valid constraints
///	simultaneously:
///	  - The horizontal visibility window spans from L to R.
///	  - The vertical visibility window spans from T to B.
///
///	To be visible, a tile must pass BOTH entering bounds (L and T) and stop
///	before hitting EITHER exiting bound (R or B). Therefore, the exact visible
///	slice is the intersection of the two 1D windows:
///
///	  row_x_min = max(L, T)  // The tile must have crossed past BOTH entry thresholds
///	  row_x_max = min(R, B)  // The loop must stop before tripping EITHER exit boundary
///
///	Note that in the center of the projected screen viewport, which has a
///	diamond shape, L and T pair as well as R and B pair swap their positions.
///	Taking the minimum and the maximum of those pairs considers this swap.
pub fn iso_visible_row_range(
    camera: Camera,
    screen: Point,
    level_width: isize,
    row: isize,
    tile_size_px: f32,
    padding: f32,
) -> (isize, isize, bool) {
    if level_width <= 0 {
        return (0, 0, false);
    }
    let ts = iso_projected_tile_size(camera, tile_size_px);
    let step = FPoint {
        x: ts.x / 2.0,
        y: ts.y / 2.0,
    };

    let L = floor_to_int((camera.pos.x - padding) / step.x + row as f32);
    let R = floor_to_int((camera.pos.x + screen.x as f32 + padding) / step.x + row as f32);
    let T = floor_to_int((camera.pos.y - padding) / step.y - row as f32);
    let B = floor_to_int((camera.pos.y + screen.y as f32 + padding) / step.y - row as f32);

    let x_min = clamp(max(L, T), 0, level_width - 1);
    let x_max = clamp(min(R, B), 0, level_width - 1);
    let ok = x_min <= x_max;
    (x_min, x_max, ok)
}

/// iso_for_each_visible_tile visits every visible tile in the level, in
/// row-major order, passing the tile's grid position and its on-screen rect to
/// `visit`.
///
/// `user_data` is forwarded to the callback so a host without closures can keep
/// state (its Level, a render context, a counter). `visit` returns a bool; when
/// it reports false the scan stops early. The callback must not need to skip
/// "empty" tiles on its own — it will be invoked once per visible tile with the
/// geometrically correct rect, so it can decide to skip rendering without
/// disturbing the positions of later tiles.
///
/// padding extends the viewport in pixels beyond the screen edges before
/// culling, so tall structures anchored at nearby tiles do not pop in; the
/// classic default is one full projected tile width.
///
/// Port note: the original threads ALL iterator state through the generic `user_data`
/// because it has no closures; in Rust the `visit` closure captures host state
/// directly, with the same false-return-stops-early semantics.
pub fn iso_for_each_visible_tile<F: FnMut(Point, FRect) -> bool>(
    camera: Camera,
    screen: Point,
    level_width: isize,
    level_height: isize,
    tile_size_px: f32,
    padding: f32,
    mut visit: F,
) {
    if level_width <= 0 || level_height <= 0 {
        return;
    }

    let (y_min, y_max) = iso_visible_y_range(camera, screen, level_height, tile_size_px);
    for y in y_min..=y_max {
        let (x_min, x_max, ok) =
            iso_visible_row_range(camera, screen, level_width, y, tile_size_px, padding);
        if !ok {
            continue;
        }

        for x in x_min..=x_max {
            // each tile gets the exact projected rect rather than a stepped
            // accumulator, so dest positions never drift
            let rect = iso_tile_to_screen_rect(camera, Point { x, y }, tile_size_px);
            if !visit(Point { x, y }, rect) {
                return;
            }
        }
    }
}
