// Rust port of tilemap_test.rs: 19 tests using the same names, inputs, and
// expected values as the originals. Where the original threaded state through the
// iterators' generic user_data, capture it in the visit closure instead.

#![allow(non_snake_case)] // NEAR keeps its helper name

use crate::isometric::{
    iso_focus_camera_on_tile, iso_for_each_visible_tile, iso_projected_tile_size,
    iso_screen_pos_to_tile, iso_tile_to_screen_rect, iso_visible_row_range, iso_visible_y_range,
    iso_zoom_at_cursor,
};
use crate::tilemap::{default_config, Camera, Config, FPoint, FRect, Point};
use crate::top_down::{
    top_down_focus_camera_on_tile, top_down_for_each_visible_tile, top_down_projected_tile_size,
    top_down_screen_pos_to_tile, top_down_tile_to_screen_rect, top_down_visible_row_range,
    top_down_visible_y_range, top_down_zoom_at_cursor,
};
use std::collections::HashMap;

const EPSILON: f32 = 1e-4;

fn NEAR(a: f32, b: f32) -> bool {
    (a - b).abs() <= EPSILON
}

const TEST_TILE_SIZE: f32 = 32.0;

#[test]
fn test_projected_tile_size() {
    let mut cam = Camera {
        pos: FPoint { x: 0.0, y: 0.0 },
        zoom: 1.0,
    };

    // iso: a diamond twice as wide as its top half is tall
    let mut ts = iso_projected_tile_size(cam, TEST_TILE_SIZE);
    assert!(
        NEAR(ts.x, 32.0) && NEAR(ts.y, 16.0),
        "iso zoom 1 should give {{32,16}}, got ({}, {})",
        ts.x,
        ts.y
    );

    cam.zoom = 2.0;
    ts = iso_projected_tile_size(cam, TEST_TILE_SIZE);
    assert!(
        NEAR(ts.x, 64.0) && NEAR(ts.y, 32.0),
        "iso zoom 2 should give {{64,32}}, got ({}, {})",
        ts.x,
        ts.y
    );

    cam.zoom = 0.5;
    ts = iso_projected_tile_size(cam, TEST_TILE_SIZE);
    assert!(
        NEAR(ts.x, 16.0) && NEAR(ts.y, 8.0),
        "iso zoom 0.5 should give {{16,8}}, got ({}, {})",
        ts.x,
        ts.y
    );

    // top-down: a square
    cam.zoom = 1.0;
    let mut ts2 = top_down_projected_tile_size(cam, TEST_TILE_SIZE);
    assert!(
        NEAR(ts2.x, 32.0) && NEAR(ts2.y, 32.0),
        "top-down zoom 1 should give {{32,32}}, got ({}, {})",
        ts2.x,
        ts2.y
    );

    cam.zoom = 2.0;
    ts2 = top_down_projected_tile_size(cam, TEST_TILE_SIZE);
    assert!(
        NEAR(ts2.x, 64.0) && NEAR(ts2.y, 64.0),
        "top-down zoom 2 should give {{64,64}}, got ({}, {})",
        ts2.x,
        ts2.y
    );
}

#[test]
fn test_iso_tile_to_screen_rect() {
    let cam = Camera {
        pos: FPoint { x: 10.0, y: 20.0 },
        zoom: 2.0,
    }; // ts = {64,32}
    let r = iso_tile_to_screen_rect(cam, Point { x: 3, y: 1 }, TEST_TILE_SIZE);
    // x = (3-1)*64/2 - 64/2 - 10 = 22
    // y = (3+1)*32/2 - 20 = 44
    assert!(
        NEAR(r.x, 22.0) && NEAR(r.y, 44.0) && NEAR(r.w, 64.0) && NEAR(r.h, 64.0),
        "iso expected {{22,44,64,64}}, got {:?}",
        r
    );
}

