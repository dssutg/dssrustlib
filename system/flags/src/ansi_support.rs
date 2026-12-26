//! Private ANSI SGR support inlined for the flags crate.
#![allow(dead_code)]

pub(crate) const ESC: &str = "\x1b";
pub(crate) const CSI: &str = "\x1b[";
pub(crate) const SGR: &str = "m";
pub(crate) const RESET: &str = "0";
pub(crate) const BOLD: &str = "1";
pub(crate) const FAINT: &str = "2";
pub(crate) const ITALIC: &str = "3";
pub(crate) const UNDERLINE: &str = "4";
pub(crate) const FG_YELLOW: &str = "33";
pub(crate) const FG_BLUE: &str = "34";
pub(crate) const FG_MAGENTA: &str = "35";
pub(crate) const FG_CYAN: &str = "36";
pub(crate) const FG_GREEN: &str = "32";
pub(crate) const FG_BRIGHT_RED: &str = "91";
pub(crate) const FG_BRIGHT_GREEN: &str = "92";
pub(crate) const FG_BRIGHT_CYAN: &str = "96";

pub(crate) fn sgr_alloc(code: &str) -> String {
    return format!("{}{}{}", CSI, code, SGR);
}
