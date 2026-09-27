package tilemap

import "core:testing"
import "core:math"

EPSILON :: 1e-4
NEAR :: proc(a, b: f32) -> bool { return math.abs(a - b) <= EPSILON }

TEST_TILE_SIZE :: 32

@(test)
test_projected_tile_size :: proc(t: ^testing.T) {
	cam := Camera{pos = {}, zoom = 1}

	// iso: a diamond twice as wide as its top half is tall
	ts := iso_projected_tile_size(cam, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(ts.x, 32) && NEAR(ts.y, 16), "iso zoom 1 should give {32,16}, got (%v,%v)", ts.x, ts.y)

	cam.zoom = 2
	ts = iso_projected_tile_size(cam, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(ts.x, 64) && NEAR(ts.y, 32), "iso zoom 2 should give {64,32}, got (%v,%v)", ts.x, ts.y)

	cam.zoom = 0.5
	ts = iso_projected_tile_size(cam, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(ts.x, 16) && NEAR(ts.y, 8), "iso zoom 0.5 should give {16,8}, got (%v,%v)", ts.x, ts.y)

	// top-down: a square
	cam.zoom = 1
	ts2 := top_down_projected_tile_size(cam, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(ts2.x, 32) && NEAR(ts2.y, 32), "top-down zoom 1 should give {32,32}, got (%v,%v)", ts2.x, ts2.y)

	cam.zoom = 2
	ts2 = top_down_projected_tile_size(cam, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(ts2.x, 64) && NEAR(ts2.y, 64), "top-down zoom 2 should give {64,64}, got (%v,%v)", ts2.x, ts2.y)
}

@(test)
test_iso_tile_to_screen_rect :: proc(t: ^testing.T) {
	cam := Camera{pos = {10, 20}, zoom = 2} // ts = {64,32}
	r := iso_tile_to_screen_rect(cam, {3, 1}, TEST_TILE_SIZE)
	// x = (3-1)*64/2 - 64/2 - 10 = 22
	// y = (3+1)*32/2 - 20 = 44
	testing.expectf(t, NEAR(r.x, 22) && NEAR(r.y, 44) && NEAR(r.w, 64) && NEAR(r.h, 64),
		"iso expected {22,44,64,64}, got %v", r)
}

@(test)
test_top_down_tile_to_screen_rect :: proc(t: ^testing.T) {
	cam := Camera{pos = {10, 20}, zoom = 2} // ts = {64,64}
	r := top_down_tile_to_screen_rect(cam, {3, 2}, TEST_TILE_SIZE)
	// x = 3*64 - 10 = 182
	// y = 2*64 - 20 = 108
	testing.expectf(t, NEAR(r.x, 182) && NEAR(r.y, 108) && NEAR(r.w, 64) && NEAR(r.h, 64),
		"top-down expected {182,108,64,64}, got %v", r)
}

@(test)
test_iso_screen_pos_to_tile :: proc(t: ^testing.T) {
	cam := Camera{pos = {10, 20}, zoom = 2}
	// unproject the top-vertex screen coordinate of tile (3,1):
	// top vertex = rect.x + w/2, rect.y = 54, 44
	got := iso_screen_pos_to_tile(cam, {54, 44}, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(got.x, 3) && NEAR(got.y, 1),
		"iso expected tile (3,1), got (%v,%v)", got.x, got.y)
}

@(test)
test_top_down_screen_pos_to_tile :: proc(t: ^testing.T) {
	cam := Camera{pos = {10, 20}, zoom = 2}
	// unproject the top-left corner of tile (3,2): (182, 108)
	got := top_down_screen_pos_to_tile(cam, {182, 108}, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(got.x, 3) && NEAR(got.y, 2),
		"top-down expected tile (3,2), got (%v,%v)", got.x, got.y)
}

