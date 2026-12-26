use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InitFlags(pub u32);
impl InitFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for InitFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for InitFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for InitFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for InitFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for InitFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for InitFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for InitFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `InitFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum InitFlag {
    /// `SDL_INIT_AUDIO` implies `SDL_INIT_EVENTS`
    AUDIO = 4,
    /// `SDL_INIT_VIDEO` implies `SDL_INIT_EVENTS`, should be initialized on the main thread
    VIDEO = 5,
    /// `SDL_INIT_JOYSTICK` implies `SDL_INIT_EVENTS`
    JOYSTICK = 9,
    /// Enumerator `HAPTIC`.
    HAPTIC = 12,
    /// `SDL_INIT_GAMEPAD` implies `SDL_INIT_JOYSTICK`
    GAMEPAD = 13,
    /// Enumerator `EVENTS`.
    EVENTS = 14,
    /// `SDL_INIT_SENSOR` implies `SDL_INIT_EVENTS`
    SENSOR = 15,
    /// `SDL_INIT_CAMERA` implies `SDL_INIT_EVENTS`
    CAMERA = 16,
}

/// SDL constant `INIT_AUDIO`.
pub const INIT_AUDIO: InitFlags = InitFlags(16);

/// SDL constant `INIT_VIDEO`.
pub const INIT_VIDEO: InitFlags = InitFlags(32);

/// SDL constant `INIT_JOYSTICK`.
pub const INIT_JOYSTICK: InitFlags = InitFlags(512);

/// SDL constant `INIT_HAPTIC`.
pub const INIT_HAPTIC: InitFlags = InitFlags(4096);

/// SDL constant `INIT_GAMEPAD`.
pub const INIT_GAMEPAD: InitFlags = InitFlags(8192);

/// SDL constant `INIT_EVENTS`.
pub const INIT_EVENTS: InitFlags = InitFlags(16384);

/// SDL constant `INIT_SENSOR`.
pub const INIT_SENSOR: InitFlags = InitFlags(32768);

/// SDL constant `INIT_CAMERA`.
pub const INIT_CAMERA: InitFlags = InitFlags(65536);

/// SDL enum `AppResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AppResult {
    /// Enumerator `CONTINUE`.
    CONTINUE = 0,
    /// Value that requests that the app continue from the main callbacks.
    SUCCESS = 1,
    /// Value that requests termination with success from the main callbacks.
    FAILURE = 2,
}

/// Callback type `AppInit_func`.
pub type AppInit_func = Option<
    unsafe extern "C" fn(
        appstate: *mut *mut c_void,
        argc: c_int,
        argv: *mut *const c_char,
    ) -> AppResult,
>;

/// Callback type `AppIterate_func`.
pub type AppIterate_func = Option<unsafe extern "C" fn(appstate: *mut c_void) -> AppResult>;

/// Callback type `AppEvent_func`.
pub type AppEvent_func =
    Option<unsafe extern "C" fn(appstate: *mut c_void, event: *mut Event) -> AppResult>;

/// Callback type `AppQuit_func`.
pub type AppQuit_func = Option<unsafe extern "C" fn(appstate: *mut c_void, result: AppResult)>;

/// Callback type `MainThreadCallback`.
pub type MainThreadCallback = Option<unsafe extern "C" fn(userdata: *mut c_void)>;

/// SDL constant `PROP_APP_METADATA_NAME_STRING`.
pub const PROP_APP_METADATA_NAME_STRING: &str = "SDL.app.metadata.name";

/// SDL constant `PROP_APP_METADATA_VERSION_STRING`.
pub const PROP_APP_METADATA_VERSION_STRING: &str = "SDL.app.metadata.version";

/// SDL constant `PROP_APP_METADATA_IDENTIFIER_STRING`.
pub const PROP_APP_METADATA_IDENTIFIER_STRING: &str = "SDL.app.metadata.identifier";

/// SDL constant `PROP_APP_METADATA_CREATOR_STRING`.
pub const PROP_APP_METADATA_CREATOR_STRING: &str = "SDL.app.metadata.creator";

/// SDL constant `PROP_APP_METADATA_COPYRIGHT_STRING`.
pub const PROP_APP_METADATA_COPYRIGHT_STRING: &str = "SDL.app.metadata.copyright";

/// SDL constant `PROP_APP_METADATA_URL_STRING`.
pub const PROP_APP_METADATA_URL_STRING: &str = "SDL.app.metadata.url";

/// SDL constant `PROP_APP_METADATA_TYPE_STRING`.
pub const PROP_APP_METADATA_TYPE_STRING: &str = "SDL.app.metadata.type";

unsafe extern "C" {
    /// SDL C binding `SDL_Init`.
    #[link_name = "SDL_Init"]
    pub fn Init(flags: InitFlags) -> bool;
    /// SDL C binding `SDL_InitSubSystem`.
    #[link_name = "SDL_InitSubSystem"]
    pub fn InitSubSystem(flags: InitFlags) -> bool;
    /// SDL C binding `SDL_QuitSubSystem`.
    #[link_name = "SDL_QuitSubSystem"]
    pub fn QuitSubSystem(flags: InitFlags);
    /// SDL C binding `SDL_WasInit`.
    #[link_name = "SDL_WasInit"]
    pub fn WasInit(flags: InitFlags) -> InitFlags;
    /// SDL C binding `SDL_Quit`.
    #[link_name = "SDL_Quit"]
    pub fn Quit();
    /// SDL C binding `SDL_IsMainThread`.
    #[link_name = "SDL_IsMainThread"]
    pub fn IsMainThread() -> bool;
    /// SDL C binding `SDL_RunOnMainThread`.
    #[link_name = "SDL_RunOnMainThread"]
    pub fn RunOnMainThread(
        callback: MainThreadCallback,
        userdata: *mut c_void,
        wait_complete: bool,
    ) -> bool;
    /// SDL C binding `SDL_SetAppMetadata`.
    #[link_name = "SDL_SetAppMetadata"]
    pub fn SetAppMetadata(
        appname: *const c_char,
        appversion: *const c_char,
        appidentifier: *const c_char,
    ) -> bool;
    /// SDL C binding `SDL_SetAppMetadataProperty`.
    #[link_name = "SDL_SetAppMetadataProperty"]
    pub fn SetAppMetadataProperty(name: *const c_char, value: *const c_char) -> bool;
    /// SDL C binding `SDL_GetAppMetadataProperty`.
    #[link_name = "SDL_GetAppMetadataProperty"]
    pub fn GetAppMetadataProperty(name: *const c_char) -> *const c_char;
}
