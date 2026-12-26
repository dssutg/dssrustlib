use crate::ttf::{
    CopyOperation, DrawCommand, DrawOperation, SubString, SubStringFlags, TextEngine,
};
use crate::*;
use crate::{image, mixer, net, ttf, vk, win32};

// Compiled checks that every public module and its exports are reachable.
#[allow(unused_imports)]
mod modules_compile {
    mod check_sdl3_assert {
        pub use crate::sdl3_assert::*;
    }
    mod check_sdl3_asyncio {
        pub use crate::sdl3_asyncio::*;
    }
    mod check_sdl3_atomic {
        pub use crate::sdl3_atomic::*;
    }
    mod check_sdl3_audio {
        pub use crate::sdl3_audio::*;
    }
    mod check_sdl3_bits {
        pub use crate::sdl3_bits::*;
    }
    mod check_sdl3_blendmode {
        pub use crate::sdl3_blendmode::*;
    }
    mod check_sdl3_camera {
        pub use crate::sdl3_camera::*;
    }
    mod check_sdl3_clipboard {
        pub use crate::sdl3_clipboard::*;
    }
    mod check_sdl3_cpuinfo {
        pub use crate::sdl3_cpuinfo::*;
    }
    mod check_sdl3_dialog {
        pub use crate::sdl3_dialog::*;
    }
    mod check_sdl3_endian {
        pub use crate::sdl3_endian::*;
    }
    mod check_sdl3_error {
        pub use crate::sdl3_error::*;
    }
    mod check_sdl3_events {
        pub use crate::sdl3_events::*;
    }
    mod check_sdl3_filesystem {
        pub use crate::sdl3_filesystem::*;
    }
    mod check_sdl3_gamepad {
        pub use crate::sdl3_gamepad::*;
    }
    mod check_sdl3_gpu {
        pub use crate::sdl3_gpu::*;
    }
    mod check_sdl3_guid {
        pub use crate::sdl3_guid::*;
    }
    mod check_sdl3_haptic {
        pub use crate::sdl3_haptic::*;
    }
    mod check_sdl3_hidapi {
        pub use crate::sdl3_hidapi::*;
    }
    mod check_sdl3_hints {
        pub use crate::sdl3_hints::*;
    }
    mod check_sdl3_init {
        pub use crate::sdl3_init::*;
    }
    mod check_sdl3_iostream {
        pub use crate::sdl3_iostream::*;
    }
    mod check_sdl3_joystick {
        pub use crate::sdl3_joystick::*;
    }
    mod check_sdl3_keyboard {
        pub use crate::sdl3_keyboard::*;
    }
    mod check_sdl3_keycode {
        pub use crate::sdl3_keycode::*;
    }
    mod check_sdl3_loadso {
        pub use crate::sdl3_loadso::*;
    }
    mod check_sdl3_locale {
        pub use crate::sdl3_locale::*;
    }
    mod check_sdl3_log {
        pub use crate::sdl3_log::*;
    }
    mod check_sdl3_main {
        pub use crate::sdl3_main::*;
    }
    mod check_sdl3_messagebox {
        pub use crate::sdl3_messagebox::*;
    }
    mod check_sdl3_metal {
        pub use crate::sdl3_metal::*;
    }
    mod check_sdl3_misc {
        pub use crate::sdl3_misc::*;
    }
    mod check_sdl3_mouse {
        pub use crate::sdl3_mouse::*;
    }
    mod check_sdl3_mutex {
        pub use crate::sdl3_mutex::*;
    }
    mod check_sdl3_pen {
        pub use crate::sdl3_pen::*;
    }
    mod check_sdl3_pixels {
        pub use crate::sdl3_pixels::*;
    }
    mod check_sdl3_platform {
        pub use crate::sdl3_platform::*;
    }
    mod check_sdl3_power {
        pub use crate::sdl3_power::*;
    }
    mod check_sdl3_process {
        pub use crate::sdl3_process::*;
    }
    mod check_sdl3_properties {
        pub use crate::sdl3_properties::*;
    }
    mod check_sdl3_rect {
        pub use crate::sdl3_rect::*;
    }
    mod check_sdl3_render {
        pub use crate::sdl3_render::*;
    }
    mod check_sdl3_scancode {
        pub use crate::sdl3_scancode::*;
    }
    mod check_sdl3_sensor {
        pub use crate::sdl3_sensor::*;
    }
    mod check_sdl3_stdinc {
        pub use crate::sdl3_stdinc::*;
    }
    mod check_sdl3_storage {
        pub use crate::sdl3_storage::*;
    }
    mod check_sdl3_surface {
        pub use crate::sdl3_surface::*;
    }
    mod check_sdl3_system {
        pub use crate::sdl3_system::*;
    }
    mod check_sdl3_thread {
        pub use crate::sdl3_thread::*;
    }
    mod check_sdl3_time {
        pub use crate::sdl3_time::*;
    }
    mod check_sdl3_timer {
        pub use crate::sdl3_timer::*;
    }
    mod check_sdl3_touch {
        pub use crate::sdl3_touch::*;
    }
    mod check_sdl3_tray {
        pub use crate::sdl3_tray::*;
    }
    mod check_sdl3_version {
        pub use crate::sdl3_version::*;
    }
    mod check_sdl3_video {
        pub use crate::sdl3_video::*;
    }
    mod check_sdl3_vulkan {
        pub use crate::sdl3_vulkan::*;
    }
    mod check_image {
        pub use crate::image::*;
    }
    mod check_mixer {
        pub use crate::mixer::*;
    }
    mod check_net {
        pub use crate::net::*;
    }
    mod check_ttf {
        pub use crate::ttf::*;
    }
    mod check_vk {
        pub use crate::vk::*;
    }
    mod check_win32 {
        pub use crate::win32::*;
    }
}

const EPS: f32 = 1e-4;

