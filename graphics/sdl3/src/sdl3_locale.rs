use crate::*;

/// SDL struct `Locale`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Locale {
    /// A language name, like "en" for English.
    pub language: *const c_char,
    /// A country, like "US" for America. Can be NULL.
    pub country: *const c_char,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetPreferredLocales`.
    #[link_name = "SDL_GetPreferredLocales"]
    pub fn GetPreferredLocales(count: *mut c_int) -> *mut *mut Locale;
}
