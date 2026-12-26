use crate::*;

/// Callback type `WindowsMessageHook`.
pub type WindowsMessageHook =
    Option<unsafe extern "C" fn(userdata: *mut c_void, msg: *mut crate::win32::MSG) -> bool>;

/// UNIX
pub type X11EventHook =
    Option<unsafe extern "C" fn(userdata: *mut c_void, xevent: *mut c_void) -> bool>;

/// iOS
pub type iOSAnimationCallback = Option<unsafe extern "C" fn(userdata: *mut c_void)>;

/// Android
pub type RequestAndroidPermissionCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, permission: *const c_char, granted: bool)>;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AndroidExternalStorageFlags(pub u32);
impl AndroidExternalStorageFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for AndroidExternalStorageFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for AndroidExternalStorageFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for AndroidExternalStorageFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for AndroidExternalStorageFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for AndroidExternalStorageFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for AndroidExternalStorageFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for AndroidExternalStorageFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `AndroidExternalStorageFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum AndroidExternalStorageFlag {
    /// Enumerator `Read`.
    Read = 0,
    /// Enumerator `Write`.
    Write = 1,
}

/// General
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Sandbox {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `UNKNOWN_CONTAINER`.
    UNKNOWN_CONTAINER = 1,
    /// Enumerator `FLATPAK`.
    FLATPAK = 2,
    /// Enumerator `SNAP`.
    SNAP = 3,
    /// Enumerator `MACOS`.
    MACOS = 4,
}

/// GDK
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct XTaskQueueHandle(pub *mut c_void);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct XUserHandle(pub *mut c_void);

unsafe extern "C" {
    /// SDL C binding `SDL_SetWindowsMessageHook`.
    #[link_name = "SDL_SetWindowsMessageHook"]
    pub fn SetWindowsMessageHook(callback: WindowsMessageHook, userdata: *mut c_void);
    /// SDL C binding `SDL_GetDirect3D9AdapterIndex`.
    #[link_name = "SDL_GetDirect3D9AdapterIndex"]
    pub fn GetDirect3D9AdapterIndex(displayID: DisplayID) -> c_int;
    /// SDL C binding `SDL_GetDXGIOutputInfo`.
    #[link_name = "SDL_GetDXGIOutputInfo"]
    pub fn GetDXGIOutputInfo(
        displayID: DisplayID,
        adapterIndex: *mut c_int,
        outputIndex: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_SetX11EventHook`.
    #[link_name = "SDL_SetX11EventHook"]
    pub fn SetX11EventHook(callback: X11EventHook, userdata: *mut c_void);
    /// SDL C binding `SDL_SetLinuxThreadPriority`.
    #[link_name = "SDL_SetLinuxThreadPriority"]
    pub fn SetLinuxThreadPriority(threadID: i64, priority: c_int) -> bool;
    /// SDL C binding `SDL_SetLinuxThreadPriorityAndPolicy`.
    #[link_name = "SDL_SetLinuxThreadPriorityAndPolicy"]
    pub fn SetLinuxThreadPriorityAndPolicy(
        threadID: i64,
        sdlPriority: c_int,
        schedPolicy: c_int,
    ) -> bool;
    /// SDL C binding `SDL_SetiOSAnimationCallback`.
    #[link_name = "SDL_SetiOSAnimationCallback"]
    pub fn SetiOSAnimationCallback(
        window: *mut Window,
        interval: c_int,
        callback: iOSAnimationCallback,
        callbackParam: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetiOSEventPump`.
    #[link_name = "SDL_SetiOSEventPump"]
    pub fn SetiOSEventPump(enabled: bool);
    /// SDL C binding `SDL_GetAndroidJNIEnv`.
    #[link_name = "SDL_GetAndroidJNIEnv"]
    pub fn GetAndroidJNIEnv() -> *mut c_void;
    /// SDL C binding `SDL_GetAndroidActivity`.
    #[link_name = "SDL_GetAndroidActivity"]
    pub fn GetAndroidActivity() -> *mut c_void;
    /// SDL C binding `SDL_GetAndroidSDKVersion`.
    #[link_name = "SDL_GetAndroidSDKVersion"]
    pub fn GetAndroidSDKVersion() -> c_int;
    /// SDL C binding `SDL_IsChromebook`.
    #[link_name = "SDL_IsChromebook"]
    pub fn IsChromebook() -> bool;
    /// SDL C binding `SDL_IsDeXMode`.
    #[link_name = "SDL_IsDeXMode"]
    pub fn IsDeXMode() -> bool;
    /// SDL C binding `SDL_SendAndroidBackButton`.
    #[link_name = "SDL_SendAndroidBackButton"]
    pub fn SendAndroidBackButton();
    /// SDL C binding `SDL_GetAndroidInternalStoragePath`.
    #[link_name = "SDL_GetAndroidInternalStoragePath"]
    pub fn GetAndroidInternalStoragePath() -> *const c_char;
    /// SDL C binding `SDL_GetAndroidExternalStorageState`.
    #[link_name = "SDL_GetAndroidExternalStorageState"]
    pub fn GetAndroidExternalStorageState() -> AndroidExternalStorageFlags;
    /// SDL C binding `SDL_GetAndroidExternalStoragePath`.
    #[link_name = "SDL_GetAndroidExternalStoragePath"]
    pub fn GetAndroidExternalStoragePath() -> *const c_char;
    /// SDL C binding `SDL_GetAndroidCachePath`.
    #[link_name = "SDL_GetAndroidCachePath"]
    pub fn GetAndroidCachePath() -> *const c_char;
    /// SDL C binding `SDL_RequestAndroidPermission`.
    #[link_name = "SDL_RequestAndroidPermission"]
    pub fn RequestAndroidPermission(
        permission: *const c_char,
        cb: RequestAndroidPermissionCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_ShowAndroidToast`.
    #[link_name = "SDL_ShowAndroidToast"]
    pub fn ShowAndroidToast(
        message: *const c_char,
        duration: c_int,
        gravity: c_int,
        xoffset: c_int,
        yoffset: c_int,
    ) -> bool;
    /// SDL C binding `SDL_SendAndroidMessage`.
    #[link_name = "SDL_SendAndroidMessage"]
    pub fn SendAndroidMessage(command: u32, param: c_int) -> bool;
    /// SDL C binding `SDL_IsTablet`.
    #[link_name = "SDL_IsTablet"]
    pub fn IsTablet() -> bool;
    /// SDL C binding `SDL_IsTV`.
    #[link_name = "SDL_IsTV"]
    pub fn IsTV() -> bool;
    /// SDL C binding `SDL_GetSandbox`.
    #[link_name = "SDL_GetSandbox"]
    pub fn GetSandbox() -> Sandbox;
    /// SDL C binding `SDL_OnApplicationWillTerminate`.
    #[link_name = "SDL_OnApplicationWillTerminate"]
    pub fn OnApplicationWillTerminate();
    /// SDL C binding `SDL_OnApplicationDidReceiveMemoryWarning`.
    #[link_name = "SDL_OnApplicationDidReceiveMemoryWarning"]
    pub fn OnApplicationDidReceiveMemoryWarning();
    /// SDL C binding `SDL_OnApplicationWillEnterBackground`.
    #[link_name = "SDL_OnApplicationWillEnterBackground"]
    pub fn OnApplicationWillEnterBackground();
    /// SDL C binding `SDL_OnApplicationDidEnterBackground`.
    #[link_name = "SDL_OnApplicationDidEnterBackground"]
    pub fn OnApplicationDidEnterBackground();
    /// SDL C binding `SDL_OnApplicationWillEnterForeground`.
    #[link_name = "SDL_OnApplicationWillEnterForeground"]
    pub fn OnApplicationWillEnterForeground();
    /// SDL C binding `SDL_OnApplicationDidEnterForeground`.
    #[link_name = "SDL_OnApplicationDidEnterForeground"]
    pub fn OnApplicationDidEnterForeground();
    /// SDL C binding `SDL_OnApplicationDidChangeStatusBarOrientation`.
    #[link_name = "SDL_OnApplicationDidChangeStatusBarOrientation"]
    pub fn OnApplicationDidChangeStatusBarOrientation();
    /// SDL C binding `SDL_GetGDKTaskQueue`.
    #[link_name = "SDL_GetGDKTaskQueue"]
    pub fn GetGDKTaskQueue(outTaskQueue: *mut XTaskQueueHandle) -> bool;
    /// SDL C binding `SDL_GetGDKDefaultUser`.
    #[link_name = "SDL_GetGDKDefaultUser"]
    pub fn GetGDKDefaultUser(outUserHandle: *mut XUserHandle) -> bool;
}
