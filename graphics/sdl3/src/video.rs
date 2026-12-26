#![allow(missing_docs)]
//! Safe window and display wrappers.

use crate::error::{get_error, Error};
use crate::pixels::PixelFormat;
use crate::rect::Rect;
use crate::surface::SurfaceRef;
use crate::VideoSubsystem;
use std::error;
use std::ffi::{CStr, CString, NulError};
use std::fmt;
use std::mem;
use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Deref, DerefMut, Not,
};
use std::sync::Arc;

type RawWindow = crate::sdl3_video::Window;

/// Window state flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct WindowFlags(pub u64);

impl WindowFlags {
    pub const FULLSCREEN: WindowFlags = WindowFlags(1);
    pub const OPENGL: WindowFlags = WindowFlags(2);
    pub const OCCLUDED: WindowFlags = WindowFlags(4);
    pub const HIDDEN: WindowFlags = WindowFlags(8);
    pub const BORDERLESS: WindowFlags = WindowFlags(16);
    pub const RESIZABLE: WindowFlags = WindowFlags(32);
    pub const MINIMIZED: WindowFlags = WindowFlags(64);
    pub const MAXIMIZED: WindowFlags = WindowFlags(128);
    pub const MOUSE_GRABBED: WindowFlags = WindowFlags(256);
    pub const INPUT_FOCUS: WindowFlags = WindowFlags(512);
    pub const MOUSE_FOCUS: WindowFlags = WindowFlags(1024);
    pub const EXTERNAL: WindowFlags = WindowFlags(2048);
    pub const MODAL: WindowFlags = WindowFlags(4096);
    pub const HIGH_PIXEL_DENSITY: WindowFlags = WindowFlags(8192);
    pub const MOUSE_CAPTURE: WindowFlags = WindowFlags(16384);
    pub const MOUSE_RELATIVE_MODE: WindowFlags = WindowFlags(32768);
    pub const ALWAYS_ON_TOP: WindowFlags = WindowFlags(65536);
    pub const UTILITY: WindowFlags = WindowFlags(131072);
    pub const TOOLTIP: WindowFlags = WindowFlags(262144);
    pub const POPUP_MENU: WindowFlags = WindowFlags(524288);
    pub const KEYBOARD_GRABBED: WindowFlags = WindowFlags(1048576);
    pub const FILL_DOCUMENT: WindowFlags = WindowFlags(1u64 << 21);
    pub const VULKAN: WindowFlags = WindowFlags(268435456);
    pub const METAL: WindowFlags = WindowFlags(536870912);
    pub const TRANSPARENT: WindowFlags = WindowFlags(1073741824);
    pub const NOT_FOCUSABLE: WindowFlags = WindowFlags(2147483648);

    pub const fn empty() -> WindowFlags {
        return WindowFlags(0);
    }

    pub const fn all() -> WindowFlags {
        return WindowFlags(
            WindowFlags::FULLSCREEN.0
                | WindowFlags::OPENGL.0
                | WindowFlags::OCCLUDED.0
                | WindowFlags::HIDDEN.0
                | WindowFlags::BORDERLESS.0
                | WindowFlags::RESIZABLE.0
                | WindowFlags::MINIMIZED.0
                | WindowFlags::MAXIMIZED.0
                | WindowFlags::MOUSE_GRABBED.0
                | WindowFlags::INPUT_FOCUS.0
                | WindowFlags::MOUSE_FOCUS.0
                | WindowFlags::EXTERNAL.0
                | WindowFlags::MODAL.0
                | WindowFlags::HIGH_PIXEL_DENSITY.0
                | WindowFlags::MOUSE_CAPTURE.0
                | WindowFlags::MOUSE_RELATIVE_MODE.0
                | WindowFlags::ALWAYS_ON_TOP.0
                | WindowFlags::UTILITY.0
                | WindowFlags::TOOLTIP.0
                | WindowFlags::POPUP_MENU.0
                | WindowFlags::KEYBOARD_GRABBED.0
                | WindowFlags::FILL_DOCUMENT.0
                | WindowFlags::VULKAN.0
                | WindowFlags::METAL.0
                | WindowFlags::TRANSPARENT.0
                | WindowFlags::NOT_FOCUSABLE.0,
        );
    }

