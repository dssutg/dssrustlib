use crate::*;

unsafe extern "C" {
    /// SDL C binding `SDL_OpenURL`.
    #[link_name = "SDL_OpenURL"]
    pub fn OpenURL(url: *const c_char) -> bool;
}
