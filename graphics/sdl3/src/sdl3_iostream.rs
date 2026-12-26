use crate::*;

/// SDL enum `IOStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum IOStatus {
    /// Enumerator `READY`.
    READY = 0,
    /// Everything is ready (no errors and not EOF).
    ERROR = 1,
    /// Read or write I/O error
    EOF = 2,
    /// End of file
    NOT_READY = 3,
    /// Non blocking I/O, not ready
    READONLY = 4,
    /// Tried to write a read-only buffer
    WRITEONLY = 5,
}

/// SDL enum `IOWhence`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum IOWhence {
    /// Enumerator `SEEK_SET`.
    SEEK_SET = 0,
    /// Seek from the beginning of data
    SEEK_CUR = 1,
    /// Seek relative to current read point
    SEEK_END = 2,
}

/// SDL constant `IO_SEEK_SET`.
pub const IO_SEEK_SET: IOWhence = IOWhence::SEEK_SET;

/// SDL constant `IO_SEEK_CUR`.
pub const IO_SEEK_CUR: IOWhence = IOWhence::SEEK_CUR;

/// SDL constant `IO_SEEK_END`.
pub const IO_SEEK_END: IOWhence = IOWhence::SEEK_END;

/// SDL struct `IOStreamInterface`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct IOStreamInterface {
    /// Field `version`.
    pub version: u32,
    /// Field `size`.
    pub size: Option<unsafe extern "C" fn(userdata: *mut c_void) -> i64>,
    /// Field `seek`.
    pub seek:
        Option<unsafe extern "C" fn(userdata: *mut c_void, offset: i64, whence: IOWhence) -> i64>,
    /// Field `read`.
    pub read: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            ptr: *mut c_void,
            size: usize,
            status: *mut IOStatus,
        ) -> usize,
    >,
    /// Field `write`.
    pub write: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            ptr: *mut c_void,
            size: usize,
            status: *mut IOStatus,
        ) -> usize,
    >,
    /// Field `flush`.
    pub flush: Option<unsafe extern "C" fn(userdata: *mut c_void, status: *mut IOStatus) -> bool>,
    /// Field `close`.
    pub close: Option<unsafe extern "C" fn(userdata: *mut c_void) -> bool>,
}

/// SDL struct `IOStream`.
#[repr(C)]
pub struct IOStream {
    _private: [u8; 0],
}

/// SDL constant `PROP_IOSTREAM_WINDOWS_HANDLE_POINTER`.
pub const PROP_IOSTREAM_WINDOWS_HANDLE_POINTER: &str = "SDL.iostream.windows.handle";

/// SDL constant `PROP_IOSTREAM_STDIO_FILE_POINTER`.
pub const PROP_IOSTREAM_STDIO_FILE_POINTER: &str = "SDL.iostream.stdio.file";

/// SDL constant `PROP_IOSTREAM_FILE_DESCRIPTOR_NUMBER`.
pub const PROP_IOSTREAM_FILE_DESCRIPTOR_NUMBER: &str = "SDL.iostream.file_descriptor";

/// SDL constant `PROP_IOSTREAM_ANDROID_AASSET_POINTER`.
pub const PROP_IOSTREAM_ANDROID_AASSET_POINTER: &str = "SDL.iostream.android.aasset";

/// SDL constant `PROP_IOSTREAM_MEMORY_POINTER`.
pub const PROP_IOSTREAM_MEMORY_POINTER: &str = "SDL.iostream.memory.base";

/// SDL constant `PROP_IOSTREAM_MEMORY_SIZE_NUMBER`.
pub const PROP_IOSTREAM_MEMORY_SIZE_NUMBER: &str = "SDL.iostream.memory.size";

/// SDL constant `PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER`.
pub const PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER: &str = "SDL.iostream.memory.free";

/// SDL constant `PROP_IOSTREAM_DYNAMIC_MEMORY_POINTER`.
pub const PROP_IOSTREAM_DYNAMIC_MEMORY_POINTER: &str = "SDL.iostream.dynamic.memory";

/// SDL constant `PROP_IOSTREAM_DYNAMIC_CHUNKSIZE_NUMBER`.
pub const PROP_IOSTREAM_DYNAMIC_CHUNKSIZE_NUMBER: &str = "SDL.iostream.dynamic.chunksize";