    pub const fn bits(self) -> u64 {
        return self.0;
    }

    pub const fn as_u32(self) -> u32 {
        return self.0 as u32;
    }

    pub const fn from_bits(bits: u64) -> Option<WindowFlags> {
        if (bits & !WindowFlags::all().0) != 0 {
            return None;
        }
        return Some(WindowFlags(bits));
    }

    pub const fn from_bits_truncate(bits: u64) -> WindowFlags {
        return WindowFlags(bits & WindowFlags::all().0);
    }

    pub const fn is_empty(self) -> bool {
        return self.0 == 0;
    }

    pub const fn contains(self, other: WindowFlags) -> bool {
        return (self.0 & other.0) == other.0;
    }

    pub const fn intersects(self, other: WindowFlags) -> bool {
        return (self.0 & other.0) != 0;
    }

    pub fn insert(&mut self, other: WindowFlags) {
        self.0 |= other.0;
        return;
    }

    pub fn remove(&mut self, other: WindowFlags) {
        self.0 &= !other.0;
        return;
    }
}

impl BitOr for WindowFlags {
    type Output = WindowFlags;
    fn bitor(self, rhs: WindowFlags) -> WindowFlags {
        return WindowFlags(self.0 | rhs.0);
    }
}

impl BitAnd for WindowFlags {
    type Output = WindowFlags;
    fn bitand(self, rhs: WindowFlags) -> WindowFlags {
        return WindowFlags(self.0 & rhs.0);
    }
}

impl BitXor for WindowFlags {
    type Output = WindowFlags;
    fn bitxor(self, rhs: WindowFlags) -> WindowFlags {
        return WindowFlags(self.0 ^ rhs.0);
    }
}

impl BitOrAssign for WindowFlags {
    fn bitor_assign(&mut self, rhs: WindowFlags) {
        self.0 |= rhs.0;
        return;
    }
}

impl BitAndAssign for WindowFlags {
    fn bitand_assign(&mut self, rhs: WindowFlags) {
        self.0 &= rhs.0;
        return;
    }
}

impl BitXorAssign for WindowFlags {
    fn bitxor_assign(&mut self, rhs: WindowFlags) {
        self.0 ^= rhs.0;
        return;
    }
}

impl Not for WindowFlags {
    type Output = WindowFlags;
    fn not(self) -> WindowFlags {
        return WindowFlags(!self.0);
    }
}

impl From<crate::sdl3_video::WindowFlags> for WindowFlags {
    fn from(value: crate::sdl3_video::WindowFlags) -> WindowFlags {
        return WindowFlags::from_bits_truncate(value.0);
    }
}

impl From<WindowFlags> for crate::sdl3_video::WindowFlags {
    fn from(value: WindowFlags) -> crate::sdl3_video::WindowFlags {
        return crate::sdl3_video::WindowFlags(value.0);
    }
}

/// Window position request.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum WindowPos {
    Undefined,
    Centered,
    Positioned(i32),
}

impl From<i32> for WindowPos {
    fn from(pos: i32) -> WindowPos {
        return WindowPos::Positioned(pos);
    }
}

fn to_ll_windowpos(pos: WindowPos) -> i32 {
    return match pos {
        WindowPos::Undefined => crate::sdl3_video::WINDOWPOS_UNDEFINED_MASK,
        WindowPos::Centered => crate::sdl3_video::WINDOWPOS_CENTERED_MASK,
        WindowPos::Positioned(x) => x,
    };
}

/// Fullscreen state of a window.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum FullscreenType {
    Off = 0,
    True = 0x00_00_00_01,
    Desktop = 0x00_00_10_01,
}

impl FullscreenType {
    pub fn from_window_flags(window_flags: WindowFlags) -> FullscreenType {
        let bits = window_flags.bits();
        if (bits & FullscreenType::Desktop as u64) == FullscreenType::Desktop as u64 {
            return FullscreenType::Desktop;
        }
        if (bits & FullscreenType::True as u64) == FullscreenType::True as u64 {
            return FullscreenType::True;
        }
        return FullscreenType::Off;
    }
}

/// Display orientation.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Orientation {
    Unknown,
    Landscape,
    LandscapeFlipped,
    Portrait,
    PortraitFlipped,
}

