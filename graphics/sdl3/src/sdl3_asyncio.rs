use crate::*;

/// SDL struct `AsyncIO`.
#[repr(C)]
pub struct AsyncIO {
    _private: [u8; 0],
}

/// SDL enum `AsyncIOTaskType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AsyncIOTaskType {
    /// Enumerator `READ`.
    READ = 0,
    /// A read operation.
    WRITE = 1,
    /// A write operation.
    CLOSE = 2,
}

/// SDL enum `AsyncIOResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AsyncIOResult {
    /// Enumerator `COMPLETE`.
    COMPLETE = 0,
    /// request was completed without error
    FAILURE = 1,
    /// request failed for some reason; check SDL_GetError()!
    CANCELED = 2,
}

/// SDL struct `AsyncIOOutcome`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AsyncIOOutcome {
    /// what generated this task. This pointer will be invalid if it was closed!
    pub asyncio: *mut AsyncIO,
    /// What sort of task was this? Read, write, etc?
    pub r#type: AsyncIOTaskType,
    /// the result of the work (success, failure, cancellation).
    pub result: AsyncIOResult,
    /// buffer where data was read/written.
    pub buffer: *mut c_void,
    /// offset in the SDL_AsyncIO where data was read/written.
    pub offset: u64,
    /// number of bytes the task was to read/write.
    pub bytes_requested: u64,
    /// actual number of bytes that were read/written.
    pub bytes_transferred: u64,
    /// pointer provided by the app when starting the task
    pub userdata: *mut c_void,
}

/// SDL struct `AsyncIOQueue`.
#[repr(C)]
pub struct AsyncIOQueue {
    _private: [u8; 0],
}

unsafe extern "C" {
    /// SDL C binding `SDL_AsyncIOFromFile`.
    #[link_name = "SDL_AsyncIOFromFile"]
    pub fn AsyncIOFromFile(file: *const c_char, mode: *const c_char) -> *mut AsyncIO;
    /// SDL C binding `SDL_GetAsyncIOSize`.
    #[link_name = "SDL_GetAsyncIOSize"]
    pub fn GetAsyncIOSize(asyncio: *mut AsyncIO) -> i64;
    /// SDL C binding `SDL_ReadAsyncIO`.
    #[link_name = "SDL_ReadAsyncIO"]
    pub fn ReadAsyncIO(
        asyncio: *mut AsyncIO,
        ptr: *mut c_void,
        offset: u64,
        size: u64,
        queue: *mut AsyncIOQueue,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_WriteAsyncIO`.
    #[link_name = "SDL_WriteAsyncIO"]
    pub fn WriteAsyncIO(
        asyncio: *mut AsyncIO,
        ptr: *mut c_void,
        offset: u64,
        size: u64,
        queue: *mut AsyncIOQueue,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_CloseAsyncIO`.
    #[link_name = "SDL_CloseAsyncIO"]
    pub fn CloseAsyncIO(
        asyncio: *mut AsyncIO,
        flush: bool,
        queue: *mut AsyncIOQueue,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_CreateAsyncIOQueue`.
    #[link_name = "SDL_CreateAsyncIOQueue"]
    pub fn CreateAsyncIOQueue() -> *mut AsyncIOQueue;
    /// SDL C binding `SDL_DestroyAsyncIOQueue`.
    #[link_name = "SDL_DestroyAsyncIOQueue"]
    pub fn DestroyAsyncIOQueue(queue: *mut AsyncIOQueue);
    /// SDL C binding `SDL_GetAsyncIOResult`.
    #[link_name = "SDL_GetAsyncIOResult"]
    pub fn GetAsyncIOResult(queue: *mut AsyncIOQueue, outcome: *mut AsyncIOOutcome) -> bool;
    /// SDL C binding `SDL_WaitAsyncIOResult`.
    #[link_name = "SDL_WaitAsyncIOResult"]
    pub fn WaitAsyncIOResult(
        queue: *mut AsyncIOQueue,
        outcome: *mut AsyncIOOutcome,
        timeoutMS: i32,
    ) -> bool;
    /// SDL C binding `SDL_SignalAsyncIOQueue`.
    #[link_name = "SDL_SignalAsyncIOQueue"]
    pub fn SignalAsyncIOQueue(queue: *mut AsyncIOQueue);
    /// SDL C binding `SDL_LoadFileAsync`.
    #[link_name = "SDL_LoadFileAsync"]
    pub fn LoadFileAsync(
        file: *const c_char,
        queue: *mut AsyncIOQueue,
        userdata: *mut c_void,
    ) -> bool;
}
