use crate::*;

/// SDL struct `Thread`.
#[repr(C)]
pub struct Thread {
    _private: [u8; 0],
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct ThreadID(pub u64);

///
pub type TLSID = AtomicInt;

/// SDL enum `ThreadPriority`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ThreadPriority {
    /// Enumerator `LOW`.
    LOW = 0,
    /// Enumerator `NORMAL`.
    NORMAL = 1,
    /// Enumerator `HIGH`.
    HIGH = 2,
    /// Enumerator `TIME_CRITICAL`.
    TIME_CRITICAL = 3,
}

/// SDL enum `ThreadState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ThreadState {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// The thread is not valid
    ALIVE = 1,
    /// The thread is currently running
    DETACHED = 2,
    /// The thread is detached and can't be waited on
    COMPLETE = 3,
}

/// Callback type `ThreadFunction`.
pub type ThreadFunction = Option<unsafe extern "C" fn(data: *mut c_void) -> c_int>;

/// Callback type `TLSDestructorCallback`.
pub type TLSDestructorCallback = Option<unsafe extern "C" fn(value: *mut c_void)>;

/// SDL constant `PROP_THREAD_CREATE_ENTRY_FUNCTION_POINTER`.
pub const PROP_THREAD_CREATE_ENTRY_FUNCTION_POINTER: &str = "SDL.thread.create.entry_function";

/// SDL constant `PROP_THREAD_CREATE_NAME_STRING`.
pub const PROP_THREAD_CREATE_NAME_STRING: &str = "SDL.thread.create.name";

/// SDL constant `PROP_THREAD_CREATE_USERDATA_POINTER`.
pub const PROP_THREAD_CREATE_USERDATA_POINTER: &str = "SDL.thread.create.userdata";

/// SDL constant `PROP_THREAD_CREATE_STACKSIZE_NUMBER`.
pub const PROP_THREAD_CREATE_STACKSIZE_NUMBER: &str = "SDL.thread.create.stacksize";

/// Creates a thread running `fn`, using platform runtime thread entry helpers.
/// # Safety `name` must be a valid NUL-terminated C string and `fn_`/`data` must satisfy SDL's thread contract.
pub unsafe fn CreateThread(
    fn_: ThreadFunction,
    name: *const c_char,
    data: *mut c_void,
) -> *mut Thread {
    return unsafe {
        CreateThreadRuntime(fn_, name, data, BeginThreadFunction(), EndThreadFunction())
    };
}
/// Creates a thread configured through properties, using runtime entry helpers.
pub fn CreateThreadWithProperties(props: PropertiesID) -> *mut Thread {
    return unsafe {
        CreateThreadWithPropertiesRuntime(props, BeginThreadFunction(), EndThreadFunction())
    };
}
#[cfg(windows)]
extern "C" {
    fn _beginthreadex(
        security: *mut c_void,
        stack_size: c_uint,
        start_address: Option<unsafe extern "C" fn(*mut c_void) -> c_uint>,
        arglist: *mut c_void,
        initflag: c_uint,
        thraddr: *mut c_uint,
    ) -> usize;
    fn _endthreadex(retval: c_uint);
}
/// Returns the platform thread-begin helper function pointer.
pub fn BeginThreadFunction() -> FunctionPointer {
    #[cfg(windows)]
    {
        return Some(unsafe {
            core::mem::transmute::<
                unsafe extern "C" fn(
                    *mut c_void,
                    c_uint,
                    Option<unsafe extern "C" fn(*mut c_void) -> c_uint>,
                    *mut c_void,
                    c_uint,
                    *mut c_uint,
                ) -> usize,
                unsafe extern "C" fn(),
            >(_beginthreadex)
        });
    }
    #[cfg(not(windows))]
    {
        return None;
    }
}
/// Returns the platform thread-end helper function pointer.
pub fn EndThreadFunction() -> FunctionPointer {
    #[cfg(windows)]
    {
        return Some(unsafe {
            core::mem::transmute::<unsafe extern "C" fn(c_uint), unsafe extern "C" fn()>(
                _endthreadex,
            )
        });
    }
    #[cfg(not(windows))]
    {
        return None;
    }
}

unsafe extern "C" {
    /// SDL C binding `SDL_CreateThreadRuntime`.
    #[link_name = "SDL_CreateThreadRuntime"]
    pub fn CreateThreadRuntime(
        r#fn: ThreadFunction,
        name: *const c_char,
        data: *mut c_void,
        pfnBeginThread: FunctionPointer,
        pfnEndThread: FunctionPointer,
    ) -> *mut Thread;
    /// SDL C binding `SDL_CreateThreadWithPropertiesRuntime`.
    #[link_name = "SDL_CreateThreadWithPropertiesRuntime"]
    pub fn CreateThreadWithPropertiesRuntime(
        props: PropertiesID,
        pfnBeginThread: FunctionPointer,
        pfnEndThread: FunctionPointer,
    ) -> *mut Thread;
    /// SDL C binding `SDL_GetThreadName`.
    #[link_name = "SDL_GetThreadName"]
    pub fn GetThreadName(thread: *mut Thread) -> *const c_char;
    /// SDL C binding `SDL_GetCurrentThreadID`.
    #[link_name = "SDL_GetCurrentThreadID"]
    pub fn GetCurrentThreadID() -> ThreadID;
    /// SDL C binding `SDL_GetThreadID`.
    #[link_name = "SDL_GetThreadID"]
    pub fn GetThreadID(thread: *mut Thread) -> ThreadID;
    /// SDL C binding `SDL_GetThreadState`.
    #[link_name = "SDL_GetThreadState"]
    pub fn GetThreadState(thread: *mut Thread) -> ThreadState;
    /// SDL C binding `SDL_GetTLS`.
    #[link_name = "SDL_GetTLS"]
    pub fn GetTLS(id: *mut TLSID) -> *mut c_void;
    /// SDL C binding `SDL_SetTLS`.
    #[link_name = "SDL_SetTLS"]
    pub fn SetTLS(id: *mut TLSID, value: *mut c_void, destructor: TLSDestructorCallback) -> bool;
    /// SDL C binding `SDL_SetCurrentThreadPriority`.
    #[link_name = "SDL_SetCurrentThreadPriority"]
    pub fn SetCurrentThreadPriority(priority: ThreadPriority) -> bool;
    /// SDL C binding `SDL_WaitThread`.
    #[link_name = "SDL_WaitThread"]
    pub fn WaitThread(thread: *mut Thread, status: *mut c_int);
    /// SDL C binding `SDL_DetachThread`.
    #[link_name = "SDL_DetachThread"]
    pub fn DetachThread(thread: *mut Thread);
    /// SDL C binding `SDL_CleanupTLS`.
    #[link_name = "SDL_CleanupTLS"]
    pub fn CleanupTLS();
}
