// Top-down (orthogonal, axis-aligned) projection and frustum culling for
// tile-maps.
//
// In this projection a tile renders as an axis-aligned square, so there is no
// half-plane window algebra and the "parallelogram" collapses to a rectangle.
// Everything mirrors the isometric file 1:1: projection/unprojection is a
// plain grid scale + camera offset, and a tile's culling anchor is its
// rect's top-left corner (rect.x, rect.y):
//
//	screen_x = x * ts.x - camera.pos.x
//	screen_y = y * ts.y - camera.pos.y
//
// where ts = {tile_size_px*zoom, tile_size_px*zoom} is the (square) projected
// tile size. screen coordinates grow down/right; tile-screen y grows with y.
package tilemap

import "core:math"

// top_down_projected_tile_size returns the on-screen size of one tile at the
// camera's zoom. A top-down tile is a plain square, so x == y.
top_down_projected_tile_size :: proc(camera: Camera, tile_size_px: f32) -> FPoint {
	return {
		tile_size_px * camera.zoom,
		tile_size_px * camera.zoom,
	}
}

// top_down_tile_to_screen_rect projects a tile grid position to its screen
// rect: an axis-aligned square with w == h. top_down_screen_pos_to_tile
// inverts this mapping at the rect's top-left corner.
top_down_tile_to_screen_rect :: proc(camera: Camera, tile_pos: Point, tile_size_px: f32) -> FRect {
	ts := top_down_projected_tile_size(camera, tile_size_px)
	x := f32(tile_pos.x) * ts.x - camera.pos.x
	y := f32(tile_pos.y) * ts.y - camera.pos.y
	return {x, y, ts.x, ts.y}
}

// top_down_screen_pos_to_tile unprojects a screen position back to a
// fractional tile grid position through the camera: the inverse of
// top_down_tile_to_screen_rect.
top_down_screen_pos_to_tile :: proc(camera: Camera, screen_pos: Point, tile_size_px: f32) -> FPoint {
	ts := top_down_projected_tile_size(camera, tile_size_px)
	sx := f32(screen_pos.x) + camera.pos.x
	sy := f32(screen_pos.y) + camera.pos.y
	return {sx / ts.x, sy / ts.y}
}

// top_down_focus_camera_on_tile moves the camera so the given tile sits
// centered in the viewport: the tile's rect center lands at the screen
// center, so after the call top_down_tile_to_screen_rect returns
// {screen.x/2 - ts.x/2, screen.y/2 - ts.y/2, ...} for the tile.
top_down_focus_camera_on_tile :: proc(
	camera: ^Camera,
	tile_pos: Point,
	screen: Point,
	tile_size_px: f32,
) {
	ts := top_down_projected_tile_size(camera^, tile_size_px)
	camera.pos.x = f32(tile_pos.x) * ts.x + ts.x / 2.0 - f32(screen.x) / 2.0
	camera.pos.y = f32(tile_pos.y) * ts.y + ts.y / 2.0 - f32(screen.y) / 2.0
}

// top_down_zoom_at_cursor changes the camera zoom to new_zoom (clamped to the
// configured zoom range) while keeping the world point under the cursor fixed
// on screen: unproject the cursor to a tile before the change, then recompute
// the camera offset so the same tile lands back under the cursor after it.
top_down_zoom_at_cursor :: proc(
	camera: ^Camera,
	mouse_pos: Point,
	new_zoom: f32,
	tile_size_px: f32,
	config: Config,
) {
	old_ts := top_down_projected_tile_size(camera^, tile_size_px)
	tile_pos := top_down_screen_pos_to_tile(camera^, mouse_pos, tile_size_px)

	// Apply the new zoom.
	camera.zoom = clamp(new_zoom, config.zoom_min, config.zoom_max)

	// Reproject the cursor tile to the new camera offset.
	ts := top_down_projected_tile_size(camera^, tile_size_px)
	camera.pos.x = tile_pos.x * ts.x - f32(mouse_pos.x)
	camera.pos.y = tile_pos.y * ts.y - f32(mouse_pos.y)
}

// top_down_visible_y_range returns the inclusive [y_min, y_max] band of tile
// rows that intersect the padded viewport, clamped to the level height. The
// viewport is axis-aligned, so the band is just the padded screen top/bottom
// translated back through the projection.
top_down_visible_y_range :: proc(
	camera: Camera,
	screen: Point,
	level_height: int,
	tile_size_px: f32,
	padding: f32,
) -> (y_min, y_max: int) {
	ts := top_down_projected_tile_size(camera, tile_size_px)
	y_min = clamp(int(math.floor((camera.pos.y - padding) / ts.y)), 0, level_height - 1)
	y_max = clamp(int(math.floor((camera.pos.y + f32(screen.y) + padding) / ts.y)), 0, level_height - 1)
	return
}

// top_down_visible_row_range returns the inclusive [x_min, x_max] of tile
// columns visible in grid row `row`, clamped to the level width, and reports
// via ok whether the row is on screen at all. Unlike the isometric projection,
// the column window does not shift with the row — it is the padded screen
// left/right translated back through the projection; ok is false when the row
// falls outside the padded vertical band or the column window is empty.
top_down_visible_row_range :: proc(
	camera: Camera,
	screen: Point,
	level_width: int,
	row: int,
	tile_size_px: f32,
	padding: f32,
) -> (x_min, x_max: int, ok: bool) {
	if level_width <= 0 {
		return
	}
	ts := top_down_projected_tile_size(camera, tile_size_px)

	// The row's horizontal window.
	x_min = clamp(int(math.floor((camera.pos.x - padding) / ts.x)), 0, level_width - 1)
	x_max = clamp(int(math.floor((camera.pos.x + f32(screen.x) + padding) / ts.x)), 0, level_width - 1)

	// The row is on screen only if it lies inside the padded vertical band.
	y_min := int(math.floor((camera.pos.y - padding) / ts.y))
	y_max := int(math.floor((camera.pos.y + f32(screen.y) + padding) / ts.y))

	ok = x_min <= x_max && y_min <= row && row <= y_max
	return
}

// top_down_for_each_visible_tile visits every visible tile in the level, in
// row-major order, passing the tile's grid position and its on-screen rect to
// `visit`.
//
// `user_data` is forwarded to the callback so a host without closures can keep
// state (its Level, a render context, a counter). `visit` returns a bool; when
// it reports false the scan stops early.
//
// padding extends the viewport in pixels beyond the screen edges before
// culling.
top_down_for_each_visible_tile :: proc(
	camera: Camera,
	screen: Point,
	level_width, level_height: int,
	tile_size_px: f32,
	padding: f32,
	user_data: $T,
	visit: proc(user_data: T, tile_pos: Point, rect: FRect) -> bool,
) {
	if level_width <= 0 || level_height <= 0 {
		return
	}

	y_min, y_max := top_down_visible_y_range(camera, screen, level_height, tile_size_px, padding)
	for y in y_min ..= y_max {
		x_min, x_max, ok := top_down_visible_row_range(camera, screen, level_width, y, tile_size_px, padding)
		if !ok {
			continue
		}

		for x in x_min ..= x_max {
			rect := top_down_tile_to_screen_rect(camera, Point{x, y}, tile_size_px)
			if !visit(user_data, Point{x, y}, rect) {
				return
			}
		}
	}
}