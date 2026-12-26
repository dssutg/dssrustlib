//! Color modes, ANSI style palettes, and the `color_code` helper.

use std::borrow::Cow;

use crate::ansi_support;

/// Controls whether command-line usage and errors emit ANSI color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color_Mode {
    /// Never emit ANSI escape sequences.
    Never,
    /// Emit ANSI sequences only for terminal streams without `NO_COLOR`.
    Auto,
    /// Emit ANSI sequences regardless of the stream or `NO_COLOR`.
    Always,
}

/// Text style to combine with a foreground color in [`color_code`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color_Style {
    /// No style code; return the color unchanged.
    Normal,
    /// Bold text (`1`).
    Bold,
    /// Faint text (`2`).
    Faint,
    /// Italic text (`3`).
    Italic,
    /// Underlined text (`4`).
    Underline,
}

/// Combines an ANSI foreground color code with a text style.
/// The result is an SGR code suitable for a [`Color_Palette`] field.
pub fn color_code(color: &str, style: Color_Style) -> String {
    let style_code: &str;
    match style {
        Color_Style::Normal => return color.to_string(),
        Color_Style::Bold => style_code = ansi_support::BOLD,
        Color_Style::Faint => style_code = ansi_support::FAINT,
        Color_Style::Italic => style_code = ansi_support::ITALIC,
        Color_Style::Underline => style_code = ansi_support::UNDERLINE,
    }
    return format!("{};{}", style_code, color);
}

/// Defines the ANSI SGR styles used by command-line usage and error output.
/// Each field is an SGR code or a semicolon-separated sequence of codes, such as `color_code(ansi::FG_YELLOW, Color_Style::Bold)`. The reset field is applied after each styled section.
/// Rust's `String` cannot be used in a `const`, so the fields use `Cow<'static, str>`: the default palette borrows static literals while custom palettes can own strings returned by [`color_code`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Color_Palette {
    /// Reset sequence applied after each styled section.
    pub reset: Cow<'static, str>,
    /// Style for headings such as `Usage:` and `Flags:`.
    pub heading: Cow<'static, str>,
    /// Style for program and flag identifiers.
    pub identifier: Cow<'static, str>,
    /// Style for type placeholders.
    pub placeholder: Cow<'static, str>,
    /// Style for secondary metadata such as `, required`.
    pub secondary: Cow<'static, str>,
    /// Style for error labels.
    pub error: Cow<'static, str>,
}

/// The default palette used by `write_usage`, `print_errors`, and `parse_or_exit`.
pub const DEFAULT_COLOR_PALETTE: Color_Palette = Color_Palette {
    reset: Cow::Borrowed(ansi_support::RESET),
    heading: Cow::Borrowed("1;92"),
    identifier: Cow::Borrowed("1;96"),
    placeholder: Cow::Borrowed("36"),
    secondary: Cow::Borrowed("2"),
    error: Cow::Borrowed("1;91"),
};

pub(crate) fn palette_text<'a>(value: &'a Cow<'static, str>) -> &'a str {
    match value {
        Cow::Borrowed(text) => return text,
        Cow::Owned(text) => return text.as_str(),
    }
}
