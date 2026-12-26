use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct DisplayID(pub u32);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct WindowID(pub u32);

/// SDL constant `PROP_GLOBAL_VIDEO_WAYLAND_WL_DISPLAY_POINTER`.
pub const PROP_GLOBAL_VIDEO_WAYLAND_WL_DISPLAY_POINTER: &str = "SDL.video.wayland.wl_display";

/// SDL enum `SystemTheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SystemTheme {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Unknown system theme
    LIGHT = 1,
    /// Light colored system theme
    DARK = 2,
}

/// SDL struct `DisplayModeData`.
#[repr(C)]
pub struct DisplayModeData {
    _private: [u8; 0],
}

/// SDL struct `DisplayMode`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayMode {
    /// the display this mode is associated with
    pub displayID: DisplayID,
    /// pixel format
    pub format: PixelFormat,
    /// width
    pub w: c_int,
    /// height
    pub h: c_int,
    /// scale converting size to pixels (e.g. a 1920x1080 mode with 2.0 scale would have 3840x2160 pixels)
    pub pixel_density: f32,
    /// refresh rate (or 0.0f for unspecified)
    pub refresh_rate: f32,
    /// precise refresh rate numerator (or 0 for unspecified)
    pub refresh_rate_numerator: c_int,
    /// precise refresh rate denominator
    pub refresh_rate_denominator: c_int,
    /// Private
    pub internal: *mut DisplayModeData,
}

/// SDL enum `DisplayOrientation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DisplayOrientation {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// The display orientation can't be determined
    LANDSCAPE = 1,
    /// The display is in landscape mode, with the right side up, relative to portrait mode
    LANDSCAPE_FLIPPED = 2,
    /// The display is in landscape mode, with the left side up, relative to portrait mode
    PORTRAIT = 3,
    /// The display is in portrait mode
    PORTRAIT_FLIPPED = 4,
}

/// SDL struct `Window`.
#[repr(C)]
pub struct Window {
    _private: [u8; 0],
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WindowFlags(pub u64);
impl WindowFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u64 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u64) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for WindowFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for WindowFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for WindowFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for WindowFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for WindowFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for WindowFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for WindowFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `WindowFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u64)]
pub enum WindowFlag {
    /// Enumerator `FULLSCREEN`.
    FULLSCREEN = 0,
    /// Enumerator `OPENGL`.
    OPENGL = 1,
    /// Enumerator `OCCLUDED`.
    OCCLUDED = 2,
    /// Enumerator `HIDDEN`.
    HIDDEN = 3,
    /// Enumerator `BORDERLESS`.
    BORDERLESS = 4,
    /// Enumerator `RESIZABLE`.
    RESIZABLE = 5,
    /// Enumerator `MINIMIZED`.
    MINIMIZED = 6,
    /// Enumerator `MAXIMIZED`.
    MAXIMIZED = 7,
    /// Enumerator `MOUSE_GRABBED`.
    MOUSE_GRABBED = 8,
    /// Enumerator `INPUT_FOCUS`.
    INPUT_FOCUS = 9,
    /// Enumerator `MOUSE_FOCUS`.
    MOUSE_FOCUS = 10,
    /// Enumerator `EXTERNAL`.
    EXTERNAL = 11,
    /// Enumerator `MODAL`.
    MODAL = 12,
    /// Enumerator `HIGH_PIXEL_DENSITY`.
    HIGH_PIXEL_DENSITY = 13,
    /// Enumerator `MOUSE_CAPTURE`.
    MOUSE_CAPTURE = 14,
    /// Enumerator `MOUSE_RELATIVE_MODE`.
    MOUSE_RELATIVE_MODE = 15,
    /// Enumerator `ALWAYS_ON_TOP`.
    ALWAYS_ON_TOP = 16,
    /// Enumerator `UTILITY`.
    UTILITY = 17,
    /// Enumerator `TOOLTIP`.
    TOOLTIP = 18,
    /// Enumerator `POPUP_MENU`.
    POPUP_MENU = 19,
    /// Enumerator `KEYBOARD_GRABBED`.
    KEYBOARD_GRABBED = 20,
    /// Enumerator `FILL_DOCUMENT`.
    FILL_DOCUMENT = 21,
    /// Enumerator `VULKAN`.
    VULKAN = 28,
    /// Enumerator `METAL`.
    METAL = 29,
    /// Enumerator `TRANSPARENT`.
    TRANSPARENT = 30,
    /// Enumerator `NOT_FOCUSABLE`.
    NOT_FOCUSABLE = 31,
}

/// window is in fullscreen mode
pub const WINDOW_FULLSCREEN: WindowFlags = WindowFlags(1);

/// window usable with OpenGL context
pub const WINDOW_OPENGL: WindowFlags = WindowFlags(2);

/// window is occluded
pub const WINDOW_OCCLUDED: WindowFlags = WindowFlags(4);

/// window is neither mapped onto the desktop nor shown in the taskbar/dock/window list; SDL_ShowWindow() is required for it to become visible
pub const WINDOW_HIDDEN: WindowFlags = WindowFlags(8);

/// no window decoration
pub const WINDOW_BORDERLESS: WindowFlags = WindowFlags(16);

/// window can be resized
pub const WINDOW_RESIZABLE: WindowFlags = WindowFlags(32);

/// window is minimized
pub const WINDOW_MINIMIZED: WindowFlags = WindowFlags(64);

/// window is maximized
pub const WINDOW_MAXIMIZED: WindowFlags = WindowFlags(128);

/// window has grabbed mouse input
pub const WINDOW_MOUSE_GRABBED: WindowFlags = WindowFlags(256);

/// window has input focus
pub const WINDOW_INPUT_FOCUS: WindowFlags = WindowFlags(512);

/// window has mouse focus
pub const WINDOW_MOUSE_FOCUS: WindowFlags = WindowFlags(1024);

/// window not created by SDL
pub const WINDOW_EXTERNAL: WindowFlags = WindowFlags(2048);

/// window is modal
pub const WINDOW_MODAL: WindowFlags = WindowFlags(4096);

/// window uses high pixel density back buffer if possible
pub const WINDOW_HIGH_PIXEL_DENSITY: WindowFlags = WindowFlags(8192);

/// window has mouse captured (unrelated to MOUSE_GRABBED)
pub const WINDOW_MOUSE_CAPTURE: WindowFlags = WindowFlags(16384);

/// window has relative mode enabled
pub const WINDOW_MOUSE_RELATIVE_MODE: WindowFlags = WindowFlags(32768);

/// window should always be above others
pub const WINDOW_ALWAYS_ON_TOP: WindowFlags = WindowFlags(65536);

/// window should be treated as a utility window, not showing in the task bar and window list
pub const WINDOW_UTILITY: WindowFlags = WindowFlags(131072);

/// window should be treated as a tooltip and does not get mouse or keyboard focus, requires a parent window
pub const WINDOW_TOOLTIP: WindowFlags = WindowFlags(262144);

/// window should be treated as a popup menu, requires a parent window
pub const WINDOW_POPUP_MENU: WindowFlags = WindowFlags(524288);

/// window has grabbed keyboard input
pub const WINDOW_KEYBOARD_GRABBED: WindowFlags = WindowFlags(1048576);

/// window usable for Vulkan surface
pub const WINDOW_VULKAN: WindowFlags = WindowFlags(268435456);

/// window usable for Metal view
pub const WINDOW_METAL: WindowFlags = WindowFlags(536870912);

/// window with transparent buffer
pub const WINDOW_TRANSPARENT: WindowFlags = WindowFlags(1073741824);

/// window should not be focusable
pub const WINDOW_NOT_FOCUSABLE: WindowFlags = WindowFlags(2147483648);

/// SDL constant `WINDOWPOS_UNDEFINED_MASK`.
pub const WINDOWPOS_UNDEFINED_MASK: i32 = 536805376;

/// SDL constant `WINDOWPOS_UNDEFINED`.
pub const WINDOWPOS_UNDEFINED: i32 = 536805376;

/// SDL constant `WINDOWPOS_CENTERED_MASK`.
pub const WINDOWPOS_CENTERED_MASK: i32 = 805240832;

/// SDL constant `WINDOWPOS_CENTERED`.
pub const WINDOWPOS_CENTERED: i32 = 805240832;

/// SDL enum `FlashOperation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FlashOperation {
    /// Enumerator `CANCEL`.
    CANCEL = 0,
    /// Cancel any window flash state
    BRIEFLY = 1,
    /// Flash the window briefly to get attention
    UNTIL_FOCUSED = 2,
}

