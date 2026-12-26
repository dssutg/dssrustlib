use crate::*;

/// SDL struct `DateTime`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DateTime {
    /// Year
    pub year: c_int,
    /// Month [01-12]
    pub month: c_int,
    /// Day of the month [01-31]
    pub day: c_int,
    /// Hour [0-23]
    pub hour: c_int,
    /// Minute [0-59]
    pub minute: c_int,
    /// Seconds [0-60]
    pub second: c_int,
    /// Nanoseconds [0-999999999]
    pub nanosecond: c_int,
    /// Day of the week [0-6] (0 being Sunday)
    pub day_of_week: c_int,
    /// Seconds east of UTC
    pub utc_offset: c_int,
}

/// SDL enum `DateFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DateFormat {
    /// Year/Month/Day
    YYYYMMDD = 0,
    /// Day/Month/Year
    DDMMYYYY = 1,
    /// Month/Day/Year
    MMDDYYYY = 2,
}

/// SDL enum `TimeFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TimeFormat {
    /// 24 hour time
    HR24 = 0,
    /// 12 hour time
    HR12 = 1,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetDateTimeLocalePreferences`.
    #[link_name = "SDL_GetDateTimeLocalePreferences"]
    pub fn GetDateTimeLocalePreferences(
        dateFormat: *mut DateFormat,
        timeFormat: *mut TimeFormat,
    ) -> bool;
    /// SDL C binding `SDL_GetCurrentTime`.
    #[link_name = "SDL_GetCurrentTime"]
    pub fn GetCurrentTime(ticks: *mut Time) -> bool;
    /// SDL C binding `SDL_TimeToDateTime`.
    #[link_name = "SDL_TimeToDateTime"]
    pub fn TimeToDateTime(ticks: Time, dt: *mut DateTime, localTime: bool) -> bool;
    /// SDL C binding `SDL_DateTimeToTime`.
    #[link_name = "SDL_DateTimeToTime"]
    pub fn DateTimeToTime(dt: *mut DateTime, ticks: *mut Time) -> bool;
    /// SDL C binding `SDL_TimeToWindows`.
    #[link_name = "SDL_TimeToWindows"]
    pub fn TimeToWindows(ticks: Time, dwLowDateTime: *mut u32, dwHighDateTime: *mut u32);
    /// SDL C binding `SDL_TimeFromWindows`.
    #[link_name = "SDL_TimeFromWindows"]
    pub fn TimeFromWindows(dwLowDateTime: u32, dwHighDateTime: u32) -> Time;
    /// SDL C binding `SDL_GetDaysInMonth`.
    #[link_name = "SDL_GetDaysInMonth"]
    pub fn GetDaysInMonth(year: c_int, month: c_int) -> c_int;
    /// SDL C binding `SDL_GetDayOfYear`.
    #[link_name = "SDL_GetDayOfYear"]
    pub fn GetDayOfYear(year: c_int, month: c_int, day: c_int) -> c_int;
    /// SDL C binding `SDL_GetDayOfWeek`.
    #[link_name = "SDL_GetDayOfWeek"]
    pub fn GetDayOfWeek(year: c_int, month: c_int, day: c_int) -> c_int;
}