@(test)
test_screen_pos_round_trip :: proc(t: ^testing.T) {
	cam := Camera{pos = {37, -12}, zoom = 1} // integer camera: anchors land on exact pixels
	for y in 2 ..= 6 {
		for x in 1 ..= 7 {
			// iso: the top vertex (x + w/2, y) must unproject back to (x,y)
			r := iso_tile_to_screen_rect(cam, {x, y}, TEST_TILE_SIZE)
			got := iso_screen_pos_to_tile(cam, {int(r.x + r.w * 0.5), int(r.y)}, TEST_TILE_SIZE)
			testing.expectf(t, NEAR(got.x, f32(x)) && NEAR(got.y, f32(y)),
				"iso round trip for (%d,%d) gave (%v,%v)", x, y, got.x, got.y)

			// top-down: the top-left corner (x, y) must unproject back to (x,y)
			r2 := top_down_tile_to_screen_rect(cam, {x, y}, TEST_TILE_SIZE)
			got2 := top_down_screen_pos_to_tile(cam, {int(r2.x), int(r2.y)}, TEST_TILE_SIZE)
			testing.expectf(t, NEAR(got2.x, f32(x)) && NEAR(got2.y, f32(y)),
				"top-down round trip for (%d,%d) gave (%v,%v)", x, y, got2.x, got2.y)
		}
	}
}

@(test)
test_iso_focus_camera_on_tile :: proc(t: ^testing.T) {
	cam := Camera{pos = {500, 500}, zoom = 1}
	screen := Point{640, 480}
	// ts = {32,16}; pos.x = (2-3)*16 - 16 - 320 = -352; pos.y = (2+3)*8 - 240 = -200
	iso_focus_camera_on_tile(&cam, {2, 3}, screen, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(cam.pos.x, -352) && NEAR(cam.pos.y, -200),
		"iso expected pos {-352,-200}, got %v", cam.pos)

	r := iso_tile_to_screen_rect(cam, {2, 3}, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(r.x, 320) && NEAR(r.y, 240),
		"iso focused tile rect should sit at (320,240), got (%v,%v)", r.x, r.y)
}

@(test)
test_top_down_focus_camera_on_tile :: proc(t: ^testing.T) {
	cam := Camera{pos = {500, 500}, zoom = 1}
	screen := Point{640, 480}
	// ts = {32,32}; tile center at screen center:
	// pos.x = 2*32 + 16 - 320 = -240; pos.y = 3*32 + 16 - 240 = -128
	top_down_focus_camera_on_tile(&cam, {2, 3}, screen, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(cam.pos.x, -240) && NEAR(cam.pos.y, -128),
		"top-down expected pos {-240,-128}, got %v", cam.pos)

	r := top_down_tile_to_screen_rect(cam, {2, 3}, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(r.x + r.w * 0.5, 320) && NEAR(r.y + r.h * 0.5, 240),
		"top-down focused tile center should sit at (320,240), got (%v,%v)", r.x + r.w * 0.5, r.y + r.h * 0.5)
}

@(test)
test_zoom_at_cursor_fixes_tile :: proc(t: ^testing.T) {
	cam := Camera{pos = {100, 50}, zoom = 1}
	cfg := default_config()

	// iso
	mouse := Point{214, 133}
	before := iso_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE)
	iso_zoom_at_cursor(&cam, mouse, 2.5, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, 2.5), "iso zoom should be 2.5, got %v", cam.zoom)
	after := iso_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(before.x, after.x) && NEAR(before.y, after.y),
		"iso cursor tile drifted: before (%v,%v) after (%v,%v)", before.x, before.y, after.x, after.y)

	// top-down
	cam = Camera{pos = {100, 50}, zoom = 1}
	before = top_down_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE)
	top_down_zoom_at_cursor(&cam, mouse, 2.5, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, 2.5), "top-down zoom should be 2.5, got %v", cam.zoom)
	after = top_down_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE)
	testing.expectf(t, NEAR(before.x, after.x) && NEAR(before.y, after.y),
		"top-down cursor tile drifted: before (%v,%v) after (%v,%v)", before.x, before.y, after.x, after.y)
}

