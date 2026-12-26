use crate::*;
use std::error;
use std::ffi::{CStr, CString, NulError};
use std::fmt;
use std::marker::PhantomData;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::iostream::IOStream;
use crate::{get_error, Error};

/// SDL enum `DrawCommand`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DrawCommand {
    /// Enumerator `NOOP`.
    NOOP = 0,
    /// Enumerator `FILL`.
    FILL = 1,
    /// Enumerator `COPY`.
    COPY = 2,
}

/// SDL struct `FillOperation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FillOperation {
    /// Field `cmd`.
    pub cmd: DrawCommand,
    /// Field `rect`.
    pub rect: crate::Rect,
}

/// SDL struct `CopyOperation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CopyOperation {
    /// Field `cmd`.
    pub cmd: DrawCommand,
    /// Field `text_offset`.
    pub text_offset: c_int,
    /// Field `glyph_font`.
    pub glyph_font: *mut RawFont,
    /// Field `glyph_index`.
    pub glyph_index: u32,
    /// Field `src`.
    pub src: crate::Rect,
    /// Field `dst`.
    pub dst: crate::Rect,
    /// Field `reserved`.
    pub reserved: *mut c_void,
}

/// SDL union `DrawOperation`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union DrawOperation {
    /// Field `cmd`.
    pub cmd: DrawCommand,
    /// Field `fill`.
    pub fill: FillOperation,
    /// Field `copy`.
    pub copy: CopyOperation,
}

/// SDL struct `TextLayout`.
#[repr(C)]
pub struct TextLayout {
    _private: [u8; 0],
}

/// SDL struct `TextData`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextData {
    /// Field `font`.
    pub font: *mut RawFont,
    /// Field `color`.
    pub color: crate::FColor,
    /// Field `needs_layout_update`.
    pub needs_layout_update: bool,
    /// Field `layout`.
    pub layout: *mut TextLayout,
    /// Field `x`.
    pub x: c_int,
    /// Field `x`.
    pub y: c_int,
    /// Field `w`.
    pub w: c_int,
    /// Field `w`.
    pub h: c_int,
    /// Field `num_ops`.
    pub num_ops: c_int,
    /// Field `ops`.
    pub ops: *mut DrawOperation,
    /// Field `num_clusters`.
    pub num_clusters: c_int,
    /// Field `clusters`.
    pub clusters: *mut SubString,
    /// Field `props`.
    pub props: crate::PropertiesID,
    /// Field `needs_engine_update`.
    pub needs_engine_update: bool,
    /// Field `engine`.
    pub engine: *mut TextEngine,
    /// Field `engine_text`.
    pub engine_text: *mut c_void,
}

/// SDL struct `TextEngine`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TextEngine {
    /// Field `version`.
    pub version: u32,
    /// Field `userdata`.
    pub userdata: *mut c_void,
    /// Field `CreateText`.
    pub CreateText: Option<unsafe extern "C" fn(userdata: *mut c_void, text: *mut Text) -> bool>,
    /// Field `DestroyText`.
    pub DestroyText: Option<unsafe extern "C" fn(userdata: *mut c_void, Textext: *mut Text)>,
}

/// SDL constant `PROP_FONT_CREATE_FILENAME_STRING`.
pub const PROP_FONT_CREATE_FILENAME_STRING: &str = "SDL_ttf.font.create.filename";

/// SDL constant `PROP_FONT_CREATE_IOSTREAM_POINTER`.
pub const PROP_FONT_CREATE_IOSTREAM_POINTER: &str = "SDL_ttf.font.create.iostream";

/// SDL constant `PROP_FONT_CREATE_IOSTREAM_OFFSET_NUMBER`.
pub const PROP_FONT_CREATE_IOSTREAM_OFFSET_NUMBER: &str = "SDL_ttf.font.create.iostream.offset";

/// SDL constant `PROP_FONT_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN`.
pub const PROP_FONT_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN: &str =
    "SDL_ttf.font.create.iostream.autoclose";

/// SDL constant `PROP_FONT_CREATE_SIZE_FLOAT`.
pub const PROP_FONT_CREATE_SIZE_FLOAT: &str = "SDL_ttf.font.create.size";

/// SDL constant `PROP_FONT_CREATE_FACE_NUMBER`.
pub const PROP_FONT_CREATE_FACE_NUMBER: &str = "SDL_ttf.font.create.face";

/// SDL constant `PROP_FONT_CREATE_HORIZONTAL_DPI_NUMBER`.
pub const PROP_FONT_CREATE_HORIZONTAL_DPI_NUMBER: &str = "SDL_ttf.font.create.hdpi";

/// SDL constant `PROP_FONT_CREATE_VERTICAL_DPI_NUMBER`.
pub const PROP_FONT_CREATE_VERTICAL_DPI_NUMBER: &str = "SDL_ttf.font.create.vdpi";

/// SDL constant `PROP_FONT_CREATE_EXISTING_FONT`.
pub const PROP_FONT_CREATE_EXISTING_FONT: &str = "SDL_ttf.font.create.existing_font";

/// Thin (100) named font weight value
pub const FONT_WEIGHT_THIN: i32 = 100;

/// ExtraLight (200) named font weight value
pub const FONT_WEIGHT_EXTRA_LIGHT: i32 = 200;

/// Light (300) named font weight value
pub const FONT_WEIGHT_LIGHT: i32 = 300;

/// Normal (400) named font weight value
pub const FONT_WEIGHT_NORMAL: i32 = 400;

/// Medium (500) named font weight value
pub const FONT_WEIGHT_MEDIUM: i32 = 500;

/// SemiBold (600) named font weight value
pub const FONT_WEIGHT_SEMI_BOLD: i32 = 600;

/// Bold (700) named font weight value
pub const FONT_WEIGHT_BOLD: i32 = 700;

/// ExtraBold (800) named font weight value
pub const FONT_WEIGHT_EXTRA_BOLD: i32 = 800;

/// Black (900) named font weight value
pub const FONT_WEIGHT_BLACK: i32 = 900;

/// ExtraBlack (950) named font weight value
pub const FONT_WEIGHT_EXTRA_BLACK: i32 = 950;

/// SDL constant `PROP_RENDERER_TEXT_ENGINE_RENDERER`.
pub const PROP_RENDERER_TEXT_ENGINE_RENDERER: &str = "SDL_ttf.renderer_text_engine.create.renderer";

/// SDL constant `PROP_RENDERER_TEXT_ENGINE_ATLAS_TEXTURE_SIZE`.
pub const PROP_RENDERER_TEXT_ENGINE_ATLAS_TEXTURE_SIZE: &str =
    "SDL_ttf.renderer_text_engine.create.atlas_texture_size";

/// SDL constant `PROP_GPU_TEXT_ENGINE_DEVICE`.
pub const PROP_GPU_TEXT_ENGINE_DEVICE: &str = "SDL_ttf.gpu_text_engine.create.device";

/// SDL constant `PROP_GPU_TEXT_ENGINE_ATLAS_TEXTURE_SIZE`.
pub const PROP_GPU_TEXT_ENGINE_ATLAS_TEXTURE_SIZE: &str =
    "SDL_ttf.gpu_text_engine.create.atlas_texture_size";

/// SDL constant `MAJOR_VERSION`.
pub const MAJOR_VERSION: i32 = 3;

/// SDL constant `MINOR_VERSION`.
pub const MINOR_VERSION: i32 = 2;

/// SDL constant `PATCHLEVEL`.
pub const PATCHLEVEL: i32 = 2;

/// SDL struct `RawFont`.
#[repr(C)]
pub struct RawFont {
    _private: [u8; 0],
}

/// Alias for the raw font handle matching the SDL_ttf C type name.
pub type TTF_Font = RawFont;

/// SDL struct `Text`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Text {
    /// Field `text`.
    pub text: *mut u8,
    /// Field `num_lines`.
    pub num_lines: c_int,
    /// Field `refcount`.
    pub refcount: c_int,
    /// Field `internal`.
    pub internal: *mut TextData,
}

