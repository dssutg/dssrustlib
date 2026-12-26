use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct PropertiesID(pub u32);

/// SDL constant `PROP_NAME_STRING`.
pub const PROP_NAME_STRING: &str = "SDL.name";

/// SDL enum `PropertyType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PropertyType {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `POINTER`.
    POINTER = 1,
    /// Enumerator `STRING`.
    STRING = 2,
    /// Enumerator `NUMBER`.
    NUMBER = 3,
    /// Enumerator `FLOAT`.
    FLOAT = 4,
    /// Enumerator `BOOLEAN`.
    BOOLEAN = 5,
}

/// Callback type `CleanupPropertyCallback`.
pub type CleanupPropertyCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, value: *mut c_void)>;

/// Callback type `EnumeratePropertiesCallback`.
pub type EnumeratePropertiesCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, props: PropertiesID, name: *const c_char)>;

unsafe extern "C" {
    /// SDL C binding `SDL_GetGlobalProperties`.
    #[link_name = "SDL_GetGlobalProperties"]
    pub fn GetGlobalProperties() -> PropertiesID;
    /// SDL C binding `SDL_CreateProperties`.
    #[link_name = "SDL_CreateProperties"]
    pub fn CreateProperties() -> PropertiesID;
    /// SDL C binding `SDL_HasProperty`.
    #[link_name = "SDL_HasProperty"]
    pub fn HasProperty(props: PropertiesID, name: *const c_char) -> bool;
    /// SDL C binding `SDL_GetPropertyType`.
    #[link_name = "SDL_GetPropertyType"]
    pub fn GetPropertyType(props: PropertiesID, name: *const c_char) -> PropertyType;
    /// SDL C binding `SDL_GetPointerProperty`.
    #[link_name = "SDL_GetPointerProperty"]
    pub fn GetPointerProperty(
        props: PropertiesID,
        name: *const c_char,
        default_value: *mut c_void,
    ) -> *mut c_void;
    /// SDL C binding `SDL_GetStringProperty`.
    #[link_name = "SDL_GetStringProperty"]
    pub fn GetStringProperty(
        props: PropertiesID,
        name: *const c_char,
        default_value: *const c_char,
    ) -> *const c_char;
    /// SDL C binding `SDL_GetNumberProperty`.
    #[link_name = "SDL_GetNumberProperty"]
    pub fn GetNumberProperty(props: PropertiesID, name: *const c_char, default_value: i64) -> i64;
    /// SDL C binding `SDL_GetFloatProperty`.
    #[link_name = "SDL_GetFloatProperty"]
    pub fn GetFloatProperty(props: PropertiesID, name: *const c_char, default_value: f32) -> f32;
    /// SDL C binding `SDL_GetBooleanProperty`.
    #[link_name = "SDL_GetBooleanProperty"]
    pub fn GetBooleanProperty(
        props: PropertiesID,
        name: *const c_char,
        default_value: bool,
    ) -> bool;
    /// SDL C binding `SDL_CopyProperties`.
    #[link_name = "SDL_CopyProperties"]
    pub fn CopyProperties(src: PropertiesID, dst: PropertiesID) -> bool;
    /// SDL C binding `SDL_LockProperties`.
    #[link_name = "SDL_LockProperties"]
    pub fn LockProperties(props: PropertiesID) -> bool;
    /// SDL C binding `SDL_UnlockProperties`.
    #[link_name = "SDL_UnlockProperties"]
    pub fn UnlockProperties(props: PropertiesID);
    /// SDL C binding `SDL_SetPointerPropertyWithCleanup`.
    #[link_name = "SDL_SetPointerPropertyWithCleanup"]
    pub fn SetPointerPropertyWithCleanup(
        props: PropertiesID,
        name: *const c_char,
        value: *mut c_void,
        cleanup: CleanupPropertyCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetPointerProperty`.
    #[link_name = "SDL_SetPointerProperty"]
    pub fn SetPointerProperty(props: PropertiesID, name: *const c_char, value: *mut c_void)
        -> bool;
    /// SDL C binding `SDL_SetStringProperty`.
    #[link_name = "SDL_SetStringProperty"]
    pub fn SetStringProperty(
        props: PropertiesID,
        name: *const c_char,
        value: *const c_char,
    ) -> bool;
    /// SDL C binding `SDL_SetNumberProperty`.
    #[link_name = "SDL_SetNumberProperty"]
    pub fn SetNumberProperty(props: PropertiesID, name: *const c_char, value: i64) -> bool;
    /// SDL C binding `SDL_SetFloatProperty`.
    #[link_name = "SDL_SetFloatProperty"]
    pub fn SetFloatProperty(props: PropertiesID, name: *const c_char, value: f32) -> bool;
    /// SDL C binding `SDL_SetBooleanProperty`.
    #[link_name = "SDL_SetBooleanProperty"]
    pub fn SetBooleanProperty(props: PropertiesID, name: *const c_char, value: bool) -> bool;
    /// SDL C binding `SDL_ClearProperty`.
    #[link_name = "SDL_ClearProperty"]
    pub fn ClearProperty(props: PropertiesID, name: *const c_char) -> bool;
    /// SDL C binding `SDL_EnumerateProperties`.
    #[link_name = "SDL_EnumerateProperties"]
    pub fn EnumerateProperties(
        props: PropertiesID,
        callback: EnumeratePropertiesCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_DestroyProperties`.
    #[link_name = "SDL_DestroyProperties"]
    pub fn DestroyProperties(props: PropertiesID);
}
