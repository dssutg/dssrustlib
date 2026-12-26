//! Minimal Windows types referenced by the SDL3 system bindings.

/// Windows `DWORD` (unsigned 32-bit integer).
pub type DWORD = u32;

/// Windows `LONG` (signed 32-bit integer in the Win32 API).
pub type LONG = i32;

/// Windows `UINT` (unsigned 32-bit integer).
pub type UINT = u32;

/// Windows `WPARAM` (unsigned pointer-sized integer).
pub type WPARAM = usize;

/// Windows `LPARAM` (signed pointer-sized integer).
pub type LPARAM = isize;

/// Windows `POINT` structure.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct POINT {
    /// Horizontal coordinate.
    pub x: LONG,
    /// Vertical coordinate.
    pub y: LONG,
}

/// Windows `HWND` opaque handle.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct HWND(pub *mut core::ffi::c_void);

/// Windows `MSG` message structure used by the SDL Windows message hook.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSG {
    /// Window handle receiving the message.
    pub hwnd: HWND,
    /// Message identifier.
    pub message: UINT,
    /// Additional message word parameter.
    pub wParam: WPARAM,
    /// Additional message long parameter.
    pub lParam: LPARAM,
    /// Message time in milliseconds.
    pub time: DWORD,
    /// Cursor position in screen coordinates.
    pub pt: POINT,
}
