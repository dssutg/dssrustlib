use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct MouseID(pub u32);

/// SDL struct `Cursor`.
#[repr(C)]
pub struct Cursor {
    _private: [u8; 0],
}

/// SDL enum `SystemCursor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SystemCursor {
    /// Enumerator `DEFAULT`.
    DEFAULT = 0,
    /// Default cursor. Usually an arrow.
    TEXT = 1,
    /// Text selection. Usually an I-beam.
    WAIT = 2,
    /// Wait. Usually an hourglass or watch or spinning ball.
    CROSSHAIR = 3,
    /// Crosshair.
    PROGRESS = 4,
    /// Program is busy but still interactive. Usually it's WAIT with an arrow.
    NWSE_RESIZE = 5,
    /// Double arrow pointing northwest and southeast.
    NESW_RESIZE = 6,
    /// Double arrow pointing northeast and southwest.
    EW_RESIZE = 7,
    /// Double arrow pointing west and east.
    NS_RESIZE = 8,
    /// Double arrow pointing north and south.
    MOVE = 9,
    /// Four pointed arrow pointing north, south, east, and west.
    NOT_ALLOWED = 10,
    /// Not permitted. Usually a slashed circle or crossbones.
    POINTER = 11,
    /// Pointer that indicates a link. Usually a pointing hand.
    NW_RESIZE = 12,
    /// Window resize top-left. This may be a single arrow or a double arrow like NWSE_RESIZE.
    N_RESIZE = 13,
    /// Window resize top. May be NS_RESIZE.
    NE_RESIZE = 14,
    /// Window resize top-right. May be NESW_RESIZE.
    E_RESIZE = 15,
    /// Window resize right. May be EW_RESIZE.
    SE_RESIZE = 16,
    /// Window resize bottom-right. May be NWSE_RESIZE.
    S_RESIZE = 17,
    /// Window resize bottom. May be NS_RESIZE.
    SW_RESIZE = 18,
    /// Window resize bottom-left. May be NESW_RESIZE.
    W_RESIZE = 19,
}

/// SDL enum `MouseWheelDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MouseWheelDirection {
    /// Enumerator `NORMAL`.
    NORMAL = 0,
    /// The scroll direction is normal
    FLIPPED = 1,
}

/// SDL struct `CursorFrameInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorFrameInfo {
    /// Field `surface`.
    pub surface: *mut Surface,
    /// Field `duration`.
    pub duration: u32,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MouseButtonFlags(pub u32);
