//! Constant references to widely supported ANSI escape codes and helpers for building SGR, color, and cursor-movement sequences.
//! For more information, see: - <https://en.wikipedia.org/wiki/ANSI_escape_code> - <https://www.vt100.net/docs/vt102-ug/chapter5.html> - <https://invisible-island.net/xterm/ctlseqs/ctlseqs.html>
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::single_match,
    clippy::collapsible_match,
    clippy::collapsible_if,
    clippy::manual_ok_err,
    clippy::manual_map,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_range_contains,
    clippy::manual_strip,
    clippy::needless_late_init,
    clippy::needless_lifetimes,
    clippy::ptr_arg,
    clippy::redundant_pattern_matching,
    clippy::comparison_to_empty,
    clippy::len_zero
)]
#![warn(missing_docs)]

/// Bell character.
pub const BEL: &str = "\x07";
/// Backspace character.
pub const BS: &str = "\x08";
/// Escape character.
pub const ESC: &str = "\x1b";

// Fe escape sequences

/// Control Sequence Introducer (`ESC [`).
pub const CSI: &str = "\x1b[";
/// Operating System Command (`ESC ]`).
pub const OSC: &str = "\x1b]";
/// String Terminator (`ESC \`).
pub const ST: &str = "\x1b\\";

// CSI sequences

/// Cursor Up.
pub const CUU: &str = "A";
/// Cursor Down.
pub const CUD: &str = "B";
/// Cursor Forward.
pub const CUF: &str = "C";
/// Cursor Back.
pub const CUB: &str = "D";
/// Cursor Next Line.
pub const CNL: &str = "E";
/// Cursor Previous Line.
pub const CPL: &str = "F";
/// Cursor Horizontal Absolute.
pub const CHA: &str = "G";
/// Cursor Position.
pub const CUP: &str = "H";
/// Erase in Display.
pub const ED: &str = "J";
/// Erase in Line.
pub const EL: &str = "K";
/// Scroll Up.
pub const SU: &str = "S";
/// Scroll Down.
pub const SD: &str = "T";
/// Horizontal Vertical Position.
pub const HVP: &str = "f";
/// Select Graphic Rendition.
pub const SGR: &str = "m";
///
pub const AUX_ON: &str = "5i";
///
pub const AUX_OFF: &str = "4i";
/// Device Status Report.
pub const DSR: &str = "6n";

// CSI: private sequences

/// Save Current Cursor Position.
pub const SCP: &str = "s";
/// Restore Saved Cursor Position.
pub const RCP: &str = "u";
/// Auto Wrap Mode (Enabled).
pub const DECAWM_ON: &str = "?7h";
/// Auto Wrap Mode (Disabled).
pub const DECAWM_OFF: &str = "?7l";
/// Text Cursor Enable Mode (Visible).
pub const DECTCEM_SHOW: &str = "?25h";
/// Text Cursor Enable Mode (Invisible).
pub const DECTCEM_HIDE: &str = "?25l";
/// Alternate Screen Buffer (Enter).
pub const DECASB_ENTER: &str = "?1049h";
/// Alternate Screen Buffer (Exit).
pub const DECASB_EXIT: &str = "?1049l";

// SGR sequences

/// Reset all SGR attributes.
pub const RESET: &str = "0";
/// Bold text.
pub const BOLD: &str = "1";
/// Faint text.
pub const FAINT: &str = "2";
/// Italic text (not widely supported).
pub const ITALIC: &str = "3";
/// Underlined text.
pub const UNDERLINE: &str = "4";
/// Slow blink.
pub const BLINK_SLOW: &str = "5";
/// Rapid blink (not widely supported).
pub const BLINK_RAPID: &str = "6";
/// Inverted colors (reverse video).
pub const INVERT: &str = "7";
/// Hidden text (not widely supported).
pub const HIDE: &str = "8";
/// Strikethrough text.
pub const STRIKE: &str = "9";
/// Primary font.
pub const FONT_PRIMARY: &str = "10";
/// Alternate font 1.
pub const FONT_ALT1: &str = "11";
/// Alternate font 2.
pub const FONT_ALT2: &str = "12";
/// Alternate font 3.
pub const FONT_ALT3: &str = "13";
/// Alternate font 4.
pub const FONT_ALT4: &str = "14";
/// Alternate font 5.
pub const FONT_ALT5: &str = "15";
/// Alternate font 6.
pub const FONT_ALT6: &str = "16";
/// Alternate font 7.
pub const FONT_ALT7: &str = "17";
/// Alternate font 8.
pub const FONT_ALT8: &str = "18";
/// Alternate font 9.
pub const FONT_ALT9: &str = "19";
/// Fraktur font (rarely supported).
pub const FONT_FRAKTUR: &str = "20";
/// Doubly underlined text (may be interpreted as disable bold).
pub const UNDERLINE_DOUBLE: &str = "21";
/// Disable bold and faint.
pub const NO_BOLD_FAINT: &str = "22";
/// Disable italic and blackletter.
pub const NO_ITALIC_BLACKLETTER: &str = "23";
/// Disable underline.
pub const NO_UNDERLINE: &str = "24";
/// Disable blink.
pub const NO_BLINK: &str = "25";
/// Proportional spacing.
pub const PROPORTIONAL_SPACING: &str = "26";
/// Disable reverse video.
pub const NO_REVERSE: &str = "27";
/// Disable hidden text.
pub const NO_HIDE: &str = "28";
/// Disable strikethrough.
pub const NO_STRIKE: &str = "29";