/// Raw SDL enum `FontStyle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum RawFontStyle {
    /// Enumerator `BOLD`.
    BOLD = 0,
    /// Enumerator `ITALIC`.
    ITALIC = 1,
    /// Enumerator `UNDERLINE`.
    UNDERLINE = 2,
    /// Enumerator `STRIKETHROUGH`.
    STRIKETHROUGH = 3,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontStyleFlags(pub u32);
impl FontStyleFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for FontStyleFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for FontStyleFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for FontStyleFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for FontStyleFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for FontStyleFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for FontStyleFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for FontStyleFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// NOTE: This is called TTF_HintingFlags but its not a bit_set so
/// the "flags" doesn't really make sense, its just the hinting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Hinting {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `NORMAL`.
    NORMAL = 0,
    /// Enumerator `LIGHT`.
    LIGHT = 1,
    /// Enumerator `MONO`.
    MONO = 2,
    /// Enumerator `NONE`.
    NONE = 3,
    /// Enumerator `LIGHT_SUBPIXEL`.
    LIGHT_SUBPIXEL = 4,
}

/// SDL enum `HorizontalAlignment`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum HorizontalAlignment {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `LEFT`.
    LEFT = 0,
    /// Enumerator `CENTER`.
    CENTER = 1,
    /// Enumerator `RIGHT`.
    RIGHT = 2,
}

/// SDL enum `Direction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Direction {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `LTR`.
    LTR = 4,
    /// Enumerator `RTL`.
    RTL = 5,
    /// Enumerator `TTB`.
    TTB = 6,
    /// Enumerator `BTT`.
    BTT = 7,
}

/// SDL enum `ImageType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ImageType {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `ALPHA`.
    ALPHA = 1,
    /// Enumerator `COLOR`.
    COLOR = 2,
    /// Enumerator `SDF`.
    SDF = 3,
}

/// SDL struct `GPUAtlasDrawSequence`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUAtlasDrawSequence {
    /// Field `atlas_texture`.
    pub atlas_texture: *mut crate::GPUTexture,
    /// Field `xy`.
    pub xy: *mut crate::FPoint,
    /// Field `xy`.
    pub uv: *mut crate::FPoint,
    /// Field `num_vertices`.
    pub num_vertices: c_int,
    /// Field `indices`.
    pub indices: *mut c_int,
    /// Field `num_indices`.
    pub num_indices: c_int,
    /// Field `image_type`.
    pub image_type: ImageType,
    /// Field `next`.
    pub next: *mut GPUAtlasDrawSequence,
}

/// SDL enum `GPUTextEngineWinding`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUTextEngineWinding {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `CLOCKWISE`.
    CLOCKWISE = 0,
    /// Enumerator `COUNTER_CLOCKWISE`.
    COUNTER_CLOCKWISE = 1,
}

/// Bit-field struct `SubStringFlags` (backing `u32`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SubStringFlags(pub u32);
impl SubStringFlags {
    /// Bit-field `direction` (8 bits at offset 0).
    pub fn direction(self) -> u8 {
        return self.0 as u8;
    }
    /// Sets `direction`.
    pub fn set_direction(&mut self, value: u8) {
        self.0 = (self.0 & !(0xff)) | (value as u32);
        return;
    }
    /// Bit-field `text_start` (1 bits at offset 8).
    pub fn text_start(self) -> bool {
        return ((self.0 >> 8) & 0x1) != 0;
    }
    /// Sets `text_start`.
    pub fn set_text_start(&mut self, value: bool) {
        let bits: u32 = if value { 1 } else { 0 };
        self.0 = (self.0 & !(0x1 << 8)) | (bits << 8);
        return;
    }
    /// Bit-field `line_start` (1 bits at offset 9).
    pub fn line_start(self) -> bool {
        return ((self.0 >> 9) & 0x1) != 0;
    }
    /// Sets `line_start`.
    pub fn set_line_start(&mut self, value: bool) {
        let bits: u32 = if value { 1 } else { 0 };
        self.0 = (self.0 & !(0x1 << 9)) | (bits << 9);
        return;
    }
    /// Bit-field `line_end` (1 bits at offset 10).
    pub fn line_end(self) -> bool {
        return ((self.0 >> 10) & 0x1) != 0;
    }
    /// Sets `line_end`.
    pub fn set_line_end(&mut self, value: bool) {
        let bits: u32 = if value { 1 } else { 0 };
        self.0 = (self.0 & !(0x1 << 10)) | (bits << 10);
        return;
    }
    /// Bit-field `text_end` (1 bits at offset 11).
    pub fn text_end(self) -> bool {
        return ((self.0 >> 11) & 0x1) != 0;
    }
    /// Sets `text_end`.
    pub fn set_text_end(&mut self, value: bool) {
        let bits: u32 = if value { 1 } else { 0 };
        self.0 = (self.0 & !(0x1 << 11)) | (bits << 11);
        return;
    }
}

/// SDL struct `SubString`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubString {
    /// Field `flags`.
    pub flags: SubStringFlags,
    /// Field `offset`.
    pub offset: c_int,
    /// Field `offset`.
    pub length: c_int,
    /// Field `line_index`.
    pub line_index: c_int,
    /// Field `line_index`.
    pub cluster_index: c_int,
    /// Field `rect`.
    pub rect: crate::Rect,
}

/// Returns the raw bytes pointer and length for a string-like value.
pub fn ExpandString<S: AsRef<[u8]>>(str: S) -> (*const u8, usize) {
    let bytes = str.as_ref();
    return (bytes.as_ptr(), bytes.len());
}