@(test)
test_zoom_clamped :: proc(t: ^testing.T) {
	cfg := default_config()
	cam := Camera{pos = {100, 50}, zoom = 1}
	iso_zoom_at_cursor(&cam, {50, 50}, 0.01, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, cfg.zoom_min), "iso low zoom should clamp to %v, got %v", cfg.zoom_min, cam.zoom)

	cam = Camera{pos = {100, 50}, zoom = 1}
	iso_zoom_at_cursor(&cam, {50, 50}, 99.0, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, cfg.zoom_max), "iso high zoom should clamp to %v, got %v", cfg.zoom_max, cam.zoom)

	cam = Camera{pos = {100, 50}, zoom = 1}
	top_down_zoom_at_cursor(&cam, {50, 50}, 0.01, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, cfg.zoom_min), "top-down low zoom should clamp to %v, got %v", cfg.zoom_min, cam.zoom)

	cam = Camera{pos = {100, 50}, zoom = 1}
	top_down_zoom_at_cursor(&cam, {50, 50}, 99.0, TEST_TILE_SIZE, cfg)
	testing.expectf(t, NEAR(cam.zoom, cfg.zoom_max), "top-down high zoom should clamp to %v, got %v", cfg.zoom_max, cam.zoom)
}

@(test)
test_default_config_and_custom_zoom_range :: proc(t: ^testing.T) {
	cfg := default_config()
	testing.expectf(t, NEAR(cfg.zoom_min, 0.5) && NEAR(cfg.zoom_max, 5.0),
		"default config should be [0.5,5.0], got [%v,%v]", cfg.zoom_min, cfg.zoom_max)

	custom := Config{zoom_min = 1.0, zoom_max = 3.0}
	cam := Camera{pos = {100, 50}, zoom = 1}
	iso_zoom_at_cursor(&cam, {50, 50}, 0.5, TEST_TILE_SIZE, custom)
	testing.expectf(t, NEAR(cam.zoom, 1.0), "custom min should clamp to 1.0, got %v", cam.zoom)
	iso_zoom_at_cursor(&cam, {50, 50}, 10.0, TEST_TILE_SIZE, custom)
	testing.expectf(t, NEAR(cam.zoom, 3.0), "custom max should clamp to 3.0, got %v", cam.zoom)
}

// anchor projects the tile's culling anchor to screen space and returns the
// margin (one culling step) for that projection:
//   - iso: the diamond top vertex, margin = {ts.x/2, ts.y/2}
//   - top-down: the rect top-left corner, margin = {ts.x, ts.y}
//
// The row-window culling uses floor() on the entering edge equations, so it is
// conservative by up to one step per boundary. The oracle therefore checks two
// inclusions instead of equality:
//   - every tile picked is inside the padded viewport expanded by one step
//   - every tile whose anchor is strictly inside the padded viewport by one
//     step is picked
anchor_and_margin :: proc(use_iso: bool, cam: Camera, tile: Point, tile_size_px: f32) -> (anchor, margin: FPoint) {
	if use_iso {
		ts := iso_projected_tile_size(cam, tile_size_px)
		step := FPoint{ts.x / 2.0, ts.y / 2.0}
		return {
			f32(tile.x - tile.y) * step.x - cam.pos.x,
			f32(tile.x + tile.y) * step.y - cam.pos.y,
		}, step
	}
	ts := top_down_projected_tile_size(cam, tile_size_px)
	return {
		f32(tile.x) * ts.x - cam.pos.x,
		f32(tile.y) * ts.y - cam.pos.y,
	}, ts
}