unsafe extern "C" {
    /// SDL C binding `SDL_IOFromFile`.
    #[link_name = "SDL_IOFromFile"]
    pub fn IOFromFile(file: *const c_char, mode: *const c_char) -> *mut IOStream;
    /// SDL C binding `SDL_IOFromMem`.
    #[link_name = "SDL_IOFromMem"]
    pub fn IOFromMem(mem: *mut c_void, size: usize) -> *mut IOStream;
    /// SDL C binding `SDL_IOFromConstMem`.
    #[link_name = "SDL_IOFromConstMem"]
    pub fn IOFromConstMem(mem: *mut c_void, size: usize) -> *mut IOStream;
    /// SDL C binding `SDL_IOFromDynamicMem`.
    #[link_name = "SDL_IOFromDynamicMem"]
    pub fn IOFromDynamicMem() -> *mut IOStream;
    /// SDL C binding `SDL_OpenIO`.
    #[link_name = "SDL_OpenIO"]
    pub fn OpenIO(iface: *mut IOStreamInterface, userdata: *mut c_void) -> *mut IOStream;
    /// SDL C binding `SDL_CloseIO`.
    #[link_name = "SDL_CloseIO"]
    pub fn CloseIO(ctx: *mut IOStream) -> bool;
    /// SDL C binding `SDL_GetIOProperties`.
    #[link_name = "SDL_GetIOProperties"]
    pub fn GetIOProperties(ctx: *mut IOStream) -> PropertiesID;
    /// SDL C binding `SDL_GetIOStatus`.
    #[link_name = "SDL_GetIOStatus"]
    pub fn GetIOStatus(ctx: *mut IOStream) -> IOStatus;
    /// SDL C binding `SDL_GetIOSize`.
    #[link_name = "SDL_GetIOSize"]
    pub fn GetIOSize(ctx: *mut IOStream) -> i64;
    /// SDL C binding `SDL_SeekIO`.
    #[link_name = "SDL_SeekIO"]
    pub fn SeekIO(ctx: *mut IOStream, offset: i64, whence: IOWhence) -> i64;
    /// SDL C binding `SDL_TellIO`.
    #[link_name = "SDL_TellIO"]
    pub fn TellIO(ctx: *mut IOStream) -> i64;
    /// SDL C binding `SDL_ReadIO`.
    #[link_name = "SDL_ReadIO"]
    pub fn ReadIO(ctx: *mut IOStream, ptr: *mut c_void, size: usize) -> usize;
    /// SDL C binding `SDL_WriteIO`.
    #[link_name = "SDL_WriteIO"]
    pub fn WriteIO(ctx: *mut IOStream, ptr: *mut c_void, size: usize) -> usize;
    /// SDL C binding `SDL_IOprintf`.
    #[link_name = "SDL_IOprintf"]
    pub fn IOprintf(ctx: *mut IOStream, fmt: *const c_char, ...) -> usize;
    /// SDL C binding `SDL_IOvprintf`.
    #[link_name = "SDL_IOvprintf"]
    pub fn IOvprintf(ctx: *mut IOStream, fmt: *const c_char, ap: *mut c_void) -> usize;
    /// SDL C binding `SDL_FlushIO`.
    #[link_name = "SDL_FlushIO"]
    pub fn FlushIO(ctx: *mut IOStream) -> bool;
    /// SDL C binding `SDL_LoadFile_IO`.
    #[link_name = "SDL_LoadFile_IO"]
    pub fn LoadFile_IO(src: *mut IOStream, datasize: *mut usize, closeio: bool) -> *mut c_void;
    /// SDL C binding `SDL_LoadFile`.
    #[link_name = "SDL_LoadFile"]
    pub fn LoadFile(file: *const c_char, datasize: *mut usize) -> *mut c_void;
    /// SDL C binding `SDL_SaveFile_IO`.
    #[link_name = "SDL_SaveFile_IO"]
    pub fn SaveFile_IO(
        src: *mut IOStream,
        data: *mut c_void,
        datasize: usize,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `SDL_SaveFile`.
    #[link_name = "SDL_SaveFile"]
    pub fn SaveFile(file: *const c_char, data: *mut c_void, datasize: usize) -> bool;
    /// SDL C binding `SDL_ReadU8`.
    #[link_name = "SDL_ReadU8"]
    pub fn ReadU8(src: *mut IOStream, value: *mut u8) -> bool;
    /// SDL C binding `SDL_ReadS8`.
    #[link_name = "SDL_ReadS8"]
    pub fn ReadS8(src: *mut IOStream, value: *mut i8) -> bool;
    /// SDL C binding `SDL_ReadU16LE`.
    #[link_name = "SDL_ReadU16LE"]
    pub fn ReadU16LE(src: *mut IOStream, value: *mut u16) -> bool;
    /// SDL C binding `SDL_ReadS16LE`.
    #[link_name = "SDL_ReadS16LE"]
    pub fn ReadS16LE(src: *mut IOStream, value: *mut i16) -> bool;
    /// SDL C binding `SDL_ReadU16BE`.
    #[link_name = "SDL_ReadU16BE"]
    pub fn ReadU16BE(src: *mut IOStream, value: *mut u16) -> bool;
    /// SDL C binding `SDL_ReadS16BE`.
    #[link_name = "SDL_ReadS16BE"]
    pub fn ReadS16BE(src: *mut IOStream, value: *mut i16) -> bool;
    /// SDL C binding `SDL_ReadU32LE`.
    #[link_name = "SDL_ReadU32LE"]
    pub fn ReadU32LE(src: *mut IOStream, value: *mut u32) -> bool;
    /// SDL C binding `SDL_ReadS32LE`.
    #[link_name = "SDL_ReadS32LE"]
    pub fn ReadS32LE(src: *mut IOStream, value: *mut i32) -> bool;
    /// SDL C binding `SDL_ReadU32BE`.
    #[link_name = "SDL_ReadU32BE"]
    pub fn ReadU32BE(src: *mut IOStream, value: *mut u32) -> bool;
    /// SDL C binding `SDL_ReadS32BE`.
    #[link_name = "SDL_ReadS32BE"]
    pub fn ReadS32BE(src: *mut IOStream, value: *mut i32) -> bool;
    /// SDL C binding `SDL_ReadU64LE`.
    #[link_name = "SDL_ReadU64LE"]
    pub fn ReadU64LE(src: *mut IOStream, value: *mut u64) -> bool;
    /// SDL C binding `SDL_ReadS64LE`.
    #[link_name = "SDL_ReadS64LE"]
    pub fn ReadS64LE(src: *mut IOStream, value: *mut i64) -> bool;
    /// SDL C binding `SDL_ReadU64BE`.
    #[link_name = "SDL_ReadU64BE"]
    pub fn ReadU64BE(src: *mut IOStream, value: *mut u64) -> bool;
    /// SDL C binding `SDL_ReadS64BE`.
    #[link_name = "SDL_ReadS64BE"]
    pub fn ReadS64BE(src: *mut IOStream, value: *mut i64) -> bool;
    /// SDL C binding `SDL_WriteU8`.
    #[link_name = "SDL_WriteU8"]
    pub fn WriteU8(dst: *mut IOStream, value: u8) -> bool;
    /// SDL C binding `SDL_WriteS8`.
    #[link_name = "SDL_WriteS8"]
    pub fn WriteS8(dst: *mut IOStream, value: i8) -> bool;
    /// SDL C binding `SDL_WriteU16LE`.
    #[link_name = "SDL_WriteU16LE"]
    pub fn WriteU16LE(dst: *mut IOStream, value: u16) -> bool;
    /// SDL C binding `SDL_WriteS16LE`.
    #[link_name = "SDL_WriteS16LE"]
    pub fn WriteS16LE(dst: *mut IOStream, value: i16) -> bool;
    /// SDL C binding `SDL_WriteU16BE`.
    #[link_name = "SDL_WriteU16BE"]
    pub fn WriteU16BE(dst: *mut IOStream, value: u16) -> bool;
    /// SDL C binding `SDL_WriteS16BE`.
    #[link_name = "SDL_WriteS16BE"]
    pub fn WriteS16BE(dst: *mut IOStream, value: i16) -> bool;
    /// SDL C binding `SDL_WriteU32LE`.
    #[link_name = "SDL_WriteU32LE"]
    pub fn WriteU32LE(dst: *mut IOStream, value: u32) -> bool;
    /// SDL C binding `SDL_WriteS32LE`.
    #[link_name = "SDL_WriteS32LE"]
    pub fn WriteS32LE(dst: *mut IOStream, value: i32) -> bool;
    /// SDL C binding `SDL_WriteU32BE`.
    #[link_name = "SDL_WriteU32BE"]
    pub fn WriteU32BE(dst: *mut IOStream, value: u32) -> bool;
    /// SDL C binding `SDL_WriteS32BE`.
    #[link_name = "SDL_WriteS32BE"]
    pub fn WriteS32BE(dst: *mut IOStream, value: i32) -> bool;
    /// SDL C binding `SDL_WriteU64LE`.
    #[link_name = "SDL_WriteU64LE"]
    pub fn WriteU64LE(dst: *mut IOStream, value: u64) -> bool;
    /// SDL C binding `SDL_WriteS64LE`.
    #[link_name = "SDL_WriteS64LE"]
    pub fn WriteS64LE(dst: *mut IOStream, value: i64) -> bool;
    /// SDL C binding `SDL_WriteU64BE`.
    #[link_name = "SDL_WriteU64BE"]
    pub fn WriteU64BE(dst: *mut IOStream, value: u64) -> bool;
    /// SDL C binding `SDL_WriteS64BE`.
    #[link_name = "SDL_WriteS64BE"]
    pub fn WriteS64BE(dst: *mut IOStream, value: i64) -> bool;
}