unsafe extern "C" {
    /// SDL C binding `TTF_Version`.
    #[link_name = "TTF_Version"]
    pub fn Version() -> c_int;
    /// SDL C binding `TTF_WasInit`.
    #[link_name = "TTF_WasInit"]
    pub fn WasInit() -> c_int;
    /// SDL C binding `TTF_OpenFont`.
    #[link_name = "TTF_OpenFont"]
    pub fn OpenFont(file: *const c_char, ptsize: f32) -> *mut RawFont;
    /// SDL C binding `TTF_OpenFontIO`.
    #[link_name = "TTF_OpenFontIO"]
    pub fn OpenFontIO(src: *mut crate::IOStream, closeio: bool, ptsize: f32) -> *mut RawFont;
    /// SDL C binding `TTF_OpenFontWithProperties`.
    #[link_name = "TTF_OpenFontWithProperties"]
    pub fn OpenFontWithProperties(props: crate::PropertiesID) -> *mut RawFont;
    /// SDL C binding `TTF_CopyFont`.
    #[link_name = "TTF_CopyFont"]
    pub fn CopyFont(existing_font: *mut RawFont) -> *mut RawFont;
    /// SDL C binding `TTF_GetFontProperties`.
    #[link_name = "TTF_GetFontProperties"]
    pub fn GetFontProperties(font: *mut RawFont) -> crate::PropertiesID;
    /// SDL C binding `TTF_GetFontGeneration`.
    #[link_name = "TTF_GetFontGeneration"]
    pub fn GetFontGeneration(font: *mut RawFont) -> u32;
    /// SDL C binding `TTF_GetFontSize`.
    #[link_name = "TTF_GetFontSize"]
    pub fn GetFontSize(font: *mut RawFont) -> f32;
    /// SDL C binding `TTF_SetFontStyle`.
    #[link_name = "TTF_SetFontStyle"]
    pub fn SetFontStyle(font: *mut RawFont, style: FontStyleFlags);
    /// SDL C binding `TTF_GetFontStyle`.
    #[link_name = "TTF_GetFontStyle"]
    pub fn GetFontStyle(font: *mut RawFont) -> FontStyleFlags;
    /// SDL C binding `TTF_SetFontOutline`.
    #[link_name = "TTF_SetFontOutline"]
    pub fn SetFontOutline(font: *mut RawFont, outline: c_int) -> bool;
    /// SDL C binding `TTF_GetFontOutline`.
    #[link_name = "TTF_GetFontOutline"]
    pub fn GetFontOutline(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_SetFontHinting`.
    #[link_name = "TTF_SetFontHinting"]
    pub fn SetFontHinting(font: *mut RawFont, hinting: Hinting);
    /// SDL C binding `TTF_GetFontHinting`.
    #[link_name = "TTF_GetFontHinting"]
    pub fn GetFontHinting(font: *mut RawFont) -> Hinting;
    /// SDL C binding `TTF_GetNumFontFaces`.
    #[link_name = "TTF_GetNumFontFaces"]
    pub fn GetNumFontFaces(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_SetFontSDF`.
    #[link_name = "TTF_SetFontSDF"]
    pub fn SetFontSDF(font: *mut RawFont, enabled: bool) -> bool;
    /// SDL C binding `TTF_GetFontSDF`.
    #[link_name = "TTF_GetFontSDF"]
    pub fn GetFontSDF(font: *mut RawFont) -> bool;
    /// SDL C binding `TTF_GetFontWeight`.
    #[link_name = "TTF_GetFontWeight"]
    pub fn GetFontWeight(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_SetFontWrapAlignment`.
    #[link_name = "TTF_SetFontWrapAlignment"]
    pub fn SetFontWrapAlignment(font: *mut RawFont, align: HorizontalAlignment);
    /// SDL C binding `TTF_GetFontWrapAlignment`.
    #[link_name = "TTF_GetFontWrapAlignment"]
    pub fn GetFontWrapAlignment(font: *mut RawFont) -> HorizontalAlignment;
    /// SDL C binding `TTF_GetFontHeight`.
    #[link_name = "TTF_GetFontHeight"]
    pub fn GetFontHeight(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_GetFontAscent`.
    #[link_name = "TTF_GetFontAscent"]
    pub fn GetFontAscent(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_GetFontDescent`.
    #[link_name = "TTF_GetFontDescent"]
    pub fn GetFontDescent(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_SetFontLineSkip`.
    #[link_name = "TTF_SetFontLineSkip"]
    pub fn SetFontLineSkip(font: *mut RawFont, lineskip: c_int);
    /// SDL C binding `TTF_GetFontLineSkip`.
    #[link_name = "TTF_GetFontLineSkip"]
    pub fn GetFontLineSkip(font: *mut RawFont) -> c_int;
    /// SDL C binding `TTF_SetFontKerning`.
    #[link_name = "TTF_SetFontKerning"]
    pub fn SetFontKerning(font: *mut RawFont, enabled: bool);
    /// SDL C binding `TTF_GetFontKerning`.
    #[link_name = "TTF_GetFontKerning"]
    pub fn GetFontKerning(font: *mut RawFont) -> bool;
    /// SDL C binding `TTF_FontIsFixedWidth`.
    #[link_name = "TTF_FontIsFixedWidth"]
    pub fn FontIsFixedWidth(font: *mut RawFont) -> bool;
    /// SDL C binding `TTF_FontIsScalable`.
    #[link_name = "TTF_FontIsScalable"]
    pub fn FontIsScalable(font: *mut RawFont) -> bool;
    /// SDL C binding `TTF_GetFontFamilyName`.
    #[link_name = "TTF_GetFontFamilyName"]
    pub fn GetFontFamilyName(font: *mut RawFont) -> *const c_char;
    /// SDL C binding `TTF_GetFontStyleName`.
    #[link_name = "TTF_GetFontStyleName"]
    pub fn GetFontStyleName(font: *mut RawFont) -> *const c_char;
    /// SDL C binding `TTF_GetFontDirection`.
    #[link_name = "TTF_GetFontDirection"]
    pub fn GetFontDirection(font: *mut RawFont) -> Direction;
    /// SDL C binding `TTF_StringToTag`.
    #[link_name = "TTF_StringToTag"]
    pub fn StringToTag(string: *const c_char) -> u32;
    /// SDL C binding `TTF_GetFontScript`.
    #[link_name = "TTF_GetFontScript"]
    pub fn GetFontScript(font: *mut RawFont) -> u32;
    /// SDL C binding `TTF_GetGlyphScript`.
    #[link_name = "TTF_GetGlyphScript"]
    pub fn GetGlyphScript(ch: u32) -> u32;
    /// SDL C binding `TTF_FontHasGlyph`.
    #[link_name = "TTF_FontHasGlyph"]
    pub fn FontHasGlyph(font: *mut RawFont, ch: u32) -> bool;
    /// SDL C binding `TTF_GetGlyphImage`.
    #[link_name = "TTF_GetGlyphImage"]
    pub fn GetGlyphImage(
        font: *mut RawFont,
        ch: u32,
        image_type: *mut ImageType,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_GetGlyphImageForIndex`.
    #[link_name = "TTF_GetGlyphImageForIndex"]
    pub fn GetGlyphImageForIndex(
        font: *mut RawFont,
        glyph_index: u32,
        image_type: *mut ImageType,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Solid`.
    #[link_name = "TTF_RenderText_Solid"]
    pub fn RenderText_Solid(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Solid_Wrapped`.
    #[link_name = "TTF_RenderText_Solid_Wrapped"]
    pub fn RenderText_Solid_Wrapped(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        wrap_Length: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Solid`.
    #[link_name = "TTF_RenderGlyph_Solid"]
    pub fn RenderGlyph_Solid(font: *mut RawFont, ch: u32, fg: crate::Color) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Shaded`.
    #[link_name = "TTF_RenderText_Shaded"]
    pub fn RenderText_Shaded(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Shaded_Wrapped`.
    #[link_name = "TTF_RenderText_Shaded_Wrapped"]
    pub fn RenderText_Shaded_Wrapped(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Shaded`.
    #[link_name = "TTF_RenderGlyph_Shaded"]
    pub fn RenderGlyph_Shaded(
        font: *mut RawFont,
        ch: u32,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Blended`.
    #[link_name = "TTF_RenderText_Blended"]
    pub fn RenderText_Blended(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Blended_Wrapped`.
    #[link_name = "TTF_RenderText_Blended_Wrapped"]
    pub fn RenderText_Blended_Wrapped(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Blended`.
    #[link_name = "TTF_RenderGlyph_Blended"]
    pub fn RenderGlyph_Blended(
        font: *mut RawFont,
        ch: u32,
        fg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_LCD`.
    #[link_name = "TTF_RenderText_LCD"]
    pub fn RenderText_LCD(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_LCD_Wrapped`.
    #[link_name = "TTF_RenderText_LCD_Wrapped"]
    pub fn RenderText_LCD_Wrapped(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_LCD`.
    #[link_name = "TTF_RenderGlyph_LCD"]
    pub fn RenderGlyph_LCD(
        font: *mut RawFont,
        ch: u32,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_CreateSurfaceTextEngine`.
    #[link_name = "TTF_CreateSurfaceTextEngine"]
    pub fn CreateSurfaceTextEngine() -> *mut TextEngine;
    /// SDL C binding `TTF_CreateRendererTextEngine`.
    #[link_name = "TTF_CreateRendererTextEngine"]
    pub fn CreateRendererTextEngine(renderer: *mut crate::Renderer) -> *mut TextEngine;
    /// SDL C binding `TTF_CreateRendererTextEngineWithProperties`.
    #[link_name = "TTF_CreateRendererTextEngineWithProperties"]
    pub fn CreateRendererTextEngineWithProperties(props: crate::PropertiesID) -> *mut TextEngine;
    /// SDL C binding `TTF_CreateGPUTextEngine`.
    #[link_name = "TTF_CreateGPUTextEngine"]
    pub fn CreateGPUTextEngine(device: *mut crate::GPUDevice) -> *mut TextEngine;
    /// SDL C binding `TTF_CreateGPUTextEngineWithProperties`.
    #[link_name = "TTF_CreateGPUTextEngineWithProperties"]
    pub fn CreateGPUTextEngineWithProperties(props: crate::PropertiesID) -> *mut TextEngine;
    /// SDL C binding `TTF_GetGPUTextDrawData`.
    #[link_name = "TTF_GetGPUTextDrawData"]
    pub fn GetGPUTextDrawData(text: *mut Text) -> *mut GPUAtlasDrawSequence;
    /// SDL C binding `TTF_SetGPUTextEngineWinding`.
    #[link_name = "TTF_SetGPUTextEngineWinding"]
    pub fn SetGPUTextEngineWinding(engine: *mut TextEngine, winding: GPUTextEngineWinding);
    /// SDL C binding `TTF_GetGPUTextEngineWinding`.
    #[link_name = "TTF_GetGPUTextEngineWinding"]
    pub fn GetGPUTextEngineWinding(engine: *mut TextEngine) -> GPUTextEngineWinding;
    /// SDL C binding `TTF_CreateText`.
    #[link_name = "TTF_CreateText"]
    pub fn CreateText(
        engine: *mut TextEngine,
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
    ) -> *mut Text;
    /// SDL C binding `TTF_GetTextProperties`.
    #[link_name = "TTF_GetTextProperties"]
    pub fn GetTextProperties(text: *mut Text) -> crate::PropertiesID;
    /// SDL C binding `TTF_GetTextEngine`.
    #[link_name = "TTF_GetTextEngine"]
    pub fn GetTextEngine(text: *mut Text) -> *mut TextEngine;
    /// SDL C binding `TTF_GetTextFont`.
    #[link_name = "TTF_GetTextFont"]
    pub fn GetTextFont(text: *mut Text) -> *mut RawFont;
    /// SDL C binding `TTF_GetTextDirection`.
    #[link_name = "TTF_GetTextDirection"]
    pub fn GetTextDirection(text: *mut Text) -> Direction;
    /// SDL C binding `TTF_GetTextScript`.
    #[link_name = "TTF_GetTextScript"]
    pub fn GetTextScript(text: *mut Text) -> u32;
    /// SDL C binding `TTF_TextWrapWhitespaceVisible`.
    #[link_name = "TTF_TextWrapWhitespaceVisible"]
    pub fn TextWrapWhitespaceVisible(text: *mut Text) -> bool;
    /// SDL C binding `TTF_GetTextSubStringsForRange`.
    #[link_name = "TTF_GetTextSubStringsForRange"]
    pub fn GetTextSubStringsForRange(
        text: *mut Text,
        offset: c_int,
        length: c_int,
        count: *mut c_int,
    ) -> *mut *mut SubString;
    /// SDL C binding `TTF_GetFreeTypeVersion`.
    #[link_name = "TTF_GetFreeTypeVersion"]
    pub fn GetFreeTypeVersion(major: *mut c_int, minor: *mut c_int, patch: *mut c_int);
    /// SDL C binding `TTF_GetHarfBuzzVersion`.
    #[link_name = "TTF_GetHarfBuzzVersion"]
    pub fn GetHarfBuzzVersion(major: *mut c_int, minor: *mut c_int, patch: *mut c_int);
    /// SDL C binding `TTF_Init`.
    #[link_name = "TTF_Init"]
    pub fn Init() -> bool;
    /// SDL C binding `TTF_AddFallbackFont`.
    #[link_name = "TTF_AddFallbackFont"]
    pub fn AddFallbackFont(font: *mut RawFont, fallback: *mut RawFont) -> bool;
    /// SDL C binding `TTF_RemoveFallbackFont`.
    #[link_name = "TTF_RemoveFallbackFont"]
    pub fn RemoveFallbackFont(font: *mut RawFont, fallback: *mut RawFont);
    /// SDL C binding `TTF_ClearFallbackFonts`.
    #[link_name = "TTF_ClearFallbackFonts"]
    pub fn ClearFallbackFonts(font: *mut RawFont);
    /// SDL C binding `TTF_SetFontSize`.
    #[link_name = "TTF_SetFontSize"]
    pub fn SetFontSize(font: *mut RawFont, ptsize: f32) -> bool;
    /// SDL C binding `TTF_SetFontSizeDPI`.
    #[link_name = "TTF_SetFontSizeDPI"]
    pub fn SetFontSizeDPI(font: *mut RawFont, ptsize: f32, hdpi: c_int, vdpi: c_int) -> bool;
    /// SDL C binding `TTF_GetFontDPI`.
    #[link_name = "TTF_GetFontDPI"]
    pub fn GetFontDPI(font: *mut RawFont, hdpi: *mut c_int, vdpi: *mut c_int) -> bool;
    /// SDL C binding `TTF_SetFontDirection`.
    #[link_name = "TTF_SetFontDirection"]
    pub fn SetFontDirection(font: *mut RawFont, direction: Direction) -> bool;
    /// SDL C binding `TTF_TagToString`.
    #[link_name = "TTF_TagToString"]
    pub fn TagToString(tag: u32, string: *mut c_char, size: usize);
    /// SDL C binding `TTF_SetFontScript`.
    #[link_name = "TTF_SetFontScript"]
    pub fn SetFontScript(font: *mut RawFont, script: u32) -> bool;
    /// SDL C binding `TTF_SetFontLanguage`.
    #[link_name = "TTF_SetFontLanguage"]
    pub fn SetFontLanguage(font: *mut RawFont, language_bcp47: *const c_char) -> bool;
    /// SDL C binding `TTF_GetGlyphMetrics`.
    #[link_name = "TTF_GetGlyphMetrics"]
    pub fn GetGlyphMetrics(
        font: *mut RawFont,
        ch: u32,
        minx: *mut c_int,
        maxx: *mut c_int,
        miny: *mut c_int,
        maxy: *mut c_int,
        advance: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_GetGlyphKerning`.
    #[link_name = "TTF_GetGlyphKerning"]
    pub fn GetGlyphKerning(
        font: *mut RawFont,
        previous_ch: u32,
        ch: u32,
        kerning: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_GetStringSize`.
    #[link_name = "TTF_GetStringSize"]
    pub fn GetStringSize(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        w: *mut c_int,
        h: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_GetStringSizeWrapped`.
    #[link_name = "TTF_GetStringSizeWrapped"]
    pub fn GetStringSizeWrapped(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        wrap_width: c_int,
        w: *mut c_int,
        h: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_MeasureString`.
    #[link_name = "TTF_MeasureString"]
    pub fn MeasureString(
        font: *mut RawFont,
        text: *mut u8,
        length: usize,
        max_width: c_int,
        measured_width: *mut c_int,
        measured_length: *mut usize,
    ) -> bool;
    /// SDL C binding `TTF_DrawSurfaceText`.
    #[link_name = "TTF_DrawSurfaceText"]
    pub fn DrawSurfaceText(
        text: *mut Text,
        x: c_int,
        y: c_int,
        surface: *mut crate::Surface,
    ) -> bool;
    /// SDL C binding `TTF_DestroySurfaceTextEngine`.
    #[link_name = "TTF_DestroySurfaceTextEngine"]
    pub fn DestroySurfaceTextEngine(engine: *mut TextEngine);
    /// SDL C binding `TTF_DrawRendererText`.
    #[link_name = "TTF_DrawRendererText"]
    pub fn DrawRendererText(text: *mut Text, x: f32, y: f32) -> bool;
    /// SDL C binding `TTF_DestroyRendererTextEngine`.
    #[link_name = "TTF_DestroyRendererTextEngine"]
    pub fn DestroyRendererTextEngine(engine: *mut TextEngine);
    /// SDL C binding `TTF_DestroyGPUTextEngine`.
    #[link_name = "TTF_DestroyGPUTextEngine"]
    pub fn DestroyGPUTextEngine(engine: *mut TextEngine);
    /// SDL C binding `TTF_SetTextEngine`.
    #[link_name = "TTF_SetTextEngine"]
    pub fn SetTextEngine(text: *mut Text, engine: *mut TextEngine) -> bool;
    /// SDL C binding `TTF_SetTextFont`.
    #[link_name = "TTF_SetTextFont"]
    pub fn SetTextFont(text: *mut Text, font: *mut RawFont) -> bool;
    /// SDL C binding `TTF_SetTextDirection`.
    #[link_name = "TTF_SetTextDirection"]
    pub fn SetTextDirection(text: *mut Text, direction: Direction) -> bool;
    /// SDL C binding `TTF_SetTextScript`.
    #[link_name = "TTF_SetTextScript"]
    pub fn SetTextScript(text: *mut Text, script: u32) -> bool;
    /// SDL C binding `TTF_SetTextColor`.
    #[link_name = "TTF_SetTextColor"]
    pub fn SetTextColor(text: *mut Text, r: u8, g: u8, b: u8, a: u8) -> bool;
    /// SDL C binding `TTF_SetTextColorFloat`.
    #[link_name = "TTF_SetTextColorFloat"]
    pub fn SetTextColorFloat(text: *mut Text, r: f32, g: f32, b: f32, a: f32) -> bool;
    /// SDL C binding `TTF_GetTextColor`.
    #[link_name = "TTF_GetTextColor"]
    pub fn GetTextColor(text: *mut Text, r: *mut u8, g: *mut u8, b: *mut u8, a: *mut u8) -> bool;
    /// SDL C binding `TTF_GetTextColorFloat`.
    #[link_name = "TTF_GetTextColorFloat"]
    pub fn GetTextColorFloat(
        text: *mut Text,
        r: *mut f32,
        g: *mut f32,
        b: *mut f32,
        a: *mut f32,
    ) -> bool;
    /// SDL C binding `TTF_SetTextPosition`.
    #[link_name = "TTF_SetTextPosition"]
    pub fn SetTextPosition(text: *mut Text, x: c_int, y: c_int) -> bool;
    /// SDL C binding `TTF_GetTextPosition`.
    #[link_name = "TTF_GetTextPosition"]
    pub fn GetTextPosition(text: *mut Text, x: *mut c_int, y: *mut c_int) -> bool;
    /// SDL C binding `TTF_SetTextWrapWidth`.
    #[link_name = "TTF_SetTextWrapWidth"]
    pub fn SetTextWrapWidth(text: *mut Text, wrap_width: c_int) -> bool;
    /// SDL C binding `TTF_GetTextWrapWidth`.
    #[link_name = "TTF_GetTextWrapWidth"]
    pub fn GetTextWrapWidth(text: *mut Text, wrap_width: *mut c_int) -> bool;
    /// SDL C binding `TTF_SetTextWrapWhitespaceVisible`.
    #[link_name = "TTF_SetTextWrapWhitespaceVisible"]
    pub fn SetTextWrapWhitespaceVisible(text: *mut Text, visible: bool) -> bool;
    /// SDL C binding `TTF_SetTextString`.
    #[link_name = "TTF_SetTextString"]
    pub fn SetTextString(text: *mut Text, string: *mut u8, length: usize) -> bool;
    /// SDL C binding `TTF_InsertTextString`.
    #[link_name = "TTF_InsertTextString"]
    pub fn InsertTextString(text: *mut Text, offset: c_int, string: *mut u8, length: usize)
        -> bool;
    /// SDL C binding `TTF_AppendTextString`.
    #[link_name = "TTF_AppendTextString"]
    pub fn AppendTextString(text: *mut Text, string: *mut u8, length: usize) -> bool;
    /// SDL C binding `TTF_DeleteTextString`.
    #[link_name = "TTF_DeleteTextString"]
    pub fn DeleteTextString(text: *mut Text, offset: c_int, length: c_int) -> bool;
    /// SDL C binding `TTF_GetTextSize`.
    #[link_name = "TTF_GetTextSize"]
    pub fn GetTextSize(text: *mut Text, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `TTF_GetTextSubString`.
    #[link_name = "TTF_GetTextSubString"]
    pub fn GetTextSubString(text: *mut Text, offset: c_int, substring: *mut SubString) -> bool;
    /// SDL C binding `TTF_GetTextSubStringForLine`.
    #[link_name = "TTF_GetTextSubStringForLine"]
    pub fn GetTextSubStringForLine(text: *mut Text, line: c_int, substring: *mut SubString)
        -> bool;
    /// SDL C binding `TTF_GetTextSubStringForPoint`.
    #[link_name = "TTF_GetTextSubStringForPoint"]
    pub fn GetTextSubStringForPoint(
        text: *mut Text,
        x: c_int,
        y: c_int,
        substring: *mut SubString,
    ) -> bool;
    /// SDL C binding `TTF_GetPreviousTextSubString`.
    #[link_name = "TTF_GetPreviousTextSubString"]
    pub fn GetPreviousTextSubString(
        text: *mut Text,
        substring: *mut SubString,
        previous: *mut SubString,
    ) -> bool;
    /// SDL C binding `TTF_GetNextTextSubString`.
    #[link_name = "TTF_GetNextTextSubString"]
    pub fn GetNextTextSubString(
        text: *mut Text,
        substring: *mut SubString,
        next: *mut SubString,
    ) -> bool;
    /// SDL C binding `TTF_UpdateText`.
    #[link_name = "TTF_UpdateText"]
    pub fn UpdateText(text: *mut Text) -> bool;
    /// SDL C binding `TTF_DestroyText`.
    #[link_name = "TTF_DestroyText"]
    pub fn DestroyText(text: *mut Text);
    /// SDL C binding `TTF_CloseFont`.
    #[link_name = "TTF_CloseFont"]
    pub fn CloseFont(font: *mut RawFont);
    /// SDL C binding `TTF_Quit`.
    #[link_name = "TTF_Quit"]
    pub fn Quit();
}

/// Raw SDL_ttf bindings re-exported for callers that need the C surface.
pub mod sys {
    pub use super::*;
}

/// Bit flags describing a font's style.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontStyle(pub u32);

impl FontStyle {
    /// No style applied.
    pub const NORMAL: FontStyle = FontStyle(0);
    /// Bold style.
    pub const BOLD: FontStyle = FontStyle(1);
    /// Italic style.
    pub const ITALIC: FontStyle = FontStyle(2);
    /// Underline style.
    pub const UNDERLINE: FontStyle = FontStyle(4);
    /// Strikethrough style.
    pub const STRIKETHROUGH: FontStyle = FontStyle(8);

    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }

    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> FontStyle {
        return FontStyle(bits);
    }

    /// Builds a flag set from a raw bit mask, discarding unknown bits.
    pub const fn from_bits_truncate(bits: u32) -> FontStyle {
        return FontStyle(bits & 0x0F);
    }

    /// Returns an empty flag set.
    pub const fn empty() -> FontStyle {
        return FontStyle(0);
    }

    /// Returns all defined style flags.
    pub const fn all() -> FontStyle {
        return FontStyle(0x0F);
    }

    /// Returns true if no style bits are set.
    pub const fn is_empty(self) -> bool {
        return self.0 == 0;
    }

    /// Returns true if all bits in `other` are set.
    pub const fn contains(self, other: FontStyle) -> bool {
        return (self.0 & other.0) == other.0;
    }

    /// Returns true if any bit in `other` is set.
    pub const fn intersects(self, other: FontStyle) -> bool {
        return (self.0 & other.0) != 0;
    }
}

impl core::ops::BitOr for FontStyle {
    type Output = FontStyle;
    fn bitor(self, rhs: FontStyle) -> FontStyle {
        return FontStyle(self.0 | rhs.0);
    }
}

impl core::ops::BitAnd for FontStyle {
    type Output = FontStyle;
    fn bitand(self, rhs: FontStyle) -> FontStyle {
        return FontStyle(self.0 & rhs.0);
    }
}

impl core::ops::BitXor for FontStyle {
    type Output = FontStyle;
    fn bitxor(self, rhs: FontStyle) -> FontStyle {
        return FontStyle(self.0 ^ rhs.0);
    }
}

impl core::ops::BitOrAssign for FontStyle {
    fn bitor_assign(&mut self, rhs: FontStyle) {
        self.0 |= rhs.0;
        return;
    }
}

impl core::ops::BitAndAssign for FontStyle {
    fn bitand_assign(&mut self, rhs: FontStyle) {
        self.0 &= rhs.0;
        return;
    }
}

impl core::ops::BitXorAssign for FontStyle {
    fn bitxor_assign(&mut self, rhs: FontStyle) {
        self.0 ^= rhs.0;
        return;
    }
}

impl core::ops::Not for FontStyle {
    type Output = FontStyle;
    fn not(self) -> FontStyle {
        return FontStyle(!self.0);
    }
}

/// Information about a specific glyph in a font face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphMetrics {
    /// Minimum x offset of the glyph.
    pub minx: i32,
    /// Maximum x offset of the glyph.
    pub maxx: i32,
    /// Minimum y offset of the glyph.
    pub miny: i32,
    /// Maximum y offset of the glyph.
    pub maxy: i32,
    /// Horizontal advance of the glyph.
    pub advance: i32,
}

/// The result of an SDL_ttf font operation.
pub type FontResult<T> = Result<T, FontError>;

/// A font-related error.
#[derive(Clone, Debug)]
pub enum FontError {
    /// A byte string contains an embedded NUL byte.
    InvalidLatin1Text(NulError),
    /// SDL_ttf reported an error.
    SdlError(Error),
}

impl fmt::Display for FontError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FontError::InvalidLatin1Text(value) => {
                return write!(formatter, "Invalid text bytes: {}", value);
            }
            FontError::SdlError(value) => {
                return write!(formatter, "SDL3 error: {}", value);
            }
        }
    }
}

impl error::Error for FontError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            FontError::InvalidLatin1Text(value) => return Some(value),
            FontError::SdlError(value) => return Some(value),
        }
    }
}

static TTF_COUNT: AtomicU32 = AtomicU32::new(0);

fn path_to_cstring(path: &Path) -> Result<CString, Error> {
    let text = match path.to_str() {
        Some(value) => value,
        None => return Err(Error(String::from("path contains invalid UTF-8"))),
    };
    let c_text = match CString::new(text) {
        Ok(value) => value,
        Err(error) => return Err(Error(error.to_string())),
    };
    return Ok(c_text);
}

fn raw_color(color: crate::pixels::Color) -> crate::sdl3_pixels::Color {
    return crate::sdl3_pixels::Color {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    };
}

fn surface_from_ll<'a>(
    raw: *mut crate::sdl3_surface::Surface,
) -> Result<crate::surface::Surface<'a>, Error> {
    if raw.is_null() {
        return Err(get_error());
    }
    return Ok(unsafe { crate::surface::Surface::from_ll(raw) });
}

/// RAII context for SDL_ttf initialization.
#[must_use]
pub struct Sdl3TtfContext;

impl Sdl3TtfContext {
    fn new() -> Result<Sdl3TtfContext, Error> {
        let previous = TTF_COUNT.fetch_add(1, Ordering::Relaxed);
        if previous == 0 {
            let ok = unsafe { Init() };
            if !ok {
                TTF_COUNT.store(0, Ordering::Relaxed);
                return Err(get_error());
            }
        }
        return Ok(Sdl3TtfContext);
    }

    /// Load a font from a file with the given point size.
    #[doc(alias = "TTF_OpenFont")]
    pub fn load_font<P: AsRef<Path>>(
        &self,
        path: P,
        point_size: f32,
    ) -> Result<Font<'static>, Error> {
        let c_path = match path_to_cstring(path.as_ref()) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let raw = unsafe { OpenFont(c_path.as_ptr(), point_size) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Font::new(self.clone(), raw, None));
    }

    /// Load a font from an SDL IOStream with the given point size.
    #[doc(alias = "TTF_OpenFontIO")]
    pub fn load_font_from_iostream<'r>(
        &self,
        iostream: IOStream<'r>,
        point_size: f32,
    ) -> Result<Font<'r>, Error> {
        let raw = unsafe { OpenFontIO(iostream.raw(), false, point_size) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Font::new(self.clone(), raw, Some(iostream)));
    }
}