impl Orientation {
    pub fn from_ll(value: crate::sdl3_video::DisplayOrientation) -> Orientation {
        return match value {
            crate::sdl3_video::DisplayOrientation::UNKNOWN => Orientation::Unknown,
            crate::sdl3_video::DisplayOrientation::LANDSCAPE => Orientation::Landscape,
            crate::sdl3_video::DisplayOrientation::LANDSCAPE_FLIPPED => {
                Orientation::LandscapeFlipped
            }
            crate::sdl3_video::DisplayOrientation::PORTRAIT => Orientation::Portrait,
            crate::sdl3_video::DisplayOrientation::PORTRAIT_FLIPPED => Orientation::PortraitFlipped,
        };
    }

    pub fn to_ll(self) -> crate::sdl3_video::DisplayOrientation {
        return match self {
            Orientation::Unknown => crate::sdl3_video::DisplayOrientation::UNKNOWN,
            Orientation::Landscape => crate::sdl3_video::DisplayOrientation::LANDSCAPE,
            Orientation::LandscapeFlipped => {
                crate::sdl3_video::DisplayOrientation::LANDSCAPE_FLIPPED
            }
            Orientation::Portrait => crate::sdl3_video::DisplayOrientation::PORTRAIT,
            Orientation::PortraitFlipped => crate::sdl3_video::DisplayOrientation::PORTRAIT_FLIPPED,
        };
    }
}

/// A display identifier wrapper.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct Display {
    pub(crate) id: crate::sdl3_video::DisplayID,
}

impl fmt::Debug for Display {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_struct("Display").field("id", &self.id.0).finish();
    }
}

impl Display {
    pub(crate) fn from_ll(id: crate::sdl3_video::DisplayID) -> Display {
        return Display { id };
    }

    pub fn to_ll(&self) -> crate::sdl3_video::DisplayID {
        return self.id;
    }

    pub fn id(&self) -> u32 {
        return self.id.0;
    }
}

/// Display mode description.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DisplayMode {
    pub display: Display,
    pub format: PixelFormat,
    pub w: i32,
    pub h: i32,
    pub pixel_density: f32,
    pub refresh_rate: f32,
    pub refresh_rate_numerator: i32,
    pub refresh_rate_denominator: i32,
    internal: *mut crate::sdl3_video::DisplayModeData,
}

impl DisplayMode {
    pub fn new(
        display: Display,
        format: PixelFormat,
        w: i32,
        h: i32,
        pixel_density: f32,
        refresh_rate: f32,
        refresh_rate_numerator: i32,
        refresh_rate_denominator: i32,
        internal: *mut crate::sdl3_video::DisplayModeData,
    ) -> DisplayMode {
        return DisplayMode {
            display,
            format,
            w,
            h,
            pixel_density,
            refresh_rate,
            refresh_rate_numerator,
            refresh_rate_denominator,
            internal,
        };
    }

    /// # Safety
    /// `raw` must point to a valid display mode structure.
    pub unsafe fn from_ll(raw: &crate::sdl3_video::DisplayMode) -> DisplayMode {
        return DisplayMode::new(
            Display::from_ll(raw.displayID),
            PixelFormat::from_ll(raw.format),
            raw.w,
            raw.h,
            raw.pixel_density,
            raw.refresh_rate,
            raw.refresh_rate_numerator,
            raw.refresh_rate_denominator,
            raw.internal,
        );
    }

    pub fn to_ll(&self) -> crate::sdl3_video::DisplayMode {
        let mut mode: crate::sdl3_video::DisplayMode = unsafe { mem::zeroed() };
        mode.displayID = self.display.id;
        mode.format = self.format.into_raw();
        mode.w = self.w;
        mode.h = self.h;
        mode.pixel_density = self.pixel_density;
        mode.refresh_rate = self.refresh_rate;
        mode.refresh_rate_numerator = self.refresh_rate_numerator;
        mode.refresh_rate_denominator = self.refresh_rate_denominator;
        mode.internal = self.internal;
        return mode;
    }
}

/// Errors returned while building a window.
#[derive(Debug)]
pub enum WindowBuildError {
    HeightOverflows(u32),
    WidthOverflows(u32),
    InvalidTitle(NulError),
    SdlError(Error),
}

