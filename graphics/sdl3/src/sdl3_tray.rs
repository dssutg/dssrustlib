use crate::*;

/// SDL struct `Tray`.
#[repr(C)]
pub struct Tray {
    _private: [u8; 0],
}

/// SDL struct `TrayMenu`.
#[repr(C)]
pub struct TrayMenu {
    _private: [u8; 0],
}

/// SDL struct `TrayEntry`.
#[repr(C)]
pub struct TrayEntry {
    _private: [u8; 0],
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TrayEntryFlags(pub u32);
impl TrayEntryFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for TrayEntryFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for TrayEntryFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for TrayEntryFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for TrayEntryFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for TrayEntryFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for TrayEntryFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for TrayEntryFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `TrayEntryFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum TrayEntryFlag {
    /// Make the entry a simple button. Required.
    BUTTON = 0,
    /// Make the entry a checkbox. Required.
    CHECKBOX = 1,
    /// Prepare the entry to have a submenu. Required
    SUBMENU = 2,
    /// Make the entry disabled. Optional.
    DISABLED = 31,
    /// Make the entry checked. This is valid only for checkboxes. Optional.
    CHECKED = 30,
}

/// Make the entry a simple button. Required.
pub const TRAYENTRY_BUTTON: TrayEntryFlags = TrayEntryFlags(1);

/// Make the entry a checkbox. Required.
pub const TRAYENTRY_CHECKBOX: TrayEntryFlags = TrayEntryFlags(2);

/// Prepare the entry to have a submenu. Required
pub const TRAYENTRY_SUBMENU: TrayEntryFlags = TrayEntryFlags(4);

/// Make the entry disabled. Optional.
pub const TRAYENTRY_DISABLED: TrayEntryFlags = TrayEntryFlags(2147483648);

/// Make the entry checked. This is valid only for checkboxes. Optional.
pub const TRAYENTRY_CHECKED: TrayEntryFlags = TrayEntryFlags(1073741824);

/// Callback type `TrayCallback`.
pub type TrayCallback = Option<unsafe extern "C" fn(userdata: *mut c_void, entry: *mut TrayEntry)>;

unsafe extern "C" {
    /// SDL C binding `SDL_CreateTray`.
    #[link_name = "SDL_CreateTray"]
    pub fn CreateTray(icon: *mut Surface, tooltip: *const c_char) -> *mut Tray;
    /// SDL C binding `SDL_SetTrayIcon`.
    #[link_name = "SDL_SetTrayIcon"]
    pub fn SetTrayIcon(tray: *mut Tray, icon: *mut Surface);
    /// SDL C binding `SDL_SetTrayTooltip`.
    #[link_name = "SDL_SetTrayTooltip"]
    pub fn SetTrayTooltip(tray: *mut Tray, tooltip: *const c_char);
    /// SDL C binding `SDL_CreateTrayMenu`.
    #[link_name = "SDL_CreateTrayMenu"]
    pub fn CreateTrayMenu(tray: *mut Tray) -> *mut TrayMenu;
    /// SDL C binding `SDL_CreateTraySubmenu`.
    #[link_name = "SDL_CreateTraySubmenu"]
    pub fn CreateTraySubmenu(entry: *mut TrayEntry) -> *mut TrayMenu;
    /// SDL C binding `SDL_GetTrayMenu`.
    #[link_name = "SDL_GetTrayMenu"]
    pub fn GetTrayMenu(tray: *mut Tray) -> *mut TrayMenu;
    /// SDL C binding `SDL_GetTraySubmenu`.
    #[link_name = "SDL_GetTraySubmenu"]
    pub fn GetTraySubmenu(entry: *mut TrayEntry) -> *mut TrayMenu;
    /// SDL C binding `SDL_GetTrayEntries`.
    #[link_name = "SDL_GetTrayEntries"]
    pub fn GetTrayEntries(menu: *mut TrayMenu, size: *mut c_int) -> *mut *mut TrayEntry;
    /// SDL C binding `SDL_RemoveTrayEntry`.
    #[link_name = "SDL_RemoveTrayEntry"]
    pub fn RemoveTrayEntry(entry: *mut TrayEntry);
    /// SDL C binding `SDL_InsertTrayEntryAt`.
    #[link_name = "SDL_InsertTrayEntryAt"]
    pub fn InsertTrayEntryAt(
        menu: *mut TrayMenu,
        pos: c_int,
        label: *const c_char,
        flags: TrayEntryFlags,
    ) -> *mut TrayEntry;
    /// SDL C binding `SDL_SetTrayEntryLabel`.
    #[link_name = "SDL_SetTrayEntryLabel"]
    pub fn SetTrayEntryLabel(entry: *mut TrayEntry, label: *const c_char);
    /// SDL C binding `SDL_GetTrayEntryLabel`.
    #[link_name = "SDL_GetTrayEntryLabel"]
    pub fn GetTrayEntryLabel(entry: *mut TrayEntry) -> *const c_char;
    /// SDL C binding `SDL_SetTrayEntryChecked`.
    #[link_name = "SDL_SetTrayEntryChecked"]
    pub fn SetTrayEntryChecked(entry: *mut TrayEntry, checked: bool);
    /// SDL C binding `SDL_GetTrayEntryChecked`.
    #[link_name = "SDL_GetTrayEntryChecked"]
    pub fn GetTrayEntryChecked(entry: *mut TrayEntry) -> bool;
    /// SDL C binding `SDL_SetTrayEntryEnabled`.
    #[link_name = "SDL_SetTrayEntryEnabled"]
    pub fn SetTrayEntryEnabled(entry: *mut TrayEntry, enabled: bool);
    /// SDL C binding `SDL_GetTrayEntryEnabled`.
    #[link_name = "SDL_GetTrayEntryEnabled"]
    pub fn GetTrayEntryEnabled(entry: *mut TrayEntry) -> bool;
    /// SDL C binding `SDL_SetTrayEntryCallback`.
    #[link_name = "SDL_SetTrayEntryCallback"]
    pub fn SetTrayEntryCallback(
        entry: *mut TrayEntry,
        callback: TrayCallback,
        userdata: *mut c_void,
    );
    /// SDL C binding `SDL_ClickTrayEntry`.
    #[link_name = "SDL_ClickTrayEntry"]
    pub fn ClickTrayEntry(entry: *mut TrayEntry);
    /// SDL C binding `SDL_DestroyTray`.
    #[link_name = "SDL_DestroyTray"]
    pub fn DestroyTray(tray: *mut Tray);
    /// SDL C binding `SDL_GetTrayEntryParent`.
    #[link_name = "SDL_GetTrayEntryParent"]
    pub fn GetTrayEntryParent(entry: *mut TrayEntry) -> *mut TrayMenu;
    /// SDL C binding `SDL_GetTrayMenuParentEntry`.
    #[link_name = "SDL_GetTrayMenuParentEntry"]
    pub fn GetTrayMenuParentEntry(menu: *mut TrayMenu) -> *mut TrayEntry;
    /// SDL C binding `SDL_GetTrayMenuParentTray`.
    #[link_name = "SDL_GetTrayMenuParentTray"]
    pub fn GetTrayMenuParentTray(menu: *mut TrayMenu) -> *mut Tray;
    /// SDL C binding `SDL_UpdateTrays`.
    #[link_name = "SDL_UpdateTrays"]
    pub fn UpdateTrays();
}