impl Clone for Sdl3TtfContext {
    fn clone(&self) -> Sdl3TtfContext {
        let previous = TTF_COUNT.fetch_add(1, Ordering::Relaxed);
        assert!(previous > 0, "cloning an uninitialized SDL_ttf context");
        return Sdl3TtfContext;
    }
}

impl Drop for Sdl3TtfContext {
    fn drop(&mut self) {
        let previous = TTF_COUNT.fetch_sub(1, Ordering::Relaxed);
        assert!(previous > 0, "dropping an uninitialized SDL_ttf context");
        if previous == 1 {
            unsafe {
                Quit();
            }
        }
        return;
    }
}

/// Initialize SDL_ttf and return an RAII context guard.
#[doc(alias = "TTF_Init")]
pub fn init() -> Result<Sdl3TtfContext, Error> {
    return Sdl3TtfContext::new();
}

/// Return true if SDL_ttf has been initialized.
#[doc(alias = "TTF_WasInit")]
pub fn has_been_initialized() -> bool {
    return unsafe { WasInit() == 1 };
}

/// Get the version of the dynamically linked SDL_ttf library.
#[doc(alias = "TTF_Version")]
pub fn get_linked_version() -> i32 {
    return unsafe { Version() };
}

enum RenderableText<'a> {
    Utf8(&'a str),
    Char(String),
}

