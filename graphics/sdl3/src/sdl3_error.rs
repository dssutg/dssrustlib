use crate::*;

/// Reports that an operation is unsupported.
pub fn Unsupported() -> bool {
    return unsafe { SetError(c"That operation is not supported".as_ptr()) };
}
/// Reports that `param` is an invalid parameter.
/// # Safety `param` must be a valid NUL-terminated C string.
pub unsafe fn InvalidParamError(param: *const c_char) -> bool {
    return unsafe { SetError(c"Parameter '%s' is invalid".as_ptr(), param) };
}

unsafe extern "C" {
    /// SDL C binding `SDL_SetError`.
    #[link_name = "SDL_SetError"]
    pub fn SetError(fmt: *const c_char, ...) -> bool;
    /// SDL C binding `SDL_SetErrorV`.
    #[link_name = "SDL_SetErrorV"]
    pub fn SetErrorV(fmt: *const c_char, ap: *mut c_void) -> bool;
    /// SDL C binding `SDL_OutOfMemory`.
    #[link_name = "SDL_OutOfMemory"]
    pub fn OutOfMemory() -> bool;
    /// SDL C binding `SDL_GetError`.
    #[link_name = "SDL_GetError"]
    pub fn GetError() -> *const c_char;
    /// SDL C binding `SDL_ClearError`.
    #[link_name = "SDL_ClearError"]
    pub fn ClearError() -> bool;
}
