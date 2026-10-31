//! Top-down (orthogonal, axis-aligned) projection and frustum culling for
//! tile-maps.
//!
//! In this projection a tile renders as an axis-aligned square, so there is no
//! half-plane window algebra and the "parallelogram" collapses to a rectangle.
//! Everything mirrors the isometric file 1:1: projection/unprojection is a
//! plain grid scale + camera offset, and a tile's culling anchor is its
//! rect's top-left corner (rect.x, rect.y):
//!
//!	screen_x = x * ts.x - camera.pos.x
//!	screen_y = y * ts.y - camera.pos.y
//!
//! where ts = {tile_size_px*zoom, tile_size_px*zoom} is the (square) projected
//! tile size. screen coordinates grow down/right; tile-screen y grows with y.

use crate::tilemap::{clamp, floor_to_int, Camera, Config, FPoint, FRect, Point};

/// top_down_projected_tile_size returns the on-screen size of one tile at the
/// camera's zoom. A top-down tile is a plain square, so x == y.
pub fn top_down_projected_tile_size(camera: Camera, tile_size_px: f32) -> FPoint {
    FPoint {
        x: tile_size_px * camera.zoom,
        y: tile_size_px * camera.zoom,
    }
}

/// top_down_tile_to_screen_rect projects a tile grid position to its screen
/// rect: an axis-aligned square with w == h. top_down_screen_pos_to_tile
/// inverts this mapping at the rect's top-left corner.
pub fn top_down_tile_to_screen_rect(camera: Camera, tile_pos: Point, tile_size_px: f32) -> FRect {
    let ts = top_down_projected_tile_size(camera, tile_size_px);
    let x = tile_pos.x as f32 * ts.x - camera.pos.x;
    let y = tile_pos.y as f32 * ts.y - camera.pos.y;
    FRect {
        x,
        y,
        w: ts.x,
        h: ts.y,
    }
}

/// top_down_screen_pos_to_tile unprojects a screen position back to a
/// fractional tile grid position through the camera: the inverse of
/// top_down_tile_to_screen_rect.
pub fn top_down_screen_pos_to_tile(camera: Camera, screen_pos: Point, tile_size_px: f32) -> FPoint {
    let ts = top_down_projected_tile_size(camera, tile_size_px);
    let sx = screen_pos.x as f32 + camera.pos.x;
    let sy = screen_pos.y as f32 + camera.pos.y;
    FPoint {
        x: sx / ts.x,
        y: sy / ts.y,
    }
}

/// top_down_focus_camera_on_tile moves the camera so the given tile sits
/// centered in the viewport: the tile's rect center lands at the screen
/// center, so after the call top_down_tile_to_screen_rect returns
/// {screen.x/2 - ts.x/2, screen.y/2 - ts.y/2, ...} for the tile.
pub fn top_down_focus_camera_on_tile(
    camera: &mut Camera,
    tile_pos: Point,
    screen: Point,
    tile_size_px: f32,
) {
    let ts = top_down_projected_tile_size(*camera, tile_size_px);
    camera.pos.x = tile_pos.x as f32 * ts.x + ts.x / 2.0 - screen.x as f32 / 2.0;
    camera.pos.y = tile_pos.y as f32 * ts.y + ts.y / 2.0 - screen.y as f32 / 2.0;
}

/// top_down_zoom_at_cursor changes the camera zoom to new_zoom (clamped to the
/// configured zoom range) while keeping the world point under the cursor fixed
/// on screen: unproject the cursor to a tile before the change, then recompute
/// the camera offset so the same tile lands back under the cursor after it.
pub fn top_down_zoom_at_cursor(
    camera: &mut Camera,
    mouse_pos: Point,
    new_zoom: f32,
    tile_size_px: f32,
    config: Config,
) {
    let old_ts = top_down_projected_tile_size(*camera, tile_size_px);
    let _ = old_ts;
    let tile_pos = top_down_screen_pos_to_tile(*camera, mouse_pos, tile_size_px);

    // Apply the new zoom.
    camera.zoom = clamp(new_zoom, config.zoom_min, config.zoom_max);

    // Reproject the cursor tile to the new camera offset.
    let ts = top_down_projected_tile_size(*camera, tile_size_px);
    camera.pos.x = tile_pos.x * ts.x - mouse_pos.x as f32;
    camera.pos.y = tile_pos.y * ts.y - mouse_pos.y as f32;
}

/// top_down_visible_y_range returns the inclusive [y_min, y_max] band of tile
/// rows that intersect the padded viewport, clamped to the level height. The
/// viewport is axis-aligned, so the band is just the padded screen top/bottom
/// translated back through the projection.
pub fn top_down_visible_y_range(
    camera: Camera,
    screen: Point,
    level_height: isize,
    tile_size_px: f32,
    padding: f32,
) -> (isize, isize) {
    let ts = top_down_projected_tile_size(camera, tile_size_px);
    let y_min = clamp(
        floor_to_int((camera.pos.y - padding) / ts.y),
        0,
        level_height - 1,
    );
    let y_max = clamp(
        floor_to_int((camera.pos.y + screen.y as f32 + padding) / ts.y),
        0,
        level_height - 1,
    );
    (y_min, y_max)
}

/// top_down_visible_row_range returns the inclusive [x_min, x_max] of tile
/// columns visible in grid row `row`, clamped to the level width, and reports
/// via ok whether the row is on screen at all. Unlike the isometric projection,
/// the column window does not shift with the row — it is the padded screen
/// left/right translated back through the projection; ok is false when the row
/// falls outside the padded vertical band or the column window is empty.
pub fn top_down_visible_row_range(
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
    let ts = top_down_projected_tile_size(camera, tile_size_px);

    // The row's horizontal window.
    let x_min = clamp(
        floor_to_int((camera.pos.x - padding) / ts.x),
        0,
        level_width - 1,
    );
    let x_max = clamp(
        floor_to_int((camera.pos.x + screen.x as f32 + padding) / ts.x),
        0,
        level_width - 1,
    );

    // The row is on screen only if it lies inside the padded vertical band.
    let y_min = floor_to_int((camera.pos.y - padding) / ts.y);
    let y_max = floor_to_int((camera.pos.y + screen.y as f32 + padding) / ts.y);

    let ok = x_min <= x_max && y_min <= row && row <= y_max;
    (x_min, x_max, ok)
}

/// top_down_for_each_visible_tile visits every visible tile in the level, in
/// row-major order, passing the tile's grid position and its on-screen rect to
/// `visit`.
///
/// `user_data` is forwarded to the callback so a host without closures can keep
/// state (its Level, a render context, a counter). `visit` returns a bool; when
/// it reports false the scan stops early.
///
/// padding extends the viewport in pixels beyond the screen edges before
/// culling.
///
/// Port note: the original threads ALL iterator state through the generic `user_data`
/// because it has no closures; in Rust the `visit` closure captures host state
/// directly, with the same false-return-stops-early semantics.
pub fn top_down_for_each_visible_tile<F: FnMut(Point, FRect) -> bool>(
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

    let (y_min, y_max) =
        top_down_visible_y_range(camera, screen, level_height, tile_size_px, padding);
    for y in y_min..=y_max {
        let (x_min, x_max, ok) =
            top_down_visible_row_range(camera, screen, level_width, y, tile_size_px, padding);
        if !ok {
            continue;
        }

        for x in x_min..=x_max {
            let rect = top_down_tile_to_screen_rect(camera, Point { x, y }, tile_size_px);
            if !visit(Point { x, y }, rect) {
                return;
            }
        }
    }
}
