#![allow(missing_docs)]
//! Safe mouse, cursor and button types.

use crate::error::{get_error, Error};
use crate::surface::SurfaceRef;
use crate::video::Window;

/// A mouse button.
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum MouseButton {
    Unknown = 0,
    Left = 1,
    Middle = 2,
    Right = 3,
    X1 = 4,
    X2 = 5,
}

impl MouseButton {
    /// Converts a raw SDL button code into a mouse button.
    pub fn from_ll(button: u8) -> MouseButton {
        return match button {
            1 => MouseButton::Left,
            2 => MouseButton::Middle,
            3 => MouseButton::Right,
            4 => MouseButton::X1,
            5 => MouseButton::X2,
            _ => MouseButton::Unknown,
        };
    }

    /// Returns the raw SDL button code.
    pub fn to_ll(self) -> u8 {
        return self as u8;
    }
}

impl From<u8> for MouseButton {
    fn from(value: u8) -> MouseButton {
        return MouseButton::from_ll(value);
    }
}

impl From<MouseButton> for u8 {
    fn from(value: MouseButton) -> u8 {
        return value.to_ll();
    }
}

/// The direction of a mouse wheel scroll event.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum MouseWheelDirection {
    Normal,
    Flipped,
    Unknown(u32),
}

impl MouseWheelDirection {
    /// Converts a raw direction value.
    pub fn from_ll(direction: u32) -> MouseWheelDirection {
        return match direction {
            0 => MouseWheelDirection::Normal,
            1 => MouseWheelDirection::Flipped,
            _ => MouseWheelDirection::Unknown(direction),
        };
    }

    /// Returns the raw direction value.
    pub fn to_ll(self) -> u32 {
        return match self {
            MouseWheelDirection::Normal => 0,
            MouseWheelDirection::Flipped => 1,
            MouseWheelDirection::Unknown(direction) => direction,
        };
    }
}

impl From<crate::sdl3_mouse::MouseWheelDirection> for MouseWheelDirection {
    fn from(value: crate::sdl3_mouse::MouseWheelDirection) -> MouseWheelDirection {
        return match value {
            crate::sdl3_mouse::MouseWheelDirection::NORMAL => MouseWheelDirection::Normal,
            crate::sdl3_mouse::MouseWheelDirection::FLIPPED => MouseWheelDirection::Flipped,
        };
    }
}

impl From<MouseWheelDirection> for crate::sdl3_mouse::MouseWheelDirection {
    fn from(value: MouseWheelDirection) -> crate::sdl3_mouse::MouseWheelDirection {
        return match value {
            MouseWheelDirection::Normal => crate::sdl3_mouse::MouseWheelDirection::NORMAL,
            MouseWheelDirection::Flipped => crate::sdl3_mouse::MouseWheelDirection::FLIPPED,
            MouseWheelDirection::Unknown(_) => crate::sdl3_mouse::MouseWheelDirection::NORMAL,
        };
    }
}

/// A standard system cursor shape.
#[repr(u32)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum SystemCursor {
    Arrow,
    IBeam,
    Wait,
    Crosshair,
    WaitArrow,
    SizeNWSE,
    SizeNESW,
    SizeWE,
    SizeNS,
    SizeAll,
    No,
    Hand,
}

impl SystemCursor {
    /// Converts the system cursor into its raw SDL enum value.
    pub fn to_ll(self) -> crate::sdl3_mouse::SystemCursor {
        return match self {
            SystemCursor::Arrow => crate::sdl3_mouse::SystemCursor::DEFAULT,
            SystemCursor::IBeam => crate::sdl3_mouse::SystemCursor::TEXT,
            SystemCursor::Wait => crate::sdl3_mouse::SystemCursor::WAIT,
            SystemCursor::Crosshair => crate::sdl3_mouse::SystemCursor::CROSSHAIR,
            SystemCursor::WaitArrow => crate::sdl3_mouse::SystemCursor::PROGRESS,
            SystemCursor::SizeNWSE => crate::sdl3_mouse::SystemCursor::NWSE_RESIZE,
            SystemCursor::SizeNESW => crate::sdl3_mouse::SystemCursor::NESW_RESIZE,
            SystemCursor::SizeWE => crate::sdl3_mouse::SystemCursor::EW_RESIZE,
            SystemCursor::SizeNS => crate::sdl3_mouse::SystemCursor::NS_RESIZE,
            SystemCursor::SizeAll => crate::sdl3_mouse::SystemCursor::MOVE,
            SystemCursor::No => crate::sdl3_mouse::SystemCursor::NOT_ALLOWED,
            SystemCursor::Hand => crate::sdl3_mouse::SystemCursor::POINTER,
        };
    }