/// Foreground black.
pub const FG_BLACK: &str = "30";
/// Foreground red.
pub const FG_RED: &str = "31";
/// Foreground green.
pub const FG_GREEN: &str = "32";
/// Foreground yellow.
pub const FG_YELLOW: &str = "33";
/// Foreground blue.
pub const FG_BLUE: &str = "34";
/// Foreground magenta.
pub const FG_MAGENTA: &str = "35";
/// Foreground cyan.
pub const FG_CYAN: &str = "36";
/// Foreground white.
pub const FG_WHITE: &str = "37";
/// Extended foreground color selector.
pub const FG_COLOR: &str = "38";
/// 8-bit foreground color selector; followed by `;n` where `n` is 0..=255.
pub const FG_COLOR_8_BIT: &str = "38;5";
/// 24-bit foreground color selector; followed by `;r;g;b`.
pub const FG_COLOR_24_BIT: &str = "38;2";
/// Default foreground color.
pub const FG_DEFAULT: &str = "39";

/// Background black.
pub const BG_BLACK: &str = "40";
/// Background red.
pub const BG_RED: &str = "41";
/// Background green.
pub const BG_GREEN: &str = "42";
/// Background yellow.
pub const BG_YELLOW: &str = "43";
/// Background blue.
pub const BG_BLUE: &str = "44";
/// Background magenta.
pub const BG_MAGENTA: &str = "45";
/// Background cyan.
pub const BG_CYAN: &str = "46";
/// Background white.
pub const BG_WHITE: &str = "47";
/// Extended background color selector.
pub const BG_COLOR: &str = "48";
/// 8-bit background color selector; followed by `;n` where `n` is 0..=255.
pub const BG_COLOR_8_BIT: &str = "48;5";
/// 24-bit background color selector; followed by `;r;g;b`.
pub const BG_COLOR_24_BIT: &str = "48;2";
/// Default background color.
pub const BG_DEFAULT: &str = "49";

/// Disable proportional spacing.
pub const NO_PROPORTIONAL_SPACING: &str = "50";
/// Framed text.
pub const FRAMED: &str = "51";
/// Encircled text.
pub const ENCIRCLED: &str = "52";
/// Overlined text.
pub const OVERLINED: &str = "53";
/// Disable frame and encircle.
pub const NO_FRAME_ENCIRCLE: &str = "54";
/// Disable overline.
pub const NO_OVERLINE: &str = "55";

// SGR: non-standard bright colors

/// Bright foreground black (grey).
pub const FG_BRIGHT_BLACK: &str = "90";
/// Bright foreground red.
pub const FG_BRIGHT_RED: &str = "91";
/// Bright foreground green.
pub const FG_BRIGHT_GREEN: &str = "92";
/// Bright foreground yellow.
pub const FG_BRIGHT_YELLOW: &str = "93";
/// Bright foreground blue.
pub const FG_BRIGHT_BLUE: &str = "94";
/// Bright foreground magenta.
pub const FG_BRIGHT_MAGENTA: &str = "95";
/// Bright foreground cyan.
pub const FG_BRIGHT_CYAN: &str = "96";
/// Bright foreground white.
pub const FG_BRIGHT_WHITE: &str = "97";

/// Bright background black (grey).
pub const BG_BRIGHT_BLACK: &str = "100";
/// Bright background red.
pub const BG_BRIGHT_RED: &str = "101";
/// Bright background green.
pub const BG_BRIGHT_GREEN: &str = "102";
/// Bright background yellow.
pub const BG_BRIGHT_YELLOW: &str = "103";
/// Bright background blue.
pub const BG_BRIGHT_BLUE: &str = "104";
/// Bright background magenta.
pub const BG_BRIGHT_MAGENTA: &str = "105";
/// Bright background cyan.
pub const BG_BRIGHT_CYAN: &str = "106";
/// Bright background white.
pub const BG_BRIGHT_WHITE: &str = "107";

