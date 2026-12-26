use crate::*;

/// SDL constant `MAJOR_VERSION`.
pub const MAJOR_VERSION: i32 = 3;

/// SDL constant `MINOR_VERSION`.
pub const MINOR_VERSION: i32 = 4;

/// SDL constant `MICRO_VERSION`.
pub const MICRO_VERSION: i32 = 22;

/// SDL constant `VERSION`.
pub const VERSION: i32 = 3004022;

/// Packs major, minor and patch numbers into an SDL version number.
pub fn VERSIONNUM(major: c_int, minor: c_int, patch: c_int) -> c_int {
    return (major * 1000000) + (minor * 1000) + patch;
}
/// Extracts the major version number from an SDL version number.
pub fn VERSIONNUM_MAJOR(version: c_int) -> c_int {
    return version / 1000000;
}
/// Extracts the minor version number from an SDL version number.
pub fn VERSIONNUM_MINOR(version: c_int) -> c_int {
    return (version / 1000) % 1000;
}
/// Extracts the micro/patch version number from an SDL version number.
pub fn VERSIONNUM_MICRO(version: c_int) -> c_int {
    return version % 1000;
}
/// Returns true when `VERSION` is at least the requested version.
pub fn VERSION_ATLEAST(X: c_int, Y: c_int, Z: c_int) -> bool {
    return VERSION >= VERSIONNUM(X, Y, Z);
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetVersion`.
    #[link_name = "SDL_GetVersion"]
    pub fn GetVersion() -> c_int;
    /// SDL C binding `SDL_GetRevision`.
    #[link_name = "SDL_GetRevision"]
    pub fn GetRevision() -> *const c_char;
}