    /// Converts a raw SDL system cursor value.
    pub fn from_ll(raw: crate::sdl3_mouse::SystemCursor) -> SystemCursor {
        return match raw {
            crate::sdl3_mouse::SystemCursor::DEFAULT => SystemCursor::Arrow,
            crate::sdl3_mouse::SystemCursor::TEXT => SystemCursor::IBeam,
            crate::sdl3_mouse::SystemCursor::WAIT => SystemCursor::Wait,
            crate::sdl3_mouse::SystemCursor::CROSSHAIR => SystemCursor::Crosshair,
            crate::sdl3_mouse::SystemCursor::PROGRESS => SystemCursor::WaitArrow,
            crate::sdl3_mouse::SystemCursor::NWSE_RESIZE => SystemCursor::SizeNWSE,
            crate::sdl3_mouse::SystemCursor::NESW_RESIZE => SystemCursor::SizeNESW,
            crate::sdl3_mouse::SystemCursor::EW_RESIZE => SystemCursor::SizeWE,
            crate::sdl3_mouse::SystemCursor::NS_RESIZE => SystemCursor::SizeNS,
            crate::sdl3_mouse::SystemCursor::MOVE => SystemCursor::SizeAll,
            crate::sdl3_mouse::SystemCursor::NOT_ALLOWED => SystemCursor::No,
            crate::sdl3_mouse::SystemCursor::POINTER => SystemCursor::Hand,
            crate::sdl3_mouse::SystemCursor::NW_RESIZE => SystemCursor::SizeNWSE,
            crate::sdl3_mouse::SystemCursor::N_RESIZE => SystemCursor::SizeNS,
            crate::sdl3_mouse::SystemCursor::NE_RESIZE => SystemCursor::SizeNESW,
            crate::sdl3_mouse::SystemCursor::E_RESIZE => SystemCursor::SizeWE,
            crate::sdl3_mouse::SystemCursor::SE_RESIZE => SystemCursor::SizeNWSE,
            crate::sdl3_mouse::SystemCursor::S_RESIZE => SystemCursor::SizeNS,
            crate::sdl3_mouse::SystemCursor::SW_RESIZE => SystemCursor::SizeNESW,
            crate::sdl3_mouse::SystemCursor::W_RESIZE => SystemCursor::SizeWE,
        };
    }
}

impl From<SystemCursor> for crate::sdl3_mouse::SystemCursor {
    fn from(value: SystemCursor) -> crate::sdl3_mouse::SystemCursor {
        return value.to_ll();
    }
}

impl From<crate::sdl3_mouse::SystemCursor> for SystemCursor {
    fn from(value: crate::sdl3_mouse::SystemCursor) -> SystemCursor {
        return SystemCursor::from_ll(value);
    }
}

/// An owned SDL cursor.
pub struct Cursor {
    raw: *mut crate::sdl3_mouse::Cursor,
}

impl Drop for Cursor {
    #[doc(alias = "SDL_DestroyCursor")]
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                crate::sdl3_mouse::DestroyCursor(self.raw);
            }
        }
        return;
    }
}

impl Cursor {
    /// Returns the raw SDL cursor pointer.
    pub fn raw(&self) -> *mut crate::sdl3_mouse::Cursor {
        return self.raw;
    }

    /// Wraps an existing raw cursor pointer.
    ///
    /// # Safety
    /// `raw` must be a valid owned SDL cursor pointer.
    pub unsafe fn from_raw(raw: *mut crate::sdl3_mouse::Cursor) -> Cursor {
        return Cursor { raw };
    }

