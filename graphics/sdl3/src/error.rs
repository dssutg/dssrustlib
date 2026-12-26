#![allow(missing_docs)]
//! Safe SDL3 error handling helpers.

use std::error;
use std::ffi::{CStr, CString, NulError};
use std::fmt;

/// An SDL error message.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.write_str(&self.0);
    }
}

impl error::Error for Error {
    fn description(&self) -> &str {
        return &self.0;
    }
}

impl Error {
    /// Returns true when SDL did not provide an error message.
    pub fn is_empty(&self) -> bool {
        return self.0.is_empty();
    }

    /// Builds an error message from a string slice.
    pub fn new(message: &str) -> Error {
        return Error(message.to_owned());
    }
}

/// Reads the current SDL error string.
#[doc(alias = "SDL_GetError")]
pub fn get_error() -> Error {
    let ptr = unsafe { crate::sdl3_error::GetError() };
    if ptr.is_null() {
        return Error(String::new());
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    return Error(cstr.to_string_lossy().into_owned());
}

/// Sets the current SDL error string.
#[doc(alias = "SDL_SetError")]
pub fn set_error(err: &str) -> Result<(), NulError> {
    let c_string = match CString::new(err) {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    unsafe {
        crate::sdl3_error::SetError(
            c"%s".as_ptr() as *const crate::c_char,
            c_string.as_ptr() as *const crate::c_char,
        );
    }
    return Ok(());
}

/// Clears the current SDL error string.
#[doc(alias = "SDL_ClearError")]
pub fn clear_error() {
    unsafe {
        crate::sdl3_error::ClearError();
    }
    return;
}
