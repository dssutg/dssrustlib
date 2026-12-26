use crate::*;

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
    pub glyph_font: *mut Font,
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
    pub font: *mut Font,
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

/// SDL struct `Font`.
#[repr(C)]
pub struct Font {
    _private: [u8; 0],
}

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

/// SDL enum `FontStyle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum FontStyle {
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
    pub fn OpenFont(file: *const c_char, ptsize: f32) -> *mut Font;
    /// SDL C binding `TTF_OpenFontIO`.
    #[link_name = "TTF_OpenFontIO"]
    pub fn OpenFontIO(src: *mut crate::IOStream, closeio: bool, ptsize: f32) -> *mut Font;
    /// SDL C binding `TTF_OpenFontWithProperties`.
    #[link_name = "TTF_OpenFontWithProperties"]
    pub fn OpenFontWithProperties(props: crate::PropertiesID) -> *mut Font;
    /// SDL C binding `TTF_CopyFont`.
    #[link_name = "TTF_CopyFont"]
    pub fn CopyFont(existing_font: *mut Font) -> *mut Font;
    /// SDL C binding `TTF_GetFontProperties`.
    #[link_name = "TTF_GetFontProperties"]
    pub fn GetFontProperties(font: *mut Font) -> crate::PropertiesID;
    /// SDL C binding `TTF_GetFontGeneration`.
    #[link_name = "TTF_GetFontGeneration"]
    pub fn GetFontGeneration(font: *mut Font) -> u32;
    /// SDL C binding `TTF_GetFontSize`.
    #[link_name = "TTF_GetFontSize"]
    pub fn GetFontSize(font: *mut Font) -> f32;
    /// SDL C binding `TTF_SetFontStyle`.
    #[link_name = "TTF_SetFontStyle"]
    pub fn SetFontStyle(font: *mut Font, style: FontStyleFlags);
    /// SDL C binding `TTF_GetFontStyle`.
    #[link_name = "TTF_GetFontStyle"]
    pub fn GetFontStyle(font: *mut Font) -> FontStyleFlags;
    /// SDL C binding `TTF_SetFontOutline`.
    #[link_name = "TTF_SetFontOutline"]
    pub fn SetFontOutline(font: *mut Font, outline: c_int) -> bool;
    /// SDL C binding `TTF_GetFontOutline`.
    #[link_name = "TTF_GetFontOutline"]
    pub fn GetFontOutline(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_SetFontHinting`.
    #[link_name = "TTF_SetFontHinting"]
    pub fn SetFontHinting(font: *mut Font, hinting: Hinting);
    /// SDL C binding `TTF_GetFontHinting`.
    #[link_name = "TTF_GetFontHinting"]
    pub fn GetFontHinting(font: *mut Font) -> Hinting;
    /// SDL C binding `TTF_GetNumFontFaces`.
    #[link_name = "TTF_GetNumFontFaces"]
    pub fn GetNumFontFaces(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_SetFontSDF`.
    #[link_name = "TTF_SetFontSDF"]
    pub fn SetFontSDF(font: *mut Font, enabled: bool) -> bool;
    /// SDL C binding `TTF_GetFontSDF`.
    #[link_name = "TTF_GetFontSDF"]
    pub fn GetFontSDF(font: *mut Font) -> bool;
    /// SDL C binding `TTF_GetFontWeight`.
    #[link_name = "TTF_GetFontWeight"]
    pub fn GetFontWeight(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_SetFontWrapAlignment`.
    #[link_name = "TTF_SetFontWrapAlignment"]
    pub fn SetFontWrapAlignment(font: *mut Font, align: HorizontalAlignment);
    /// SDL C binding `TTF_GetFontWrapAlignment`.
    #[link_name = "TTF_GetFontWrapAlignment"]
    pub fn GetFontWrapAlignment(font: *mut Font) -> HorizontalAlignment;
    /// SDL C binding `TTF_GetFontHeight`.
    #[link_name = "TTF_GetFontHeight"]
    pub fn GetFontHeight(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_GetFontAscent`.
    #[link_name = "TTF_GetFontAscent"]
    pub fn GetFontAscent(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_GetFontDescent`.
    #[link_name = "TTF_GetFontDescent"]
    pub fn GetFontDescent(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_SetFontLineSkip`.
    #[link_name = "TTF_SetFontLineSkip"]
    pub fn SetFontLineSkip(font: *mut Font, lineskip: c_int);
    /// SDL C binding `TTF_GetFontLineSkip`.
    #[link_name = "TTF_GetFontLineSkip"]
    pub fn GetFontLineSkip(font: *mut Font) -> c_int;
    /// SDL C binding `TTF_SetFontKerning`.
    #[link_name = "TTF_SetFontKerning"]
    pub fn SetFontKerning(font: *mut Font, enabled: bool);
    /// SDL C binding `TTF_GetFontKerning`.
    #[link_name = "TTF_GetFontKerning"]
    pub fn GetFontKerning(font: *mut Font) -> bool;
    /// SDL C binding `TTF_FontIsFixedWidth`.
    #[link_name = "TTF_FontIsFixedWidth"]
    pub fn FontIsFixedWidth(font: *mut Font) -> bool;
    /// SDL C binding `TTF_FontIsScalable`.
    #[link_name = "TTF_FontIsScalable"]
    pub fn FontIsScalable(font: *mut Font) -> bool;
    /// SDL C binding `TTF_GetFontFamilyName`.
    #[link_name = "TTF_GetFontFamilyName"]
    pub fn GetFontFamilyName(font: *mut Font) -> *const c_char;
    /// SDL C binding `TTF_GetFontStyleName`.
    #[link_name = "TTF_GetFontStyleName"]
    pub fn GetFontStyleName(font: *mut Font) -> *const c_char;
    /// SDL C binding `TTF_GetFontDirection`.
    #[link_name = "TTF_GetFontDirection"]
    pub fn GetFontDirection(font: *mut Font) -> Direction;
    /// SDL C binding `TTF_StringToTag`.
    #[link_name = "TTF_StringToTag"]
    pub fn StringToTag(string: *const c_char) -> u32;
    /// SDL C binding `TTF_GetFontScript`.
    #[link_name = "TTF_GetFontScript"]
    pub fn GetFontScript(font: *mut Font) -> u32;
    /// SDL C binding `TTF_GetGlyphScript`.
    #[link_name = "TTF_GetGlyphScript"]
    pub fn GetGlyphScript(ch: u32) -> u32;
    /// SDL C binding `TTF_FontHasGlyph`.
    #[link_name = "TTF_FontHasGlyph"]
    pub fn FontHasGlyph(font: *mut Font, ch: u32) -> bool;
    /// SDL C binding `TTF_GetGlyphImage`.
    #[link_name = "TTF_GetGlyphImage"]
    pub fn GetGlyphImage(
        font: *mut Font,
        ch: u32,
        image_type: *mut ImageType,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_GetGlyphImageForIndex`.
    #[link_name = "TTF_GetGlyphImageForIndex"]
    pub fn GetGlyphImageForIndex(
        font: *mut Font,
        glyph_index: u32,
        image_type: *mut ImageType,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Solid`.
    #[link_name = "TTF_RenderText_Solid"]
    pub fn RenderText_Solid(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Solid_Wrapped`.
    #[link_name = "TTF_RenderText_Solid_Wrapped"]
    pub fn RenderText_Solid_Wrapped(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        wrap_Length: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Solid`.
    #[link_name = "TTF_RenderGlyph_Solid"]
    pub fn RenderGlyph_Solid(font: *mut Font, ch: u32, fg: crate::Color) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Shaded`.
    #[link_name = "TTF_RenderText_Shaded"]
    pub fn RenderText_Shaded(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Shaded_Wrapped`.
    #[link_name = "TTF_RenderText_Shaded_Wrapped"]
    pub fn RenderText_Shaded_Wrapped(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Shaded`.
    #[link_name = "TTF_RenderGlyph_Shaded"]
    pub fn RenderGlyph_Shaded(
        font: *mut Font,
        ch: u32,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Blended`.
    #[link_name = "TTF_RenderText_Blended"]
    pub fn RenderText_Blended(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_Blended_Wrapped`.
    #[link_name = "TTF_RenderText_Blended_Wrapped"]
    pub fn RenderText_Blended_Wrapped(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_Blended`.
    #[link_name = "TTF_RenderGlyph_Blended"]
    pub fn RenderGlyph_Blended(font: *mut Font, ch: u32, fg: crate::Color) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_LCD`.
    #[link_name = "TTF_RenderText_LCD"]
    pub fn RenderText_LCD(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderText_LCD_Wrapped`.
    #[link_name = "TTF_RenderText_LCD_Wrapped"]
    pub fn RenderText_LCD_Wrapped(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        fg: crate::Color,
        bg: crate::Color,
        wrap_width: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `TTF_RenderGlyph_LCD`.
    #[link_name = "TTF_RenderGlyph_LCD"]
    pub fn RenderGlyph_LCD(
        font: *mut Font,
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
        font: *mut Font,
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
    pub fn GetTextFont(text: *mut Text) -> *mut Font;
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
    pub fn AddFallbackFont(font: *mut Font, fallback: *mut Font) -> bool;
    /// SDL C binding `TTF_RemoveFallbackFont`.
    #[link_name = "TTF_RemoveFallbackFont"]
    pub fn RemoveFallbackFont(font: *mut Font, fallback: *mut Font);
    /// SDL C binding `TTF_ClearFallbackFonts`.
    #[link_name = "TTF_ClearFallbackFonts"]
    pub fn ClearFallbackFonts(font: *mut Font);
    /// SDL C binding `TTF_SetFontSize`.
    #[link_name = "TTF_SetFontSize"]
    pub fn SetFontSize(font: *mut Font, ptsize: f32) -> bool;
    /// SDL C binding `TTF_SetFontSizeDPI`.
    #[link_name = "TTF_SetFontSizeDPI"]
    pub fn SetFontSizeDPI(font: *mut Font, ptsize: f32, hdpi: c_int, vdpi: c_int) -> bool;
    /// SDL C binding `TTF_GetFontDPI`.
    #[link_name = "TTF_GetFontDPI"]
    pub fn GetFontDPI(font: *mut Font, hdpi: *mut c_int, vdpi: *mut c_int) -> bool;
    /// SDL C binding `TTF_SetFontDirection`.
    #[link_name = "TTF_SetFontDirection"]
    pub fn SetFontDirection(font: *mut Font, direction: Direction) -> bool;
    /// SDL C binding `TTF_TagToString`.
    #[link_name = "TTF_TagToString"]
    pub fn TagToString(tag: u32, string: *mut c_char, size: usize);
    /// SDL C binding `TTF_SetFontScript`.
    #[link_name = "TTF_SetFontScript"]
    pub fn SetFontScript(font: *mut Font, script: u32) -> bool;
    /// SDL C binding `TTF_SetFontLanguage`.
    #[link_name = "TTF_SetFontLanguage"]
    pub fn SetFontLanguage(font: *mut Font, language_bcp47: *const c_char) -> bool;
    /// SDL C binding `TTF_GetGlyphMetrics`.
    #[link_name = "TTF_GetGlyphMetrics"]
    pub fn GetGlyphMetrics(
        font: *mut Font,
        ch: u32,
        minx: *mut c_int,
        maxx: *mut c_int,
        miny: *mut c_int,
        maxy: *mut c_int,
        advance: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_GetGlyphKerning`.
    #[link_name = "TTF_GetGlyphKerning"]
    pub fn GetGlyphKerning(font: *mut Font, previous_ch: u32, ch: u32, kerning: *mut c_int)
        -> bool;
    /// SDL C binding `TTF_GetStringSize`.
    #[link_name = "TTF_GetStringSize"]
    pub fn GetStringSize(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        w: *mut c_int,
        h: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_GetStringSizeWrapped`.
    #[link_name = "TTF_GetStringSizeWrapped"]
    pub fn GetStringSizeWrapped(
        font: *mut Font,
        text: *mut u8,
        length: usize,
        wrap_width: c_int,
        w: *mut c_int,
        h: *mut c_int,
    ) -> bool;
    /// SDL C binding `TTF_MeasureString`.
    #[link_name = "TTF_MeasureString"]
    pub fn MeasureString(
        font: *mut Font,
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
    pub fn SetTextFont(text: *mut Text, font: *mut Font) -> bool;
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
    pub fn CloseFont(font: *mut Font);
    /// SDL C binding `TTF_Quit`.
    #[link_name = "TTF_Quit"]
    pub fn Quit();
}