    /// Creates a cursor from bitmap data and mask.
    #[doc(alias = "SDL_CreateCursor")]
    pub fn new(
        data: &[u8],
        mask: &[u8],
        width: i32,
        height: i32,
        hot_x: i32,
        hot_y: i32,
    ) -> Result<Cursor, Error> {
        let raw = unsafe {
            crate::sdl3_mouse::CreateCursor(
                data.as_ptr() as *mut u8,
                mask.as_ptr() as *mut u8,
                width,
                height,
                hot_x,
                hot_y,
            )
        };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Cursor { raw });
    }

    /// Creates a color cursor from a surface.
    #[doc(alias = "SDL_CreateColorCursor")]
    pub fn from_surface<S: AsRef<SurfaceRef>>(
        surface: S,
        hot_x: i32,
        hot_y: i32,
    ) -> Result<Cursor, Error> {
        let raw =
            unsafe { crate::sdl3_mouse::CreateColorCursor(surface.as_ref().raw(), hot_x, hot_y) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Cursor { raw });
    }

    /// Creates a cursor for a standard system cursor shape.
    #[doc(alias = "SDL_CreateSystemCursor")]
    pub fn from_system(cursor: SystemCursor) -> Result<Cursor, Error> {
        let raw = unsafe { crate::sdl3_mouse::CreateSystemCursor(cursor.to_ll()) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Cursor { raw });
    }

    /// Sets this cursor as the active cursor.
    #[doc(alias = "SDL_SetCursor")]
    pub fn set(&self) {
        unsafe {
            crate::sdl3_mouse::SetCursor(self.raw);
        }
        return;
    }
}

/// A snapshot of mouse position and button state.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct MouseState {
    mouse_state: u32,
    x: f32,
    y: f32,
}

impl MouseState {
    /// Reads the current mouse state. Requires an event pump.
    #[doc(alias = "SDL_GetMouseState")]
    pub fn new(_e: &crate::EventPump) -> MouseState {
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let raw = unsafe { crate::sdl3_mouse::GetMouseState(&mut x, &mut y) };
        return MouseState {
            mouse_state: raw.0,
            x,
            y,
        };
    }

    /// Builds a mouse state from a raw button mask.
    pub fn from_sdl_state(state: u32) -> MouseState {
        return MouseState {
            mouse_state: state,
            x: 0.0,
            y: 0.0,
        };
    }

    /// Returns the raw button mask.
    pub fn to_sdl_state(&self) -> u32 {
        return self.mouse_state;
    }

    fn button_mask(button: i32) -> u32 {
        return 1u32.wrapping_shl((button - 1) as u32);
    }

    /// Returns true if the left button is pressed.
    pub fn left(&self) -> bool {
        return (self.mouse_state & MouseState::button_mask(1)) != 0;
    }

    /// Returns true if the middle button is pressed.
    pub fn middle(&self) -> bool {
        return (self.mouse_state & MouseState::button_mask(2)) != 0;
    }

    /// Returns true if the right button is pressed.
    pub fn right(&self) -> bool {
        return (self.mouse_state & MouseState::button_mask(3)) != 0;
    }

    /// Returns true if the X1 button is pressed.
    pub fn x1(&self) -> bool {
        return (self.mouse_state & MouseState::button_mask(4)) != 0;
    }

    /// Returns true if the X2 button is pressed.
    pub fn x2(&self) -> bool {
        return (self.mouse_state & MouseState::button_mask(5)) != 0;
    }

    /// Returns the x coordinate.
    pub fn x(&self) -> f32 {
        return self.x;
    }

    /// Returns the y coordinate.
    pub fn y(&self) -> f32 {
        return self.y;
    }

    /// Returns true if the given button is pressed.
    pub fn is_mouse_button_pressed(&self, mouse_button: MouseButton) -> bool {
        let code = mouse_button as i32;
        if code <= 0 {
            return false;
        }
        return (self.mouse_state & MouseState::button_mask(code)) != 0;
    }
}

/// Relative mouse motion state.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct RelativeMouseState {
    mouse_state: u32,
    x: f32,
    y: f32,
}

impl RelativeMouseState {
    /// Reads the relative mouse state. Requires an event pump.
    #[doc(alias = "SDL_GetRelativeMouseState")]
    pub fn new(_e: &crate::EventPump) -> RelativeMouseState {
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let raw = unsafe { crate::sdl3_mouse::GetRelativeMouseState(&mut x, &mut y) };
        return RelativeMouseState {
            mouse_state: raw.0,
            x,
            y,
        };
    }

    pub fn from_sdl_state(state: u32) -> RelativeMouseState {
        return RelativeMouseState {
            mouse_state: state,
            x: 0.0,
            y: 0.0,
        };
    }

    pub fn to_sdl_state(&self) -> u32 {
        return self.mouse_state;
    }

