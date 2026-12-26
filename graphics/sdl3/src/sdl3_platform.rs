use crate::*;

unsafe extern "C" {
    /// SDL C binding `SDL_GetPlatform`.
    #[link_name = "SDL_GetPlatform"]
    pub fn GetPlatform() -> *const c_char;
}