#[test]
fn test_versions_and_constants() {
    assert_eq!(MAJOR_VERSION, 3, "got/want MAJOR_VERSION");
    assert_eq!(MINOR_VERSION, 4, "got/want MINOR_VERSION");
    assert_eq!(MICRO_VERSION, 22, "got/want MICRO_VERSION");
    assert_eq!(VERSION, 3004022, "got/want VERSION");
    assert_eq!(VERSIONNUM(3, 4, 22), VERSION, "got/want VERSIONNUM");
    assert_eq!(VERSIONNUM_MAJOR(VERSION), 3, "got/want major");
    assert_eq!(VERSIONNUM_MINOR(VERSION), 4, "got/want minor");
    assert_eq!(VERSIONNUM_MICRO(VERSION), 22, "got/want micro");
    assert!(VERSION_ATLEAST(3, 4, 22), "at least current");
    assert!(!VERSION_ATLEAST(3, 5, 0), "not newer version");
    assert_eq!(image::MAJOR_VERSION, 3, "image major");
    assert_eq!(image::MINOR_VERSION, 4, "image minor");
    assert_eq!(image::PATCHLEVEL, 10, "image patch");
    assert_eq!(mixer::MAJOR_VERSION, 3, "mixer major");
    assert_eq!(mixer::MINOR_VERSION, 2, "mixer minor");
    assert_eq!(mixer::MICRO_VERSION, 6, "mixer micro");
    assert_eq!(net::MAJOR_VERSION, 3, "net major");
    assert_eq!(net::MINOR_VERSION, 2, "net minor");
    assert_eq!(net::MICRO_VERSION, 0, "net micro");
    assert_eq!(ttf::MAJOR_VERSION, 3, "ttf major");
    assert_eq!(ttf::MINOR_VERSION, 2, "ttf minor");
    assert_eq!(ttf::PATCHLEVEL, 2, "ttf patch");
    assert_eq!(PROP_NAME_STRING, "SDL.name", "property string value");
    assert_eq!(
        image::PROP_METADATA_TITLE_STRING,
        "SDL_image.metadata.title",
        "image property string"
    );
    assert_eq!(
        mixer::PROP_METADATA_TITLE_STRING,
        "SDL_mixer.metadata.title",
        "mixer property string"
    );
    assert_eq!(
        net::PROP_SERVER_REUSEADDR_BOOLEAN,
        "NET.server.reuseaddr",
        "net property string"
    );
    assert_eq!(
        ttf::PROP_FONT_CREATE_SIZE_FLOAT,
        "SDL_ttf.font.create.size",
        "ttf property string"
    );
    assert_eq!(HINT_LOGGING, "SDL_LOGGING", "hint string");
    assert_eq!(
        PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN, PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN,
        "gamepad alias"
    );
    assert_eq!(ALPHA_OPAQUE, 255, "alpha opaque");
    assert_eq!(ALPHA_TRANSPARENT, 0, "alpha transparent");
    assert!((ALPHA_OPAQUE_FLOAT - 1.0).abs() < EPS, "alpha opaque float");
    assert!(
        (ALPHA_TRANSPARENT_FLOAT - 0.0).abs() < EPS,
        "alpha transparent float"
    );
    assert!((FLT_EPSILON - f32::EPSILON).abs() < EPS, "FLT_EPSILON");
    assert!((STANDARD_GRAVITY - 9.80665).abs() < EPS, "gravity");
    assert_eq!(SIZE_MAX, usize::MAX, "SIZE_MAX");
    assert_eq!(ICONV_ERROR, usize::MAX, "ICONV_ERROR");
    assert_eq!(ICONV_E2BIG, usize::MAX - 1, "ICONV_E2BIG");
    assert_eq!(ICONV_EILSEQ, usize::MAX - 2, "ICONV_EILSEQ");
    assert_eq!(ICONV_EINVAL, usize::MAX - 3, "ICONV_EINVAL");
    assert_eq!(JOYSTICK_TYPE_COUNT, 10, "joystick type count");
    assert_eq!(JOYSTICK_AXIS_MAX, 32767, "axis max");
    assert_eq!(JOYSTICK_AXIS_MIN, -32768, "axis min");
    assert_eq!(HAPTIC_INFINITY, u32::MAX, "haptic infinity");
    assert_eq!(HAPTIC_CONSTANT, 1, "haptic constant");
    assert_eq!(HAPTIC_GAIN, 1 << 16, "haptic gain");
    assert_eq!(HAPTIC_PAUSE, 1 << 19, "haptic pause");
    assert_eq!(TOUCH_MOUSEID.0, u32::MAX, "touch mouse id");
    assert_eq!(MOUSE_TOUCHID.0, u64::MAX, "mouse touch id");
    assert_eq!(PEN_MOUSEID.0, u32::MAX - 1, "pen mouse id");
    assert_eq!(PEN_TOUCHID.0, u64::MAX - 1, "pen touch id");
    assert_eq!(ttf::FONT_WEIGHT_BOLD, 700, "font weight bold");
    assert_eq!(ttf::FONT_WEIGHT_BLACK, 900, "font weight black");
    assert_eq!(mixer::DURATION_UNKNOWN, -1, "duration unknown");
    assert_eq!(mixer::DURATION_INFINITE, -2, "duration infinite");
    assert_eq!(CACHELINE_SIZE, 128, "cache line size");
    assert_eq!(DEBUG_TEXT_FONT_CHARACTER_SIZE, 8, "debug text size");
    assert_eq!(RENDERER_VSYNC_DISABLED, 0, "vsync disabled");
    assert_eq!(RENDERER_VSYNC_ADAPTIVE, -1, "vsync adaptive");
    assert_eq!(WINDOW_SURFACE_VSYNC_ADAPTIVE, -1, "window vsync adaptive");
    assert_eq!(MS_PER_SECOND, 1000, "ms per second");
    assert_eq!(US_PER_SECOND, 1_000_000, "us per second");
    assert_eq!(NS_PER_SECOND, 1_000_000_000, "ns per second");
    assert_eq!(NS_PER_MS, 1_000_000, "ns per ms");
    assert_eq!(NS_PER_US, 1000, "ns per us");
    assert_eq!(K_A, 0x61, "K_A");
    assert_eq!(K_SPACE, 0x20, "K_SPACE");
    assert_eq!(K_SCANCODE_MASK, 1 << 30, "scancode mask");
    assert_eq!(K_EXTENDED_MASK, 1 << 29, "extended mask");
    return;
}

