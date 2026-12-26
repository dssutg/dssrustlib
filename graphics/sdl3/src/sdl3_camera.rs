use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct CameraID(pub u32);

/// SDL struct `Camera`.
#[repr(C)]
pub struct Camera {
    _private: [u8; 0],
}

/// SDL struct `CameraSpec`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraSpec {
    /// Frame format
    pub format: PixelFormat,
    /// Frame colorspace
    pub colorspace: Colorspace,
    /// Frame width
    pub width: c_int,
    /// Frame height
    pub height: c_int,
    /// Frame rate numerator ((num / denom) == FPS, (denom / num) == duration in seconds)
    pub framerate_numerator: c_int,
    /// Frame rate demoninator ((num / denom) == FPS, (denom / num) == duration in seconds)
    pub framerate_denominator: c_int,
}

/// SDL enum `CameraPosition`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CameraPosition {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `FRONT_FACING`.
    FRONT_FACING = 1,
    /// Enumerator `BACK_FACING`.
    BACK_FACING = 2,
}

/// SDL enum `CameraPermissionState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CameraPermissionState {
    /// Enumerator `DENIED`.
    DENIED = -1,
    /// Enumerator `PENDING`.
    PENDING = 0,
    /// Enumerator `APPROVED`.
    APPROVED = 1,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetNumCameraDrivers`.
    #[link_name = "SDL_GetNumCameraDrivers"]
    pub fn GetNumCameraDrivers() -> c_int;
    /// SDL C binding `SDL_GetCameraDriver`.
    #[link_name = "SDL_GetCameraDriver"]
    pub fn GetCameraDriver(index: c_int) -> *const c_char;
    /// SDL C binding `SDL_GetCurrentCameraDriver`.
    #[link_name = "SDL_GetCurrentCameraDriver"]
    pub fn GetCurrentCameraDriver() -> *const c_char;
    /// SDL C binding `SDL_GetCameras`.
    #[link_name = "SDL_GetCameras"]
    pub fn GetCameras(count: *mut c_int) -> *mut CameraID;
    /// SDL C binding `SDL_GetCameraSupportedFormats`.
    #[link_name = "SDL_GetCameraSupportedFormats"]
    pub fn GetCameraSupportedFormats(
        instance_id: CameraID,
        count: *mut c_int,
    ) -> *mut *mut CameraSpec;
    /// SDL C binding `SDL_GetCameraName`.
    #[link_name = "SDL_GetCameraName"]
    pub fn GetCameraName(instance_id: CameraID) -> *const c_char;
    /// SDL C binding `SDL_GetCameraPosition`.
    #[link_name = "SDL_GetCameraPosition"]
    pub fn GetCameraPosition(instance_id: CameraID) -> CameraPosition;
    /// SDL C binding `SDL_OpenCamera`.
    #[link_name = "SDL_OpenCamera"]
    pub fn OpenCamera(instance_id: CameraID, spec: *mut CameraSpec) -> *mut Camera;
    /// SDL C binding `SDL_GetCameraPermissionState`.
    #[link_name = "SDL_GetCameraPermissionState"]
    pub fn GetCameraPermissionState(camera: *mut Camera) -> CameraPermissionState;
    /// SDL C binding `SDL_GetCameraID`.
    #[link_name = "SDL_GetCameraID"]
    pub fn GetCameraID(camera: *mut Camera) -> CameraID;
    /// SDL C binding `SDL_GetCameraProperties`.
    #[link_name = "SDL_GetCameraProperties"]
    pub fn GetCameraProperties(camera: *mut Camera) -> PropertiesID;
    /// SDL C binding `SDL_GetCameraFormat`.
    #[link_name = "SDL_GetCameraFormat"]
    pub fn GetCameraFormat(camera: *mut Camera, spec: *mut CameraSpec) -> bool;
    /// SDL C binding `SDL_AcquireCameraFrame`.
    #[link_name = "SDL_AcquireCameraFrame"]
    pub fn AcquireCameraFrame(camera: *mut Camera, timestampNS: *mut u64) -> *mut Surface;
    /// SDL C binding `SDL_ReleaseCameraFrame`.
    #[link_name = "SDL_ReleaseCameraFrame"]
    pub fn ReleaseCameraFrame(camera: *mut Camera, frame: *mut Surface);
    /// SDL C binding `SDL_CloseCamera`.
    #[link_name = "SDL_CloseCamera"]
    pub fn CloseCamera(camera: *mut Camera);
}
