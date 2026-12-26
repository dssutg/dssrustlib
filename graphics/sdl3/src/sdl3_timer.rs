use crate::*;

/// SDL constant `MS_PER_SECOND`.
pub const MS_PER_SECOND: u64 = 1000;

/// SDL constant `US_PER_SECOND`.
pub const US_PER_SECOND: u64 = 1000000;

/// SDL constant `NS_PER_SECOND`.
pub const NS_PER_SECOND: u64 = 1000000000;

/// SDL constant `NS_PER_MS`.
pub const NS_PER_MS: u64 = 1000000;

/// SDL constant `NS_PER_US`.
pub const NS_PER_US: u64 = 1000;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct TimerID(pub u32);

/// Callback type `TimerCallback`.
pub type TimerCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, timerID: TimerID, interval: u32) -> u32>;

/// Callback type `NSTimerCallback`.
pub type NSTimerCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, timerID: TimerID, interval: u64) -> u64>;

/// Converts seconds to nanoseconds.
pub fn SECONDS_TO_NS(S: u64) -> u64 {
    return S * NS_PER_SECOND;
}
/// Converts nanoseconds to seconds.
pub fn NS_TO_SECONDS(NS: u64) -> u64 {
    return NS / NS_PER_SECOND;
}
/// Converts milliseconds to nanoseconds.
pub fn MS_TO_NS(MS: u64) -> u64 {
    return MS * NS_PER_MS;
}
/// Converts nanoseconds to milliseconds.
pub fn NS_TO_MS(NS: u64) -> u64 {
    return NS / NS_PER_MS;
}
/// Converts microseconds to nanoseconds.
pub fn US_TO_NS(US: u64) -> u64 {
    return US * NS_PER_US;
}
/// Converts nanoseconds to microseconds.
pub fn NS_TO_US(NS: u64) -> u64 {
    return NS / NS_PER_US;
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetTicks`.
    #[link_name = "SDL_GetTicks"]
    pub fn GetTicks() -> u64;
    /// SDL C binding `SDL_GetTicksNS`.
    #[link_name = "SDL_GetTicksNS"]
    pub fn GetTicksNS() -> u64;
    /// SDL C binding `SDL_GetPerformanceCounter`.
    #[link_name = "SDL_GetPerformanceCounter"]
    pub fn GetPerformanceCounter() -> u64;
    /// SDL C binding `SDL_GetPerformanceFrequency`.
    #[link_name = "SDL_GetPerformanceFrequency"]
    pub fn GetPerformanceFrequency() -> u64;
    /// SDL C binding `SDL_Delay`.
    #[link_name = "SDL_Delay"]
    pub fn Delay(ms: u32);
    /// SDL C binding `SDL_DelayNS`.
    #[link_name = "SDL_DelayNS"]
    pub fn DelayNS(ns: u64);
    /// SDL C binding `SDL_DelayPrecise`.
    #[link_name = "SDL_DelayPrecise"]
    pub fn DelayPrecise(ns: u64);
    /// SDL C binding `SDL_AddTimer`.
    #[link_name = "SDL_AddTimer"]
    pub fn AddTimer(interval: u32, callback: TimerCallback, userdata: *mut c_void) -> TimerID;
    /// SDL C binding `SDL_AddTimerNS`.
    #[link_name = "SDL_AddTimerNS"]
    pub fn AddTimerNS(interval: u64, callback: NSTimerCallback, userdata: *mut c_void) -> TimerID;
    /// SDL C binding `SDL_RemoveTimer`.
    #[link_name = "SDL_RemoveTimer"]
    pub fn RemoveTimer(id: TimerID) -> bool;
}
