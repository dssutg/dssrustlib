use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MetalView(pub *mut c_void);

unsafe extern "C" {
    /// SDL C binding `SDL_Metal_CreateView`.
    #[link_name = "SDL_Metal_CreateView"]
    pub fn Metal_CreateView(window: *mut Window) -> MetalView;
    /// SDL C binding `SDL_Metal_DestroyView`.
    #[link_name = "SDL_Metal_DestroyView"]
    pub fn Metal_DestroyView(view: MetalView);
    /// SDL C binding `SDL_Metal_GetLayer`.
    #[link_name = "SDL_Metal_GetLayer"]
    pub fn Metal_GetLayer(view: MetalView) -> *mut c_void;
}