#[test]
fn test_enum_and_flag_values() {
    assert_eq!(BlendModeFlag::BLEND as u32, 0, "BLEND bit position");
    assert_eq!(BlendModeFlag::ADD as u32, 1, "ADD bit position");
    assert_eq!(BlendModeFlag::MOD as u32, 2, "MOD bit position");
    assert_eq!(BlendModeFlag::MUL as u32, 3, "MUL bit position");
    assert_eq!(
        BlendModeFlag::BLEND_PREMULTIPLIED as u32,
        4,
        "premultiplied position"
    );
    assert_eq!(
        BlendModeFlag::ADD_PREMULTIPLIED as u32,
        5,
        "add premultiplied position"
    );
    assert_eq!(BLENDMODE_NONE.bits(), 0, "blend none");
    assert_eq!(BLENDMODE_BLEND.bits(), 1, "blend");
    assert_eq!(BLENDMODE_ADD.bits(), 2, "add");
    assert_eq!(BLENDMODE_MOD.bits(), 4, "mod");
    assert_eq!(BLENDMODE_MUL.bits(), 8, "mul");
    assert_eq!(BLENDMODE_BLEND_PREMULTIPLIED.bits(), 16, "premultiplied");
    assert_eq!(BLENDMODE_ADD_PREMULTIPLIED.bits(), 32, "add premultiplied");
    assert_eq!(BLENDMODE_INVALID.bits(), 0x7FFF_FFFF, "invalid");
    assert_eq!((BLENDMODE_BLEND | BLENDMODE_ADD).bits(), 3, "flag or");
    assert_eq!((BLENDMODE_BLEND & BLENDMODE_ADD).bits(), 0, "flag and");
    assert_eq!((!BLENDMODE_NONE).bits(), u32::MAX, "flag not");
    assert_eq!(INIT_AUDIO.bits(), 1 << 4, "INIT_AUDIO");
    assert_eq!(INIT_VIDEO.bits(), 1 << 5, "INIT_VIDEO");
    assert_eq!(INIT_JOYSTICK.bits(), 1 << 9, "INIT_JOYSTICK");
    assert_eq!(INIT_HAPTIC.bits(), 1 << 12, "INIT_HAPTIC");
    assert_eq!(INIT_GAMEPAD.bits(), 1 << 13, "INIT_GAMEPAD");
    assert_eq!(INIT_EVENTS.bits(), 1 << 14, "INIT_EVENTS");
    assert_eq!(INIT_SENSOR.bits(), 1 << 15, "INIT_SENSOR");
    assert_eq!(INIT_CAMERA.bits(), 1 << 16, "INIT_CAMERA");
    assert_eq!(InitFlags::from_bits(0x20), INIT_VIDEO, "from_bits");
    assert_eq!(SURFACE_PREALLOCATED.bits(), 1, "surface preallocated");
    assert_eq!(SURFACE_LOCK_NEEDED.bits(), 2, "surface lock needed");
    assert_eq!(SURFACE_LOCKED.bits(), 4, "surface locked");
    assert_eq!(SURFACE_SIMD_ALIGNED.bits(), 8, "surface simd aligned");
    assert_eq!(KMOD_NONE.bits(), 0, "kmod none");
    assert_eq!(KMOD_LSHIFT.bits(), 1, "kmod lshift");
    assert_eq!(KMOD_RSHIFT.bits(), 2, "kmod rshift");
    assert_eq!(KMOD_LCTRL.bits(), 1 << 6, "kmod lctrl");
    assert_eq!(KMOD_CTRL.bits(), (1 << 6) | (1 << 7), "kmod ctrl");
    assert_eq!(KMOD_SHIFT.bits(), (1 << 0) | (1 << 1), "kmod shift");
    assert_eq!(KMOD_ALT.bits(), (1 << 8) | (1 << 9), "kmod alt");
    assert_eq!(KMOD_GUI.bits(), (1 << 10) | (1 << 11), "kmod gui");
    assert_eq!(WINDOW_FULLSCREEN.0, 1, "window fullscreen");
    assert_eq!(WINDOW_HIDDEN.0, 1 << 3, "window hidden");
    assert_eq!(WINDOW_VULKAN.0, 1 << 28, "window vulkan");
    assert_eq!(WINDOW_TRANSPARENT.0, 1 << 30, "window transparent");
    assert_eq!(WINDOW_NOT_FOCUSABLE.0, 1 << 31, "window not focusable");
    assert_eq!(GL_CONTEXT_PROFILE_CORE.bits(), 1, "gl core profile");
    assert_eq!(GL_CONTEXT_DEBUG_FLAG.bits(), 1, "gl debug flag");
    assert_eq!(GL_CONTEXT_RELEASE_BEHAVIOR_FLUSH.bits(), 1, "gl flush flag");
    assert_eq!(GL_CONTEXT_RESET_LOSE_CONTEXT.bits(), 1, "gl lose context");
    assert_eq!(GL_CONTEXT_RELEASE_BEHAVIOR_NONE.bits(), 0, "gl none");
    assert_eq!(GPU_SHADERFORMAT_INVALID.bits(), 0, "gpu shader invalid");
    assert_eq!(GLOB_CASEINSENSITIVE.bits(), 1, "glob case insensitive");
    assert_eq!(TRAYENTRY_BUTTON.bits(), 1 << 0, "tray button");
    assert_eq!(TRAYENTRY_CHECKBOX.bits(), 1 << 1, "tray checkbox");
    assert_eq!(TRAYENTRY_SUBMENU.bits(), 1 << 2, "tray submenu");
    assert_eq!(TRAYENTRY_DISABLED.bits(), 1 << 31, "tray disabled");
    assert_eq!(TRAYENTRY_CHECKED.bits(), 1 << 30, "tray checked");
    assert_eq!(BUTTON_LEFT, 1, "button left");
    assert_eq!(BUTTON_MIDDLE, 2, "button middle");
    assert_eq!(BUTTON_RIGHT, 3, "button right");
    assert_eq!(BUTTON_X1, 4, "button x1");
    assert_eq!(BUTTON_X2, 5, "button x2");
    assert_eq!(BUTTON_LMASK.bits(), 1 << 0, "button lmask");
    assert_eq!(BUTTON_MMASK.bits(), 1 << 1, "button mmask");
    assert_eq!(BUTTON_RMASK.bits(), 1 << 2, "button rmask");
    assert_eq!(BUTTON_X1MASK.bits(), 1 << 3, "button x1mask");
    assert_eq!(BUTTON_X2MASK.bits(), 1 << 4, "button x2mask");
    assert_eq!(HAT_CENTERED, 0, "hat centered");
    assert_eq!(HAT_UP, 1, "hat up");
    assert_eq!(HAT_RIGHT, 2, "hat right");
    assert_eq!(HAT_DOWN, 4, "hat down");
    assert_eq!(HAT_LEFT, 8, "hat left");
    assert_eq!(HAT_RIGHTUP, 3, "hat rightup");
    assert_eq!(HAT_RIGHTDOWN, 6, "hat rightdown");
    assert_eq!(HAT_LEFTUP, 9, "hat leftup");
    assert_eq!(HAT_LEFTDOWN, 12, "hat leftdown");
    return;
}