impl MouseButtonFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for MouseButtonFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for MouseButtonFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for MouseButtonFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for MouseButtonFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for MouseButtonFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for MouseButtonFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for MouseButtonFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `MouseButtonFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MouseButtonFlag {
    /// Enumerator `LEFT`.
    LEFT = 0,
    /// Enumerator `MIDDLE`.
    MIDDLE = 1,
    /// Enumerator `RIGHT`.
    RIGHT = 2,
    /// Enumerator `X1`.
    X1 = 3,
    /// Enumerator `X2`.
    X2 = 4,
}

/// SDL constant `BUTTON_LEFT`.
pub const BUTTON_LEFT: u8 = 1;

/// SDL constant `BUTTON_MIDDLE`.
pub const BUTTON_MIDDLE: u8 = 2;

/// SDL constant `BUTTON_RIGHT`.
pub const BUTTON_RIGHT: u8 = 3;

/// SDL constant `BUTTON_X1`.
pub const BUTTON_X1: u8 = 4;

/// SDL constant `BUTTON_X2`.
pub const BUTTON_X2: u8 = 5;

/// SDL constant `BUTTON_LMASK`.
pub const BUTTON_LMASK: MouseButtonFlags = MouseButtonFlags(1);

/// SDL constant `BUTTON_MMASK`.
pub const BUTTON_MMASK: MouseButtonFlags = MouseButtonFlags(2);

/// SDL constant `BUTTON_RMASK`.
pub const BUTTON_RMASK: MouseButtonFlags = MouseButtonFlags(4);

/// SDL constant `BUTTON_X1MASK`.
pub const BUTTON_X1MASK: MouseButtonFlags = MouseButtonFlags(8);

/// SDL constant `BUTTON_X2MASK`.
pub const BUTTON_X2MASK: MouseButtonFlags = MouseButtonFlags(16);

/// Callback type `MouseMotionTransformCallback`.
pub type MouseMotionTransformCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        timestamp: u64,
        window: *mut Window,
        mouseID: MouseID,
        x: *mut f32,
        y: *mut f32,
    ),
>;

unsafe extern "C" {
    /// SDL C binding `SDL_HasMouse`.
    #[link_name = "SDL_HasMouse"]
    pub fn HasMouse() -> bool;
    /// SDL C binding `SDL_GetMice`.
    #[link_name = "SDL_GetMice"]
    pub fn GetMice(count: *mut c_int) -> *mut MouseID;
    /// SDL C binding `SDL_GetMouseNameForID`.
    #[link_name = "SDL_GetMouseNameForID"]
    pub fn GetMouseNameForID(instance_id: MouseID) -> *const c_char;
    /// SDL C binding `SDL_GetMouseFocus`.
    #[link_name = "SDL_GetMouseFocus"]
    pub fn GetMouseFocus() -> *mut Window;
    /// SDL C binding `SDL_GetMouseState`.
    #[link_name = "SDL_GetMouseState"]
    pub fn GetMouseState(x: *mut f32, y: *mut f32) -> MouseButtonFlags;
    /// SDL C binding `SDL_GetGlobalMouseState`.
    #[link_name = "SDL_GetGlobalMouseState"]
    pub fn GetGlobalMouseState(x: *mut f32, y: *mut f32) -> MouseButtonFlags;
    /// SDL C binding `SDL_GetRelativeMouseState`.
    #[link_name = "SDL_GetRelativeMouseState"]
    pub fn GetRelativeMouseState(x: *mut f32, y: *mut f32) -> MouseButtonFlags;
    /// SDL C binding `SDL_WarpMouseInWindow`.
    #[link_name = "SDL_WarpMouseInWindow"]
    pub fn WarpMouseInWindow(window: *mut Window, x: f32, y: f32);
    /// SDL C binding `SDL_WarpMouseGlobal`.
    #[link_name = "SDL_WarpMouseGlobal"]
    pub fn WarpMouseGlobal(x: f32, y: f32) -> bool;
    /// SDL C binding `SDL_SetRelativeMouseTransform`.
    #[link_name = "SDL_SetRelativeMouseTransform"]
    pub fn SetRelativeMouseTransform(
        callback: MouseMotionTransformCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetWindowRelativeMouseMode`.
    #[link_name = "SDL_SetWindowRelativeMouseMode"]
    pub fn SetWindowRelativeMouseMode(window: *mut Window, enabled: bool) -> bool;
    /// SDL C binding `SDL_GetWindowRelativeMouseMode`.
    #[link_name = "SDL_GetWindowRelativeMouseMode"]
    pub fn GetWindowRelativeMouseMode(window: *mut Window) -> bool;
    /// SDL C binding `SDL_CaptureMouse`.
    #[link_name = "SDL_CaptureMouse"]
    pub fn CaptureMouse(enabled: bool) -> bool;
    /// SDL C binding `SDL_CreateCursor`.
    #[link_name = "SDL_CreateCursor"]
    pub fn CreateCursor(
        data: *mut u8,
        mask: *mut u8,
        w: c_int,
        h: c_int,
        hot_x: c_int,
        hot_y: c_int,
    ) -> *mut Cursor;
    /// SDL C binding `SDL_CreateColorCursor`.
    #[link_name = "SDL_CreateColorCursor"]
    pub fn CreateColorCursor(surface: *mut Surface, hot_x: c_int, hot_y: c_int) -> *mut Cursor;
    /// SDL C binding `SDL_CreateAnimatedCursor`.
    #[link_name = "SDL_CreateAnimatedCursor"]
    pub fn CreateAnimatedCursor(
        frames: *mut CursorFrameInfo,
        frame_count: c_int,
        hot_x: c_int,
        hot_y: c_int,
    ) -> *mut Cursor;
    /// SDL C binding `SDL_CreateSystemCursor`.
    #[link_name = "SDL_CreateSystemCursor"]
    pub fn CreateSystemCursor(id: SystemCursor) -> *mut Cursor;
    /// SDL C binding `SDL_SetCursor`.
    #[link_name = "SDL_SetCursor"]
    pub fn SetCursor(cursor: *mut Cursor) -> bool;
    /// SDL C binding `SDL_GetCursor`.
    #[link_name = "SDL_GetCursor"]
    pub fn GetCursor() -> *mut Cursor;
    /// SDL C binding `SDL_GetDefaultCursor`.
    #[link_name = "SDL_GetDefaultCursor"]
    pub fn GetDefaultCursor() -> *mut Cursor;
    /// SDL C binding `SDL_DestroyCursor`.
    #[link_name = "SDL_DestroyCursor"]
    pub fn DestroyCursor(cursor: *mut Cursor);
    /// SDL C binding `SDL_ShowCursor`.
    #[link_name = "SDL_ShowCursor"]
    pub fn ShowCursor() -> bool;
    /// SDL C binding `SDL_HideCursor`.
    #[link_name = "SDL_HideCursor"]
    pub fn HideCursor() -> bool;
    /// SDL C binding `SDL_CursorVisible`.
    #[link_name = "SDL_CursorVisible"]
    pub fn CursorVisible() -> bool;
}