// Fp Escape sequences

/// DEC Save Cursor.
pub const DECSC: &str = "\x1b7";
/// DEC Restore Cursor.
pub const DECRC: &str = "\x1b8";

// OSC sequences

/// Window title selector; followed by `;<text>` and `ST`.
pub const WINDOW_TITLE: &str = "2";
/// Hyperlink selector; followed by `;[params];<URI>` and `ST`, closed by `OSC HYPERLINK ";;" ST`.
pub const HYPERLINK: &str = "8";
/// Clipboard selector; followed by `;c;<Base64-encoded string>` and `ST`.
pub const CLIPBOARD: &str = "52";

/// Buffer size sufficient for any cursor movement helper, including `move_cursor`, for all values representable by `int`. SGR and color helpers depend on the lengths of their string arguments and have no fixed maximum buffer size.
pub const CURSOR_SEQUENCE_BUF_MAX: usize = 4 + 6 * std::mem::size_of::<isize>();

/// Copies `text` into `buf` and returns the written prefix as a string.
fn copy_to_buf<'a>(buf: &'a mut [u8], text: &str) -> &'a str {
    let bytes = text.as_bytes();
    let mut count = bytes.len();
    if count > buf.len() {
        count = buf.len();
    }
    let mut i: usize = 0;
    while i < count {
        buf[i] = bytes[i];
        i += 1;
    }
    match std::str::from_utf8(&buf[..count]) {
        Ok(value) => return value,
        Err(_) => return "",
    }
}

/// Returns an SGR sequence for `code`, allocating the result.
pub fn sgr_alloc(code: &str) -> String {
    return format!("{}{}{}", CSI, code, SGR);
}

/// Writes an SGR sequence for `code` into `buf` and returns the written slice.
pub fn sgr_buf<'a>(buf: &'a mut [u8], code: &str) -> &'a str {
    let text = sgr_alloc(code);
    return copy_to_buf(buf, &text);
}

/// Returns an SGR sequence for `code` (allocating alias of [`sgr_alloc`]).
pub fn sgr(code: &str) -> String {
    return sgr_alloc(code);
}

/// Wraps `text` in an SGR style and resets the style afterward, allocating the result.
pub fn color_alloc<T: std::fmt::Display>(text: T, codes: &str) -> String {
    return format!("{}{}{}{}{}{}{}", CSI, codes, SGR, text, CSI, RESET, SGR);
}

/// Writes `text` wrapped in an SGR style into `buf` and returns the written slice.
pub fn color_buf<'a, T: std::fmt::Display>(buf: &'a mut [u8], text: T, codes: &str) -> &'a str {
    let value = color_alloc(text, codes);
    return copy_to_buf(buf, &value);
}

/// Wraps `text` in an SGR style and resets the style afterward (allocating alias of [`color_alloc`]).
/// `codes` may contain multiple semicolon-separated SGR parameters, such as `BOLD + ";" + FG_RED` or `FG_COLOR_24_BIT + ";255;0;0"`.
pub fn color<T: std::fmt::Display>(text: T, codes: &str) -> String {
    return color_alloc(text, codes);
}

/// Returns a sequence that clears the screen and moves the cursor to the home position.
pub fn clear_screen() -> &'static str {
    return "\x1b[2J\x1b[H";
}

/// Returns a sequence that clears the entire current line.
pub fn clear_line() -> &'static str {
    return "\x1b[2K";
}

/// Returns a sequence that clears from the cursor to the end of the line.
pub fn clear_to_end_of_line() -> &'static str {
    return "\x1b[0K";
}

/// Returns a sequence that clears from the start of the line to the cursor.
pub fn clear_to_start_of_line() -> &'static str {
    return "\x1b[1K";
}

/// Returns a sequence that clears from the cursor to the end of the display.
pub fn clear_display_to_end() -> &'static str {
    return "\x1b[0J";
}

/// Returns a sequence that hides the text cursor.
pub fn hide_cursor() -> &'static str {
    return "\x1b[?25l";
}

/// Returns a sequence that shows the text cursor.
pub fn show_cursor() -> &'static str {
    return "\x1b[?25h";
}

/// Returns a sequence that enters the alternate screen buffer.
pub fn enter_alt_screen() -> &'static str {
    return "\x1b[?1049h";
}