    pub fn x(&self) -> f32 {
        return self.x;
    }

    pub fn y(&self) -> f32 {
        return self.y;
    }
}

/// Mouse utility functions. Access with `Sdl::mouse()`.
pub struct MouseUtil {
    _sdldrop: crate::SdlDrop,
}

impl MouseUtil {
    pub(crate) fn new(sdldrop: crate::SdlDrop) -> MouseUtil {
        return MouseUtil { _sdldrop: sdldrop };
    }

    /// Gets the id of the window which currently has mouse focus.
    #[doc(alias = "SDL_GetMouseFocus")]
    pub fn focused_window_id(&self) -> Option<u32> {
        let raw = unsafe { crate::sdl3_mouse::GetMouseFocus() };
        if raw.is_null() {
            return None;
        }
        let id = unsafe { crate::sdl3_video::GetWindowID(raw) };
        return Some(id.0);
    }

    /// Moves the mouse cursor to a position within a window.
    #[doc(alias = "SDL_WarpMouseInWindow")]
    pub fn warp_mouse_in_window(&self, window: &Window, x: f32, y: f32) {
        unsafe {
            crate::sdl3_mouse::WarpMouseInWindow(window.raw(), x, y);
        }
        return;
    }

    /// Enables or disables relative mouse mode for a window.
    #[doc(alias = "SDL_SetWindowRelativeMouseMode")]
    pub fn set_relative_mouse_mode(&self, window: &Window, on: bool) {
        unsafe {
            crate::sdl3_mouse::SetWindowRelativeMouseMode(window.raw(), on);
        }
        return;
    }

    /// Returns true when relative mouse mode is active for a window.
    #[doc(alias = "SDL_GetWindowRelativeMouseMode")]
    pub fn relative_mouse_mode(&self, window: &Window) -> bool {
        return unsafe { crate::sdl3_mouse::GetWindowRelativeMouseMode(window.raw()) };
    }

    /// Returns true if the cursor is currently visible.
    #[doc(alias = "SDL_CursorVisible")]
    pub fn is_cursor_showing(&self) -> bool {
        return unsafe { crate::sdl3_mouse::CursorVisible() };
    }

    /// Shows or hides the mouse cursor.
    #[doc(alias = "SDL_ShowCursor")]
    pub fn show_cursor(&self, show: bool) {
        unsafe {
            if show {
                crate::sdl3_mouse::ShowCursor();
            } else {
                crate::sdl3_mouse::HideCursor();
            }
        }
        return;
    }

    /// Enables or disables mouse capture.
    #[doc(alias = "SDL_CaptureMouse")]
    pub fn capture(&self, enable: bool) {
        unsafe {
            crate::sdl3_mouse::CaptureMouse(enable);
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_and_wheel_conversions() {
        assert_eq!(MouseButton::from_ll(1), MouseButton::Left, "left button");
        assert_eq!(MouseButton::from_ll(3), MouseButton::Right, "right button");
        assert_eq!(
            MouseButton::from_ll(99),
            MouseButton::Unknown,
            "unknown button"
        );
        assert_eq!(MouseButton::X2.to_ll(), 5, "x2 raw code");
        assert_eq!(
            MouseWheelDirection::from_ll(1),
            MouseWheelDirection::Flipped,
            "flipped wheel"
        );
        assert_eq!(MouseWheelDirection::Unknown(9).to_ll(), 9, "unknown wheel");
    }

    #[test]
    fn system_cursor_mapping() {
        assert_eq!(
            SystemCursor::Arrow.to_ll(),
            crate::sdl3_mouse::SystemCursor::DEFAULT,
            "arrow cursor"
        );
        assert_eq!(
            SystemCursor::IBeam.to_ll(),
            crate::sdl3_mouse::SystemCursor::TEXT,
            "ibeam cursor"
        );
        assert_eq!(
            SystemCursor::Hand.to_ll(),
            crate::sdl3_mouse::SystemCursor::POINTER,
            "hand cursor"
        );
    }

    #[test]
    fn mouse_state_buttons() {
        let state = MouseState::from_sdl_state(0b0000_0011);
        assert!(state.left(), "left pressed");
        assert!(state.middle(), "middle pressed");
        assert!(!state.right(), "right released");
        assert!(
            state.is_mouse_button_pressed(MouseButton::Left),
            "button query"
        );
    }
}