/// SDL enum `ProgressState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ProgressState {
    /// An invalid progress state indicating an error; check SDL_GetError()
    INVALID = -1,
    /// Enumerator `NONE`.
    NONE = 0,
    /// No progress bar is shown
    INDETERMINATE = 1,
    /// The progress bar is shown in a indeterminate state
    NORMAL = 2,
    /// The progress bar is shown in a normal state
    PAUSED = 3,
    /// The progress bar is shown in a paused state
    ERROR = 4,
}

/// SDL struct `GLContextState`.
#[repr(C)]
pub struct GLContextState {
    _private: [u8; 0],
}

///
pub type GLContext = *mut GLContextState;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EGLDisplay(pub *mut c_void);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EGLConfig(pub *mut c_void);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EGLSurface(pub *mut c_void);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct EGLAttrib(pub usize);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct EGLint(pub c_int);

/// Callback type `EGLAttribArrayCallback`.
pub type EGLAttribArrayCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void) -> *mut EGLint>;

/// Callback type `EGLIntArrayCallback`.
pub type EGLIntArrayCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        display: EGLDisplay,
        config: EGLConfig,
    ) -> *mut EGLint,
>;

/// SDL enum `GLAttr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GLAttr {
    /// Enumerator `RED_SIZE`.
    RED_SIZE = 0,
    /// the minimum number of bits for the red channel of the color buffer; defaults to 8.
    GREEN_SIZE = 1,
    /// the minimum number of bits for the green channel of the color buffer; defaults to 8.
    BLUE_SIZE = 2,
    /// the minimum number of bits for the blue channel of the color buffer; defaults to 8.
    ALPHA_SIZE = 3,
    /// the minimum number of bits for the alpha channel of the color buffer; defaults to 8.
    BUFFER_SIZE = 4,
    /// the minimum number of bits for frame buffer size; defaults to 0.
    DOUBLEBUFFER = 5,
    /// whether the output is single or double buffered; defaults to double buffering on.
    DEPTH_SIZE = 6,
    /// the minimum number of bits in the depth buffer; defaults to 16.
    STENCIL_SIZE = 7,
    /// the minimum number of bits in the stencil buffer; defaults to 0.
    ACCUM_RED_SIZE = 8,
    /// the minimum number of bits for the red channel of the accumulation buffer; defaults to 0.
    ACCUM_GREEN_SIZE = 9,
    /// the minimum number of bits for the green channel of the accumulation buffer; defaults to 0.
    ACCUM_BLUE_SIZE = 10,
    /// the minimum number of bits for the blue channel of the accumulation buffer; defaults to 0.
    ACCUM_ALPHA_SIZE = 11,
    /// the minimum number of bits for the alpha channel of the accumulation buffer; defaults to 0.
    STEREO = 12,
    /// whether the output is stereo 3D; defaults to off.
    MULTISAMPLEBUFFERS = 13,
    /// the number of buffers used for multisample anti-aliasing; defaults to 0.
    MULTISAMPLESAMPLES = 14,
    /// the number of samples used around the current pixel used for multisample anti-aliasing.
    ACCELERATED_VISUAL = 15,
    /// set to 1 to require hardware acceleration, set to 0 to force software rendering; defaults to allow either.
    RETAINED_BACKING = 16,
    /// not used (deprecated).
    CONTEXT_MAJOR_VERSION = 17,
    /// OpenGL context major version.
    CONTEXT_MINOR_VERSION = 18,
    /// OpenGL context minor version.
    CONTEXT_FLAGS = 19,
    /// some combination of 0 or more of elements of the SDL_GLContextFlag enumeration; defaults to 0.
    CONTEXT_PROFILE_MASK = 20,
    /// type of GL context (Core, Compatibility, ES). See SDL_GLProfile; default value depends on platform.
    SHARE_WITH_CURRENT_CONTEXT = 21,
    /// OpenGL context sharing; defaults to 0.
    FRAMEBUFFER_SRGB_CAPABLE = 22,
    /// requests sRGB-capable visual if 1. Defaults to -1 ("don't care"). This is a request; GL drivers might not comply!
    CONTEXT_RELEASE_BEHAVIOR = 23,
    /// sets context the release behavior. See SDL_GLContextReleaseFlag; defaults to FLUSH.
    CONTEXT_RESET_NOTIFICATION = 24,
    /// set context reset notification. See SDL_GLContextResetNotification; defaults to NO_NOTIFICATION.
    CONTEXT_NO_ERROR = 25,
    /// Enumerator `FLOATBUFFERS`.
    FLOATBUFFERS = 26,
    /// Enumerator `EGL_PLATFORM`.
    EGL_PLATFORM = 27,
}

/// SDL constant `GL_RED_SIZE`.
pub const GL_RED_SIZE: GLAttr = GLAttr::RED_SIZE;

/// SDL constant `GL_GREEN_SIZE`.
pub const GL_GREEN_SIZE: GLAttr = GLAttr::GREEN_SIZE;

/// SDL constant `GL_BLUE_SIZE`.
pub const GL_BLUE_SIZE: GLAttr = GLAttr::BLUE_SIZE;

/// SDL constant `GL_ALPHA_SIZE`.
pub const GL_ALPHA_SIZE: GLAttr = GLAttr::ALPHA_SIZE;

/// SDL constant `GL_BUFFER_SIZE`.
pub const GL_BUFFER_SIZE: GLAttr = GLAttr::BUFFER_SIZE;

/// SDL constant `GL_DOUBLEBUFFER`.
pub const GL_DOUBLEBUFFER: GLAttr = GLAttr::DOUBLEBUFFER;

/// SDL constant `GL_DEPTH_SIZE`.
pub const GL_DEPTH_SIZE: GLAttr = GLAttr::DEPTH_SIZE;

/// SDL constant `GL_STENCIL_SIZE`.
pub const GL_STENCIL_SIZE: GLAttr = GLAttr::STENCIL_SIZE;

/// SDL constant `GL_ACCUM_RED_SIZE`.
pub const GL_ACCUM_RED_SIZE: GLAttr = GLAttr::ACCUM_RED_SIZE;

/// SDL constant `GL_ACCUM_GREEN_SIZE`.
pub const GL_ACCUM_GREEN_SIZE: GLAttr = GLAttr::ACCUM_GREEN_SIZE;

/// SDL constant `GL_ACCUM_BLUE_SIZE`.
pub const GL_ACCUM_BLUE_SIZE: GLAttr = GLAttr::ACCUM_BLUE_SIZE;

/// SDL constant `GL_ACCUM_ALPHA_SIZE`.
pub const GL_ACCUM_ALPHA_SIZE: GLAttr = GLAttr::ACCUM_ALPHA_SIZE;

/// SDL constant `GL_STEREO`.
pub const GL_STEREO: GLAttr = GLAttr::STEREO;

/// SDL constant `GL_MULTISAMPLEBUFFERS`.
pub const GL_MULTISAMPLEBUFFERS: GLAttr = GLAttr::MULTISAMPLEBUFFERS;

/// SDL constant `GL_MULTISAMPLESAMPLES`.
pub const GL_MULTISAMPLESAMPLES: GLAttr = GLAttr::MULTISAMPLESAMPLES;

/// SDL constant `GL_ACCELERATED_VISUAL`.
pub const GL_ACCELERATED_VISUAL: GLAttr = GLAttr::ACCELERATED_VISUAL;

/// SDL constant `GL_RETAINED_BACKING`.
pub const GL_RETAINED_BACKING: GLAttr = GLAttr::RETAINED_BACKING;

/// SDL constant `GL_CONTEXT_MAJOR_VERSION`.
pub const GL_CONTEXT_MAJOR_VERSION: GLAttr = GLAttr::CONTEXT_MAJOR_VERSION;

/// SDL constant `GL_CONTEXT_MINOR_VERSION`.
pub const GL_CONTEXT_MINOR_VERSION: GLAttr = GLAttr::CONTEXT_MINOR_VERSION;

/// SDL constant `GL_CONTEXT_FLAGS`.
pub const GL_CONTEXT_FLAGS: GLAttr = GLAttr::CONTEXT_FLAGS;

/// SDL constant `GL_CONTEXT_PROFILE_MASK`.
pub const GL_CONTEXT_PROFILE_MASK: GLAttr = GLAttr::CONTEXT_PROFILE_MASK;