#[test]
fn test_enum_discriminants() {
    assert_eq!(AudioFormat::U8 as i32, 0x0008, "audio U8");
    assert_eq!(AudioFormat::S8 as i32, 0x8008, "audio S8");
    assert_eq!(AudioFormat::S16LE as i32, 0x8010, "audio S16LE");
    assert_eq!(AudioFormat::S16BE as i32, 0x9010, "audio S16BE");
    assert_eq!(AudioFormat::S32LE as i32, 0x8020, "audio S32LE");
    assert_eq!(AudioFormat::F32LE as i32, 0x8120, "audio F32LE");
    assert_eq!(AudioFormat::F32BE as i32, 0x9120, "audio F32BE");
    assert_eq!(
        AudioFormat::S16 as i32,
        AudioFormat::S16LE as i32,
        "native S16"
    );
    assert_eq!(
        AudioFormat::S32 as i32,
        AudioFormat::S32LE as i32,
        "native S32"
    );
    assert_eq!(
        AudioFormat::F32 as i32,
        AudioFormat::F32LE as i32,
        "native F32"
    );
    assert_eq!(PixelFormat::UNKNOWN as i32, 0, "pixel unknown");
    assert_eq!(PixelFormat::ARGB8888 as i32, 0x16362004, "ARGB8888");
    assert_eq!(PixelFormat::RGBA8888 as i32, 0x16462004, "RGBA8888");
    assert_eq!(PixelFormat::ABGR8888 as i32, 0x16762004, "ABGR8888");
    assert_eq!(PixelFormat::BGRA8888 as i32, 0x16862004, "BGRA8888");
    assert_eq!(PixelFormat::XRGB8888 as i32, 0x16161804, "XRGB8888");
    assert_eq!(PixelFormat::MJPG as i32, 0x47504a4d, "MJPG");
    assert_eq!(
        PixelFormat::RGBA32 as i32,
        PixelFormat::ABGR8888 as i32,
        "RGBA32 alias"
    );
    assert_eq!(
        PixelFormat::ARGB32 as i32,
        PixelFormat::BGRA8888 as i32,
        "ARGB32 alias"
    );
    assert_eq!(
        PixelFormat::BGRA32 as i32,
        PixelFormat::ARGB8888 as i32,
        "BGRA32 alias"
    );
    assert_eq!(
        PixelFormat::ABGR32 as i32,
        PixelFormat::RGBA8888 as i32,
        "ABGR32 alias"
    );
    assert_eq!(
        PixelFormat::RGBX32 as i32,
        PixelFormat::XBGR8888 as i32,
        "RGBX32 alias"
    );
    assert_eq!(
        PixelFormat::XRGB32 as i32,
        PixelFormat::BGRX8888 as i32,
        "XRGB32 alias"
    );
    assert_eq!(
        PixelFormat::BGRX32 as i32,
        PixelFormat::XRGB8888 as i32,
        "BGRX32 alias"
    );
    assert_eq!(
        PixelFormat::XBGR32 as i32,
        PixelFormat::RGBX8888 as i32,
        "XBGR32 alias"
    );
    assert_eq!(Colorspace::SRGB as i32, 0x120005a0, "SRGB");
    assert_eq!(Colorspace::SRGB_LINEAR as i32, 0x12000500, "SRGB linear");
    assert_eq!(
        Colorspace::RGB_DEFAULT as i32,
        Colorspace::SRGB as i32,
        "RGB_DEFAULT alias"
    );
    assert_eq!(
        Colorspace::YUV_DEFAULT as i32,
        Colorspace::BT601_LIMITED as i32,
        "YUV_DEFAULT alias"
    );
    assert_eq!(EventType::QUIT as u32, 0x100, "QUIT");
    assert_eq!(
        EventType::DISPLAY_ORIENTATION as u32,
        0x151,
        "DISPLAY_ORIENTATION"
    );
    assert_eq!(EventType::WINDOW_SHOWN as u32, 0x202, "WINDOW_SHOWN");
    assert_eq!(EventType::KEY_DOWN as u32, 0x300, "KEY_DOWN");
    assert_eq!(EventType::MOUSE_MOTION as u32, 0x400, "MOUSE_MOTION");
    assert_eq!(
        EventType::GAMEPAD_AXIS_MOTION as u32,
        0x650,
        "GAMEPAD_AXIS_MOTION"
    );
    assert_eq!(EventType::FINGER_DOWN as u32, 0x700, "FINGER_DOWN");
    assert_eq!(EventType::PINCH_BEGIN as u32, 0x710, "PINCH_BEGIN");
    assert_eq!(
        EventType::CLIPBOARD_UPDATE as u32,
        0x900,
        "CLIPBOARD_UPDATE"
    );
    assert_eq!(EventType::DROP_FILE as u32, 0x1000, "DROP_FILE");
    assert_eq!(
        EventType::AUDIO_DEVICE_ADDED as u32,
        0x1100,
        "AUDIO_DEVICE_ADDED"
    );
    assert_eq!(EventType::SENSOR_UPDATE as u32, 0x1200, "SENSOR_UPDATE");
    assert_eq!(
        EventType::PEN_PROXIMITY_IN as u32,
        0x1300,
        "PEN_PROXIMITY_IN"
    );
    assert_eq!(
        EventType::CAMERA_DEVICE_ADDED as u32,
        0x1400,
        "CAMERA_DEVICE_ADDED"
    );
    assert_eq!(
        EventType::RENDER_TARGETS_RESET as u32,
        0x2000,
        "RENDER_TARGETS_RESET"
    );
    assert_eq!(EventType::USER as u32, 0x8000, "USER");
    assert_eq!(EventType::LAST as u32, 0xFFFF, "LAST");
    assert_eq!(
        EventType::DISPLAY_FIRST,
        EventType::DISPLAY_ORIENTATION,
        "DISPLAY_FIRST alias"
    );
    assert_eq!(
        EventType::DISPLAY_LAST,
        EventType::DISPLAY_USABLE_BOUNDS_CHANGED,
        "DISPLAY_LAST alias"
    );
    assert_eq!(
        EventType::WINDOW_FIRST,
        EventType::WINDOW_SHOWN,
        "WINDOW_FIRST alias"
    );
    assert_eq!(
        EventType::WINDOW_LAST,
        EventType::WINDOW_HDR_STATE_CHANGED,
        "WINDOW_LAST alias"
    );
    assert_eq!(Scancode::UNKNOWN as i32, 0, "scancode unknown");
    assert_eq!(Scancode::A as i32, 4, "scancode A");
    assert_eq!(Scancode::RETURN as i32, 40, "scancode RETURN");
    assert_eq!(Scancode::UNNAMED_511 as i32, 511, "scancode sentinel");
    assert_eq!(Keycode::default().0, 0, "keycode default");
    assert_eq!(Keycode(K_A).0, 0x61, "keycode cast");
    assert_eq!(HapticDirectionType::POLAR as i32, 0, "haptic polar");
    assert_eq!(GamepadButton::INVALID as i32, -1, "gamepad invalid");
    assert_eq!(GamepadButton::SOUTH as i32, 0, "gamepad south");
    assert_eq!(GamepadButton::MISC6 as i32, 25, "gamepad misc6");
    assert_eq!(Scancode::A as i32, 4, "scancode enum value");
    assert_eq!(PowerState::ERROR as i32, -1, "power error");
    assert_eq!(PowerState::CHARGED as i32, 4, "power charged");
    assert_eq!(LogCategory::APPLICATION as i32, 0, "log category app");
    assert_eq!(LogCategory::GPU as i32, 9, "log category gpu");
    assert_eq!(LogPriority::CRITICAL as i32, 7, "log priority critical");
    assert_eq!(ttf::ImageType::SDF as i32, 3, "ttf image type sdf");
    assert_eq!(
        ttf::GPUTextEngineWinding::COUNTER_CLOCKWISE as i32,
        1,
        "ttf winding"
    );
    return;
}

