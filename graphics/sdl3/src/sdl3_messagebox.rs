use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MessageBoxFlags(pub u32);
impl MessageBoxFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for MessageBoxFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for MessageBoxFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for MessageBoxFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for MessageBoxFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for MessageBoxFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for MessageBoxFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for MessageBoxFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `MessageBoxFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MessageBoxFlag {
    /// error dialog
    ERROR = 4,
    /// warning dialog
    WARNING = 5,
    /// informational dialog
    INFORMATION = 6,
    /// buttons placed left to right
    BUTTONS_LEFT_TO_RIGHT = 7,
    /// buttons placed right to left
    BUTTONS_RIGHT_TO_LEFT = 8,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MessageBoxButtonFlags(pub u32);
impl MessageBoxButtonFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for MessageBoxButtonFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for MessageBoxButtonFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for MessageBoxButtonFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for MessageBoxButtonFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for MessageBoxButtonFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for MessageBoxButtonFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for MessageBoxButtonFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `MessageBoxButtonFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MessageBoxButtonFlag {
    /// Marks the default button when return is hit
    RETURNKEY_DEFAULT = 0,
    /// Marks the default button when return is hit
    ESCAPEKEY_DEFAULT = 1,
}

/// SDL struct `MessageBoxButtonData`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageBoxButtonData {
    /// Field `flags`.
    pub flags: MessageBoxButtonFlags,
    /// User defined button id (value returned via SDL_ShowMessageBox)
    pub buttonID: c_int,
    /// The UTF-8 button text
    pub text: *const c_char,
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct MessageBoxColor {
    /// `r` component.
    pub r: u8,
    /// `g` component.
    pub g: u8,
    /// `b` component.
    pub b: u8,
}

/// SDL enum `MessageBoxColorType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MessageBoxColorType {
    /// Enumerator `BACKGROUND`.
    BACKGROUND = 0,
    /// Enumerator `TEXT`.
    TEXT = 1,
    /// Enumerator `BUTTON_BORDER`.
    BUTTON_BORDER = 2,
    /// Enumerator `BUTTON_BACKGROUND`.
    BUTTON_BACKGROUND = 3,
    /// Enumerator `BUTTON_SELECTED`.
    BUTTON_SELECTED = 4,
}

/// SDL struct `MessageBoxColorScheme`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageBoxColorScheme {
    /// Field `colors`.
    pub colors: [MessageBoxColor; 5],
}

/// SDL struct `MessageBoxData`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageBoxData {
    /// Field `flags`.
    pub flags: MessageBoxFlags,
    /// Parent window, can be NULL
    pub window: *mut Window,
    /// UTF-8 title
    pub title: *const c_char,
    /// UTF-8 message text
    pub message: *const c_char,
    /// Field `numbuttons`.
    pub numbuttons: c_int,
    /// Field `buttons`.
    pub buttons: *mut MessageBoxButtonData,
    /// MessageBoxColorScheme, can be NULL to use system settings
    pub colorScheme: *mut MessageBoxColorScheme,
}

unsafe extern "C" {
    /// SDL C binding `SDL_ShowMessageBox`.
    #[link_name = "SDL_ShowMessageBox"]
    pub fn ShowMessageBox(messageboxdata: *mut MessageBoxData, buttonid: *mut c_int) -> bool;
    /// SDL C binding `SDL_ShowSimpleMessageBox`.
    #[link_name = "SDL_ShowSimpleMessageBox"]
    pub fn ShowSimpleMessageBox(
        flags: MessageBoxFlags,
        title: *const c_char,
        message: *const c_char,
        window: *mut Window,
    ) -> bool;
}