impl fmt::Display for WindowBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return match self {
            WindowBuildError::HeightOverflows(height) => {
                write!(f, "Window height ({height}) is too high.")
            }
            WindowBuildError::WidthOverflows(width) => {
                write!(f, "Window width ({width}) is too high.")
            }
            WindowBuildError::InvalidTitle(error) => write!(f, "Invalid window title: {error}"),
            WindowBuildError::SdlError(error) => write!(f, "SDL error: {error}"),
        };
    }
}

impl error::Error for WindowBuildError {
    fn description(&self) -> &str {
        return match self {
            WindowBuildError::HeightOverflows(_) => "window height overflow",
            WindowBuildError::WidthOverflows(_) => "window width overflow",
            WindowBuildError::InvalidTitle(_) => "invalid window title",
            WindowBuildError::SdlError(error) => &error.0,
        };
    }
}

/// Builder for SDL windows.
pub struct WindowBuilder {
    title: String,
    width: u32,
    height: u32,
    x: WindowPos,
    y: WindowPos,
    window_flags: WindowFlags,
    subsystem: VideoSubsystem,
}

impl fmt::Debug for WindowBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f
            .debug_struct("WindowBuilder")
            .field("title", &self.title)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("window_flags", &self.window_flags)
            .finish();
    }
}

impl WindowBuilder {
    /// Initializes a new window builder.
    pub fn new(subsystem: &VideoSubsystem, title: &str, width: u32, height: u32) -> WindowBuilder {
        return WindowBuilder {
            title: title.to_owned(),
            width,
            height,
            x: WindowPos::Undefined,
            y: WindowPos::Undefined,
            window_flags: WindowFlags::empty(),
            subsystem: subsystem.clone(),
        };
    }

    /// Builds the window.
    #[doc(alias = "SDL_CreateWindowWithProperties")]
    pub fn build(&self) -> Result<Window, WindowBuildError> {
        let title = match CString::new(self.title.clone()) {
            Ok(value) => value,
            Err(error) => return Err(WindowBuildError::InvalidTitle(error)),
        };
        if self.width >= (1u32 << 31) {
            return Err(WindowBuildError::WidthOverflows(self.width));
        }
        if self.height >= (1u32 << 31) {
            return Err(WindowBuildError::HeightOverflows(self.height));
        }

        unsafe {
            let props = crate::sdl3_properties::CreateProperties();
            if props.0 == 0 {
                return Err(WindowBuildError::SdlError(get_error()));
            }
            crate::sdl3_properties::SetStringProperty(
                props,
                c"SDL.window.create.title".as_ptr(),
                title.as_ptr(),
            );
            crate::sdl3_properties::SetNumberProperty(
                props,
                c"SDL.window.create.width".as_ptr(),
                self.width as i64,
            );
            crate::sdl3_properties::SetNumberProperty(
                props,
                c"SDL.window.create.height".as_ptr(),
                self.height as i64,
            );
            crate::sdl3_properties::SetNumberProperty(
                props,
                c"SDL.window.create.flags".as_ptr(),
                self.window_flags.bits() as i64,
            );
            if self.x != WindowPos::Undefined {
                crate::sdl3_properties::SetNumberProperty(
                    props,
                    c"SDL.window.create.x".as_ptr(),
                    to_ll_windowpos(self.x) as i64,
                );
            }
            if self.y != WindowPos::Undefined {
                crate::sdl3_properties::SetNumberProperty(
                    props,
                    c"SDL.window.create.y".as_ptr(),
                    to_ll_windowpos(self.y) as i64,
                );
            }
            let raw = crate::sdl3_video::CreateWindowWithProperties(props);
            crate::sdl3_properties::DestroyProperties(props);
            if raw.is_null() {
                return Err(WindowBuildError::SdlError(get_error()));
            }
            return Ok(Window::from_ll(self.subsystem.clone(), raw));
        }
    }

    pub fn window_flags(&self) -> u32 {
        return self.window_flags.as_u32();
    }

    pub fn flags(&self) -> WindowFlags {
        return self.window_flags;
    }

