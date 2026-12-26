use crate::*;

/// SDL enum `PowerState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PowerState {
    /// error determining power status
    ERROR = -1,
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// cannot determine power status
    ON_BATTERY = 1,
    /// Not plugged in, running on the battery
    NO_BATTERY = 2,
    /// Plugged in, no battery available
    CHARGING = 3,
    /// Plugged in, charging battery
    CHARGED = 4,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetPowerInfo`.
    #[link_name = "SDL_GetPowerInfo"]
    pub fn GetPowerInfo(seconds: *mut c_int, percent: *mut c_int) -> PowerState;
}
