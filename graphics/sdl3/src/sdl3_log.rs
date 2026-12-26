use crate::*;

/// SDL enum `LogCategory`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum LogCategory {
    /// Enumerator `APPLICATION`.
    APPLICATION = 0,
    /// Enumerator `ERROR`.
    ERROR = 1,
    /// Enumerator `ASSERT`.
    ASSERT = 2,
    /// Enumerator `SYSTEM`.
    SYSTEM = 3,
    /// Enumerator `AUDIO`.
    AUDIO = 4,
    /// Enumerator `VIDEO`.
    VIDEO = 5,
    /// Enumerator `RENDER`.
    RENDER = 6,
    /// Enumerator `INPUT`.
    INPUT = 7,
    /// Enumerator `TEST`.
    TEST = 8,
    /// Enumerator `GPU`.
    GPU = 9,
    /// Reserved for future SDL library use
    RESERVED2 = 10,
    /// Enumerator `RESERVED3`.
    RESERVED3 = 11,
    /// Enumerator `RESERVED4`.
    RESERVED4 = 12,
    /// Enumerator `RESERVED5`.
    RESERVED5 = 13,
    /// Enumerator `RESERVED6`.
    RESERVED6 = 14,
    /// Enumerator `RESERVED7`.
    RESERVED7 = 15,
    /// Enumerator `RESERVED8`.
    RESERVED8 = 16,
    /// Enumerator `RESERVED9`.
    RESERVED9 = 17,
    /// Enumerator `RESERVED10`.
    RESERVED10 = 18,
    /// Beyond this point is reserved for application use, e.g. enum { MYAPP_CATEGORY_AWESOME1 = CUSTOM, MYAPP_CATEGORY_AWESOME2, MYAPP_CATEGORY_AWESOME3, ... };
    CUSTOM = 19,
}

/// SDL enum `LogPriority`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum LogPriority {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `TRACE`.
    TRACE = 1,
    /// Enumerator `VERBOSE`.
    VERBOSE = 2,
    /// Enumerator `DEBUG`.
    DEBUG = 3,
    /// Enumerator `INFO`.
    INFO = 4,
    /// Enumerator `WARN`.
    WARN = 5,
    /// Enumerator `ERROR`.
    ERROR = 6,
    /// Enumerator `CRITICAL`.
    CRITICAL = 7,
}

/// Callback type `LogOutputFunction`.
pub type LogOutputFunction = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        category: LogCategory,
        priority: LogPriority,
        message: *const c_char,
    ),
>;

unsafe extern "C" {
    /// SDL C binding `SDL_SetLogPriorities`.
    #[link_name = "SDL_SetLogPriorities"]
    pub fn SetLogPriorities(priority: LogPriority);
    /// SDL C binding `SDL_SetLogPriority`.
    #[link_name = "SDL_SetLogPriority"]
    pub fn SetLogPriority(category: LogCategory, priority: LogPriority);
    /// SDL C binding `SDL_GetLogPriority`.
    #[link_name = "SDL_GetLogPriority"]
    pub fn GetLogPriority(category: LogCategory) -> LogPriority;
    /// SDL C binding `SDL_ResetLogPriorities`.
    #[link_name = "SDL_ResetLogPriorities"]
    pub fn ResetLogPriorities();
    /// SDL C binding `SDL_SetLogPriorityPrefix`.
    #[link_name = "SDL_SetLogPriorityPrefix"]
    pub fn SetLogPriorityPrefix(priority: LogPriority, prefix: *const c_char) -> bool;
    /// SDL C binding `SDL_Log`.
    #[link_name = "SDL_Log"]
    pub fn Log(fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogTrace`.
    #[link_name = "SDL_LogTrace"]
    pub fn LogTrace(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogVerbose`.
    #[link_name = "SDL_LogVerbose"]
    pub fn LogVerbose(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogDebug`.
    #[link_name = "SDL_LogDebug"]
    pub fn LogDebug(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogInfo`.
    #[link_name = "SDL_LogInfo"]
    pub fn LogInfo(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogWarn`.
    #[link_name = "SDL_LogWarn"]
    pub fn LogWarn(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogError`.
    #[link_name = "SDL_LogError"]
    pub fn LogError(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogCritical`.
    #[link_name = "SDL_LogCritical"]
    pub fn LogCritical(category: c_int, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogMessage`.
    #[link_name = "SDL_LogMessage"]
    pub fn LogMessage(category: c_int, priority: LogPriority, fmt: *const c_char, ...);
    /// SDL C binding `SDL_LogMessageV`.
    #[link_name = "SDL_LogMessageV"]
    pub fn LogMessageV(category: c_int, priority: LogPriority, fmt: *const c_char, ap: *mut c_void);
    /// SDL C binding `SDL_GetDefaultLogOutputFunction`.
    #[link_name = "SDL_GetDefaultLogOutputFunction"]
    pub fn GetDefaultLogOutputFunction() -> LogOutputFunction;
    /// SDL C binding `SDL_GetLogOutputFunction`.
    #[link_name = "SDL_GetLogOutputFunction"]
    pub fn GetLogOutputFunction(callback: *mut LogOutputFunction, userdata: *mut *mut c_void);
    /// SDL C binding `SDL_SetLogOutputFunction`.
    #[link_name = "SDL_SetLogOutputFunction"]
    pub fn SetLogOutputFunction(callback: LogOutputFunction, userdata: *mut c_void);
}