    pub fn set_window_flags(&mut self, flags: u32) -> &mut WindowBuilder {
        self.window_flags = WindowFlags::from_bits_truncate(flags as u64);
        return self;
    }

    pub fn set_flags(&mut self, flags: WindowFlags) -> &mut WindowBuilder {
        self.window_flags = flags;
        return self;
    }

    pub fn position(&mut self, x: i32, y: i32) -> &mut WindowBuilder {
        self.x = WindowPos::Positioned(x);
        self.y = WindowPos::Positioned(y);
        return self;
    }

    pub fn position_centered(&mut self) -> &mut WindowBuilder {
        self.x = WindowPos::Centered;
        self.y = WindowPos::Centered;
        return self;
    }

    pub fn fullscreen(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::FULLSCREEN;
        return self;
    }

    pub fn high_pixel_density(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::HIGH_PIXEL_DENSITY;
        return self;
    }

    pub fn opengl(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::OPENGL;
        return self;
    }

    pub fn vulkan(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::VULKAN;
        return self;
    }

    pub fn hidden(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::HIDDEN;
        return self;
    }

    pub fn borderless(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::BORDERLESS;
        return self;
    }

    pub fn resizable(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::RESIZABLE;
        return self;
    }

    pub fn minimized(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::MINIMIZED;
        return self;
    }

    pub fn maximized(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::MAXIMIZED;
        return self;
    }

    pub fn input_grabbed(&mut self) -> &mut WindowBuilder {
        self.window_flags |= WindowFlags::MOUSE_GRABBED;
        return self;
    }

    pub fn set_size(&mut self, width: u32, height: u32) -> &mut WindowBuilder {
        self.width = width;
        self.height = height;
        return self;
    }
}

struct WindowContext {
    subsystem: VideoSubsystem,
    raw: *mut RawWindow,
}

impl Drop for WindowContext {
    #[doc(alias = "SDL_DestroyWindow")]
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                crate::sdl3_video::DestroyWindow(self.raw);
            }
        }
        return;
    }
}

/// An SDL window wrapper.
#[derive(Clone)]
pub struct Window {
    context: Arc<WindowContext>,
}

impl Window {
    /// Wraps a raw window pointer while keeping the video subsystem alive.
    ///
    /// # Safety
    /// `raw` must be a valid SDL_Window pointer owned by the caller.
    pub unsafe fn from_ll(subsystem: VideoSubsystem, raw: *mut RawWindow) -> Window {
        return Window {
            context: Arc::new(WindowContext { subsystem, raw }),
        };
    }

    /// Wraps a raw window pointer.
    ///
    /// # Safety
    /// `raw` must be a valid SDL_Window pointer owned by the caller.
    pub unsafe fn from_raw(subsystem: VideoSubsystem, raw: *mut RawWindow) -> Window {
        return unsafe { Window::from_ll(subsystem, raw) };
    }

    /// Returns the raw SDL window pointer.
    pub fn raw(&self) -> *mut RawWindow {
        return self.context.raw;
    }

    /// Returns the video subsystem that owns this window.
    pub fn subsystem(&self) -> &VideoSubsystem {
        return &self.context.subsystem;
    }

    /// Returns the window identifier.
    #[doc(alias = "SDL_GetWindowID")]
    pub fn id(&self) -> u32 {
        let id = unsafe { crate::sdl3_video::GetWindowID(self.raw()) };
        return id.0;
    }

    /// Returns the window client size in pixels.
    #[doc(alias = "SDL_GetWindowSizeInPixels")]
    pub fn size_in_pixels(&self) -> (u32, u32) {
        let mut w = 0i32;
        let mut h = 0i32;
        unsafe {
            crate::sdl3_video::GetWindowSizeInPixels(self.raw(), &mut w, &mut h);
        }
        return (w as u32, h as u32);
    }

    /// Returns the window client size.
    #[doc(alias = "SDL_GetWindowSize")]
    pub fn size(&self) -> (u32, u32) {
        let mut w = 0i32;
        let mut h = 0i32;
        unsafe {
            crate::sdl3_video::GetWindowSize(self.raw(), &mut w, &mut h);
        }
        return (w as u32, h as u32);
    }