#[test]
fn test_top_down_tile_to_screen_rect() {
    let cam = Camera {
        pos: FPoint { x: 10.0, y: 20.0 },
        zoom: 2.0,
    }; // ts = {64,64}
    let r = top_down_tile_to_screen_rect(cam, Point { x: 3, y: 2 }, TEST_TILE_SIZE);
    // x = 3*64 - 10 = 182
    // y = 2*64 - 20 = 108
    assert!(
        NEAR(r.x, 182.0) && NEAR(r.y, 108.0) && NEAR(r.w, 64.0) && NEAR(r.h, 64.0),
        "top-down expected {{182,108,64,64}}, got {:?}",
        r
    );
}

#[test]
fn test_iso_screen_pos_to_tile() {
    let cam = Camera {
        pos: FPoint { x: 10.0, y: 20.0 },
        zoom: 2.0,
    };
    // unproject the top-vertex screen coordinate of tile (3,1):
    // top vertex = rect.x + w/2, rect.y = 54, 44
    let got = iso_screen_pos_to_tile(cam, Point { x: 54, y: 44 }, TEST_TILE_SIZE);
    assert!(
        NEAR(got.x, 3.0) && NEAR(got.y, 1.0),
        "iso expected tile (3,1), got ({}, {})",
        got.x,
        got.y
    );
}

#[test]
fn test_top_down_screen_pos_to_tile() {
    let cam = Camera {
        pos: FPoint { x: 10.0, y: 20.0 },
        zoom: 2.0,
    };
    // unproject the top-left corner of tile (3,2): (182, 108)
    let got = top_down_screen_pos_to_tile(cam, Point { x: 182, y: 108 }, TEST_TILE_SIZE);
    assert!(
        NEAR(got.x, 3.0) && NEAR(got.y, 2.0),
        "top-down expected tile (3,2), got ({}, {})",
        got.x,
        got.y
    );
}

#[test]
fn test_screen_pos_round_trip() {
    let cam = Camera {
        pos: FPoint { x: 37.0, y: -12.0 },
        zoom: 1.0,
    }; // integer camera: anchors land on exact pixels
    for y in 2..=6isize {
        for x in 1..=7isize {
            // iso: the top vertex (x + w/2, y) must unproject back to (x,y)
            let r = iso_tile_to_screen_rect(cam, Point { x, y }, TEST_TILE_SIZE);
            let got = iso_screen_pos_to_tile(
                cam,
                Point {
                    x: (r.x + r.w * 0.5) as isize,
                    y: r.y as isize,
                },
                TEST_TILE_SIZE,
            );
            assert!(
                NEAR(got.x, x as f32) && NEAR(got.y, y as f32),
                "iso round trip for ({}, {}) gave ({}, {})",
                x,
                y,
                got.x,
                got.y
            );

            // top-down: the top-left corner (x, y) must unproject back to (x,y)
            let r2 = top_down_tile_to_screen_rect(cam, Point { x, y }, TEST_TILE_SIZE);
            let got2 = top_down_screen_pos_to_tile(
                cam,
                Point {
                    x: r2.x as isize,
                    y: r2.y as isize,
                },
                TEST_TILE_SIZE,
            );
            assert!(
                NEAR(got2.x, x as f32) && NEAR(got2.y, y as f32),
                "top-down round trip for ({}, {}) gave ({}, {})",
                x,
                y,
                got2.x,
                got2.y
            );
        }
    }
}

#[test]
fn test_iso_focus_camera_on_tile() {
    let mut cam = Camera {
        pos: FPoint { x: 500.0, y: 500.0 },
        zoom: 1.0,
    };
    let screen = Point { x: 640, y: 480 };
    // ts = {32,16}; pos.x = (2-3)*16 - 16 - 320 = -352; pos.y = (2+3)*8 - 240 = -200
    iso_focus_camera_on_tile(&mut cam, Point { x: 2, y: 3 }, screen, TEST_TILE_SIZE);
    assert!(
        NEAR(cam.pos.x, -352.0) && NEAR(cam.pos.y, -200.0),
        "iso expected pos {{-352,-200}}, got {:?}",
        cam.pos
    );

    let r = iso_tile_to_screen_rect(cam, Point { x: 2, y: 3 }, TEST_TILE_SIZE);
    assert!(
        NEAR(r.x, 320.0) && NEAR(r.y, 240.0),
        "iso focused tile rect should sit at (320,240), got ({}, {})",
        r.x,
        r.y
    );
}

