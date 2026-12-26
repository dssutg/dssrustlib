use crate::*;

/// Callback type `ClipboardDataCallback`.
pub type ClipboardDataCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        mime_type: *const c_char,
        size: *mut usize,
    ) -> *mut c_void,
>;

/// Callback type `ClipboardCleanupCallback`.
pub type ClipboardCleanupCallback = Option<unsafe extern "C" fn(userdata: *mut c_void)>;

unsafe extern "C" {
    /// SDL C binding `SDL_SetClipboardText`.
    #[link_name = "SDL_SetClipboardText"]
    pub fn SetClipboardText(text: *const c_char) -> bool;
    /// SDL C binding `SDL_GetClipboardText`.
    #[link_name = "SDL_GetClipboardText"]
    pub fn GetClipboardText() -> *mut u8;
    /// SDL C binding `SDL_HasClipboardText`.
    #[link_name = "SDL_HasClipboardText"]
    pub fn HasClipboardText() -> bool;
    /// SDL C binding `SDL_SetPrimarySelectionText`.
    #[link_name = "SDL_SetPrimarySelectionText"]
    pub fn SetPrimarySelectionText(text: *const c_char) -> bool;
    /// SDL C binding `SDL_GetPrimarySelectionText`.
    #[link_name = "SDL_GetPrimarySelectionText"]
    pub fn GetPrimarySelectionText() -> *mut u8;
    /// SDL C binding `SDL_HasPrimarySelectionText`.
    #[link_name = "SDL_HasPrimarySelectionText"]
    pub fn HasPrimarySelectionText() -> bool;
    /// SDL C binding `SDL_SetClipboardData`.
    #[link_name = "SDL_SetClipboardData"]
    pub fn SetClipboardData(
        callback: ClipboardDataCallback,
        cleanup: ClipboardCleanupCallback,
        userdata: *mut c_void,
        mime_types: *mut *const c_char,
        num_mime_types: usize,
    ) -> bool;
    /// SDL C binding `SDL_ClearClipboardData`.
    #[link_name = "SDL_ClearClipboardData"]
    pub fn ClearClipboardData() -> bool;
    /// SDL C binding `SDL_GetClipboardData`.
    #[link_name = "SDL_GetClipboardData"]
    pub fn GetClipboardData(mime_type: *const c_char, size: *mut usize) -> *mut c_void;
    /// SDL C binding `SDL_HasClipboardData`.
    #[link_name = "SDL_HasClipboardData"]
    pub fn HasClipboardData(mime_type: *const c_char) -> bool;
    /// SDL C binding `SDL_GetClipboardMimeTypes`.
    #[link_name = "SDL_GetClipboardMimeTypes"]
    pub fn GetClipboardMimeTypes(num_mime_types: *mut usize) -> *mut *mut u8;
}
