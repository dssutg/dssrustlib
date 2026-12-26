use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct PenID(pub u32);

/// SDL constant `PEN_MOUSEID`.
pub const PEN_MOUSEID: MouseID = MouseID(4294967294);

/// SDL constant `PEN_TOUCHID`.
pub const PEN_TOUCHID: TouchID = TouchID(18446744073709551614);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PenInputFlags(pub u32);
impl PenInputFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for PenInputFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for PenInputFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for PenInputFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for PenInputFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for PenInputFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for PenInputFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for PenInputFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `PenInputFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PenInputFlag {
    /// pen is pressed down
    DOWN = 0,
    /// button 1 is pressed
    BUTTON_1 = 1,
    /// button 2 is pressed
    BUTTON_2 = 2,
    /// button 3 is pressed
    BUTTON_3 = 3,
    /// button 4 is pressed
    BUTTON_4 = 4,
    /// button 5 is pressed
    BUTTON_5 = 5,
    /// eraser tip is used
    ERASER_TIP = 30,
    /// pen is in proximity (since SDL 3.4.0)
    IN_PROXIMITY = 31,
}

/// SDL enum `PenAxis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PenAxis {
    /// Enumerator `PRESSURE`.
    PRESSURE = 0,
    /// Pen pressure. Unidirectional: 0 to 1.0
    XTILT = 1,
    /// Pen horizontal tilt angle. Bidirectional: -90.0 to 90.0 (left-to-right).
    YTILT = 2,
    /// Pen vertical tilt angle. Bidirectional: -90.0 to 90.0 (top-to-down).
    DISTANCE = 3,
    /// Pen distance to drawing surface. Unidirectional: 0.0 to 1.0
    ROTATION = 4,
    /// Pen barrel rotation. Bidirectional: -180 to 179.9 (clockwise, 0 is facing up, -180.0 is facing down).
    SLIDER = 5,
    /// Pen finger wheel or slider (e.g., Airbrush Pen). Unidirectional: 0 to 1.0
    TANGENTIAL_PRESSURE = 6,
}

/// SDL enum `PenDeviceType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PenDeviceType {
    /// Not a valid pen device.
    INVALID = -1,
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Don't know specifics of this pen.
    DIRECT = 1,
    /// Pen touches display.
    INDIRECT = 2,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetPenDeviceType`.
    #[link_name = "SDL_GetPenDeviceType"]
    pub fn GetPenDeviceType(instance_id: PenID) -> PenDeviceType;
}