// verify a tile's pick status against the anchor oracle
check_pick :: proc(
	t: ^testing.T,
	use_iso: bool,
	label: string,
	camera: Camera,
	screen: Point,
	tile: Point,
	padding: f32,
	picked: bool,
	tile_size_px: f32,
) {
	anchor, margin := anchor_and_margin(use_iso, camera, tile, tile_size_px)
	in_expanded := anchor.x >= -padding - margin.x && anchor.x <= f32(screen.x) + padding + margin.x &&
	               anchor.y >= -padding - margin.y && anchor.y <= f32(screen.y) + padding + margin.y
	strictly_inside := anchor.x >= -padding + margin.x && anchor.x <= f32(screen.x) + padding - margin.x &&
	                  anchor.y >= -padding + margin.y && anchor.y <= f32(screen.y) + padding - margin.y

	testing.expectf(t, !picked || in_expanded,
		"%s: tile (%d,%d) picked but off-screen (expanded), anchor %v margin %v", label, tile.x, tile.y, anchor, margin)
	testing.expectf(t, !strictly_inside || picked,
		"%s: tile (%d,%d) strictly visible but not picked, anchor %v margin %v", label, tile.x, tile.y, anchor, margin)
}

@(test)
test_iso_row_range_consistency :: proc(t: ^testing.T) {
	camera := Camera{pos = {24.5, -31.5}, zoom = 1.3}
	screen := Point{640, 400}
	level_w, level_h := 50, 40
	paddings := [2]f32{0.0, 100.0}
	for padding in paddings {
		for y in 0 ..< level_h {
			x_min, x_max, ok := iso_visible_row_range(camera, screen, level_w, y, TEST_TILE_SIZE, padding)
			for x in 0 ..< level_w {
				picked := ok && x_min <= x && x <= x_max
				check_pick(t, true, "iso row", camera, screen, {x, y}, padding, picked, TEST_TILE_SIZE)
			}
		}
	}
}

@(test)
test_top_down_row_range_consistency :: proc(t: ^testing.T) {
	camera := Camera{pos = {24.5, -31.5}, zoom = 1.3}
	screen := Point{640, 400}
	level_w, level_h := 50, 40
	paddings := [2]f32{0.0, 100.0}
	for padding in paddings {
		for y in 0 ..< level_h {
			x_min, x_max, ok := top_down_visible_row_range(camera, screen, level_w, y, TEST_TILE_SIZE, padding)
			for x in 0 ..< level_w {
				picked := ok && x_min <= x && x <= x_max
				check_pick(t, false, "top-down row", camera, screen, {x, y}, padding, picked, TEST_TILE_SIZE)
			}
		}
	}
}

@(test)
test_iso_visible_y_range :: proc(t: ^testing.T) {
	camera := Camera{pos = {0, 0}, zoom = 1}
	y_min, y_max := iso_visible_y_range(camera, {320, 160}, 40, TEST_TILE_SIZE)
	testing.expectf(t, y_min >= 0 && y_max >= y_min && y_max < 40,
		"iso y range [%d,%d] out of bounds for level 40", y_min, y_max)

	camera.pos = {0, 100000}
	y_min, y_max = iso_visible_y_range(camera, {320, 160}, 10, TEST_TILE_SIZE)
	testing.expectf(t, y_min == 9 && y_max == 9,
		"iso far-bottom y range should clamp to [9,9], got [%d,%d]", y_min, y_max)

	camera.pos = {0, -100000}
	y_min, y_max = iso_visible_y_range(camera, {320, 160}, 10, TEST_TILE_SIZE)
	testing.expectf(t, y_min == 0 && y_max == 0,
		"iso far-top y range should clamp to [0,0], got [%d,%d]", y_min, y_max)
}

