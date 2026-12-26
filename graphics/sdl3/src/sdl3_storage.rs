use crate::*;

/// SDL struct `StorageInterface`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct StorageInterface {
    /// The version of this interface
    pub version: u32,
    /// Called when the storage is closed
    pub close: Option<unsafe extern "C" fn(userdata: *mut c_void) -> bool>,
    /// Optional, returns whether the storage is currently ready for access
    pub ready: Option<unsafe extern "C" fn(userdata: *mut c_void) -> bool>,
    /// Enumerate a directory, optional for write-only storage
    pub enumerate: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            path: *const c_char,
            callback: EnumerateDirectoryCallback,
            callback_userdata: *mut c_void,
        ) -> bool,
    >,
    /// Get path information, optional for write-only storage
    pub info: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            path: *const c_char,
            info: *mut PathInfo,
        ) -> bool,
    >,
    /// Read a file from storage, optional for write-only storage
    pub read_file: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            path: *const c_char,
            destination: *mut c_void,
            length: u64,
        ) -> bool,
    >,
    /// Write a file to storage, optional for read-only storage
    pub write_file: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            path: *const c_char,
            source: *mut c_void,
            length: u64,
        ) -> bool,
    >,
    /// Create a directory, optional for read-only storage
    pub mkdir: Option<unsafe extern "C" fn(userdata: *mut c_void, path: *const c_char) -> bool>,
    /// Remove a file or empty directory, optional for read-only storage
    pub remove: Option<unsafe extern "C" fn(userdata: *mut c_void, path: *const c_char) -> bool>,
    /// Rename a path, optional for read-only storage
    pub rename: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            oldpath: *const c_char,
            newpath: *const c_char,
        ) -> bool,
    >,
    /// Copy a file, optional for read-only storage
    pub copy: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            oldpath: *const c_char,
            newpath: *const c_char,
        ) -> bool,
    >,
    /// Get the space remaining, optional for read-only storage
    pub space_remaining: Option<unsafe extern "C" fn(userdata: *mut c_void) -> u64>,
}

/// SDL struct `Storage`.
#[repr(C)]
pub struct Storage {
    _private: [u8; 0],
}

unsafe extern "C" {
    /// SDL C binding `SDL_OpenTitleStorage`.
    #[link_name = "SDL_OpenTitleStorage"]
    pub fn OpenTitleStorage(r#override: *const c_char, props: PropertiesID) -> *mut Storage;
    /// SDL C binding `SDL_OpenUserStorage`.
    #[link_name = "SDL_OpenUserStorage"]
    pub fn OpenUserStorage(
        org: *const c_char,
        app: *const c_char,
        props: PropertiesID,
    ) -> *mut Storage;
    /// SDL C binding `SDL_OpenFileStorage`.
    #[link_name = "SDL_OpenFileStorage"]
    pub fn OpenFileStorage(path: *const c_char) -> *mut Storage;
    /// SDL C binding `SDL_OpenStorage`.
    #[link_name = "SDL_OpenStorage"]
    pub fn OpenStorage(iface: *mut StorageInterface, userdata: *mut c_void) -> *mut Storage;
    /// SDL C binding `SDL_CloseStorage`.
    #[link_name = "SDL_CloseStorage"]
    pub fn CloseStorage(storage: *mut Storage) -> bool;
    /// SDL C binding `SDL_StorageReady`.
    #[link_name = "SDL_StorageReady"]
    pub fn StorageReady(storage: *mut Storage) -> bool;
    /// SDL C binding `SDL_GetStorageFileSize`.
    #[link_name = "SDL_GetStorageFileSize"]
    pub fn GetStorageFileSize(storage: *mut Storage, path: *const c_char, length: *mut u64)
        -> bool;
    /// SDL C binding `SDL_CreateStorageDirectory`.
    #[link_name = "SDL_CreateStorageDirectory"]
    pub fn CreateStorageDirectory(storage: *mut Storage, path: *const c_char) -> bool;
    /// SDL C binding `SDL_GetStorageSpaceRemaining`.
    #[link_name = "SDL_GetStorageSpaceRemaining"]
    pub fn GetStorageSpaceRemaining(storage: *mut Storage) -> u64;
    /// SDL C binding `SDL_GlobStorageDirectory`.
    #[link_name = "SDL_GlobStorageDirectory"]
    pub fn GlobStorageDirectory(
        storage: *mut Storage,
        path: *const c_char,
        pattern: *const c_char,
        flags: GlobFlags,
        count: *mut c_int,
    ) -> *mut *mut c_char;
    /// SDL C binding `SDL_ReadStorageFile`.
    #[link_name = "SDL_ReadStorageFile"]
    pub fn ReadStorageFile(
        storage: *mut Storage,
        path: *const c_char,
        destination: *mut c_void,
        length: u64,
    ) -> bool;
    /// SDL C binding `SDL_WriteStorageFile`.
    #[link_name = "SDL_WriteStorageFile"]
    pub fn WriteStorageFile(
        storage: *mut Storage,
        path: *const c_char,
        source: *mut c_void,
        length: u64,
    ) -> bool;
    /// SDL C binding `SDL_EnumerateStorageDirectory`.
    #[link_name = "SDL_EnumerateStorageDirectory"]
    pub fn EnumerateStorageDirectory(
        storage: *mut Storage,
        path: *const c_char,
        callback: EnumerateDirectoryCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_RemoveStoragePath`.
    #[link_name = "SDL_RemoveStoragePath"]
    pub fn RemoveStoragePath(storage: *mut Storage, path: *const c_char) -> bool;
    /// SDL C binding `SDL_RenameStoragePath`.
    #[link_name = "SDL_RenameStoragePath"]
    pub fn RenameStoragePath(
        storage: *mut Storage,
        oldpath: *const c_char,
        newpath: *const c_char,
    ) -> bool;
    /// SDL C binding `SDL_CopyStorageFile`.
    #[link_name = "SDL_CopyStorageFile"]
    pub fn CopyStorageFile(
        storage: *mut Storage,
        oldpath: *const c_char,
        newpath: *const c_char,
    ) -> bool;
    /// SDL C binding `SDL_GetStoragePathInfo`.
    #[link_name = "SDL_GetStoragePathInfo"]
    pub fn GetStoragePathInfo(
        storage: *mut Storage,
        path: *const c_char,
        info: *mut PathInfo,
    ) -> bool;
}
