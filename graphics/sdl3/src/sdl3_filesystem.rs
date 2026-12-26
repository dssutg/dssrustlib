use crate::*;

/// SDL enum `Folder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Folder {
    /// Enumerator `HOME`.
    HOME = 0,
    /// The folder which contains all of the current user's data, preferences, and documents. It usually contains most of the other folders. If a requested folder does not exist, the home folder can be considered a safe fallback to store a user's documents.
    DESKTOP = 1,
    /// The folder of files that are displayed on the desktop. Note that the existence of a desktop folder does not guarantee that the system does show icons on its desktop; certain GNU/Linux distros with a graphical environment may not have desktop icons.
    DOCUMENTS = 2,
    /// User document files, possibly application-specific. This is a good place to save a user's projects.
    DOWNLOADS = 3,
    /// Standard folder for user files downloaded from the internet.
    MUSIC = 4,
    /// Music files that can be played using a standard music player (mp3, ogg...).
    PICTURES = 5,
    /// Image files that can be displayed using a standard viewer (png, jpg...).
    PUBLICSHARE = 6,
    /// Files that are meant to be shared with other users on the same computer.
    SAVEDGAMES = 7,
    /// Save files for games.
    SCREENSHOTS = 8,
    /// Application screenshots.
    TEMPLATES = 9,
    /// Template files to be used when the user requests the desktop environment to create a new file in a certain folder, such as "New Text File.txt". Any file in the Templates folder can be used as a starting point for a new file.
    VIDEOS = 10,
}

/// SDL enum `PathType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PathType {
    /// Enumerator `NONE`.
    NONE = 0,
    /// path does not exist
    FILE = 1,
    /// a normal file
    DIRECTORY = 2,
    /// a directory
    OTHER = 3,
}

/// SDL struct `PathInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathInfo {
    /// the path type
    pub r#type: PathType,
    /// the file size in bytes
    pub size: u64,
    /// the time when the path was created
    pub create_time: Time,
    /// the last time the path was modified
    pub modify_time: Time,
    /// the last time the path was read
    pub access_time: Time,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GlobFlags(pub u32);
impl GlobFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GlobFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GlobFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GlobFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GlobFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GlobFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GlobFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GlobFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GlobFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GlobFlag {
    /// Enumerator `CASEINSENSITIVE`.
    CASEINSENSITIVE = 0,
}

/// SDL constant `GLOB_CASEINSENSITIVE`.
pub const GLOB_CASEINSENSITIVE: GlobFlags = GlobFlags(1);

/// SDL enum `EnumerationResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EnumerationResult {
    /// Enumerator `CONTINUE`.
    CONTINUE = 0,
    /// Value that requests that enumeration continue.
    SUCCESS = 1,
    /// Value that requests that enumeration stop, successfully.
    FAILURE = 2,
}

/// Callback type `EnumerateDirectoryCallback`.
pub type EnumerateDirectoryCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        dirname: *const c_char,
        fname: *const c_char,
    ) -> EnumerationResult,
>;

unsafe extern "C" {
    /// SDL C binding `SDL_GetBasePath`.
    #[link_name = "SDL_GetBasePath"]
    pub fn GetBasePath() -> *const c_char;
    /// SDL C binding `SDL_GetPrefPath`.
    #[link_name = "SDL_GetPrefPath"]
    pub fn GetPrefPath(org: *const c_char, app: *const c_char) -> *mut c_char;
    /// SDL C binding `SDL_GetUserFolder`.
    #[link_name = "SDL_GetUserFolder"]
    pub fn GetUserFolder(folder: Folder) -> *const c_char;
    /// SDL C binding `SDL_CreateDirectory`.
    #[link_name = "SDL_CreateDirectory"]
    pub fn CreateDirectory(path: *const c_char) -> bool;
    /// SDL C binding `SDL_EnumerateDirectory`.
    #[link_name = "SDL_EnumerateDirectory"]
    pub fn EnumerateDirectory(
        path: *const c_char,
        callback: EnumerateDirectoryCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_RemovePath`.
    #[link_name = "SDL_RemovePath"]
    pub fn RemovePath(path: *const c_char) -> bool;
    /// SDL C binding `SDL_RenamePath`.
    #[link_name = "SDL_RenamePath"]
    pub fn RenamePath(oldpath: *const c_char, newpath: *const c_char) -> bool;
    /// SDL C binding `SDL_CopyFile`.
    #[link_name = "SDL_CopyFile"]
    pub fn CopyFile(oldpath: *const c_char, newpath: *const c_char) -> bool;
    /// SDL C binding `SDL_GetPathInfo`.
    #[link_name = "SDL_GetPathInfo"]
    pub fn GetPathInfo(path: *const c_char, info: *mut PathInfo) -> bool;
    /// SDL C binding `SDL_GlobDirectory`.
    #[link_name = "SDL_GlobDirectory"]
    pub fn GlobDirectory(
        path: *const c_char,
        pattern: *const c_char,
        flags: GlobFlags,
        count: *mut c_int,
    ) -> *mut *mut c_char;
    /// SDL C binding `SDL_GetCurrentDirectory`.
    #[link_name = "SDL_GetCurrentDirectory"]
    pub fn GetCurrentDirectory() -> *mut c_char;
}
