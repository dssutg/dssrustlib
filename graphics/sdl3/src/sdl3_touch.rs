use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct TouchID(pub u64);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct FingerID(pub u64);

/// SDL enum `TouchDeviceType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TouchDeviceType {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `DIRECT`.
    DIRECT = 0,
    /// touch screen with window-relative coordinates
    INDIRECT_ABSOLUTE = 1,
    /// trackpad with absolute device coordinates
    INDIRECT_RELATIVE = 2,
}

/// SDL struct `Finger`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finger {
    /// the finger ID
    pub id: FingerID,
    /// the x-axis location of the touch event, normalized (0...1)
    pub x: f32,
    /// the y-axis location of the touch event, normalized (0...1)
    pub y: f32,
    /// the quantity of pressure applied, normalized (0...1)
    pub pressure: f32,
}

/// SDL constant `TOUCH_MOUSEID`.
pub const TOUCH_MOUSEID: MouseID = MouseID(4294967295);

/// SDL constant `MOUSE_TOUCHID`.
pub const MOUSE_TOUCHID: TouchID = TouchID(18446744073709551615);

unsafe extern "C" {
    /// SDL C binding `SDL_GetTouchDevices`.
    #[link_name = "SDL_GetTouchDevices"]
    pub fn GetTouchDevices(count: *mut c_int) -> *mut TouchID;
    /// SDL C binding `SDL_GetTouchDeviceName`.
    #[link_name = "SDL_GetTouchDeviceName"]
    pub fn GetTouchDeviceName(touchID: TouchID) -> *const c_char;
    /// SDL C binding `SDL_GetTouchDeviceType`.
    #[link_name = "SDL_GetTouchDeviceType"]
    pub fn GetTouchDeviceType(touchID: TouchID) -> TouchDeviceType;
    /// SDL C binding `SDL_GetTouchFingers`.
    #[link_name = "SDL_GetTouchFingers"]
    pub fn GetTouchFingers(touchID: TouchID, count: *mut c_int) -> *mut *mut Finger;
}