/// SDL constant `GL_SHARE_WITH_CURRENT_CONTEXT`.
pub const GL_SHARE_WITH_CURRENT_CONTEXT: GLAttr = GLAttr::SHARE_WITH_CURRENT_CONTEXT;

/// SDL constant `GL_FRAMEBUFFER_SRGB_CAPABLE`.
pub const GL_FRAMEBUFFER_SRGB_CAPABLE: GLAttr = GLAttr::FRAMEBUFFER_SRGB_CAPABLE;

/// SDL constant `GL_CONTEXT_RELEASE_BEHAVIOR`.
pub const GL_CONTEXT_RELEASE_BEHAVIOR: GLAttr = GLAttr::CONTEXT_RELEASE_BEHAVIOR;

/// SDL constant `GL_CONTEXT_RESET_NOTIFICATION`.
pub const GL_CONTEXT_RESET_NOTIFICATION: GLAttr = GLAttr::CONTEXT_RESET_NOTIFICATION;

/// SDL constant `GL_CONTEXT_NO_ERROR`.
pub const GL_CONTEXT_NO_ERROR: GLAttr = GLAttr::CONTEXT_NO_ERROR;

/// SDL constant `GL_FLOATBUFFERS`.
pub const GL_FLOATBUFFERS: GLAttr = GLAttr::FLOATBUFFERS;