@(test)
test_top_down_visible_y_range :: proc(t: ^testing.T) {
	camera := Camera{pos = {0, 0}, zoom = 1} // ts = {32,32}
	y_min, y_max := top_down_visible_y_range(camera, {320, 160}, 40, TEST_TILE_SIZE, 0.0)
	// rows 0..5 have anchors within screen.y=160: floor((0..160)/32) = 0..5
	testing.expectf(t, y_min == 0 && y_max == 5,
		"top-down y range should be [0,5], got [%d,%d]", y_min, y_max)

	camera.pos.y = -160
	y_min, y_max = top_down_visible_y_range(camera, {320, 160}, 40, TEST_TILE_SIZE, 0.0)
	// cam.y=-160 => rows from floor(-160/32)=-5 to floor(0/32)=0 => clamp -> [0,0]
	testing.expectf(t, y_min == 0 && y_max == 0,
		"top-down shifted y range should clamp to [0,0], got [%d,%d]", y_min, y_max)
}

// collect_visits runs a for_each_visible_tile pass and records every (pos, rect);
// never used as a closure — this is a plain helper the test bodies build their
// structs for, since Odin has no closures.
Visits :: struct {
	t:        ^testing.T,
	use_iso:  bool,
	camera:   Camera,
	level_w:  int,
	visited:  map[int]bool,
	order:    [dynamic]int,
	dupes:    int,
	rect_bad: int,
}

test_run_for_each :: proc(use_iso: bool, v: ^Visits, camera: Camera, screen: Point, level_w, level_h: int, padding: f32) {
	if use_iso {
		iso_for_each_visible_tile(camera, screen, level_w, level_h, TEST_TILE_SIZE, padding, v, visit_all)
	} else {
		top_down_for_each_visible_tile(camera, screen, level_w, level_h, TEST_TILE_SIZE, padding, v, visit_all)
	}
}

visit_all :: proc(v: ^Visits, pos: Point, rect: FRect) -> bool {
	idx := pos.y * v.level_w + pos.x
	if v.visited[idx] {
		v.dupes += 1
	}
	v.visited[idx] = true
	append(&v.order, idx)

	// the reported rect must be the tile's exact projection
	if v.use_iso {
		want := iso_tile_to_screen_rect(v.camera, pos, TEST_TILE_SIZE)
		if !(NEAR(rect.x, want.x) && NEAR(rect.y, want.y) && NEAR(rect.w, want.w) && NEAR(rect.h, want.h)) {
			v.rect_bad += 1
		}
	} else {
		want := top_down_tile_to_screen_rect(v.camera, pos, TEST_TILE_SIZE)
		if !(NEAR(rect.x, want.x) && NEAR(rect.y, want.y) && NEAR(rect.w, want.w) && NEAR(rect.h, want.h)) {
			v.rect_bad += 1
		}
	}
	return true
}

check_for_each_pass :: proc(t: ^testing.T, use_iso: bool, label: string, camera: Camera, screen: Point, level_w, level_h: int, padding: f32) {
	v := Visits{
		t = t, use_iso = use_iso, camera = camera, level_w = level_w,
		visited = make(map[int]bool), order = make([dynamic]int),
	}
	defer delete(v.visited)
	defer delete(v.order)

	test_run_for_each(use_iso, &v, camera, screen, level_w, level_h, padding)

	testing.expectf(t, v.dupes == 0, "%s: %d duplicate visits", label, v.dupes)
	testing.expectf(t, v.rect_bad == 0, "%s: %d bad rects reported", label, v.rect_bad)

	// completeness: top-down bands include padding, so strictly-inside tiles
	// must always be visited; iso pads only the row windows, not the y band, so
	// strict completeness holds only with zero padding.
	strict_all := !use_iso || padding == 0.0
	for y in 0 ..< level_h {
		for x in 0 ..< level_w {
			idx := y * level_w + x
			picked := v.visited[idx]
			anchor, margin := anchor_and_margin(use_iso, camera, {x, y}, TEST_TILE_SIZE)
			in_expanded := anchor.x >= -padding - margin.x && anchor.x <= f32(screen.x) + padding + margin.x &&
			               anchor.y >= -padding - margin.y && anchor.y <= f32(screen.y) + padding + margin.y
			strictly_inside := anchor.x >= -padding + margin.x && anchor.x <= f32(screen.x) + padding - margin.x &&
			                  anchor.y >= -padding + margin.y && anchor.y <= f32(screen.y) + padding - margin.y

			testing.expectf(t, !picked || in_expanded,
				"%s: tile (%d,%d) visited but off-screen (expanded), anchor %v", label, x, y, anchor)
			if strict_all {
				testing.expectf(t, !strictly_inside || picked,
					"%s: tile (%d,%d) strictly visible but not visited, anchor %v", label, x, y, anchor)
			}
		}
	}

	testing.expectf(t, len(v.visited) == len(v.order), "%s: %d unique visited but %d visits", label, len(v.visited), len(v.order))
}