#[test]
fn test_abi_layouts() {
    assert_eq!(core::mem::size_of::<Rect>(), 16, "Rect size");
    assert_eq!(core::mem::offset_of!(Rect, x), 0, "Rect.x");
    assert_eq!(core::mem::offset_of!(Rect, y), 4, "Rect.y");
    assert_eq!(core::mem::offset_of!(Rect, w), 8, "Rect.w");
    assert_eq!(core::mem::offset_of!(Rect, h), 12, "Rect.h");
    assert_eq!(core::mem::size_of::<FRect>(), 16, "FRect size");
    assert_eq!(core::mem::offset_of!(FRect, w), 8, "FRect.w");
    assert_eq!(core::mem::size_of::<Point>(), 8, "Point size");
    assert_eq!(core::mem::offset_of!(Point, y), 4, "Point.y");
    assert_eq!(core::mem::size_of::<FPoint>(), 8, "FPoint size");
    assert_eq!(core::mem::size_of::<Color>(), 4, "Color size");
    assert_eq!(core::mem::offset_of!(Color, g), 1, "Color.g");
    assert_eq!(core::mem::offset_of!(Color, a), 3, "Color.a");
    assert_eq!(core::mem::size_of::<FColor>(), 16, "FColor size");
    assert_eq!(core::mem::offset_of!(FColor, b), 8, "FColor.b");
    assert_eq!(
        core::mem::size_of::<MessageBoxColor>(),
        3,
        "MessageBoxColor size"
    );
    assert_eq!(core::mem::size_of::<GUID>(), 16, "GUID size");
    assert_eq!(core::mem::offset_of!(GUID, data), 0, "GUID.data");
    assert_eq!(core::mem::size_of::<AudioSpec>(), 12, "AudioSpec size");
    assert_eq!(
        core::mem::offset_of!(AudioSpec, channels),
        4,
        "AudioSpec.channels"
    );
    assert_eq!(core::mem::offset_of!(AudioSpec, freq), 8, "AudioSpec.freq");
    assert_eq!(core::mem::size_of::<CommonEvent>(), 16, "CommonEvent size");
    assert_eq!(
        core::mem::offset_of!(CommonEvent, timestamp),
        8,
        "CommonEvent.timestamp"
    );
    assert_eq!(core::mem::size_of::<Event>(), 128, "Event size");
    assert_eq!(core::mem::align_of::<Event>(), 8, "Event align");
    assert_eq!(
        core::mem::size_of::<DisplayMode>(),
        core::mem::size_of::<DisplayID>()
            + 4
            + 4
            + 4
            + 4
            + 4
            + 4
            + 4
            + core::mem::size_of::<*mut DisplayModeData>(),
        "DisplayMode size"
    );
    assert_eq!(
        core::mem::offset_of!(DisplayMode, format),
        4,
        "DisplayMode.format"
    );
    assert_eq!(
        core::mem::offset_of!(DisplayMode, pixel_density),
        16,
        "DisplayMode.pixel_density"
    );
    assert_eq!(
        core::mem::size_of::<Palette>(),
        4 + core::mem::size_of::<*mut Color>()
            + 4
            + 4
            + if core::mem::size_of::<usize>() == 8 {
                4
            } else {
                0
            },
        "Palette size"
    );
    assert_eq!(
        core::mem::size_of::<PixelFormatDetails>(),
        32,
        "PixelFormatDetails size"
    );
    assert_eq!(
        core::mem::offset_of!(PixelFormatDetails, Rmask),
        8,
        "PixelFormatDetails.Rmask"
    );
    assert_eq!(
        core::mem::offset_of!(PixelFormatDetails, Ashift),
        31,
        "PixelFormatDetails.Ashift"
    );
    assert_eq!(core::mem::size_of::<SubString>(), 36, "SubString size");
    assert_eq!(core::mem::offset_of!(SubString, rect), 20, "SubString.rect");
    assert_eq!(
        core::mem::size_of::<SubStringFlags>(),
        4,
        "SubStringFlags size"
    );
    assert_eq!(core::mem::size_of::<Time>(), 8, "Time size");
    assert_eq!(core::mem::size_of::<WindowFlags>(), 8, "WindowFlags size");
    assert_eq!(core::mem::size_of::<InitFlags>(), 4, "InitFlags size");
    assert_eq!(core::mem::size_of::<BlendMode>(), 4, "BlendMode size");
    assert_eq!(core::mem::size_of::<Keymod>(), 2, "Keymod size");
    assert_eq!(
        core::mem::size_of::<MetalView>(),
        core::mem::size_of::<usize>(),
        "MetalView size"
    );
    assert_eq!(
        core::mem::size_of::<FunctionPointer>(),
        core::mem::size_of::<usize>(),
        "FunctionPointer size"
    );
    assert_eq!(
        core::mem::size_of::<vk::Instance>(),
        core::mem::size_of::<usize>(),
        "VkInstance size"
    );
    assert_eq!(
        core::mem::size_of::<vk::SurfaceKHR>(),
        8,
        "VkSurfaceKHR size"
    );
    assert_eq!(core::mem::size_of::<win32::POINT>(), 8, "POINT size");
    assert!(core::mem::size_of::<win32::MSG>() >= 20, "MSG size");
    if core::mem::size_of::<usize>() == 8 {
        assert_eq!(
            core::mem::size_of::<IOStreamInterface>(),
            56,
            "IOStreamInterface 64-bit size"
        );
        assert_eq!(
            core::mem::offset_of!(IOStreamInterface, read),
            24,
            "IOStreamInterface.read"
        );
        assert_eq!(
            core::mem::size_of::<StorageInterface>(),
            96,
            "StorageInterface 64-bit size"
        );
        assert_eq!(
            core::mem::offset_of!(StorageInterface, space_remaining),
            88,
            "StorageInterface.space_remaining"
        );
        assert_eq!(
            core::mem::size_of::<TextEngine>(),
            32,
            "TextEngine 64-bit size"
        );
        assert_eq!(
            core::mem::offset_of!(TextEngine, CreateText),
            16,
            "TextEngine.CreateText"
        );
        assert_eq!(
            core::mem::size_of::<VirtualJoystickDesc>(),
            136,
            "VirtualJoystickDesc 64-bit size"
        );
        assert_eq!(
            core::mem::offset_of!(VirtualJoystickDesc, name),
            40,
            "VirtualJoystickDesc.name"
        );
        assert_eq!(
            core::mem::offset_of!(VirtualJoystickDesc, userdata),
            64,
            "VirtualJoystickDesc.userdata"
        );
        assert_eq!(
            core::mem::offset_of!(VirtualJoystickDesc, Update),
            72,
            "VirtualJoystickDesc.Update"
        );
        assert_eq!(
            core::mem::size_of::<vk::AllocationCallbacks>(),
            48,
            "VkAllocationCallbacks size"
        );
    } else {
        assert_eq!(
            core::mem::size_of::<IOStreamInterface>(),
            28,
            "IOStreamInterface 32-bit size"
        );
        assert_eq!(
            core::mem::size_of::<StorageInterface>(),
            48,
            "StorageInterface 32-bit size"
        );
        assert_eq!(
            core::mem::size_of::<TextEngine>(),
            16,
            "TextEngine 32-bit size"
        );
    }
    assert_eq!(
        core::mem::size_of::<GamepadBinding_input>(),
        12,
        "GamepadBinding union size"
    );
    assert_eq!(
        core::mem::offset_of!(GamepadBinding, input_type),
        0,
        "GamepadBinding.input_type"
    );
    assert_eq!(
        core::mem::offset_of!(GamepadBinding, input),
        4,
        "GamepadBinding.input"
    );
    assert_eq!(
        core::mem::offset_of!(GamepadBinding, output_type),
        16,
        "GamepadBinding.output_type"
    );
    assert_eq!(
        core::mem::offset_of!(GamepadBinding, output),
        20,
        "GamepadBinding.output"
    );
    return;
}