    /// Returns the display content scale for this window.
    #[doc(alias = "SDL_GetWindowDisplayScale")]
    pub fn display_scale(&self) -> f32 {
        return unsafe { crate::sdl3_video::GetWindowDisplayScale(self.raw()) };
    }

    /// Returns the window pixel density.
    #[doc(alias = "SDL_GetWindowPixelDensity")]
    pub fn pixel_density(&self) -> f32 {
        return unsafe { crate::sdl3_video::GetWindowPixelDensity(self.raw()) };
    }

    /// Returns the window position.
    #[doc(alias = "SDL_GetWindowPosition")]
    pub fn position(&self) -> (i32, i32) {
        let mut x = 0i32;
        let mut y = 0i32;
        unsafe {
            crate::sdl3_video::GetWindowPosition(self.raw(), &mut x, &mut y);
        }
        return (x, y);
    }

    /// Returns the minimum window size.
    #[doc(alias = "SDL_GetWindowMinimumSize")]
    pub fn minimum_size(&self) -> (u32, u32) {
        let mut w = 0i32;
        let mut h = 0i32;
        unsafe {
            crate::sdl3_video::GetWindowMinimumSize(self.raw(), &mut w, &mut h);
        }
        return (w as u32, h as u32);
    }

    /// Returns the maximum window size.
    #[doc(alias = "SDL_GetWindowMaximumSize")]
    pub fn maximum_size(&self) -> (u32, u32) {
        let mut w = 0i32;
        let mut h = 0i32;
        unsafe {
            crate::sdl3_video::GetWindowMaximumSize(self.raw(), &mut w, &mut h);
        }
        return (w as u32, h as u32);
    }

    /// Returns the window title.
    #[doc(alias = "SDL_GetWindowTitle")]
    pub fn title(&self) -> String {
        let ptr = unsafe { crate::sdl3_video::GetWindowTitle(self.raw()) };
        if ptr.is_null() {
            return String::new();
        }
        let cstr = unsafe { CStr::from_ptr(ptr) };
        return cstr.to_string_lossy().into_owned();
    }

    /// Sets the window title.
    #[doc(alias = "SDL_SetWindowTitle")]
    pub fn set_title(&self, title: &str) -> Result<(), NulError> {
        let c_title = match CString::new(title) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        unsafe {
            crate::sdl3_video::SetWindowTitle(self.raw(), c_title.as_ptr());
        }
        return Ok(());
    }

    /// Sets the window icon.
    #[doc(alias = "SDL_SetWindowIcon")]
    pub fn set_icon<S: AsRef<SurfaceRef>>(&mut self, icon: S) -> bool {
        return unsafe { crate::sdl3_video::SetWindowIcon(self.raw(), icon.as_ref().raw()) };
    }

    /// Requests a window position.
    #[doc(alias = "SDL_SetWindowPosition")]
    pub fn set_position<P: Into<WindowPos>, Q: Into<WindowPos>>(&mut self, x: P, y: Q) -> bool {
        return unsafe {
            crate::sdl3_video::SetWindowPosition(
                self.raw(),
                to_ll_windowpos(x.into()),
                to_ll_windowpos(y.into()),
            )
        };
    }