/// SDL constant `GL_EGL_PLATFORM`.
pub const GL_EGL_PLATFORM: GLAttr = GLAttr::EGL_PLATFORM;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GLProfile(pub u32);
impl GLProfile {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GLProfile {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GLProfile {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GLProfile {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GLProfile {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GLProfile {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GLProfile {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GLProfile {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GLProfileFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GLProfileFlag {
    /// OpenGL Core Profile context
    CORE = 0,
    /// OpenGL Compatibility Profile context
    COMPATIBILITY = 1,
    /// GLX_CONTEXT_ES2_PROFILE_BIT_EXT
    ES = 2,
}

/// OpenGL Core Profile context
pub const GL_CONTEXT_PROFILE_CORE: GLProfile = GLProfile(1);

/// OpenGL Compatibility Profile context
pub const GL_CONTEXT_PROFILE_COMPATIBILITY: GLProfile = GLProfile(2);

/// GLX_CONTEXT_ES2_PROFILE_BIT_EXT
pub const GL_CONTEXT_PROFILE_ES: GLProfile = GLProfile(4);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GLContextFlag(pub u32);
impl GLContextFlag {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GLContextFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GLContextFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GLContextFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GLContextFlag {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GLContextFlag {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GLContextFlag {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GLContextFlag {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GLContextFlagBit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GLContextFlagBit {
    /// Enumerator `DEBUG`.
    DEBUG = 0,
    /// Enumerator `FORWARD_COMPATIBLE`.
    FORWARD_COMPATIBLE = 1,
    /// Enumerator `ROBUST_ACCESS`.
    ROBUST_ACCESS = 2,
    /// Enumerator `RESET_ISOLATION`.
    RESET_ISOLATION = 3,
}

/// SDL constant `GL_CONTEXT_DEBUG_FLAG`.
pub const GL_CONTEXT_DEBUG_FLAG: GLContextFlag = GLContextFlag(1);

/// SDL constant `GL_CONTEXT_FORWARD_COMPATIBLE_FLAG`.
pub const GL_CONTEXT_FORWARD_COMPATIBLE_FLAG: GLContextFlag = GLContextFlag(2);

/// SDL constant `GL_CONTEXT_ROBUST_ACCESS_FLAG`.
pub const GL_CONTEXT_ROBUST_ACCESS_FLAG: GLContextFlag = GLContextFlag(4);

/// SDL constant `GL_CONTEXT_RESET_ISOLATION_FLAG`.
pub const GL_CONTEXT_RESET_ISOLATION_FLAG: GLContextFlag = GLContextFlag(8);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GLContextReleaseFlag(pub u32);
impl GLContextReleaseFlag {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GLContextReleaseFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GLContextReleaseFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GLContextReleaseFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GLContextReleaseFlag {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GLContextReleaseFlag {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GLContextReleaseFlag {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GLContextReleaseFlag {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GLContextReleaseFlagBit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GLContextReleaseFlagBit {
    /// Enumerator `BEHAVIOR_FLUSH`.
    BEHAVIOR_FLUSH = 0,
}

/// SDL constant `GL_CONTEXT_RELEASE_BEHAVIOR_NONE`.
pub const GL_CONTEXT_RELEASE_BEHAVIOR_NONE: GLContextReleaseFlag = GLContextReleaseFlag(0);

/// SDL constant `GL_CONTEXT_RELEASE_BEHAVIOR_FLUSH`.
pub const GL_CONTEXT_RELEASE_BEHAVIOR_FLUSH: GLContextReleaseFlag = GLContextReleaseFlag(1);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GLContextResetNotification(pub u32);
impl GLContextResetNotification {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GLContextResetNotification {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GLContextResetNotification {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GLContextResetNotification {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GLContextResetNotification {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GLContextResetNotification {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GLContextResetNotification {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GLContextResetNotification {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GLContextResetNotificationFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GLContextResetNotificationFlag {
    /// Enumerator `LOSE_CONTEXT`.
    LOSE_CONTEXT = 0,
}

/// SDL constant `GL_CONTEXT_RESET_NO_NOTIFICATION`.
pub const GL_CONTEXT_RESET_NO_NOTIFICATION: GLContextResetNotification =
    GLContextResetNotification(0);

/// SDL constant `GL_CONTEXT_RESET_LOSE_CONTEXT`.
pub const GL_CONTEXT_RESET_LOSE_CONTEXT: GLContextResetNotification = GLContextResetNotification(1);

/// SDL constant `PROP_DISPLAY_HDR_ENABLED_BOOLEAN`.
pub const PROP_DISPLAY_HDR_ENABLED_BOOLEAN: &str = "SDL.display.HDR_enabled";

/// SDL constant `PROP_DISPLAY_KMSDRM_PANEL_ORIENTATION_NUMBER`.
pub const PROP_DISPLAY_KMSDRM_PANEL_ORIENTATION_NUMBER: &str =
    "SDL.display.KMSDRM.panel_orientation";

/// SDL constant `PROP_DISPLAY_WAYLAND_WL_OUTPUT_POINTER`.
pub const PROP_DISPLAY_WAYLAND_WL_OUTPUT_POINTER: &str = "SDL.display.wayland.wl_output";

/// SDL constant `PROP_DISPLAY_WINDOWS_HMONITOR_POINTER`.
pub const PROP_DISPLAY_WINDOWS_HMONITOR_POINTER: &str = "SDL.display.windows.hmonitor";

/// SDL constant `PROP_WINDOW_CREATE_ALWAYS_ON_TOP_BOOLEAN`.
pub const PROP_WINDOW_CREATE_ALWAYS_ON_TOP_BOOLEAN: &str = "SDL.window.create.always_on_top";

/// SDL constant `PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN`.
pub const PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN: &str = "SDL.window.create.borderless";

/// SDL constant `PROP_WINDOW_CREATE_CONSTRAIN_POPUP_BOOLEAN`.
pub const PROP_WINDOW_CREATE_CONSTRAIN_POPUP_BOOLEAN: &str = "SDL.window.create.constrain_popup";

/// SDL constant `PROP_WINDOW_CREATE_FOCUSABLE_BOOLEAN`.
pub const PROP_WINDOW_CREATE_FOCUSABLE_BOOLEAN: &str = "SDL.window.create.focusable";

/// SDL constant `PROP_WINDOW_CREATE_EXTERNAL_GRAPHICS_CONTEXT_BOOLEAN`.
pub const PROP_WINDOW_CREATE_EXTERNAL_GRAPHICS_CONTEXT_BOOLEAN: &str =
    "SDL.window.create.external_graphics_context";

/// SDL constant `PROP_WINDOW_CREATE_FLAGS_NUMBER`.
pub const PROP_WINDOW_CREATE_FLAGS_NUMBER: &str = "SDL.window.create.flags";

/// SDL constant `PROP_WINDOW_CREATE_FULLSCREEN_BOOLEAN`.
pub const PROP_WINDOW_CREATE_FULLSCREEN_BOOLEAN: &str = "SDL.window.create.fullscreen";

/// SDL constant `PROP_WINDOW_CREATE_HEIGHT_NUMBER`.
pub const PROP_WINDOW_CREATE_HEIGHT_NUMBER: &str = "SDL.window.create.height";

/// SDL constant `PROP_WINDOW_CREATE_HIDDEN_BOOLEAN`.
pub const PROP_WINDOW_CREATE_HIDDEN_BOOLEAN: &str = "SDL.window.create.hidden";

/// SDL constant `PROP_WINDOW_CREATE_HIGH_PIXEL_DENSITY_BOOLEAN`.
pub const PROP_WINDOW_CREATE_HIGH_PIXEL_DENSITY_BOOLEAN: &str =
    "SDL.window.create.high_pixel_density";

/// SDL constant `PROP_WINDOW_CREATE_MAXIMIZED_BOOLEAN`.
pub const PROP_WINDOW_CREATE_MAXIMIZED_BOOLEAN: &str = "SDL.window.create.maximized";

/// SDL constant `PROP_WINDOW_CREATE_MENU_BOOLEAN`.
pub const PROP_WINDOW_CREATE_MENU_BOOLEAN: &str = "SDL.window.create.menu";

/// SDL constant `PROP_WINDOW_CREATE_METAL_BOOLEAN`.
pub const PROP_WINDOW_CREATE_METAL_BOOLEAN: &str = "SDL.window.create.metal";

/// SDL constant `PROP_WINDOW_CREATE_MINIMIZED_BOOLEAN`.
pub const PROP_WINDOW_CREATE_MINIMIZED_BOOLEAN: &str = "SDL.window.create.minimized";

/// SDL constant `PROP_WINDOW_CREATE_MODAL_BOOLEAN`.
pub const PROP_WINDOW_CREATE_MODAL_BOOLEAN: &str = "SDL.window.create.modal";

/// SDL constant `PROP_WINDOW_CREATE_MOUSE_GRABBED_BOOLEAN`.
pub const PROP_WINDOW_CREATE_MOUSE_GRABBED_BOOLEAN: &str = "SDL.window.create.mouse_grabbed";

/// SDL constant `PROP_WINDOW_CREATE_OPENGL_BOOLEAN`.
pub const PROP_WINDOW_CREATE_OPENGL_BOOLEAN: &str = "SDL.window.create.opengl";

/// SDL constant `PROP_WINDOW_CREATE_PARENT_POINTER`.
pub const PROP_WINDOW_CREATE_PARENT_POINTER: &str = "SDL.window.create.parent";

/// SDL constant `PROP_WINDOW_CREATE_RESIZABLE_BOOLEAN`.
pub const PROP_WINDOW_CREATE_RESIZABLE_BOOLEAN: &str = "SDL.window.create.resizable";

/// SDL constant `PROP_WINDOW_CREATE_TITLE_STRING`.
pub const PROP_WINDOW_CREATE_TITLE_STRING: &str = "SDL.window.create.title";

/// SDL constant `PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN`.
pub const PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN: &str = "SDL.window.create.transparent";

/// SDL constant `PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN`.
pub const PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN: &str = "SDL.window.create.tooltip";

/// SDL constant `PROP_WINDOW_CREATE_UTILITY_BOOLEAN`.
pub const PROP_WINDOW_CREATE_UTILITY_BOOLEAN: &str = "SDL.window.create.utility";

/// SDL constant `PROP_WINDOW_CREATE_VULKAN_BOOLEAN`.
pub const PROP_WINDOW_CREATE_VULKAN_BOOLEAN: &str = "SDL.window.create.vulkan";

/// SDL constant `PROP_WINDOW_CREATE_WIDTH_NUMBER`.
pub const PROP_WINDOW_CREATE_WIDTH_NUMBER: &str = "SDL.window.create.width";

/// SDL constant `PROP_WINDOW_CREATE_X_NUMBER`.
pub const PROP_WINDOW_CREATE_X_NUMBER: &str = "SDL.window.create.x";

/// SDL constant `PROP_WINDOW_CREATE_Y_NUMBER`.
pub const PROP_WINDOW_CREATE_Y_NUMBER: &str = "SDL.window.create.y";

/// SDL constant `PROP_WINDOW_CREATE_COCOA_WINDOW_POINTER`.
pub const PROP_WINDOW_CREATE_COCOA_WINDOW_POINTER: &str = "SDL.window.create.cocoa.window";

/// SDL constant `PROP_WINDOW_CREATE_COCOA_VIEW_POINTER`.
pub const PROP_WINDOW_CREATE_COCOA_VIEW_POINTER: &str = "SDL.window.create.cocoa.view";

/// SDL constant `PROP_WINDOW_CREATE_WINDOWSCENE_POINTER`.
pub const PROP_WINDOW_CREATE_WINDOWSCENE_POINTER: &str = "SDL.window.create.uikit.windowscene";

/// SDL constant `PROP_WINDOW_CREATE_WAYLAND_SURFACE_ROLE_CUSTOM_BOOLEAN`.
pub const PROP_WINDOW_CREATE_WAYLAND_SURFACE_ROLE_CUSTOM_BOOLEAN: &str =
    "SDL.window.create.wayland.surface_role_custom";

/// SDL constant `PROP_WINDOW_CREATE_WAYLAND_CREATE_EGL_WINDOW_BOOLEAN`.
pub const PROP_WINDOW_CREATE_WAYLAND_CREATE_EGL_WINDOW_BOOLEAN: &str =
    "SDL.window.create.wayland.create_egl_window";

/// SDL constant `PROP_WINDOW_CREATE_WAYLAND_WL_SURFACE_POINTER`.
pub const PROP_WINDOW_CREATE_WAYLAND_WL_SURFACE_POINTER: &str =
    "SDL.window.create.wayland.wl_surface";

/// SDL constant `PROP_WINDOW_CREATE_WIN32_HWND_POINTER`.
pub const PROP_WINDOW_CREATE_WIN32_HWND_POINTER: &str = "SDL.window.create.win32.hwnd";

/// SDL constant `PROP_WINDOW_CREATE_WIN32_PIXEL_FORMAT_HWND_POINTER`.
pub const PROP_WINDOW_CREATE_WIN32_PIXEL_FORMAT_HWND_POINTER: &str =
    "SDL.window.create.win32.pixel_format_hwnd";

/// SDL constant `PROP_WINDOW_CREATE_X11_WINDOW_NUMBER`.
pub const PROP_WINDOW_CREATE_X11_WINDOW_NUMBER: &str = "SDL.window.create.x11.window";

/// SDL constant `PROP_WINDOW_CREATE_EMSCRIPTEN_CANVAS_ID_STRING`.
pub const PROP_WINDOW_CREATE_EMSCRIPTEN_CANVAS_ID_STRING: &str =
    "SDL.window.create.emscripten.canvas_id";

/// SDL constant `PROP_WINDOW_CREATE_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING`.
pub const PROP_WINDOW_CREATE_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING: &str =
    "SDL.window.create.emscripten.keyboard_element";

/// SDL constant `PROP_WINDOW_SHAPE_POINTER`.
pub const PROP_WINDOW_SHAPE_POINTER: &str = "SDL.window.shape";

/// SDL constant `PROP_WINDOW_HDR_ENABLED_BOOLEAN`.
pub const PROP_WINDOW_HDR_ENABLED_BOOLEAN: &str = "SDL.window.HDR_enabled";

/// SDL constant `PROP_WINDOW_SDR_WHITE_LEVEL_FLOAT`.
pub const PROP_WINDOW_SDR_WHITE_LEVEL_FLOAT: &str = "SDL.window.SDR_white_level";

/// SDL constant `PROP_WINDOW_HDR_HEADROOM_FLOAT`.
pub const PROP_WINDOW_HDR_HEADROOM_FLOAT: &str = "SDL.window.HDR_headroom";

/// SDL constant `PROP_WINDOW_ANDROID_WINDOW_POINTER`.
pub const PROP_WINDOW_ANDROID_WINDOW_POINTER: &str = "SDL.window.android.window";

/// SDL constant `PROP_WINDOW_ANDROID_SURFACE_POINTER`.
pub const PROP_WINDOW_ANDROID_SURFACE_POINTER: &str = "SDL.window.android.surface";

/// SDL constant `PROP_WINDOW_UIKIT_WINDOW_POINTER`.
pub const PROP_WINDOW_UIKIT_WINDOW_POINTER: &str = "SDL.window.uikit.window";

/// SDL constant `PROP_WINDOW_UIKIT_METAL_VIEW_TAG_NUMBER`.
pub const PROP_WINDOW_UIKIT_METAL_VIEW_TAG_NUMBER: &str = "SDL.window.uikit.metal_view_tag";

/// SDL constant `PROP_WINDOW_UIKIT_OPENGL_FRAMEBUFFER_NUMBER`.
pub const PROP_WINDOW_UIKIT_OPENGL_FRAMEBUFFER_NUMBER: &str = "SDL.window.uikit.opengl.framebuffer";

/// SDL constant `PROP_WINDOW_UIKIT_OPENGL_RENDERBUFFER_NUMBER`.
pub const PROP_WINDOW_UIKIT_OPENGL_RENDERBUFFER_NUMBER: &str =
    "SDL.window.uikit.opengl.renderbuffer";

/// SDL constant `PROP_WINDOW_UIKIT_OPENGL_RESOLVE_FRAMEBUFFER_NUMBER`.
pub const PROP_WINDOW_UIKIT_OPENGL_RESOLVE_FRAMEBUFFER_NUMBER: &str =
    "SDL.window.uikit.opengl.resolve_framebuffer";

/// SDL constant `PROP_WINDOW_KMSDRM_DEVICE_INDEX_NUMBER`.
pub const PROP_WINDOW_KMSDRM_DEVICE_INDEX_NUMBER: &str = "SDL.window.kmsdrm.dev_index";

/// SDL constant `PROP_WINDOW_KMSDRM_DRM_FD_NUMBER`.
pub const PROP_WINDOW_KMSDRM_DRM_FD_NUMBER: &str = "SDL.window.kmsdrm.drm_fd";

/// SDL constant `PROP_WINDOW_KMSDRM_GBM_DEVICE_POINTER`.
pub const PROP_WINDOW_KMSDRM_GBM_DEVICE_POINTER: &str = "SDL.window.kmsdrm.gbm_dev";

/// SDL constant `PROP_WINDOW_COCOA_WINDOW_POINTER`.
pub const PROP_WINDOW_COCOA_WINDOW_POINTER: &str = "SDL.window.cocoa.window";

/// SDL constant `PROP_WINDOW_COCOA_METAL_VIEW_TAG_NUMBER`.
pub const PROP_WINDOW_COCOA_METAL_VIEW_TAG_NUMBER: &str = "SDL.window.cocoa.metal_view_tag";

/// SDL constant `PROP_WINDOW_OPENVR_OVERLAY_ID_NUMBER`.
pub const PROP_WINDOW_OPENVR_OVERLAY_ID_NUMBER: &str = "SDL.window.openvr.overlay_id";

/// SDL constant `PROP_WINDOW_VIVANTE_DISPLAY_POINTER`.
pub const PROP_WINDOW_VIVANTE_DISPLAY_POINTER: &str = "SDL.window.vivante.display";

/// SDL constant `PROP_WINDOW_VIVANTE_WINDOW_POINTER`.
pub const PROP_WINDOW_VIVANTE_WINDOW_POINTER: &str = "SDL.window.vivante.window";

/// SDL constant `PROP_WINDOW_VIVANTE_SURFACE_POINTER`.
pub const PROP_WINDOW_VIVANTE_SURFACE_POINTER: &str = "SDL.window.vivante.surface";

/// SDL constant `PROP_WINDOW_WIN32_HWND_POINTER`.
pub const PROP_WINDOW_WIN32_HWND_POINTER: &str = "SDL.window.win32.hwnd";

/// SDL constant `PROP_WINDOW_WIN32_HDC_POINTER`.
pub const PROP_WINDOW_WIN32_HDC_POINTER: &str = "SDL.window.win32.hdc";

/// SDL constant `PROP_WINDOW_WIN32_INSTANCE_POINTER`.
pub const PROP_WINDOW_WIN32_INSTANCE_POINTER: &str = "SDL.window.win32.instance";

/// SDL constant `PROP_WINDOW_WAYLAND_DISPLAY_POINTER`.
pub const PROP_WINDOW_WAYLAND_DISPLAY_POINTER: &str = "SDL.window.wayland.display";

/// SDL constant `PROP_WINDOW_WAYLAND_SURFACE_POINTER`.
pub const PROP_WINDOW_WAYLAND_SURFACE_POINTER: &str = "SDL.window.wayland.surface";

/// SDL constant `PROP_WINDOW_WAYLAND_VIEWPORT_POINTER`.
pub const PROP_WINDOW_WAYLAND_VIEWPORT_POINTER: &str = "SDL.window.wayland.viewport";

/// SDL constant `PROP_WINDOW_WAYLAND_EGL_WINDOW_POINTER`.
pub const PROP_WINDOW_WAYLAND_EGL_WINDOW_POINTER: &str = "SDL.window.wayland.egl_window";

/// SDL constant `PROP_WINDOW_WAYLAND_XDG_SURFACE_POINTER`.
pub const PROP_WINDOW_WAYLAND_XDG_SURFACE_POINTER: &str = "SDL.window.wayland.xdg_surface";

/// SDL constant `PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_POINTER`.
pub const PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_POINTER: &str = "SDL.window.wayland.xdg_toplevel";

/// SDL constant `PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_EXPORT_HANDLE_STRING`.
pub const PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_EXPORT_HANDLE_STRING: &str =
    "SDL.window.wayland.xdg_toplevel_export_handle";

/// SDL constant `PROP_WINDOW_WAYLAND_XDG_POPUP_POINTER`.
pub const PROP_WINDOW_WAYLAND_XDG_POPUP_POINTER: &str = "SDL.window.wayland.xdg_popup";

/// SDL constant `PROP_WINDOW_WAYLAND_XDG_POSITIONER_POINTER`.
pub const PROP_WINDOW_WAYLAND_XDG_POSITIONER_POINTER: &str = "SDL.window.wayland.xdg_positioner";

/// SDL constant `PROP_WINDOW_X11_DISPLAY_POINTER`.
pub const PROP_WINDOW_X11_DISPLAY_POINTER: &str = "SDL.window.x11.display";

/// SDL constant `PROP_WINDOW_X11_SCREEN_NUMBER`.
pub const PROP_WINDOW_X11_SCREEN_NUMBER: &str = "SDL.window.x11.screen";

/// SDL constant `PROP_WINDOW_X11_WINDOW_NUMBER`.
pub const PROP_WINDOW_X11_WINDOW_NUMBER: &str = "SDL.window.x11.window";

/// SDL constant `PROP_WINDOW_EMSCRIPTEN_CANVAS_ID_STRING`.
pub const PROP_WINDOW_EMSCRIPTEN_CANVAS_ID_STRING: &str = "SDL.window.emscripten.canvas_id";

/// SDL constant `PROP_WINDOW_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING`.
pub const PROP_WINDOW_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING: &str =
    "SDL.window.emscripten.keyboard_element";

/// SDL constant `WINDOW_SURFACE_VSYNC_DISABLED`.
pub const WINDOW_SURFACE_VSYNC_DISABLED: i32 = 0;

/// SDL constant `WINDOW_SURFACE_VSYNC_ADAPTIVE`.
pub const WINDOW_SURFACE_VSYNC_ADAPTIVE: i32 = -1;

/// SDL enum `HitTestResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum HitTestResult {
    /// Enumerator `NORMAL`.
    NORMAL = 0,
    /// Region is normal. No special properties.
    DRAGGABLE = 1,
    /// Region can drag entire window.
    RESIZE_TOPLEFT = 2,
    /// Region is the resizable top-left corner border.
    RESIZE_TOP = 3,
    /// Region is the resizable top border.
    RESIZE_TOPRIGHT = 4,
    /// Region is the resizable top-right corner border.
    RESIZE_RIGHT = 5,
    /// Region is the resizable right border.
    RESIZE_BOTTOMRIGHT = 6,
    /// Region is the resizable bottom-right corner border.
    RESIZE_BOTTOM = 7,
    /// Region is the resizable bottom border.
    RESIZE_BOTTOMLEFT = 8,
    /// Region is the resizable bottom-left corner border.
    RESIZE_LEFT = 9,
}

/// Callback type `HitTest`.
pub type HitTest = Option<
    unsafe extern "C" fn(win: *mut Window, area: *mut Point, data: *mut c_void) -> HitTestResult,
>;

/// Builds the undefined window position sentinel for display `X`.
pub fn WINDOWPOS_UNDEFINED_DISPLAY(X: c_int) -> c_int {
    return WINDOWPOS_UNDEFINED_MASK | X;
}
/// Returns true when `X` encodes the undefined window position sentinel.
pub fn WINDOWPOS_ISUNDEFINED(X: c_int) -> bool {
    return ((X as u32) & 0xFFFF0000) == (WINDOWPOS_UNDEFINED_MASK as u32);
}
/// Builds the centered window position sentinel for display `X`.
pub fn WINDOWPOS_CENTERED_DISPLAY(X: c_int) -> c_int {
    return WINDOWPOS_CENTERED_MASK | X;
}
/// Returns true when `X` encodes the centered window position sentinel.
pub fn WINDOWPOS_ISCENTERED(X: c_int) -> bool {
    return ((X as u32) & 0xFFFF0000) == (WINDOWPOS_CENTERED_MASK as u32);
}
/// Stores the OpenGL proc address for `name` at the caller-provided slot.
/// # Safety `p` must point to writable storage for a `FunctionPointer`.
pub unsafe fn gl_set_proc_address(p: *mut c_void, name: *const c_char) {
    let slot = p as *mut FunctionPointer;
    *slot = GL_GetProcAddress(name);
    return;
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetNumVideoDrivers`.
    #[link_name = "SDL_GetNumVideoDrivers"]
    pub fn GetNumVideoDrivers() -> c_int;
    /// SDL C binding `SDL_GetVideoDriver`.
    #[link_name = "SDL_GetVideoDriver"]
    pub fn GetVideoDriver(index: c_int) -> *const c_char;
    /// SDL C binding `SDL_GetCurrentVideoDriver`.
    #[link_name = "SDL_GetCurrentVideoDriver"]
    pub fn GetCurrentVideoDriver() -> *const c_char;
    /// SDL C binding `SDL_GetSystemTheme`.
    #[link_name = "SDL_GetSystemTheme"]
    pub fn GetSystemTheme() -> SystemTheme;
    /// SDL C binding `SDL_GetDisplays`.
    #[link_name = "SDL_GetDisplays"]
    pub fn GetDisplays(count: *mut c_int) -> *mut DisplayID;
    /// SDL C binding `SDL_GetPrimaryDisplay`.
    #[link_name = "SDL_GetPrimaryDisplay"]
    pub fn GetPrimaryDisplay() -> DisplayID;
    /// SDL C binding `SDL_GetDisplayProperties`.
    #[link_name = "SDL_GetDisplayProperties"]
    pub fn GetDisplayProperties(displayID: DisplayID) -> PropertiesID;
    /// SDL C binding `SDL_GetDisplayName`.
    #[link_name = "SDL_GetDisplayName"]
    pub fn GetDisplayName(displayID: DisplayID) -> *const c_char;
    /// SDL C binding `SDL_GetDisplayBounds`.
    #[link_name = "SDL_GetDisplayBounds"]
    pub fn GetDisplayBounds(displayID: DisplayID, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetDisplayUsableBounds`.
    #[link_name = "SDL_GetDisplayUsableBounds"]
    pub fn GetDisplayUsableBounds(displayID: DisplayID, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetNaturalDisplayOrientation`.
    #[link_name = "SDL_GetNaturalDisplayOrientation"]
    pub fn GetNaturalDisplayOrientation(displayID: DisplayID) -> DisplayOrientation;
    /// SDL C binding `SDL_GetCurrentDisplayOrientation`.
    #[link_name = "SDL_GetCurrentDisplayOrientation"]
    pub fn GetCurrentDisplayOrientation(displayID: DisplayID) -> DisplayOrientation;
    /// SDL C binding `SDL_GetDisplayContentScale`.
    #[link_name = "SDL_GetDisplayContentScale"]
    pub fn GetDisplayContentScale(displayID: DisplayID) -> f32;
    /// SDL C binding `SDL_GetFullscreenDisplayModes`.
    #[link_name = "SDL_GetFullscreenDisplayModes"]
    pub fn GetFullscreenDisplayModes(
        displayID: DisplayID,
        count: *mut c_int,
    ) -> *mut *mut DisplayMode;
    /// SDL C binding `SDL_GetClosestFullscreenDisplayMode`.
    #[link_name = "SDL_GetClosestFullscreenDisplayMode"]
    pub fn GetClosestFullscreenDisplayMode(
        displayID: DisplayID,
        w: c_int,
        h: c_int,
        refresh_rate: f32,
        include_high_density_modes: bool,
        closest: *mut DisplayMode,
    ) -> bool;
    /// SDL C binding `SDL_GetDesktopDisplayMode`.
    #[link_name = "SDL_GetDesktopDisplayMode"]
    pub fn GetDesktopDisplayMode(displayID: DisplayID) -> *mut DisplayMode;
    /// SDL C binding `SDL_GetCurrentDisplayMode`.
    #[link_name = "SDL_GetCurrentDisplayMode"]
    pub fn GetCurrentDisplayMode(displayID: DisplayID) -> *mut DisplayMode;
    /// SDL C binding `SDL_GetDisplayForPoint`.
    #[link_name = "SDL_GetDisplayForPoint"]
    pub fn GetDisplayForPoint(point: *mut Point) -> DisplayID;
    /// SDL C binding `SDL_GetDisplayForRect`.
    #[link_name = "SDL_GetDisplayForRect"]
    pub fn GetDisplayForRect(rect: *mut Rect) -> DisplayID;
    /// SDL C binding `SDL_GetDisplayForWindow`.
    #[link_name = "SDL_GetDisplayForWindow"]
    pub fn GetDisplayForWindow(window: *mut Window) -> DisplayID;
    /// SDL C binding `SDL_GetWindowPixelDensity`.
    #[link_name = "SDL_GetWindowPixelDensity"]
    pub fn GetWindowPixelDensity(window: *mut Window) -> f32;
    /// SDL C binding `SDL_GetWindowDisplayScale`.
    #[link_name = "SDL_GetWindowDisplayScale"]
    pub fn GetWindowDisplayScale(window: *mut Window) -> f32;
    /// SDL C binding `SDL_SetWindowFullscreenMode`.
    #[link_name = "SDL_SetWindowFullscreenMode"]
    pub fn SetWindowFullscreenMode(window: *mut Window, mode: *mut DisplayMode) -> bool;
    /// SDL C binding `SDL_GetWindowFullscreenMode`.
    #[link_name = "SDL_GetWindowFullscreenMode"]
    pub fn GetWindowFullscreenMode(window: *mut Window) -> *mut DisplayMode;
    /// SDL C binding `SDL_GetWindowICCProfile`.
    #[link_name = "SDL_GetWindowICCProfile"]
    pub fn GetWindowICCProfile(window: *mut Window, size: *mut usize) -> *mut c_void;
    /// SDL C binding `SDL_GetWindowPixelFormat`.
    #[link_name = "SDL_GetWindowPixelFormat"]
    pub fn GetWindowPixelFormat(window: *mut Window) -> PixelFormat;
    /// SDL C binding `SDL_GetWindows`.
    #[link_name = "SDL_GetWindows"]
    pub fn GetWindows(count: *mut c_int) -> *mut *mut Window;
    /// SDL C binding `SDL_CreateWindow`.
    #[link_name = "SDL_CreateWindow"]
    pub fn CreateWindow(
        title: *const c_char,
        w: c_int,
        h: c_int,
        flags: WindowFlags,
    ) -> *mut Window;
    /// SDL C binding `SDL_CreatePopupWindow`.
    #[link_name = "SDL_CreatePopupWindow"]
    pub fn CreatePopupWindow(
        parent: *mut Window,
        offset_x: c_int,
        offset_y: c_int,
        w: c_int,
        h: c_int,
        flags: WindowFlags,
    ) -> *mut Window;
    /// SDL C binding `SDL_CreateWindowWithProperties`.
    #[link_name = "SDL_CreateWindowWithProperties"]
    pub fn CreateWindowWithProperties(props: PropertiesID) -> *mut Window;
    /// SDL C binding `SDL_GetWindowID`.
    #[link_name = "SDL_GetWindowID"]
    pub fn GetWindowID(window: *mut Window) -> WindowID;
    /// SDL C binding `SDL_GetWindowFromID`.
    #[link_name = "SDL_GetWindowFromID"]
    pub fn GetWindowFromID(id: WindowID) -> *mut Window;
    /// SDL C binding `SDL_GetWindowParent`.
    #[link_name = "SDL_GetWindowParent"]
    pub fn GetWindowParent(window: *mut Window) -> *mut Window;
    /// SDL C binding `SDL_GetWindowProperties`.
    #[link_name = "SDL_GetWindowProperties"]
    pub fn GetWindowProperties(window: *mut Window) -> PropertiesID;
    /// SDL C binding `SDL_GetWindowFlags`.
    #[link_name = "SDL_GetWindowFlags"]
    pub fn GetWindowFlags(window: *mut Window) -> WindowFlags;
    /// SDL C binding `SDL_SetWindowTitle`.
    #[link_name = "SDL_SetWindowTitle"]
    pub fn SetWindowTitle(window: *mut Window, title: *const c_char) -> bool;
    /// SDL C binding `SDL_GetWindowTitle`.
    #[link_name = "SDL_GetWindowTitle"]
    pub fn GetWindowTitle(window: *mut Window) -> *const c_char;
    /// SDL C binding `SDL_SetWindowIcon`.
    #[link_name = "SDL_SetWindowIcon"]
    pub fn SetWindowIcon(window: *mut Window, icon: *mut Surface) -> bool;
    /// SDL C binding `SDL_SetWindowPosition`.
    #[link_name = "SDL_SetWindowPosition"]
    pub fn SetWindowPosition(window: *mut Window, x: c_int, y: c_int) -> bool;
    /// SDL C binding `SDL_GetWindowPosition`.
    #[link_name = "SDL_GetWindowPosition"]
    pub fn GetWindowPosition(window: *mut Window, x: *mut c_int, y: *mut c_int) -> bool;
    /// SDL C binding `SDL_SetWindowSize`.
    #[link_name = "SDL_SetWindowSize"]
    pub fn SetWindowSize(window: *mut Window, w: c_int, h: c_int) -> bool;
    /// SDL C binding `SDL_GetWindowSize`.
    #[link_name = "SDL_GetWindowSize"]
    pub fn GetWindowSize(window: *mut Window, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `SDL_GetWindowSafeArea`.
    #[link_name = "SDL_GetWindowSafeArea"]
    pub fn GetWindowSafeArea(window: *mut Window, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_SetWindowAspectRatio`.
    #[link_name = "SDL_SetWindowAspectRatio"]
    pub fn SetWindowAspectRatio(window: *mut Window, min_aspect: f32, max_aspect: f32) -> bool;
    /// SDL C binding `SDL_GetWindowAspectRatio`.
    #[link_name = "SDL_GetWindowAspectRatio"]
    pub fn GetWindowAspectRatio(
        window: *mut Window,
        min_aspect: *mut f32,
        max_aspect: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_GetWindowBordersSize`.
    #[link_name = "SDL_GetWindowBordersSize"]
    pub fn GetWindowBordersSize(
        window: *mut Window,
        top: *mut c_int,
        left: *mut c_int,
        bottom: *mut c_int,
        right: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetWindowSizeInPixels`.
    #[link_name = "SDL_GetWindowSizeInPixels"]
    pub fn GetWindowSizeInPixels(window: *mut Window, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `SDL_SetWindowMinimumSize`.
    #[link_name = "SDL_SetWindowMinimumSize"]
    pub fn SetWindowMinimumSize(window: *mut Window, min_w: c_int, min_h: c_int) -> bool;
    /// SDL C binding `SDL_GetWindowMinimumSize`.
    #[link_name = "SDL_GetWindowMinimumSize"]
    pub fn GetWindowMinimumSize(window: *mut Window, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `SDL_SetWindowMaximumSize`.
    #[link_name = "SDL_SetWindowMaximumSize"]
    pub fn SetWindowMaximumSize(window: *mut Window, max_w: c_int, max_h: c_int) -> bool;
    /// SDL C binding `SDL_GetWindowMaximumSize`.
    #[link_name = "SDL_GetWindowMaximumSize"]
    pub fn GetWindowMaximumSize(window: *mut Window, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `SDL_SetWindowBordered`.
    #[link_name = "SDL_SetWindowBordered"]
    pub fn SetWindowBordered(window: *mut Window, bordered: bool) -> bool;
    /// SDL C binding `SDL_SetWindowResizable`.
    #[link_name = "SDL_SetWindowResizable"]
    pub fn SetWindowResizable(window: *mut Window, resizable: bool) -> bool;
    /// SDL C binding `SDL_SetWindowAlwaysOnTop`.
    #[link_name = "SDL_SetWindowAlwaysOnTop"]
    pub fn SetWindowAlwaysOnTop(window: *mut Window, on_top: bool) -> bool;
    /// SDL C binding `SDL_SetWindowFillDocument`.
    #[link_name = "SDL_SetWindowFillDocument"]
    pub fn SetWindowFillDocument(window: *mut Window, fill: bool) -> bool;
    /// SDL C binding `SDL_ShowWindow`.
    #[link_name = "SDL_ShowWindow"]
    pub fn ShowWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_HideWindow`.
    #[link_name = "SDL_HideWindow"]
    pub fn HideWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_RaiseWindow`.
    #[link_name = "SDL_RaiseWindow"]
    pub fn RaiseWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_MaximizeWindow`.
    #[link_name = "SDL_MaximizeWindow"]
    pub fn MaximizeWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_MinimizeWindow`.
    #[link_name = "SDL_MinimizeWindow"]
    pub fn MinimizeWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_RestoreWindow`.
    #[link_name = "SDL_RestoreWindow"]
    pub fn RestoreWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_SetWindowFullscreen`.
    #[link_name = "SDL_SetWindowFullscreen"]
    pub fn SetWindowFullscreen(window: *mut Window, fullscreen: bool) -> bool;
    /// SDL C binding `SDL_SyncWindow`.
    #[link_name = "SDL_SyncWindow"]
    pub fn SyncWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_WindowHasSurface`.
    #[link_name = "SDL_WindowHasSurface"]
    pub fn WindowHasSurface(window: *mut Window) -> bool;
    /// SDL C binding `SDL_GetWindowSurface`.
    #[link_name = "SDL_GetWindowSurface"]
    pub fn GetWindowSurface(window: *mut Window) -> *mut Surface;
    /// SDL C binding `SDL_SetWindowSurfaceVSync`.
    #[link_name = "SDL_SetWindowSurfaceVSync"]
    pub fn SetWindowSurfaceVSync(window: *mut Window, vsync: c_int) -> bool;
    /// SDL C binding `SDL_GetWindowSurfaceVSync`.
    #[link_name = "SDL_GetWindowSurfaceVSync"]
    pub fn GetWindowSurfaceVSync(window: *mut Window, vsync: *mut c_int) -> bool;
    /// SDL C binding `SDL_UpdateWindowSurface`.
    #[link_name = "SDL_UpdateWindowSurface"]
    pub fn UpdateWindowSurface(window: *mut Window) -> bool;
    /// SDL C binding `SDL_UpdateWindowSurfaceRects`.
    #[link_name = "SDL_UpdateWindowSurfaceRects"]
    pub fn UpdateWindowSurfaceRects(window: *mut Window, rects: *mut Rect, numrects: c_int)
        -> bool;
    /// SDL C binding `SDL_DestroyWindowSurface`.
    #[link_name = "SDL_DestroyWindowSurface"]
    pub fn DestroyWindowSurface(window: *mut Window) -> bool;
    /// SDL C binding `SDL_SetWindowKeyboardGrab`.
    #[link_name = "SDL_SetWindowKeyboardGrab"]
    pub fn SetWindowKeyboardGrab(window: *mut Window, grabbed: bool) -> bool;
    /// SDL C binding `SDL_SetWindowMouseGrab`.
    #[link_name = "SDL_SetWindowMouseGrab"]
    pub fn SetWindowMouseGrab(window: *mut Window, grabbed: bool) -> bool;
    /// SDL C binding `SDL_GetWindowKeyboardGrab`.
    #[link_name = "SDL_GetWindowKeyboardGrab"]
    pub fn GetWindowKeyboardGrab(window: *mut Window) -> bool;
    /// SDL C binding `SDL_GetWindowMouseGrab`.
    #[link_name = "SDL_GetWindowMouseGrab"]
    pub fn GetWindowMouseGrab(window: *mut Window) -> bool;
    /// SDL C binding `SDL_GetGrabbedWindow`.
    #[link_name = "SDL_GetGrabbedWindow"]
    pub fn GetGrabbedWindow() -> *mut Window;
    /// SDL C binding `SDL_SetWindowMouseRect`.
    #[link_name = "SDL_SetWindowMouseRect"]
    pub fn SetWindowMouseRect(window: *mut Window, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetWindowMouseRect`.
    #[link_name = "SDL_GetWindowMouseRect"]
    pub fn GetWindowMouseRect(window: *mut Window) -> *mut Rect;
    /// SDL C binding `SDL_SetWindowOpacity`.
    #[link_name = "SDL_SetWindowOpacity"]
    pub fn SetWindowOpacity(window: *mut Window, opacity: f32) -> bool;
    /// SDL C binding `SDL_GetWindowOpacity`.
    #[link_name = "SDL_GetWindowOpacity"]
    pub fn GetWindowOpacity(window: *mut Window) -> f32;
    /// SDL C binding `SDL_SetWindowParent`.
    #[link_name = "SDL_SetWindowParent"]
    pub fn SetWindowParent(window: *mut Window, parent: *mut Window) -> bool;
    /// SDL C binding `SDL_SetWindowModal`.
    #[link_name = "SDL_SetWindowModal"]
    pub fn SetWindowModal(window: *mut Window, modal: bool) -> bool;
    /// SDL C binding `SDL_SetWindowFocusable`.
    #[link_name = "SDL_SetWindowFocusable"]
    pub fn SetWindowFocusable(window: *mut Window, focusable: bool) -> bool;
    /// SDL C binding `SDL_ShowWindowSystemMenu`.
    #[link_name = "SDL_ShowWindowSystemMenu"]
    pub fn ShowWindowSystemMenu(window: *mut Window, x: c_int, y: c_int) -> bool;
    /// SDL C binding `SDL_SetWindowHitTest`.
    #[link_name = "SDL_SetWindowHitTest"]
    pub fn SetWindowHitTest(
        window: *mut Window,
        callback: HitTest,
        callback_data: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetWindowShape`.
    #[link_name = "SDL_SetWindowShape"]
    pub fn SetWindowShape(window: *mut Window, shape: *mut Surface) -> bool;
    /// SDL C binding `SDL_FlashWindow`.
    #[link_name = "SDL_FlashWindow"]
    pub fn FlashWindow(window: *mut Window, operation: FlashOperation) -> bool;
    /// SDL C binding `SDL_SetWindowProgressState`.
    #[link_name = "SDL_SetWindowProgressState"]
    pub fn SetWindowProgressState(window: *mut Window, state: ProgressState) -> bool;
    /// SDL C binding `SDL_GetWindowProgressState`.
    #[link_name = "SDL_GetWindowProgressState"]
    pub fn GetWindowProgressState(window: *mut Window) -> ProgressState;
    /// SDL C binding `SDL_SetWindowProgressValue`.
    #[link_name = "SDL_SetWindowProgressValue"]
    pub fn SetWindowProgressValue(window: *mut Window, value: f32) -> bool;
    /// SDL C binding `SDL_GetWindowProgressValue`.
    #[link_name = "SDL_GetWindowProgressValue"]
    pub fn GetWindowProgressValue(window: *mut Window) -> f32;
    /// SDL C binding `SDL_DestroyWindow`.
    #[link_name = "SDL_DestroyWindow"]
    pub fn DestroyWindow(window: *mut Window);
    /// SDL C binding `SDL_ScreenSaverEnabled`.
    #[link_name = "SDL_ScreenSaverEnabled"]
    pub fn ScreenSaverEnabled() -> bool;
    /// SDL C binding `SDL_EnableScreenSaver`.
    #[link_name = "SDL_EnableScreenSaver"]
    pub fn EnableScreenSaver() -> bool;
    /// SDL C binding `SDL_DisableScreenSaver`.
    #[link_name = "SDL_DisableScreenSaver"]
    pub fn DisableScreenSaver() -> bool;
    /// SDL C binding `SDL_GL_LoadLibrary`.
    #[link_name = "SDL_GL_LoadLibrary"]
    pub fn GL_LoadLibrary(path: *const c_char) -> bool;
    /// SDL C binding `SDL_GL_GetProcAddress`.
    #[link_name = "SDL_GL_GetProcAddress"]
    pub fn GL_GetProcAddress(procName: *const c_char) -> FunctionPointer;
    /// SDL C binding `SDL_EGL_GetProcAddress`.
    #[link_name = "SDL_EGL_GetProcAddress"]
    pub fn EGL_GetProcAddress(procName: *const c_char) -> FunctionPointer;
    /// SDL C binding `SDL_GL_UnloadLibrary`.
    #[link_name = "SDL_GL_UnloadLibrary"]
    pub fn GL_UnloadLibrary();
    /// SDL C binding `SDL_GL_ExtensionSupported`.
    #[link_name = "SDL_GL_ExtensionSupported"]
    pub fn GL_ExtensionSupported(extension: *const c_char) -> bool;
    /// SDL C binding `SDL_GL_ResetAttributes`.
    #[link_name = "SDL_GL_ResetAttributes"]
    pub fn GL_ResetAttributes();
    /// SDL C binding `SDL_GL_SetAttribute`.
    #[link_name = "SDL_GL_SetAttribute"]
    pub fn GL_SetAttribute(attr: GLAttr, value: c_int) -> bool;
    /// SDL C binding `SDL_GL_GetAttribute`.
    #[link_name = "SDL_GL_GetAttribute"]
    pub fn GL_GetAttribute(attr: GLAttr, value: *mut c_int) -> bool;
    /// SDL C binding `SDL_GL_CreateContext`.
    #[link_name = "SDL_GL_CreateContext"]
    pub fn GL_CreateContext(window: *mut Window) -> GLContext;
    /// SDL C binding `SDL_GL_MakeCurrent`.
    #[link_name = "SDL_GL_MakeCurrent"]
    pub fn GL_MakeCurrent(window: *mut Window, ctx: GLContext) -> bool;
    /// SDL C binding `SDL_GL_GetCurrentWindow`.
    #[link_name = "SDL_GL_GetCurrentWindow"]
    pub fn GL_GetCurrentWindow() -> *mut Window;
    /// SDL C binding `SDL_GL_GetCurrentContext`.
    #[link_name = "SDL_GL_GetCurrentContext"]
    pub fn GL_GetCurrentContext() -> GLContext;
    /// SDL C binding `SDL_EGL_GetCurrentDisplay`.
    #[link_name = "SDL_EGL_GetCurrentDisplay"]
    pub fn EGL_GetCurrentDisplay() -> EGLDisplay;
    /// SDL C binding `SDL_EGL_GetCurrentConfig`.
    #[link_name = "SDL_EGL_GetCurrentConfig"]
    pub fn EGL_GetCurrentConfig() -> EGLConfig;
    /// SDL C binding `SDL_EGL_GetWindowSurface`.
    #[link_name = "SDL_EGL_GetWindowSurface"]
    pub fn EGL_GetWindowSurface(window: *mut Window) -> EGLSurface;
    /// SDL C binding `SDL_EGL_SetAttributeCallbacks`.
    #[link_name = "SDL_EGL_SetAttributeCallbacks"]
    pub fn EGL_SetAttributeCallbacks(
        platformAttribCallback: EGLAttribArrayCallback,
        surfaceAttribCallback: EGLIntArrayCallback,
        contextAttribCallback: EGLIntArrayCallback,
        userdata: *mut c_void,
    );
    /// SDL C binding `SDL_GL_SetSwapInterval`.
    #[link_name = "SDL_GL_SetSwapInterval"]
    pub fn GL_SetSwapInterval(interval: c_int) -> bool;
    /// SDL C binding `SDL_GL_GetSwapInterval`.
    #[link_name = "SDL_GL_GetSwapInterval"]
    pub fn GL_GetSwapInterval(interval: *mut c_int) -> bool;
    /// SDL C binding `SDL_GL_SwapWindow`.
    #[link_name = "SDL_GL_SwapWindow"]
    pub fn GL_SwapWindow(window: *mut Window) -> bool;
    /// SDL C binding `SDL_GL_DestroyContext`.
    #[link_name = "SDL_GL_DestroyContext"]
    pub fn GL_DestroyContext(ctx: GLContext) -> bool;
}
