use crate::*;

/// Callback type `main_func`.
pub type main_func = Option<unsafe extern "C" fn(argc: c_int, argv: *mut *const c_char) -> c_int>;

unsafe extern "C" {
    /// SDL C binding `SDL_AppInit`.
    #[link_name = "SDL_AppInit"]
    pub fn AppInit(appstate: *mut *mut c_void, argc: c_int, argv: *mut *const c_char) -> AppResult;
    /// SDL C binding `SDL_AppIterate`.
    #[link_name = "SDL_AppIterate"]
    pub fn AppIterate(appstate: *mut c_void) -> AppResult;
    /// SDL C binding `SDL_AppEvent`.
    #[link_name = "SDL_AppEvent"]
    pub fn AppEvent(appstate: *mut c_void, event: *mut Event) -> AppResult;
    /// SDL C binding `SDL_AppQuit`.
    #[link_name = "SDL_AppQuit"]
    pub fn AppQuit(appstate: *mut c_void, result: AppResult);
    /// SDL C binding `SDL_SetMainReady`.
    #[link_name = "SDL_SetMainReady"]
    pub fn SetMainReady();
    /// SDL C binding `SDL_RunApp`.
    #[link_name = "SDL_RunApp"]
    pub fn RunApp(
        argc: c_int,
        argv: *mut *const c_char,
        mainFunction: main_func,
        reserved: *mut c_void,
    ) -> c_int;
    /// SDL C binding `SDL_EnterAppMainCallbacks`.
    #[link_name = "SDL_EnterAppMainCallbacks"]
    pub fn EnterAppMainCallbacks(
        argc: c_int,
        argv: *mut *const c_char,
        appinit: AppInit_func,
        appiter: AppIterate_func,
        appevent: AppEvent_func,
        appquit: AppQuit_func,
    ) -> c_int;
    /// SDL C binding `SDL_RegisterApp`.
    #[link_name = "SDL_RegisterApp"]
    pub fn RegisterApp(name: *const c_char, style: u32, hInst: *mut c_void) -> bool;
    /// SDL C binding `SDL_UnregisterApp`.
    #[link_name = "SDL_UnregisterApp"]
    pub fn UnregisterApp();
    /// SDL C binding `SDL_GDKSuspendComplete`.
    #[link_name = "SDL_GDKSuspendComplete"]
    pub fn GDKSuspendComplete();
    /// SDL C binding `SDL_main`.
    #[link_name = "SDL_main"]
    pub fn SDL_main(argc: c_int, argv: *mut *const c_char) -> c_int;
}