impl RenderableText<'_> {
    fn convert(&self) -> FontResult<CString> {
        let bytes: &[u8] = match self {
            RenderableText::Utf8(text) => text.as_bytes(),
            RenderableText::Char(text) => text.as_bytes(),
        };
        let c_text = match CString::new(bytes) {
            Ok(value) => value,
            Err(error) => return Err(FontError::InvalidLatin1Text(error)),
        };
        return Ok(c_text);
    }
}

/// A loaded TTF font.
pub struct Font<'iostream> {
    raw: *mut RawFont,
    #[allow(dead_code)]
    context: Sdl3TtfContext,
    iostream: Option<IOStream<'iostream>>,
    _marker: PhantomData<*mut ()>,
}

impl<'r> Drop for Font<'r> {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                CloseFont(self.raw);
            }
        }
        return;
    }
}

impl<'r> Font<'r> {
    pub(crate) fn new(
        context: Sdl3TtfContext,
        raw: *mut RawFont,
        iostream: Option<IOStream<'r>>,
    ) -> Font<'r> {
        return Font {
            raw,
            context,
            iostream,
            _marker: PhantomData,
        };
    }

    /// Get the raw font pointer.
    pub fn raw(&self) -> *mut RawFont {
        return self.raw;
    }

    /// Copy this font. Fonts created from an IOStream cannot be copied.
    #[doc(alias = "TTF_CopyFont")]
    pub fn try_clone(&self) -> Result<Font<'r>, Error> {
        if self.iostream.is_some() {
            return Err(Error(String::from("Can't copy Font using IOStream")));
        }
        let raw = unsafe { CopyFont(self.raw) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Font {
            raw,
            context: self.context.clone(),
            iostream: None,
            _marker: PhantomData,
        });
    }

    /// Start rendering the given UTF-8 text.
    pub fn render<'a, 'b>(&'a self, text: &'b str) -> PartialRendering<'a, 'b>
    where
        'r: 'a,
    {
        return PartialRendering {
            text: RenderableText::Utf8(text),
            font: self,
        };
    }

    /// Start rendering the given character.
    pub fn render_char<'a>(&'a self, ch: char) -> PartialRendering<'a, 'static>
    where
        'r: 'a,
    {
        let mut text = String::with_capacity(ch.len_utf8());
        text.push(ch);
        return PartialRendering {
            text: RenderableText::Char(text),
            font: self,
        };
    }

    /// Get the width and height of the given text.
    #[doc(alias = "TTF_GetStringSize")]
    pub fn size_of(&self, text: &str) -> FontResult<(u32, u32)> {
        let c_text = match RenderableText::Utf8(text).convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let mut width: c_int = 0;
        let mut height: c_int = 0;
        let ok = unsafe {
            GetStringSize(
                self.raw,
                c_text.as_ptr() as *mut u8,
                0,
                &mut width,
                &mut height,
            )
        };
        if !ok {
            return Err(FontError::SdlError(get_error()));
        }
        return Ok((width as u32, height as u32));
    }

    /// Get the width and height of the given character.
    pub fn size_of_char(&self, ch: char) -> FontResult<(u32, u32)> {
        let mut text = String::with_capacity(ch.len_utf8());
        text.push(ch);
        return self.size_of(&text);
    }

    /// Get the font style flags.
    #[doc(alias = "TTF_GetFontStyle")]
    pub fn get_style(&self) -> FontStyle {
        let flags = unsafe { GetFontStyle(self.raw) };
        return FontStyle::from_bits(flags.bits());
    }

    /// Set the font style flags.
    #[doc(alias = "TTF_SetFontStyle")]
    pub fn set_style(&mut self, styles: FontStyle) {
        unsafe {
            SetFontStyle(self.raw, FontStyleFlags(styles.bits()));
        }
        return;
    }

    /// Add a fallback font for missing glyphs.
    #[doc(alias = "TTF_AddFallbackFont")]
    pub fn add_fallback_font(&mut self, other: &Font<'static>) -> Result<(), Error> {
        let ok = unsafe { AddFallbackFont(self.raw, other.raw) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Remove a fallback font.
    #[doc(alias = "TTF_RemoveFallbackFont")]
    pub fn remove_fallback_font(&mut self, other: &Font<'static>) {
        unsafe {
            RemoveFallbackFont(self.raw, other.raw);
        }
        return;
    }

    /// Remove all fallback fonts.
    #[doc(alias = "TTF_ClearFallbackFonts")]
    pub fn clear_fallback_font(&mut self) {
        unsafe {
            ClearFallbackFonts(self.raw);
        }
        return;
    }

    /// Remove all fallback fonts.
    #[doc(alias = "TTF_ClearFallbackFonts")]
    pub fn clear_fallback_fonts(&mut self) {
        unsafe {
            ClearFallbackFonts(self.raw);
        }
        return;
    }

    /// Get the font outline width.
    #[doc(alias = "TTF_GetFontOutline")]
    pub fn get_outline_width(&self) -> u16 {
        return unsafe { GetFontOutline(self.raw) } as u16;
    }

    /// Set the font outline width.
    #[doc(alias = "TTF_SetFontOutline")]
    pub fn set_outline_width(&mut self, width: u16) -> bool {
        return unsafe { SetFontOutline(self.raw, width as c_int) };
    }

    /// Get the Freetype hinting mode.
    #[doc(alias = "TTF_GetFontHinting")]
    pub fn get_hinting(&self) -> Hinting {
        return unsafe { GetFontHinting(self.raw) };
    }

    /// Set the Freetype hinting mode.
    #[doc(alias = "TTF_SetFontHinting")]
    pub fn set_hinting(&mut self, hinting: Hinting) {
        unsafe {
            SetFontHinting(self.raw, hinting);
        }
        return;
    }

    /// Return true if kerning is enabled.
    #[doc(alias = "TTF_GetFontKerning")]
    pub fn get_kerning(&self) -> bool {
        return unsafe { GetFontKerning(self.raw) };
    }

    /// Set whether kerning is enabled.
    #[doc(alias = "TTF_SetFontKerning")]
    pub fn set_kerning(&mut self, kerning: bool) {
        unsafe {
            SetFontKerning(self.raw, kerning);
        }
        return;
    }

    /// Get the total height of the font.
    #[doc(alias = "TTF_GetFontHeight")]
    pub fn height(&self) -> i32 {
        return unsafe { GetFontHeight(self.raw) } as i32;
    }

    /// Get the font ascent.
    #[doc(alias = "TTF_GetFontAscent")]
    pub fn ascent(&self) -> i32 {
        return unsafe { GetFontAscent(self.raw) } as i32;
    }

    /// Get the font descent (normally negative).
    #[doc(alias = "TTF_GetFontDescent")]
    pub fn descent(&self) -> i32 {
        return unsafe { GetFontDescent(self.raw) } as i32;
    }

    /// Get the recommended line spacing.
    #[doc(alias = "TTF_GetFontLineSkip")]
    pub fn recommended_line_spacing(&self) -> i32 {
        return unsafe { GetFontLineSkip(self.raw) } as i32;
    }

    /// Get the line skip setting.
    #[doc(alias = "TTF_GetFontLineSkip")]
    pub fn get_line_skip(&self) -> i32 {
        return unsafe { GetFontLineSkip(self.raw) } as i32;
    }

    /// Set the line skip setting.
    #[doc(alias = "TTF_SetFontLineSkip")]
    pub fn set_line_skip(&mut self, lineskip: i32) {
        unsafe {
            SetFontLineSkip(self.raw, lineskip);
        }
        return;
    }

    /// Get the number of faces in this font file.
    #[doc(alias = "TTF_GetNumFontFaces")]
    pub fn face_count(&self) -> u16 {
        return unsafe { GetNumFontFaces(self.raw) } as u16;
    }

    /// Return true if the current face is fixed width.
    #[doc(alias = "TTF_FontIsFixedWidth")]
    pub fn face_is_fixed_width(&self) -> bool {
        return unsafe { FontIsFixedWidth(self.raw) };
    }

    /// Return true if the current face is scalable.
    #[doc(alias = "TTF_FontIsScalable")]
    pub fn face_is_scalable(&self) -> bool {
        return unsafe { FontIsScalable(self.raw) };
    }

    /// Get the family name of the current face.
    #[doc(alias = "TTF_GetFontFamilyName")]
    pub fn face_family_name(&self) -> Option<String> {
        let c_name = unsafe { GetFontFamilyName(self.raw) };
        if c_name.is_null() {
            return None;
        }
        let name = unsafe { CStr::from_ptr(c_name) };
        return Some(String::from_utf8_lossy(name.to_bytes()).to_string());
    }

    /// Get the style name of the current face.
    #[doc(alias = "TTF_GetFontStyleName")]
    pub fn face_style_name(&self) -> Option<String> {
        let c_name = unsafe { GetFontStyleName(self.raw) };
        if c_name.is_null() {
            return None;
        }
        let name = unsafe { CStr::from_ptr(c_name) };
        return Some(String::from_utf8_lossy(name.to_bytes()).to_string());
    }

    /// Return true if the font has a glyph for the character.
    #[doc(alias = "TTF_FontHasGlyph")]
    pub fn has_glyph(&self, ch: char) -> bool {
        return unsafe { FontHasGlyph(self.raw, ch as u32) };
    }

    /// Return a glyph index-like value if the character is present.
    #[doc(alias = "TTF_FontHasGlyph")]
    pub fn find_glyph(&self, ch: char) -> Option<u16> {
        let present = unsafe { FontHasGlyph(self.raw, ch as u32) };
        if !present {
            return None;
        }
        return Some(present as u16);
    }

    /// Get glyph metrics for a character, returning `None` on failure.
    #[doc(alias = "TTF_GetGlyphMetrics")]
    pub fn find_glyph_metrics(&self, ch: char) -> Option<GlyphMetrics> {
        let mut minx: c_int = 0;
        let mut maxx: c_int = 0;
        let mut miny: c_int = 0;
        let mut maxy: c_int = 0;
        let mut advance: c_int = 0;
        let ok = unsafe {
            GetGlyphMetrics(
                self.raw,
                ch as u32,
                &mut minx,
                &mut maxx,
                &mut miny,
                &mut maxy,
                &mut advance,
            )
        };
        if !ok {
            return None;
        }
        return Some(GlyphMetrics {
            minx,
            maxx,
            miny,
            maxy,
            advance,
        });
    }

    /// Get glyph metrics for a character.
    #[doc(alias = "TTF_GetGlyphMetrics")]
    pub fn glyph_metrics(&self, ch: char) -> Result<GlyphMetrics, Error> {
        let mut minx: c_int = 0;
        let mut maxx: c_int = 0;
        let mut miny: c_int = 0;
        let mut maxy: c_int = 0;
        let mut advance: c_int = 0;
        let ok = unsafe {
            GetGlyphMetrics(
                self.raw,
                ch as u32,
                &mut minx,
                &mut maxx,
                &mut miny,
                &mut maxy,
                &mut advance,
            )
        };
        if !ok {
            return Err(get_error());
        }
        return Ok(GlyphMetrics {
            minx,
            maxx,
            miny,
            maxy,
            advance,
        });
    }

    /// Get the rendered image of a glyph as a surface.
    #[doc(alias = "TTF_GetGlyphImage")]
    pub fn glyph_image(&self, ch: char) -> Result<crate::surface::Surface<'static>, Error> {
        let mut image_type = ImageType::INVALID;
        let raw = unsafe { GetGlyphImage(self.raw, ch as u32, &mut image_type) };
        return surface_from_ll::<'static>(raw);
    }

    /// Get the rendered image of a glyph by index as a surface.
    #[doc(alias = "TTF_GetGlyphImageForIndex")]
    pub fn glyph_image_for_index(
        &self,
        glyph_index: u32,
    ) -> Result<crate::surface::Surface<'static>, Error> {
        let mut image_type = ImageType::INVALID;
        let raw = unsafe { GetGlyphImageForIndex(self.raw, glyph_index, &mut image_type) };
        return surface_from_ll::<'static>(raw);
    }

    /// Get the kerning between two characters.
    #[doc(alias = "TTF_GetGlyphKerning")]
    pub fn get_glyph_kerning(&self, previous_ch: char, ch: char) -> Result<i32, Error> {
        let mut kerning: c_int = 0;
        let ok = unsafe { GetGlyphKerning(self.raw, previous_ch as u32, ch as u32, &mut kerning) };
        if !ok {
            return Err(get_error());
        }
        return Ok(kerning);
    }

    /// Get the current font point size.
    #[doc(alias = "TTF_GetFontSize")]
    pub fn get_size(&self) -> Result<f32, Error> {
        let size = unsafe { GetFontSize(self.raw) };
        if size == 0.0 {
            return Err(get_error());
        }
        return Ok(size);
    }

    /// Set the font point size.
    #[doc(alias = "TTF_SetFontSize")]
    pub fn set_size(&self, size: f32) -> Result<(), Error> {
        let ok = unsafe { SetFontSize(self.raw, size) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Set the font point size and DPI.
    #[doc(alias = "TTF_SetFontSizeDPI")]
    pub fn set_size_dpi(&self, point_size: f32, hdpi: i32, vdpi: i32) -> Result<(), Error> {
        let ok = unsafe { SetFontSizeDPI(self.raw, point_size, hdpi, vdpi) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Get the font weight.
    #[doc(alias = "TTF_GetFontWeight")]
    pub fn get_weight(&self) -> i32 {
        return unsafe { GetFontWeight(self.raw) } as i32;
    }

    /// Return true if SDF rendering is enabled.
    #[doc(alias = "TTF_GetFontSDF")]
    pub fn is_sdf(&self) -> bool {
        return unsafe { GetFontSDF(self.raw) };
    }

    /// Enable or disable SDF rendering.
    #[doc(alias = "TTF_SetFontSDF")]
    pub fn set_sdf(&self, enabled: bool) -> Result<(), Error> {
        let ok = unsafe { SetFontSDF(self.raw, enabled) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Get the properties associated with this font.
    #[doc(alias = "TTF_GetFontProperties")]
    pub fn properties(&self) -> crate::properties::Properties {
        let id = unsafe { GetFontProperties(self.raw) };
        return crate::properties::Properties::const_from_ll(id);
    }
}

/// A builder for rendering text with a font.
#[must_use]
pub struct PartialRendering<'f, 'text> {
    text: RenderableText<'text>,
    font: &'f Font<'f>,
}

impl<'f, 'text> PartialRendering<'f, 'text> {
    /// Render text in solid mode.
    #[doc(alias = "TTF_RenderText_Solid")]
    pub fn solid<'b, T>(self, color: T) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let color_value: crate::pixels::Color = color.into();
        let raw = unsafe {
            RenderText_Solid(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(color_value),
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }

    /// Render text in shaded mode.
    #[doc(alias = "TTF_RenderText_Shaded")]
    pub fn shaded<'b, T>(self, color: T, background: T) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let foreground: crate::pixels::Color = color.into();
        let background_value: crate::pixels::Color = background.into();
        let raw = unsafe {
            RenderText_Shaded(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(foreground),
                raw_color(background_value),
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }

    /// Render text in blended mode.
    #[doc(alias = "TTF_RenderText_Blended")]
    pub fn blended<'b, T>(self, color: T) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let color_value: crate::pixels::Color = color.into();
        let raw = unsafe {
            RenderText_Blended(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(color_value),
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }

    /// Render wrapped text in blended mode.
    #[doc(alias = "TTF_RenderText_Blended_Wrapped")]
    pub fn blended_wrapped<'b, T>(
        self,
        color: T,
        wrap_max_width: i32,
    ) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let color_value: crate::pixels::Color = color.into();
        let raw = unsafe {
            RenderText_Blended_Wrapped(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(color_value),
                wrap_max_width,
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }

    /// Render text in LCD subpixel mode.
    #[doc(alias = "TTF_RenderText_LCD")]
    pub fn lcd<'b, T>(self, foreground: T, background: T) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let foreground_value: crate::pixels::Color = foreground.into();
        let background_value: crate::pixels::Color = background.into();
        let raw = unsafe {
            RenderText_LCD(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(foreground_value),
                raw_color(background_value),
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }

    /// Render wrapped text in LCD subpixel mode.
    #[doc(alias = "TTF_RenderText_LCD_Wrapped")]
    pub fn lcd_wrapped<'b, T>(
        self,
        foreground: T,
        background: T,
        wrap_max_width: i32,
    ) -> FontResult<crate::surface::Surface<'b>>
    where
        T: Into<crate::pixels::Color>,
    {
        let source = match self.text.convert() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let foreground_value: crate::pixels::Color = foreground.into();
        let background_value: crate::pixels::Color = background.into();
        let raw = unsafe {
            RenderText_LCD_Wrapped(
                self.font.raw,
                source.as_ptr() as *mut u8,
                0,
                raw_color(foreground_value),
                raw_color(background_value),
                wrap_max_width,
            )
        };
        let surface = match surface_from_ll::<'b>(raw) {
            Ok(value) => value,
            Err(error) => return Err(FontError::SdlError(error)),
        };
        return Ok(surface);
    }
}

#[cfg(test)]
mod ttf_safe_test {
    use super::*;

    #[test]
    fn test_font_style_bits() {
        assert_eq!(FontStyle::NORMAL.bits(), 0, "got/want normal bits");
        assert_eq!(FontStyle::BOLD.bits(), 1, "got/want bold bits");
        assert_eq!(FontStyle::ITALIC.bits(), 2, "got/want italic bits");
        assert_eq!(FontStyle::UNDERLINE.bits(), 4, "got/want underline bits");
        assert_eq!(
            FontStyle::STRIKETHROUGH.bits(),
            8,
            "got/want strikethrough bits"
        );
        let combined = FontStyle::BOLD | FontStyle::UNDERLINE;
        assert_eq!(combined.bits(), 5, "got/want combined bits");
        assert!(combined.contains(FontStyle::BOLD), "contains bold");
        assert!(
            combined.intersects(FontStyle::UNDERLINE),
            "intersects underline"
        );
        assert!(!combined.contains(FontStyle::ITALIC), "not contains italic");
        assert_eq!(
            FontStyle::from_bits_truncate(0xFF).bits(),
            0x0F,
            "got/want truncated bits"
        );
        assert!(FontStyle::empty().is_empty(), "empty style");
        return;
    }

    #[test]
    fn test_glyph_metrics_default() {
        let metrics = GlyphMetrics::default();
        assert_eq!(metrics.minx, 0, "got/want minx");
        assert_eq!(metrics.maxx, 0, "got/want maxx");
        assert_eq!(metrics.miny, 0, "got/want miny");
        assert_eq!(metrics.maxy, 0, "got/want maxy");
        assert_eq!(metrics.advance, 0, "got/want advance");
        let other = GlyphMetrics {
            minx: 1,
            maxx: 2,
            miny: 3,
            maxy: 4,
            advance: 5,
        };
        assert_eq!(other.advance, 5, "got/want advance field");
        return;
    }

    #[test]
    fn test_safe_ttf_signatures_compile() {
        assert_eq!(
            core::mem::size_of::<Sdl3TtfContext>(),
            0,
            "got/want context size"
        );
        assert_eq!(FONT_WEIGHT_BOLD, 700, "got/want bold weight");
        assert_eq!(FONT_WEIGHT_BLACK, 900, "got/want black weight");
        assert_eq!(ImageType::SDF as i32, 3, "got/want SDF image type");
        return;
    }
}
