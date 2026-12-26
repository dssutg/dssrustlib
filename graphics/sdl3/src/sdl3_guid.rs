use crate::*;

/// SDL struct `GUID`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GUID {
    /// Field `data`.
    pub data: [u8; 16],
}

unsafe extern "C" {
    /// SDL C binding `SDL_GUIDToString`.
    #[link_name = "SDL_GUIDToString"]
    pub fn GUIDToString(guid: GUID, pszGUID: *mut c_char, cbGUID: c_int);
    /// SDL C binding `SDL_StringToGUID`.
    #[link_name = "SDL_StringToGUID"]
    pub fn StringToGUID(pchGUID: *const c_char) -> GUID;
}
