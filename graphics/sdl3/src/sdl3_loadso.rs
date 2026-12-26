use crate::*;

/// SDL struct `SharedObject`.
#[repr(C)]
pub struct SharedObject {
    _private: [u8; 0],
}

unsafe extern "C" {
    /// SDL C binding `SDL_LoadObject`.
    #[link_name = "SDL_LoadObject"]
    pub fn LoadObject(sofile: *const c_char) -> *mut SharedObject;
    /// SDL C binding `SDL_LoadFunction`.
    #[link_name = "SDL_LoadFunction"]
    pub fn LoadFunction(handle: *mut SharedObject, name: *const c_char) -> FunctionPointer;
    /// SDL C binding `SDL_UnloadObject`.
    #[link_name = "SDL_UnloadObject"]
    pub fn UnloadObject(handle: *mut SharedObject);
}