#[test]
fn test_bits_and_endian() {
    assert_eq!(MostSignificantBitIndex32(0), -1, "msb zero");
    assert_eq!(MostSignificantBitIndex32(1), 0, "msb one");
    assert_eq!(MostSignificantBitIndex32(0x8000_0000), 31, "msb high");
    assert_eq!(MostSignificantBitIndex32(0x00FF_0000), 23, "msb mid");
    assert!(!HasExactlyOneBitSet32(0), "zero not one bit");
    assert!(HasExactlyOneBitSet32(1), "one bit");
    assert!(HasExactlyOneBitSet32(0x8000_0000), "high one bit");
    assert!(!HasExactlyOneBitSet32(3), "two bits");
    assert_eq!(Swap16(0x1234), 0x3412, "Swap16");
    assert_eq!(Swap32(0x1234_5678), 0x7856_3412, "Swap32");
    assert_eq!(
        Swap64(0x0123_4567_89AB_CDEF),
        0xEFCD_AB89_6745_2301,
        "Swap64"
    );
    assert_eq!(
        SwapFloat(1.0).to_bits(),
        1.0f32.to_bits().swap_bytes(),
        "SwapFloat"
    );
    assert_eq!(SwapFloat(SwapFloat(3.5)), 3.5, "SwapFloat roundtrip");
    #[cfg(target_endian = "little")]
    {
        assert_eq!(BYTEORDER, LIL_ENDIAN, "little BYTEORDER");
        assert_eq!(Swap16LE(0x1234), 0x1234, "Swap16LE little");
        assert_eq!(Swap32LE(0x1234_5678), 0x1234_5678, "Swap32LE little");
        assert_eq!(Swap16BE(0x1234), 0x3412, "Swap16BE little");
        assert_eq!(Swap32BE(0x1234_5678), 0x7856_3412, "Swap32BE little");
    }
    #[cfg(target_endian = "big")]
    {
        assert_eq!(BYTEORDER, BIG_ENDIAN, "big BYTEORDER");
        assert_eq!(Swap16LE(0x1234), 0x3412, "Swap16LE big");
        assert_eq!(Swap16BE(0x1234), 0x1234, "Swap16BE big");
    }
    return;
}

#[test]
fn test_rect_helpers() {
    let r = Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    };
    assert!(!RectEmpty(r), "non-empty rect");
    assert!(
        RectEmpty(Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 10
        }),
        "zero width"
    );
    assert!(
        RectEqual(
            r,
            Rect {
                x: 10,
                y: 20,
                w: 30,
                h: 40
            }
        ),
        "rect equal"
    );
    assert!(
        !RectEqual(
            r,
            Rect {
                x: 10,
                y: 20,
                w: 31,
                h: 40
            }
        ),
        "rect unequal"
    );
    assert!(
        PointInRect(Point { x: 10, y: 20 }, r),
        "inclusive min corner"
    );
    assert!(PointInRect(Point { x: 39, y: 59 }, r), "inside max-1");
    assert!(!PointInRect(Point { x: 40, y: 20 }, r), "exclusive max x");
    assert!(!PointInRect(Point { x: 10, y: 60 }, r), "exclusive max y");
    assert!(!PointInRect(Point { x: 9, y: 20 }, r), "before min x");
    let fr = FRect {
        x: 1.0,
        y: 2.0,
        w: 3.0,
        h: 4.0,
    };
    assert!(
        PointInRectFloat(FPoint { x: 4.0, y: 6.0 }, fr),
        "inclusive float max"
    );
    assert!(
        !PointInRectFloat(FPoint { x: 4.1, y: 6.0 }, fr),
        "float outside"
    );
    assert!(
        RectsEqualFloat(
            fr,
            FRect {
                x: 1.0,
                y: 2.0,
                w: 3.0,
                h: 4.0
            }
        ),
        "float rect equal"
    );
    assert!(
        RectsEqualEpsilon(
            fr,
            FRect {
                x: 1.001,
                y: 2.0,
                w: 3.0,
                h: 4.0
            },
            0.01
        ),
        "epsilon equal"
    );
    assert!(
        !RectsEqualEpsilon(
            fr,
            FRect {
                x: 1.001,
                y: 2.0,
                w: 3.0,
                h: 4.0
            },
            0.0001
        ),
        "epsilon unequal"
    );
    let mut out = FRect {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };
    unsafe {
        RectToFRect(
            Rect {
                x: -2,
                y: 3,
                w: 5,
                h: 7,
            },
            &mut out,
        );
    }
    assert_eq!(
        out,
        FRect {
            x: -2.0,
            y: 3.0,
            w: 5.0,
            h: 7.0
        },
        "RectToFRect"
    );
    let a = stdinc_abs_check(-3.0);
    assert!((a - 3.0).abs() < EPS, "abs helper");
    return;
}

fn stdinc_abs_check(x: f32) -> f32 {
    return abs(x);
}

#[test]
fn test_audio_helpers() {
    let s16 = DEFINE_AUDIO_FORMAT(1, 0, 0, 16);
    assert_eq!(s16, AudioFormat::S16LE as u16, "DEFINE_AUDIO_FORMAT S16LE");
    assert_eq!(
        DEFINE_AUDIO_FORMAT(0, 0, 0, 8),
        AudioFormat::U8 as u16,
        "DEFINE_AUDIO_FORMAT U8"
    );
    assert_eq!(
        DEFINE_AUDIO_FORMAT(1, 1, 0, 16),
        AudioFormat::S16BE as u16,
        "DEFINE_AUDIO_FORMAT S16BE"
    );
    assert_eq!(AUDIO_BITSIZE(AudioFormat::S16LE), 16, "bitsize 16");
    assert_eq!(AUDIO_BITSIZE(AudioFormat::U8), 8, "bitsize 8");
    assert_eq!(AUDIO_BITSIZE(AudioFormat::F32LE), 32, "bitsize 32");
    assert_eq!(AUDIO_BYTESIZE(AudioFormat::S16LE), 2, "bytesize 2");
    assert_eq!(AUDIO_BYTESIZE(AudioFormat::F32LE), 4, "bytesize 4");
    assert!(AUDIO_ISFLOAT(AudioFormat::F32LE), "F32LE is float");
    assert!(!AUDIO_ISFLOAT(AudioFormat::S16LE), "S16LE is int");
    assert!(AUDIO_ISINT(AudioFormat::S16LE), "S16LE int");
    assert!(AUDIO_ISBIGENDIAN(AudioFormat::S16BE), "S16BE big");
    assert!(AUDIO_ISLITTLEENDIAN(AudioFormat::S16LE), "S16LE little");
    assert!(AUDIO_ISSIGNED(AudioFormat::S16LE), "S16LE signed");
    assert!(!AUDIO_ISSIGNED(AudioFormat::U8), "U8 unsigned");
    assert!(AUDIO_ISUNSIGNED(AudioFormat::U8), "U8 signed false");
    let spec = AudioSpec {
        format: AudioFormat::S16LE,
        channels: 2,
        freq: 48000,
    };
    assert_eq!(AUDIO_FRAMESIZE(spec), 4, "framesize stereo 16-bit");
    let mono = AudioSpec {
        format: AudioFormat::F32LE,
        channels: 1,
        freq: 44100,
    };
    assert_eq!(AUDIO_FRAMESIZE(mono), 4, "framesize mono float");
    return;
}

