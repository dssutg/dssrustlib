#![allow(missing_docs)]
//! Safe clipboard access.

use crate::error::{get_error, Error};
use crate::VideoSubsystem;
use std::ffi::{CStr, CString};
use std::ptr;

/// Clipboard utility functions. Access with `VideoSubsystem::clipboard()`.
pub struct ClipboardUtil {
    _subsystem: VideoSubsystem,
}

impl VideoSubsystem {
    /// Returns clipboard utilities for this video subsystem.
    pub fn clipboard(&self) -> ClipboardUtil {
        return ClipboardUtil {
            _subsystem: self.clone(),
        };
    }
}

impl ClipboardUtil {
    /// Sets the clipboard text.
    #[doc(alias = "SDL_SetClipboardText")]
    pub fn set_clipboard_text(&self, text: &str) -> Result<(), Error> {
        let c_text = match CString::new(text) {
            Ok(value) => value,
            Err(_) => return Err(Error("clipboard text contains a nul byte".to_owned())),
        };
        let ok = unsafe { crate::sdl3_clipboard::SetClipboardText(c_text.as_ptr()) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Gets the clipboard text.
    #[doc(alias = "SDL_GetClipboardText")]
    pub fn clipboard_text(&self) -> Result<String, Error> {
        let buf = unsafe { crate::sdl3_clipboard::GetClipboardText() };
        if buf.is_null() {
            return Err(get_error());
        }
        let cstr = unsafe { CStr::from_ptr(buf as *const crate::c_char) };
        let text = cstr.to_string_lossy().into_owned();
        unsafe {
            crate::sdl3_stdinc::free(buf as *mut crate::c_void);
        }
        return Ok(text);
    }

    /// Returns true when clipboard text is available.
    #[doc(alias = "SDL_HasClipboardText")]
    pub fn has_clipboard_text(&self) -> bool {
        return unsafe { crate::sdl3_clipboard::HasClipboardText() };
    }

    /// Sets the primary selection text.
    #[doc(alias = "SDL_SetPrimarySelectionText")]
    pub fn set_primary_selection_text(&self, text: &str) -> Result<(), Error> {
        let c_text = match CString::new(text) {
            Ok(value) => value,
            Err(_) => {
                return Err(Error(
                    "primary selection text contains a nul byte".to_owned(),
                ))
            }
        };
        let ok = unsafe { crate::sdl3_clipboard::SetPrimarySelectionText(c_text.as_ptr()) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Gets the primary selection text.
    #[doc(alias = "SDL_GetPrimarySelectionText")]
    pub fn primary_selection_text(&self) -> Result<String, Error> {
        let buf = unsafe { crate::sdl3_clipboard::GetPrimarySelectionText() };
        if buf.is_null() {
            return Err(get_error());
        }
        let cstr = unsafe { CStr::from_ptr(buf as *const crate::c_char) };
        let text = cstr.to_string_lossy().into_owned();
        unsafe {
            crate::sdl3_stdinc::free(buf as *mut crate::c_void);
        }
        return Ok(text);
    }

    /// Returns true when primary selection text is available.
    #[doc(alias = "SDL_HasPrimarySelectionText")]
    pub fn has_primary_selection_text(&self) -> bool {
        return unsafe { crate::sdl3_clipboard::HasPrimarySelectionText() };
    }

    /// Clears clipboard data.
    #[doc(alias = "SDL_ClearClipboardData")]
    pub fn clear_clipboard_data(&self) -> Result<(), Error> {
        let ok = unsafe { crate::sdl3_clipboard::ClearClipboardData() };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Gets raw clipboard data for a MIME type.
    pub fn clipboard_data(&self, mime_type: &str) -> Result<Vec<u8>, Error> {
        let c_mime = match CString::new(mime_type) {
            Ok(value) => value,
            Err(_) => return Err(Error("mime type contains a nul byte".to_owned())),
        };
        let mut size = 0usize;
        let ptr = unsafe { crate::sdl3_clipboard::GetClipboardData(c_mime.as_ptr(), &mut size) };
        if ptr.is_null() {
            return Err(get_error());
        }
        let mut out = Vec::with_capacity(size);
        if size > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(ptr as *const u8, out.as_mut_ptr(), size);
            }
            unsafe {
                out.set_len(size);
            }
        }
        unsafe {
            crate::sdl3_stdinc::free(ptr);
        }
        return Ok(out);
    }

    /// Returns true when clipboard data is available for a MIME type.
    pub fn has_clipboard_data(&self, mime_type: &str) -> bool {
        let c_mime = match CString::new(mime_type) {
            Ok(value) => value,
            Err(_) => return false,
        };
        return unsafe { crate::sdl3_clipboard::HasClipboardData(c_mime.as_ptr()) };
    }

    /// Returns the available clipboard MIME types.
    pub fn clipboard_mime_types(&self) -> Vec<String> {
        let mut count = 0usize;
        let ptr = unsafe { crate::sdl3_clipboard::GetClipboardMimeTypes(&mut count) };
        let mut result = Vec::with_capacity(count);
        if ptr.is_null() {
            return result;
        }
        let mut index = 0usize;
        while index < count {
            let entry = unsafe { *ptr.add(index) };
            if !entry.is_null() {
                let cstr = unsafe { CStr::from_ptr(entry as *const crate::c_char) };
                result.push(cstr.to_string_lossy().into_owned());
                unsafe {
                    crate::sdl3_stdinc::free(entry as *mut crate::c_void);
                }
            }
            index += 1;
        }
        unsafe {
            crate::sdl3_stdinc::free(ptr as *mut crate::c_void);
        }
        let _ = ptr::null::<u8>();
        return result;
    }
}