#[test]
fn test_top_down_focus_camera_on_tile() {
    let mut cam = Camera {
        pos: FPoint { x: 500.0, y: 500.0 },
        zoom: 1.0,
    };
    let screen = Point { x: 640, y: 480 };
    // ts = {32,32}; tile center at screen center:
    // pos.x = 2*32 + 16 - 320 = -240; pos.y = 3*32 + 16 - 240 = -128
    top_down_focus_camera_on_tile(&mut cam, Point { x: 2, y: 3 }, screen, TEST_TILE_SIZE);
    assert!(
        NEAR(cam.pos.x, -240.0) && NEAR(cam.pos.y, -128.0),
        "top-down expected pos {{-240,-128}}, got {:?}",
        cam.pos
    );

    let r = top_down_tile_to_screen_rect(cam, Point { x: 2, y: 3 }, TEST_TILE_SIZE);
    assert!(
        NEAR(r.x + r.w * 0.5, 320.0) && NEAR(r.y + r.h * 0.5, 240.0),
        "top-down focused tile center should sit at (320,240), got ({}, {})",
        r.x + r.w * 0.5,
        r.y + r.h * 0.5
    );
}

#[test]
fn test_zoom_at_cursor_fixes_tile() {
    let mut cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    let cfg = default_config();

    // iso
    let mouse = Point { x: 214, y: 133 };
    let mut before = iso_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE);
    iso_zoom_at_cursor(&mut cam, mouse, 2.5, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, 2.5),
        "iso zoom should be 2.5, got {}",
        cam.zoom
    );
    let mut after = iso_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE);
    assert!(
        NEAR(before.x, after.x) && NEAR(before.y, after.y),
        "iso cursor tile drifted: before ({}, {}) after ({}, {})",
        before.x,
        before.y,
        after.x,
        after.y
    );

    // top-down
    cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    before = top_down_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE);
    top_down_zoom_at_cursor(&mut cam, mouse, 2.5, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, 2.5),
        "top-down zoom should be 2.5, got {}",
        cam.zoom
    );
    after = top_down_screen_pos_to_tile(cam, mouse, TEST_TILE_SIZE);
    assert!(
        NEAR(before.x, after.x) && NEAR(before.y, after.y),
        "top-down cursor tile drifted: before ({}, {}) after ({}, {})",
        before.x,
        before.y,
        after.x,
        after.y
    );
}

#[test]
fn test_zoom_clamped() {
    let cfg = default_config();
    let mut cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    iso_zoom_at_cursor(&mut cam, Point { x: 50, y: 50 }, 0.01, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, cfg.zoom_min),
        "iso low zoom should clamp to {}, got {}",
        cfg.zoom_min,
        cam.zoom
    );

    cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    iso_zoom_at_cursor(&mut cam, Point { x: 50, y: 50 }, 99.0, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, cfg.zoom_max),
        "iso high zoom should clamp to {}, got {}",
        cfg.zoom_max,
        cam.zoom
    );

    cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    top_down_zoom_at_cursor(&mut cam, Point { x: 50, y: 50 }, 0.01, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, cfg.zoom_min),
        "top-down low zoom should clamp to {}, got {}",
        cfg.zoom_min,
        cam.zoom
    );

    cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    top_down_zoom_at_cursor(&mut cam, Point { x: 50, y: 50 }, 99.0, TEST_TILE_SIZE, cfg);
    assert!(
        NEAR(cam.zoom, cfg.zoom_max),
        "top-down high zoom should clamp to {}, got {}",
        cfg.zoom_max,
        cam.zoom
    );
}