#[test]
fn test_pixel_helpers() {
    assert_eq!(FOURCC(b'A', b'B', b'C', b'D'), 0x4443_4241, "FOURCC");
    assert_eq!(
        DEFINE_PIXELFOURCC(b'M', b'J', b'P', b'G'),
        0x4750_4a4d,
        "DEFINE_PIXELFOURCC MJPG"
    );
    assert_eq!(
        DEFINE_PIXELFOURCC(b'M', b'J', b'P', b'G'),
        PixelFormat::MJPG as u32,
        "fourcc matches MJPG"
    );
    let argb = DEFINE_PIXELFORMAT(
        PixelType::PACKED32,
        PackedOrder::ARGB,
        PackedLayout::LAYOUT_8888,
        32,
        4,
    );
    assert_eq!(argb, PixelFormat::ARGB8888, "DEFINE_PIXELFORMAT ARGB8888");
    let xrgb = DEFINE_PIXELFORMAT(
        PixelType::PACKED32,
        PackedOrder::XRGB,
        PackedLayout::LAYOUT_8888,
        24,
        4,
    );
    assert_eq!(xrgb, PixelFormat::XRGB8888, "DEFINE_PIXELFORMAT XRGB8888");
    assert_eq!(PIXELFLAG(argb), 1, "PIXELFLAG packed");
    assert_eq!(PIXELTYPE(argb), PixelType::PACKED32, "PIXELTYPE");
    assert_eq!(PIXELORDER(argb), PackedOrder::ARGB, "PIXELORDER");
    assert_eq!(PIXELLAYOUT(argb), PackedLayout::LAYOUT_8888, "PIXELLAYOUT");
    assert_eq!(
        PIXELARRAYORDER(PixelFormat::RGBA128_FLOAT),
        ArrayOrder::RGBA,
        "PIXELARRAYORDER"
    );
    assert_eq!(
        PIXELTYPE(PixelFormat::RGBA128_FLOAT),
        PixelType::ARRAYF32,
        "ARRAYF32 type"
    );
    assert_eq!(BITSPERPIXEL(argb), 32, "BITSPERPIXEL ARGB8888");
    assert_eq!(BITSPERPIXEL(PixelFormat::MJPG), 0, "BITSPERPIXEL FOURCC");
    assert!(ISPIXELFORMAT_PACKED(argb), "ISPIXELFORMAT_PACKED");
    assert!(!ISPIXELFORMAT_INDEXED(argb), "not indexed");
    assert!(!ISPIXELFORMAT_ARRAY(argb), "not array");
    assert!(!ISPIXELFORMAT_10BIT(argb), "not 10bit");
    assert!(!ISPIXELFORMAT_FLOAT(argb), "not float");
    assert!(ISPIXELFORMAT_ALPHA(argb), "ARGB has alpha");
    assert!(!ISPIXELFORMAT_ALPHA(xrgb), "XRGB no alpha");
    assert!(ISPIXELFORMAT_FOURCC(PixelFormat::MJPG), "MJPG is fourcc");
    assert!(!ISPIXELFORMAT_FOURCC(argb), "packed is not fourcc");
    assert!(
        !ISPIXELFORMAT_FOURCC(PixelFormat::UNKNOWN),
        "unknown not fourcc"
    );
    assert!(ISPIXELFORMAT_INDEXED(PixelFormat::INDEX8), "INDEX8 indexed");
    assert_eq!(BITSPERPIXEL(PixelFormat::INDEX8), 8, "INDEX8 bpp");
    assert_eq!(
        PIXELTYPE(PixelFormat::RGB332),
        PixelType::PACKED8,
        "RGB332 type"
    );
    let cs = DEFINE_COLORSPACE(
        ColorType::RGB,
        ColorRange::FULL,
        ColorPrimaries::BT709,
        TransferCharacteristics::SRGB,
        MatrixCoefficients::IDENTITY,
        ChromaLocation::NONE,
    );
    assert_eq!(cs, Colorspace::SRGB, "DEFINE_COLORSPACE SRGB");
    assert_eq!(COLORSPACETYPE(cs), ColorType::RGB, "COLORSPACETYPE");
    assert_eq!(COLORSPACERANGE(cs), ColorRange::FULL, "COLORSPACERANGE");
    assert_eq!(
        COLORSPACECHROMA(cs),
        ChromaLocation::NONE,
        "COLORSPACECHROMA"
    );
    assert_eq!(
        COLORSPACEPRIMARIES(cs),
        ColorPrimaries::BT709,
        "COLORSPACEPRIMARIES"
    );
    assert_eq!(
        COLORSPACETRANSFER(cs),
        TransferCharacteristics::SRGB,
        "COLORSPACETRANSFER"
    );
    assert_eq!(
        COLORSPACEMATRIX(cs),
        MatrixCoefficients::IDENTITY,
        "COLORSPACEMATRIX"
    );
    assert!(ISCOLORSPACE_FULL_RANGE(cs), "SRGB full range");
    assert!(!ISCOLORSPACE_LIMITED_RANGE(cs), "SRGB not limited");
    assert!(!ISCOLORSPACE_MATRIX_BT709(cs), "SRGB identity matrix");
    let bt2020 = Colorspace::BT2020_LIMITED;
    assert_eq!(COLORSPACETYPE(bt2020), ColorType::YCBCR, "BT2020 type");
    assert_eq!(COLORSPACERANGE(bt2020), ColorRange::LIMITED, "BT2020 range");
    assert_eq!(
        COLORSPACEPRIMARIES(bt2020),
        ColorPrimaries::BT2020,
        "BT2020 primaries"
    );
    assert_eq!(
        COLORSPACETRANSFER(bt2020),
        TransferCharacteristics::PQ,
        "BT2020 transfer"
    );
    assert_eq!(
        COLORSPACEMATRIX(bt2020),
        MatrixCoefficients::BT2020_NCL,
        "BT2020 matrix"
    );
    assert_eq!(
        COLORSPACECHROMA(bt2020),
        ChromaLocation::LEFT,
        "BT2020 chroma"
    );
    assert!(ISCOLORSPACE_LIMITED_RANGE(bt2020), "BT2020 limited");
    assert!(
        ISCOLORSPACE_MATRIX_BT2020_NCL(bt2020),
        "BT2020 matrix predicate"
    );
    return;
}