    /// Sets the window size.
    #[doc(alias = "SDL_SetWindowSize")]
    pub fn set_size<W: Into<i64>, H: Into<i64>>(
        &mut self,
        width: W,
        height: H,
    ) -> Result<(), Error> {
        let w = width.into();
        let h = height.into();
        if w < 0 || h < 0 || w > i32::MAX as i64 || h > i32::MAX as i64 {
            return Err(Error("window size is out of range".to_owned()));
        }
        let ok = unsafe { crate::sdl3_video::SetWindowSize(self.raw(), w as i32, h as i32) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Sets the minimum window size.
    #[doc(alias = "SDL_SetWindowMinimumSize")]
    pub fn set_minimum_size<W: Into<i64>, H: Into<i64>>(
        &mut self,
        width: W,
        height: H,
    ) -> Result<(), Error> {
        let w = width.into();
        let h = height.into();
        if w < 0 || h < 0 || w > i32::MAX as i64 || h > i32::MAX as i64 {
            return Err(Error("window size is out of range".to_owned()));
        }
        let ok = unsafe { crate::sdl3_video::SetWindowMinimumSize(self.raw(), w as i32, h as i32) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Sets the maximum window size.
    #[doc(alias = "SDL_SetWindowMaximumSize")]
    pub fn set_maximum_size<W: Into<i64>, H: Into<i64>>(
        &mut self,
        width: W,
        height: H,
    ) -> Result<(), Error> {
        let w = width.into();
        let h = height.into();
        if w < 0 || h < 0 || w > i32::MAX as i64 || h > i32::MAX as i64 {
            return Err(Error("window size is out of range".to_owned()));
        }
        let ok = unsafe { crate::sdl3_video::SetWindowMaximumSize(self.raw(), w as i32, h as i32) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Sets whether the window can be resized.
    #[doc(alias = "SDL_SetWindowResizable")]
    pub fn set_resizable(&mut self, resizable: bool) -> bool {
        return unsafe { crate::sdl3_video::SetWindowResizable(self.raw(), resizable) };
    }

    /// Sets whether the window is bordered.
    #[doc(alias = "SDL_SetWindowBordered")]
    pub fn set_bordered(&mut self, bordered: bool) -> bool {
        return unsafe { crate::sdl3_video::SetWindowBordered(self.raw(), bordered) };
    }

    /// Shows the window.
    #[doc(alias = "SDL_ShowWindow")]
    pub fn show(&mut self) -> bool {
        return unsafe { crate::sdl3_video::ShowWindow(self.raw()) };
    }

    /// Hides the window.
    #[doc(alias = "SDL_HideWindow")]
    pub fn hide(&mut self) -> bool {
        return unsafe { crate::sdl3_video::HideWindow(self.raw()) };
    }

    /// Raises the window.
    #[doc(alias = "SDL_RaiseWindow")]
    pub fn raise(&mut self) -> bool {
        return unsafe { crate::sdl3_video::RaiseWindow(self.raw()) };
    }

    /// Maximizes the window.
    #[doc(alias = "SDL_MaximizeWindow")]
    pub fn maximize(&mut self) -> bool {
        return unsafe { crate::sdl3_video::MaximizeWindow(self.raw()) };
    }

    /// Minimizes the window.
    #[doc(alias = "SDL_MinimizeWindow")]
    pub fn minimize(&mut self) -> bool {
        return unsafe { crate::sdl3_video::MinimizeWindow(self.raw()) };
    }

    /// Restores the window.
    #[doc(alias = "SDL_RestoreWindow")]
    pub fn restore(&mut self) -> bool {
        return unsafe { crate::sdl3_video::RestoreWindow(self.raw()) };
    }

    /// Sets or clears fullscreen mode.
    #[doc(alias = "SDL_SetWindowFullscreen")]
    pub fn set_fullscreen(&mut self, fullscreen: bool) -> Result<(), Error> {
        let ok = unsafe { crate::sdl3_video::SetWindowFullscreen(self.raw(), fullscreen) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Sets the window opacity.
    #[doc(alias = "SDL_SetWindowOpacity")]
    pub fn set_opacity(&mut self, opacity: f32) -> Result<(), Error> {
        let ok = unsafe { crate::sdl3_video::SetWindowOpacity(self.raw(), opacity) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Returns the window opacity.
    #[doc(alias = "SDL_GetWindowOpacity")]
    pub fn opacity(&self) -> Result<f32, Error> {
        return Ok(unsafe { crate::sdl3_video::GetWindowOpacity(self.raw()) });
    }

    /// Returns the current window flags.
    #[doc(alias = "SDL_GetWindowFlags")]
    pub fn window_flags(&self) -> WindowFlags {
        let raw = unsafe { crate::sdl3_video::GetWindowFlags(self.raw()) };
        return WindowFlags::from(raw);
    }

    pub fn has_input_focus(&self) -> bool {
        return self.window_flags().contains(WindowFlags::INPUT_FOCUS);
    }

    pub fn has_mouse_focus(&self) -> bool {
        return self.window_flags().contains(WindowFlags::MOUSE_FOCUS);
    }

    pub fn is_maximized(&self) -> bool {
        return self.window_flags().contains(WindowFlags::MAXIMIZED);
    }

    pub fn is_minimized(&self) -> bool {
        return self.window_flags().contains(WindowFlags::MINIMIZED);
    }

    /// Returns the window's backing surface.
    #[doc(alias = "SDL_GetWindowSurface")]
    pub fn surface<'a>(&'a self, _e: &'a crate::EventPump) -> Result<WindowSurfaceRef<'a>, Error> {
        let raw = unsafe { crate::sdl3_video::GetWindowSurface(self.raw()) };
        if raw.is_null() {
            return Err(get_error());
        }
        let surface_ref = unsafe { SurfaceRef::from_ll_mut(raw) };
        return Ok(WindowSurfaceRef(surface_ref, self));
    }

    /// Returns the safe window flags derived from fullscreen state.
    pub fn fullscreen_state(&self) -> FullscreenType {
        return FullscreenType::from_window_flags(self.window_flags());
    }

    /// Returns a safe rectangle for the window.
    pub fn rect(&self) -> Rect {
        let (w, h) = self.size();
        return Rect::new(0, 0, w, h);
    }
}

/// A reference to a window's backing surface.
pub struct WindowSurfaceRef<'a>(&'a mut SurfaceRef, &'a Window);

impl Deref for WindowSurfaceRef<'_> {
    type Target = SurfaceRef;
    fn deref(&self) -> &SurfaceRef {
        return self.0;
    }
}

impl DerefMut for WindowSurfaceRef<'_> {
    fn deref_mut(&mut self) -> &mut SurfaceRef {
        return self.0;
    }
}

impl WindowSurfaceRef<'_> {
    /// Updates the window with changes made to the surface.
    #[doc(alias = "SDL_UpdateWindowSurface")]
    pub fn update_window(&self) -> Result<(), Error> {
        let ok = unsafe { crate::sdl3_video::UpdateWindowSurface(self.1.raw()) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Updates only the given rectangles of the window.
    #[doc(alias = "SDL_UpdateWindowSurfaceRects")]
    pub fn update_window_rects(&self, rects: &[Rect]) -> Result<(), Error> {
        let ok = unsafe {
            crate::sdl3_video::UpdateWindowSurfaceRects(
                self.1.raw(),
                Rect::raw_slice(rects) as *mut crate::sdl3_rect::Rect,
                rects.len() as i32,
            )
        };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Updates the window and releases this surface reference.
    pub fn finish(self) -> Result<(), Error> {
        return self.update_window();
    }
}

impl VideoSubsystem {
    /// Creates a window builder.
    pub fn window(&self, title: &str, width: u32, height: u32) -> WindowBuilder {
        return WindowBuilder::new(self, title, width, height);
    }

    /// Returns the current video driver name.
    #[doc(alias = "SDL_GetCurrentVideoDriver")]
    pub fn current_video_driver(&self) -> &'static str {
        let ptr = unsafe { crate::sdl3_video::GetCurrentVideoDriver() };
        if ptr.is_null() {
            return "";
        }
        let cstr = unsafe { CStr::from_ptr(ptr) };
        return match cstr.to_str() {
            Ok(value) => value,
            Err(_) => "",
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_flags_operations() {
        let flags = WindowFlags::RESIZABLE | WindowFlags::HIDDEN;
        assert!(flags.contains(WindowFlags::RESIZABLE), "contains resizable");
        assert!(flags.contains(WindowFlags::HIDDEN), "contains hidden");
        assert!(!flags.contains(WindowFlags::FULLSCREEN), "no fullscreen");
        assert_eq!(flags.bits(), 32 | 8, "bits value");
        assert_eq!(
            WindowFlags::from(crate::sdl3_video::WINDOW_RESIZABLE),
            WindowFlags::RESIZABLE,
            "raw conversion"
        );
        assert_eq!(
            FullscreenType::from_window_flags(WindowFlags::FULLSCREEN),
            FullscreenType::True,
            "fullscreen type"
        );
    }

    #[test]
    fn orientation_round_trip() {
        let orientation = Orientation::Portrait;
        assert_eq!(
            Orientation::from_ll(orientation.to_ll()),
            orientation,
            "orientation round trip"
        );
        assert_eq!(
            crate::sdl3_video::DisplayOrientation::LANDSCAPE,
            crate::sdl3_video::DisplayOrientation::LANDSCAPE,
            "raw orientation"
        );
    }
}
