#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod isometric;
pub mod tilemap;
pub mod top_down;

pub use isometric::{
    iso_focus_camera_on_tile, iso_for_each_visible_tile, iso_projected_tile_size,
    iso_screen_pos_to_tile, iso_tile_to_screen_rect, iso_visible_row_range, iso_visible_y_range,
    iso_zoom_at_cursor,
};
pub use tilemap::{
    default_config, Camera, Config, FPoint, FRect, Max_Camera_Zoom, Min_Camera_Zoom, Point,
};
pub use top_down::{
    top_down_focus_camera_on_tile, top_down_for_each_visible_tile, top_down_projected_tile_size,
    top_down_screen_pos_to_tile, top_down_tile_to_screen_rect, top_down_visible_row_range,
    top_down_visible_y_range, top_down_zoom_at_cursor,
};

#[cfg(test)]
mod tilemap_test;