#[test]
fn test_default_config_and_custom_zoom_range() {
    let cfg = default_config();
    assert!(
        NEAR(cfg.zoom_min, 0.5) && NEAR(cfg.zoom_max, 5.0),
        "default config should be [0.5,5.0], got [{},{}]",
        cfg.zoom_min,
        cfg.zoom_max
    );

    let custom = Config {
        zoom_min: 1.0,
        zoom_max: 3.0,
    };
    let mut cam = Camera {
        pos: FPoint { x: 100.0, y: 50.0 },
        zoom: 1.0,
    };
    iso_zoom_at_cursor(
        &mut cam,
        Point { x: 50, y: 50 },
        0.5,
        TEST_TILE_SIZE,
        custom,
    );
    assert!(
        NEAR(cam.zoom, 1.0),
        "custom min should clamp to 1.0, got {}",
        cam.zoom
    );
    iso_zoom_at_cursor(
        &mut cam,
        Point { x: 50, y: 50 },
        10.0,
        TEST_TILE_SIZE,
        custom,
    );
    assert!(
        NEAR(cam.zoom, 3.0),
        "custom max should clamp to 3.0, got {}",
        cam.zoom
    );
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
fn anchor_and_margin(
    use_iso: bool,
    cam: Camera,
    tile: Point,
    tile_size_px: f32,
) -> (FPoint, FPoint) {
    if use_iso {
        let ts = iso_projected_tile_size(cam, tile_size_px);
        let step = FPoint {
            x: ts.x / 2.0,
            y: ts.y / 2.0,
        };
        return (
            FPoint {
                x: (tile.x - tile.y) as f32 * step.x - cam.pos.x,
                y: (tile.x + tile.y) as f32 * step.y - cam.pos.y,
            },
            step,
        );
    }
    let ts = top_down_projected_tile_size(cam, tile_size_px);
    (
        FPoint {
            x: tile.x as f32 * ts.x - cam.pos.x,
            y: tile.y as f32 * ts.y - cam.pos.y,
        },
        ts,
    )
}

// verify a tile's pick status against the anchor oracle
fn check_pick(
    use_iso: bool,
    label: &str,
    camera: Camera,
    screen: Point,
    tile: Point,
    padding: f32,
    picked: bool,
    tile_size_px: f32,
) {
    let (anchor, margin) = anchor_and_margin(use_iso, camera, tile, tile_size_px);
    let in_expanded = anchor.x >= -padding - margin.x
        && anchor.x <= screen.x as f32 + padding + margin.x
        && anchor.y >= -padding - margin.y
        && anchor.y <= screen.y as f32 + padding + margin.y;
    let strictly_inside = anchor.x >= -padding + margin.x
        && anchor.x <= screen.x as f32 + padding - margin.x
        && anchor.y >= -padding + margin.y
        && anchor.y <= screen.y as f32 + padding - margin.y;

    assert!(
        !picked || in_expanded,
        "{}: tile ({},{}) picked but off-screen (expanded), anchor {:?} margin {:?}",
        label,
        tile.x,
        tile.y,
        anchor,
        margin
    );
    assert!(
        !strictly_inside || picked,
        "{}: tile ({},{}) strictly visible but not picked, anchor {:?} margin {:?}",
        label,
        tile.x,
        tile.y,
        anchor,
        margin
    );
}

#[test]
fn test_iso_row_range_consistency() {
    let camera = Camera {
        pos: FPoint { x: 24.5, y: -31.5 },
        zoom: 1.3,
    };
    let screen = Point { x: 640, y: 400 };
    let level_w: isize = 50;
    let level_h: isize = 40;
    let paddings = [0.0_f32, 100.0];
    for &padding in paddings.iter() {
        for y in 0..level_h {
            let (x_min, x_max, ok) =
                iso_visible_row_range(camera, screen, level_w, y, TEST_TILE_SIZE, padding);
            for x in 0..level_w {
                let picked = ok && x_min <= x && x <= x_max;
                check_pick(
                    true,
                    "iso row",
                    camera,
                    screen,
                    Point { x, y },
                    padding,
                    picked,
                    TEST_TILE_SIZE,
                );
            }
        }
    }
}

#[test]
fn test_top_down_row_range_consistency() {
    let camera = Camera {
        pos: FPoint { x: 24.5, y: -31.5 },
        zoom: 1.3,
    };
    let screen = Point { x: 640, y: 400 };
    let level_w: isize = 50;
    let level_h: isize = 40;
    let paddings = [0.0_f32, 100.0];
    for &padding in paddings.iter() {
        for y in 0..level_h {
            let (x_min, x_max, ok) =
                top_down_visible_row_range(camera, screen, level_w, y, TEST_TILE_SIZE, padding);
            for x in 0..level_w {
                let picked = ok && x_min <= x && x <= x_max;
                check_pick(
                    false,
                    "top-down row",
                    camera,
                    screen,
                    Point { x, y },
                    padding,
                    picked,
                    TEST_TILE_SIZE,
                );
            }
        }
    }
}

#[test]
fn test_iso_visible_y_range() {
    let mut camera = Camera {
        pos: FPoint { x: 0.0, y: 0.0 },
        zoom: 1.0,
    };
    let (y_min, y_max) = iso_visible_y_range(camera, Point { x: 320, y: 160 }, 40, TEST_TILE_SIZE);
    assert!(
        y_min >= 0 && y_max >= y_min && y_max < 40,
        "iso y range [{},{}] out of bounds for level 40",
        y_min,
        y_max
    );

    camera.pos = FPoint {
        x: 0.0,
        y: 100000.0,
    };
    let (y_min, y_max) = iso_visible_y_range(camera, Point { x: 320, y: 160 }, 10, TEST_TILE_SIZE);
    assert!(
        y_min == 9 && y_max == 9,
        "iso far-bottom y range should clamp to [9,9], got [{},{}]",
        y_min,
        y_max
    );

    camera.pos = FPoint {
        x: 0.0,
        y: -100000.0,
    };
    let (y_min, y_max) = iso_visible_y_range(camera, Point { x: 320, y: 160 }, 10, TEST_TILE_SIZE);
    assert!(
        y_min == 0 && y_max == 0,
        "iso far-top y range should clamp to [0,0], got [{},{}]",
        y_min,
        y_max
    );
}

#[test]
fn test_top_down_visible_y_range() {
    let mut camera = Camera {
        pos: FPoint { x: 0.0, y: 0.0 },
        zoom: 1.0,
    }; // ts = {32,32}
    let (y_min, y_max) =
        top_down_visible_y_range(camera, Point { x: 320, y: 160 }, 40, TEST_TILE_SIZE, 0.0);
    // rows 0..5 have anchors within screen.y=160: floor((0..160)/32) = 0..5
    assert!(
        y_min == 0 && y_max == 5,
        "top-down y range should be [0,5], got [{},{}]",
        y_min,
        y_max
    );

    camera.pos.y = -160.0;
    let (y_min, y_max) =
        top_down_visible_y_range(camera, Point { x: 320, y: 160 }, 40, TEST_TILE_SIZE, 0.0);
    // cam.y=-160 => rows from floor(-160/32)=-5 to floor(0/32)=0 => clamp -> [0,0]
    assert!(
        y_min == 0 && y_max == 0,
        "top-down shifted y range should clamp to [0,0], got [{},{}]",
        y_min,
        y_max
    );
}

// collect_visits runs a for_each_visible_tile pass and records every (pos, rect);
// never used as a closure — this is a plain helper the test bodies build their
// structs for, since the language has no closures.
// Port note: the fields the original pushed through `user_data` are captured by the
// `visit` closure here; the carried `t: ^testing.T` has no counterpart since
// assertions run in check_for_each_pass after the pass. The original map/dynamic
// array and its defer deletes are plain std collections that drop themselves
// (no tracked allocator assertions exist in the original test file to port).
struct Visits {
    use_iso: bool,
    camera: Camera,
    level_w: isize,
    visited: HashMap<isize, bool>,
    order: Vec<isize>,
    dupes: isize,
    rect_bad: isize,
}

fn test_run_for_each(
    use_iso: bool,
    v: &mut Visits,
    camera: Camera,
    screen: Point,
    level_w: isize,
    level_h: isize,
    padding: f32,
) {
    if use_iso {
        iso_for_each_visible_tile(
            camera,
            screen,
            level_w,
            level_h,
            TEST_TILE_SIZE,
            padding,
            |pos, rect| visit_all(v, pos, rect),
        );
    } else {
        top_down_for_each_visible_tile(
            camera,
            screen,
            level_w,
            level_h,
            TEST_TILE_SIZE,
            padding,
            |pos, rect| visit_all(v, pos, rect),
        );
    }
}

fn visit_all(v: &mut Visits, pos: Point, rect: FRect) -> bool {
    let idx = pos.y * v.level_w + pos.x;
    if *v.visited.get(&idx).unwrap_or(&false) {
        v.dupes += 1;
    }
    v.visited.insert(idx, true);
    v.order.push(idx);

    // the reported rect must be the tile's exact projection
    if v.use_iso {
        let want = iso_tile_to_screen_rect(v.camera, pos, TEST_TILE_SIZE);
        if !(NEAR(rect.x, want.x)
            && NEAR(rect.y, want.y)
            && NEAR(rect.w, want.w)
            && NEAR(rect.h, want.h))
        {
            v.rect_bad += 1;
        }
    } else {
        let want = top_down_tile_to_screen_rect(v.camera, pos, TEST_TILE_SIZE);
        if !(NEAR(rect.x, want.x)
            && NEAR(rect.y, want.y)
            && NEAR(rect.w, want.w)
            && NEAR(rect.h, want.h))
        {
            v.rect_bad += 1;
        }
    }
    true
}

fn check_for_each_pass(
    use_iso: bool,
    label: &str,
    camera: Camera,
    screen: Point,
    level_w: isize,
    level_h: isize,
    padding: f32,
) {
    let mut v = Visits {
        use_iso,
        camera,
        level_w,
        visited: HashMap::new(),
        order: Vec::new(),
        dupes: 0,
        rect_bad: 0,
    };

    test_run_for_each(use_iso, &mut v, camera, screen, level_w, level_h, padding);

    assert!(v.dupes == 0, "{}: {} duplicate visits", label, v.dupes);
    assert!(
        v.rect_bad == 0,
        "{}: {} bad rects reported",
        label,
        v.rect_bad
    );

    // completeness: top-down bands include padding, so strictly-inside tiles
    // must always be visited; iso pads only the row windows, not the y band, so
    // strict completeness holds only with zero padding.
    let strict_all = !use_iso || padding == 0.0;
    for y in 0..level_h {
        for x in 0..level_w {
            let idx = y * level_w + x;
            let picked = *v.visited.get(&idx).unwrap_or(&false);
            let (anchor, margin) =
                anchor_and_margin(use_iso, camera, Point { x, y }, TEST_TILE_SIZE);
            let in_expanded = anchor.x >= -padding - margin.x
                && anchor.x <= screen.x as f32 + padding + margin.x
                && anchor.y >= -padding - margin.y
                && anchor.y <= screen.y as f32 + padding + margin.y;
            let strictly_inside = anchor.x >= -padding + margin.x
                && anchor.x <= screen.x as f32 + padding - margin.x
                && anchor.y >= -padding + margin.y
                && anchor.y <= screen.y as f32 + padding - margin.y;

            assert!(
                !picked || in_expanded,
                "{}: tile ({},{}) visited but off-screen (expanded), anchor {:?}",
                label,
                x,
                y,
                anchor
            );
            if strict_all {
                assert!(
                    !strictly_inside || picked,
                    "{}: tile ({},{}) strictly visible but not visited, anchor {:?}",
                    label,
                    x,
                    y,
                    anchor
                );
            }
        }
    }

    assert!(
        v.visited.len() == v.order.len(),
        "{}: {} unique visited but {} visits",
        label,
        v.visited.len(),
        v.order.len()
    );
}

#[test]
fn test_iso_for_each_visible_tile() {
    let camera = Camera {
        pos: FPoint { x: 24.5, y: -31.5 },
        zoom: 1.3,
    };
    check_for_each_pass(true, "iso", camera, Point { x: 640, y: 400 }, 50, 40, 0.0);
    check_for_each_pass(true, "iso", camera, Point { x: 640, y: 400 }, 50, 40, 100.0);
    // a zoomed-out camera covering the whole level must visit every tile
    check_for_each_pass(
        true,
        "iso full",
        Camera {
            pos: FPoint { x: 0.0, y: 0.0 },
            zoom: 0.5,
        },
        Point { x: 640, y: 400 },
        20,
        20,
        0.0,
    );
}

#[test]
fn test_top_down_for_each_visible_tile() {
    let camera = Camera {
        pos: FPoint { x: 24.5, y: -31.5 },
        zoom: 1.3,
    };
    check_for_each_pass(
        false,
        "top-down",
        camera,
        Point { x: 640, y: 400 },
        50,
        40,
        0.0,
    );
    check_for_each_pass(
        false,
        "top-down",
        camera,
        Point { x: 640, y: 400 },
        50,
        40,
        100.0,
    );
    check_for_each_pass(
        false,
        "top-down full",
        Camera {
            pos: FPoint { x: 0.0, y: 0.0 },
            zoom: 0.5,
        },
        Point { x: 640, y: 400 },
        20,
        20,
        0.0,
    );
}

#[test]
fn test_for_each_visible_tile_early_stop() {
    let camera = Camera {
        pos: FPoint { x: 24.5, y: -31.5 },
        zoom: 1.3,
    };

    let mut nb_calls = 0isize;
    iso_for_each_visible_tile(
        camera,
        Point { x: 640, y: 400 },
        50,
        40,
        TEST_TILE_SIZE,
        200.0,
        |_pos, _rect| {
            nb_calls += 1;
            nb_calls < 5 // stop after 5 tiles
        },
    );
    assert!(nb_calls == 5, "iso expected 5 calls, got {}", nb_calls);

    nb_calls = 0;
    top_down_for_each_visible_tile(
        camera,
        Point { x: 640, y: 400 },
        50,
        40,
        TEST_TILE_SIZE,
        200.0,
        |_pos, _rect| {
            nb_calls += 1;
            nb_calls < 5
        },
    );
    assert!(nb_calls == 5, "top-down expected 5 calls, got {}", nb_calls);
}

#[test]
fn test_empty_level() {
    let mut count = 0isize;
    iso_for_each_visible_tile(
        Camera {
            pos: FPoint { x: 0.0, y: 0.0 },
            zoom: 0.0,
        },
        Point { x: 640, y: 400 },
        0,
        0,
        TEST_TILE_SIZE,
        200.0,
        |_pos, _rect| {
            count += 1;
            true
        },
    );
    assert!(
        count == 0,
        "iso empty level should visit nothing, visited {}",
        count
    );

    count = 0;
    top_down_for_each_visible_tile(
        Camera {
            pos: FPoint { x: 0.0, y: 0.0 },
            zoom: 0.0,
        },
        Point { x: 640, y: 400 },
        0,
        0,
        TEST_TILE_SIZE,
        200.0,
        |_pos, _rect| {
            count += 1;
            true
        },
    );
    assert!(
        count == 0,
        "top-down empty level should visit nothing, visited {}",
        count
    );
}