@(test)
test_iso_for_each_visible_tile :: proc(t: ^testing.T) {
	camera := Camera{pos = {24.5, -31.5}, zoom = 1.3}
	check_for_each_pass(t, true, "iso", camera, {640, 400}, 50, 40, 0.0)
	check_for_each_pass(t, true, "iso", camera, {640, 400}, 50, 40, 100.0)
	// a zoomed-out camera covering the whole level must visit every tile
	check_for_each_pass(t, true, "iso full", Camera{pos = {0, 0}, zoom = 0.5}, {640, 400}, 20, 20, 0.0)
}

@(test)
test_top_down_for_each_visible_tile :: proc(t: ^testing.T) {
	camera := Camera{pos = {24.5, -31.5}, zoom = 1.3}
	check_for_each_pass(t, false, "top-down", camera, {640, 400}, 50, 40, 0.0)
	check_for_each_pass(t, false, "top-down", camera, {640, 400}, 50, 40, 100.0)
	check_for_each_pass(t, false, "top-down full", Camera{pos = {0, 0}, zoom = 0.5}, {640, 400}, 20, 20, 0.0)
}

@(test)
test_for_each_visible_tile_early_stop :: proc(t: ^testing.T) {
	camera := Camera{pos = {24.5, -31.5}, zoom = 1.3}

	ctx := struct{ nb_calls: int }{}
	iso_for_each_visible_tile(
		camera, {640, 400}, 50, 40, TEST_TILE_SIZE, 200.0,
		&ctx,
		proc(ctx: ^struct{ nb_calls: int }, pos: Point, rect: FRect) -> bool {
			ctx.nb_calls += 1
			return ctx.nb_calls < 5 // stop after 5 tiles
		},
	)
	testing.expectf(t, ctx.nb_calls == 5, "iso expected 5 calls, got %d", ctx.nb_calls)

	ctx.nb_calls = 0
	top_down_for_each_visible_tile(
		camera, {640, 400}, 50, 40, TEST_TILE_SIZE, 200.0,
		&ctx,
		proc(ctx: ^struct{ nb_calls: int }, pos: Point, rect: FRect) -> bool {
			ctx.nb_calls += 1
			return ctx.nb_calls < 5
		},
	)
	testing.expectf(t, ctx.nb_calls == 5, "top-down expected 5 calls, got %d", ctx.nb_calls)
}

@(test)
test_empty_level :: proc(t: ^testing.T) {
	ctx := struct{ count: int }{}
	iso_for_each_visible_tile(
		Camera{}, {640, 400}, 0, 0, TEST_TILE_SIZE, 200.0,
		&ctx,
		proc(ctx: ^struct{ count: int }, pos: Point, rect: FRect) -> bool {
			ctx.count += 1
			return true
		},
	)
	testing.expectf(t, ctx.count == 0, "iso empty level should visit nothing, visited %d", ctx.count)

	ctx.count = 0
	top_down_for_each_visible_tile(
		Camera{}, {640, 400}, 0, 0, TEST_TILE_SIZE, 200.0,
		&ctx,
		proc(ctx: ^struct{ count: int }, pos: Point, rect: FRect) -> bool {
			ctx.count += 1
			return true
		},
	)
	testing.expectf(t, ctx.count == 0, "top-down empty level should visit nothing, visited %d", ctx.count)
}