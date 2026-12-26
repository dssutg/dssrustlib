//! # Attribution
//! The bindings mirror SDL3's public C API. SDL, SDL_image, SDL_mixer, SDL_net and SDL_ttf are Copyright (C) 1997-2026 Sam Lantinga and contributors and are distributed under the zlib license; see `LICENSE.txt` in this crate.
//! # Linking SDL3 (required for consumers that call the FFI functions)
//! This crate bundles **no** SDL3 libraries and intentionally declares its `extern "C"` functions with no unconditional `#[link(name = "SDL3")]` attribute. Consequently the crate itself compiles, links and runs its tests on machines with no SDL3 installed, as long as the FFI functions are not called.
//! A downstream program that actually calls the SDL bindings must link or dynamically load the SDL3 shared library itself, for example by:
//! - adding a Cargo build script that prints `cargo:rustc-link-lib=SDL3` (plus `SDL3_image`, `SDL3_mixer`, `SDL3_net`, `SDL3_ttf` for the subpackages in use), and the appropriate search path; or - passing the corresponding `-lSDL3` options to the system linker; or - loading the shared library with `dlopen`/`LoadLibrary` and resolving the exported `SDL_*`, `IMG_*`, `MIX_*`, `NET_*` and `TTF_*` symbols itself.
//! All functions inside `unsafe extern "C"` blocks are raw FFI declarations: callers are responsible for SDL initialization, valid pointers, lifetimes, callback signatures and calling only after linking the relevant library. Pure helpers (colour/pixel decoding, rectangle math, endian helpers, version helpers, flag bit operations, and string slice expansion) are safe Rust functions and can be tested without SDL3.
//! `struct #raw_union` becomes a `#[repr(C)]` `union`. `INIT_INTERFACE` is provided as an unsafe zero-fill helper (it cannot generically assign a `version` field).
//! # Surface coverage
#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]
#![allow(unused_imports)]
#![allow(clippy::needless_return)]
#![warn(missing_docs)]

pub use core::ffi::{
    c_char, c_double, c_float, c_int, c_long, c_longlong, c_schar, c_short, c_uchar, c_uint,
    c_ulong, c_ulonglong, c_ushort, c_void,
};

// Safe wrapper modules layered over the raw bindings below.
///
pub mod error;
///
pub mod sdl;
///
pub use sdl::*;
///
pub mod audio;
///
pub mod clipboard;
///
pub mod event;
///
pub mod gpu;
///
pub mod iostream;
///
pub mod keyboard;
///
pub mod loadso;
///
pub mod mouse;
///
pub mod pixels;
///
pub mod properties;
///
pub mod rect;
///
pub mod surface;
///
pub mod sys;
///
pub mod video;

///
pub mod sdl3_assert;
pub use sdl3_assert::*;

///
pub mod sdl3_asyncio;
pub use sdl3_asyncio::*;

///
pub mod sdl3_atomic;
pub use sdl3_atomic::*;

///
pub mod sdl3_audio;
pub use sdl3_audio::*;

///
pub mod sdl3_bits;
pub use sdl3_bits::*;

///
pub mod sdl3_blendmode;
pub use sdl3_blendmode::*;

///
pub mod sdl3_camera;
pub use sdl3_camera::*;

///
pub mod sdl3_clipboard;
pub use sdl3_clipboard::*;

///
pub mod sdl3_cpuinfo;
pub use sdl3_cpuinfo::*;

///
pub mod sdl3_dialog;
pub use sdl3_dialog::*;

///
pub mod sdl3_endian;
pub use sdl3_endian::*;

///
pub mod sdl3_error;
pub use sdl3_error::*;

///
pub mod sdl3_events;
pub use sdl3_events::*;

///
pub mod sdl3_filesystem;
pub use sdl3_filesystem::*;

///
pub mod sdl3_gamepad;
pub use sdl3_gamepad::*;

///
pub mod sdl3_gpu;
pub use sdl3_gpu::*;

///
pub mod sdl3_guid;
pub use sdl3_guid::*;

///
pub mod sdl3_haptic;
pub use sdl3_haptic::*;

///
pub mod sdl3_hidapi;
pub use sdl3_hidapi::*;

///
pub mod sdl3_hints;
pub use sdl3_hints::*;

///
pub mod sdl3_init;
pub use sdl3_init::*;

///
pub mod sdl3_iostream;
pub use sdl3_iostream::*;

///
pub mod sdl3_joystick;
pub use sdl3_joystick::*;

///
pub mod sdl3_keyboard;
pub use sdl3_keyboard::*;

///
pub mod sdl3_keycode;
pub use sdl3_keycode::*;

///
pub mod sdl3_loadso;
pub use sdl3_loadso::*;

///
pub mod sdl3_locale;
pub use sdl3_locale::*;

///
pub mod sdl3_log;
pub use sdl3_log::*;

///
pub mod sdl3_main;
pub use sdl3_main::*;

///
pub mod sdl3_messagebox;
pub use sdl3_messagebox::*;

///
pub mod sdl3_metal;
pub use sdl3_metal::*;

///
pub mod sdl3_misc;
pub use sdl3_misc::*;

///
pub mod sdl3_mouse;
pub use sdl3_mouse::*;

///
pub mod sdl3_mutex;
pub use sdl3_mutex::*;

///
pub mod sdl3_pen;
pub use sdl3_pen::*;

///
pub mod sdl3_pixels;
pub use sdl3_pixels::*;

///
pub mod sdl3_platform;
pub use sdl3_platform::*;

///
pub mod sdl3_power;
pub use sdl3_power::*;

///
pub mod sdl3_process;
pub use sdl3_process::*;

///
pub mod sdl3_properties;
pub use sdl3_properties::*;

///
pub mod sdl3_rect;
pub use sdl3_rect::*;

///
pub mod sdl3_render;
pub use sdl3_render::*;

///
pub mod sdl3_scancode;
pub use sdl3_scancode::*;

///
pub mod sdl3_sensor;
pub use sdl3_sensor::*;

///
pub mod sdl3_stdinc;
pub use sdl3_stdinc::*;

///
pub mod sdl3_storage;
pub use sdl3_storage::*;

///
pub mod sdl3_surface;
pub use sdl3_surface::*;

///
pub mod sdl3_system;
pub use sdl3_system::*;

///
pub mod sdl3_thread;
pub use sdl3_thread::*;

///
pub mod sdl3_time;
pub use sdl3_time::*;

///
pub mod sdl3_timer;
pub use sdl3_timer::*;

///
pub mod sdl3_touch;
pub use sdl3_touch::*;

///
pub mod sdl3_tray;
pub use sdl3_tray::*;

///
pub mod sdl3_version;
pub use sdl3_version::*;

///
pub mod sdl3_video;
pub use sdl3_video::*;

///
pub mod sdl3_vulkan;
pub use sdl3_vulkan::*;

///
pub mod image;

///
pub mod mixer;

///
pub mod net;

///
pub mod ttf;

/// Minimal Vulkan handle/callback ABI types needed by SDL Vulkan bindings.
pub mod vk;

/// Minimal Windows `MSG` type needed by the SDL message hook binding.
pub mod win32;

#[cfg(test)]
mod sdl3_test;