#[test]
fn test_misc_helpers() {
    assert_eq!(
        SCANCODE_TO_KEYCODE(Scancode::A).0,
        4 | K_SCANCODE_MASK,
        "scancode to keycode A"
    );
    assert_eq!(
        SCANCODE_TO_KEYCODE(Scancode::RETURN).0,
        40 | K_SCANCODE_MASK,
        "scancode to keycode RETURN"
    );
    assert_eq!(SECONDS_TO_NS(2), 2_000_000_000, "seconds to ns");
    assert_eq!(NS_TO_SECONDS(2_000_000_000), 2, "ns to seconds");
    assert_eq!(MS_TO_NS(500), 500_000_000, "ms to ns");
    assert_eq!(NS_TO_MS(500_000_000), 500, "ns to ms");
    assert_eq!(US_TO_NS(1500), 1_500_000, "us to ns");
    assert_eq!(NS_TO_US(1_500_000), 1500, "ns to us");
    assert_eq!(
        WINDOWPOS_UNDEFINED_DISPLAY(2),
        WINDOWPOS_UNDEFINED_MASK | 2,
        "undefined display"
    );
    assert!(
        WINDOWPOS_ISUNDEFINED(WINDOWPOS_UNDEFINED_DISPLAY(1)),
        "is undefined"
    );
    assert!(!WINDOWPOS_ISUNDEFINED(0), "0 not undefined");
    assert_eq!(
        WINDOWPOS_CENTERED_DISPLAY(3),
        WINDOWPOS_CENTERED_MASK | 3,
        "centered display"
    );
    assert!(
        WINDOWPOS_ISCENTERED(WINDOWPOS_CENTERED_DISPLAY(0)),
        "is centered"
    );
    assert!(!WINDOWPOS_ISCENTERED(10), "10 not centered");
    assert_eq!(min(3, 7), 3, "min");
    assert_eq!(max(3, 7), 7, "max");
    assert_eq!(clamp(10, 0, 5), 5, "clamp high");
    assert_eq!(clamp(-1, 0, 5), 0, "clamp low");
    assert_eq!(clamp(3, 0, 5), 3, "clamp inside");
    assert_eq!(size_mul_check_overflow(3, 4), (12, true), "mul no overflow");
    assert!(
        !size_mul_check_overflow(usize::MAX, 2).1,
        "mul overflow flag"
    );
    assert_eq!(size_add_check_overflow(2, 3), (5, true), "add no overflow");
    assert!(
        !size_add_check_overflow(usize::MAX, 1).1,
        "add overflow flag"
    );
    let mut dst = 0usize;
    let ok = unsafe { size_mul_check_overflow_ptr(6, 7, &mut dst) };
    assert!(ok, "mul ptr ok");
    assert_eq!(dst, 42, "mul ptr result");
    let ok2 = unsafe { size_mul_check_overflow_ptr(usize::MAX, 2, &mut dst) };
    assert!(!ok2, "mul ptr overflow");
    let ok3 = unsafe { size_add_check_overflow_ptr(6, 7, &mut dst) };
    assert!(ok3, "add ptr ok");
    assert_eq!(dst, 13, "add ptr result");
    let mut z = [1u8, 2, 3, 4];
    unsafe {
        zeroa(&mut z);
    }
    assert_eq!(z, [0u8, 0, 0, 0], "zeroa");
    let mut x = 99u32;
    let mut y = 0u32;
    unsafe {
        copyp(&mut y, &mut x);
    }
    assert_eq!(y, 99, "copyp");
    unsafe {
        zerop(&mut y);
    }
    assert_eq!(y, 0, "zerop");
    let mut iface = 77u32;
    unsafe {
        INIT_INTERFACE(&mut iface);
    }
    assert_eq!(iface, 0, "INIT_INTERFACE zeroes");
    return;
}

#[test]
fn test_string_conversion_and_surface_flags() {
    let src: &[u8] = b"hello SDL3";
    let (ptr, len) = ttf::ExpandString(src);
    assert_eq!(len, src.len(), "ExpandString length");
    assert_eq!(ptr, src.as_ptr(), "ExpandString pointer");
    let (ptr2, len2) = ttf::ExpandString("abc");
    assert_eq!(len2, 3, "ExpandString str length");
    assert_eq!(
        unsafe { *ptr2.offset(0) },
        b'a',
        "ExpandString str first byte"
    );
    assert_eq!(
        unsafe { *ptr2.offset(2) },
        b'c',
        "ExpandString str last byte"
    );

    let mut flags = SubStringFlags(0);
    flags.set_direction(7);
    flags.set_text_start(true);
    flags.set_line_start(false);
    flags.set_line_end(true);
    flags.set_text_end(true);
    assert_eq!(flags.direction(), 7, "bitfield direction");
    assert!(flags.text_start(), "bitfield text_start");
    assert!(!flags.line_start(), "bitfield line_start");
    assert!(flags.line_end(), "bitfield line_end");
    assert!(flags.text_end(), "bitfield text_end");
    assert_eq!(flags.0 & 0xFF, 7, "direction raw bits");
    assert_eq!((flags.0 >> 8) & 0x1, 1, "text_start bit");
    assert_eq!((flags.0 >> 9) & 0x1, 0, "line_start bit");
    assert_eq!((flags.0 >> 10) & 0x1, 1, "line_end bit");
    assert_eq!((flags.0 >> 11) & 0x1, 1, "text_end bit");

    let mut flags2 = SubStringFlags(0xFF);
    flags2.set_text_start(false);
    assert!(!flags2.text_start(), "clear bitfield bool");
    assert_eq!(flags2.0 & 0xFF, 0xFF, "clear preserves other bits");

    let mut surf = Surface {
        flags: SurfaceFlags(0),
        format: PixelFormat::UNKNOWN,
        w: 1,
        h: 1,
        pitch: 4,
        pixels: core::ptr::null_mut(),
        refcount: 1,
        reserved: core::ptr::null_mut(),
    };
    assert!(!unsafe { MUSTLOCK(&mut surf) }, "surface unlocked");
    surf.flags = SurfaceFlags(1 << (SurfaceFlag::LOCK_NEEDED as u32));
    assert!(unsafe { MUSTLOCK(&mut surf) }, "surface lock needed");
    return;
}

#[test]
fn test_bitfield_and_unions_smoke() {
    let op = DrawOperation {
        cmd: DrawCommand::NOOP,
    };
    let cmd = unsafe { op.cmd };
    assert_eq!(cmd, DrawCommand::NOOP, "DrawOperation union");
    assert_eq!(
        core::mem::size_of::<DrawOperation>(),
        core::mem::size_of::<CopyOperation>(),
        "union size"
    );
    let event = Event {
        padding: [0u8; 128],
    };
    let common = unsafe { event.common };
    assert_eq!(common._pad0, 0, "Event union common access");
    return;
}