/// Returns a sequence that exits the alternate screen buffer.
pub fn exit_alt_screen() -> &'static str {
    return "\x1b[?1049l";
}

/// Returns a sequence that moves the cursor to `row` and `column`, allocating the result.
pub fn move_cursor_alloc(row: i64, column: i64) -> String {
    return format!("{}{};{}{}", CSI, row, column, CUP);
}

/// Writes a cursor-position sequence for `row` and `column` into `buf`.
pub fn move_cursor_buf<'a>(buf: &'a mut [u8], row: i64, column: i64) -> &'a str {
    let text = move_cursor_alloc(row, column);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-position sequence (allocating alias of [`move_cursor_alloc`]).
pub fn move_cursor(row: i64, column: i64) -> String {
    return move_cursor_alloc(row, column);
}

/// Returns a sequence that moves the cursor up by `count`, allocating the result.
pub fn move_cursor_up_alloc(count: i64) -> String {
    return format!("{}{}{}", CSI, count, CUU);
}

/// Writes a cursor-up sequence for `count` into `buf`.
pub fn move_cursor_up_buf<'a>(buf: &'a mut [u8], count: i64) -> &'a str {
    let text = move_cursor_up_alloc(count);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-up sequence (allocating alias of [`move_cursor_up_alloc`]).
pub fn move_cursor_up(count: i64) -> String {
    return move_cursor_up_alloc(count);
}

/// Returns a sequence that moves the cursor down by `count`, allocating the result.
pub fn move_cursor_down_alloc(count: i64) -> String {
    return format!("{}{}{}", CSI, count, CUD);
}

/// Writes a cursor-down sequence for `count` into `buf`.
pub fn move_cursor_down_buf<'a>(buf: &'a mut [u8], count: i64) -> &'a str {
    let text = move_cursor_down_alloc(count);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-down sequence (allocating alias of [`move_cursor_down_alloc`]).
pub fn move_cursor_down(count: i64) -> String {
    return move_cursor_down_alloc(count);
}

/// Returns a sequence that moves the cursor forward by `count`, allocating the result.
pub fn move_cursor_forward_alloc(count: i64) -> String {
    return format!("{}{}{}", CSI, count, CUF);
}

/// Writes a cursor-forward sequence for `count` into `buf`.
pub fn move_cursor_forward_buf<'a>(buf: &'a mut [u8], count: i64) -> &'a str {
    let text = move_cursor_forward_alloc(count);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-forward sequence (allocating alias of [`move_cursor_forward_alloc`]).
pub fn move_cursor_forward(count: i64) -> String {
    return move_cursor_forward_alloc(count);
}

/// Returns a sequence that moves the cursor backward by `count`, allocating the result.
pub fn move_cursor_backward_alloc(count: i64) -> String {
    return format!("{}{}{}", CSI, count, CUB);
}

/// Writes a cursor-backward sequence for `count` into `buf`.
pub fn move_cursor_backward_buf<'a>(buf: &'a mut [u8], count: i64) -> &'a str {
    let text = move_cursor_backward_alloc(count);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-backward sequence (allocating alias of [`move_cursor_backward_alloc`]).
pub fn move_cursor_backward(count: i64) -> String {
    return move_cursor_backward_alloc(count);
}

/// Returns a sequence that moves the cursor to the previous line `count` times, allocating the result.
pub fn move_cursor_previous_line_alloc(count: i64) -> String {
    return format!("{}{}{}", CSI, count, CPL);
}

/// Writes a cursor-previous-line sequence for `count` into `buf`.
pub fn move_cursor_previous_line_buf<'a>(buf: &'a mut [u8], count: i64) -> &'a str {
    let text = move_cursor_previous_line_alloc(count);
    return copy_to_buf(buf, &text);
}

/// Returns a cursor-previous-line sequence (allocating alias of [`move_cursor_previous_line_alloc`]).
pub fn move_cursor_previous_line(count: i64) -> String {
    return move_cursor_previous_line_alloc(count);
}

/// Returns a sequence that saves the current cursor position.
pub fn save_cursor() -> &'static str {
    return "\x1b[s";
}

/// Returns a sequence that restores the saved cursor position.
pub fn restore_cursor() -> &'static str {
    return "\x1b[u";
}

/// Returns a sequence that disables automatic line wrapping.
pub fn disable_auto_wrap() -> &'static str {
    return "\x1b[?7l";
}

/// Returns a sequence that enables automatic line wrapping.
pub fn enable_auto_wrap() -> &'static str {
    return "\x1b[?7h";
}

#[cfg(test)]
mod ansi_test;
