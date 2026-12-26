use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceFlags(pub u32);
impl SurfaceFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for SurfaceFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for SurfaceFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for SurfaceFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for SurfaceFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for SurfaceFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for SurfaceFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for SurfaceFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `SurfaceFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SurfaceFlag {
    /// Surface uses preallocated pixel memory
    PREALLOCATED = 0,
    /// Surface needs to be locked to access pixels
    LOCK_NEEDED = 1,
    /// Surface is currently locked
    LOCKED = 2,
    /// Surface uses pixel memory allocated with SDL_aligned_alloc()
    SIMD_ALIGNED = 3,
}

/// SDL constant `SURFACE_PREALLOCATED`.
pub const SURFACE_PREALLOCATED: SurfaceFlags = SurfaceFlags(1);

/// SDL constant `SURFACE_LOCK_NEEDED`.
pub const SURFACE_LOCK_NEEDED: SurfaceFlags = SurfaceFlags(2);

/// SDL constant `SURFACE_LOCKED`.
pub const SURFACE_LOCKED: SurfaceFlags = SurfaceFlags(4);

/// SDL constant `SURFACE_SIMD_ALIGNED`.
pub const SURFACE_SIMD_ALIGNED: SurfaceFlags = SurfaceFlags(8);

/// SDL enum `ScaleMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ScaleMode {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `NEAREST`.
    NEAREST = 0,
    /// nearest pixel sampling
    LINEAR = 1,
    /// linear filtering
    PIXELART = 2,
}

/// SDL enum `FlipMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FlipMode {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Do not flip
    HORIZONTAL = 1,
    /// flip horizontally
    VERTICAL = 2,
    /// flip vertically
    /// flip horizontally and vertically (not a diagonal flip)
    HORIZONTAL_AND_VERTICAL = 3,
}

/// SDL struct `Surface`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// The flags of the surface, read-only
    pub flags: SurfaceFlags,
    /// The format of the surface, read-only
    pub format: PixelFormat,
    /// The width of the surface, read-only.
    pub w: c_int,
    /// The height of the surface, read-only.
    pub h: c_int,
    /// The distance in bytes between rows of pixels, read-only
    pub pitch: c_int,
    /// A pointer to the pixels of the surface, the pixels are writeable if non-NULL
    pub pixels: *mut c_void,
    /// Application reference count, used when freeing surface
    pub refcount: c_int,
    /// Reserved for internal use
    pub reserved: *mut c_void,
}

/// SDL constant `PROP_SURFACE_SDR_WHITE_POINT_FLOAT`.
pub const PROP_SURFACE_SDR_WHITE_POINT_FLOAT: &str = "SDL.surface.SDR_white_point";

/// SDL constant `PROP_SURFACE_HDR_HEADROOM_FLOAT`.
pub const PROP_SURFACE_HDR_HEADROOM_FLOAT: &str = "SDL.surface.HDR_headroom";

/// SDL constant `PROP_SURFACE_TONEMAP_OPERATOR_STRING`.
pub const PROP_SURFACE_TONEMAP_OPERATOR_STRING: &str = "SDL.surface.tonemap";

/// SDL constant `PROP_SURFACE_HOTSPOT_X_NUMBER`.
pub const PROP_SURFACE_HOTSPOT_X_NUMBER: &str = "SDL.surface.hotspot.x";

/// SDL constant `PROP_SURFACE_HOTSPOT_Y_NUMBER`.
pub const PROP_SURFACE_HOTSPOT_Y_NUMBER: &str = "SDL.surface.hotspot.y";

/// SDL constant `PROP_SURFACE_ROTATION_FLOAT`.
pub const PROP_SURFACE_ROTATION_FLOAT: &str = "SDL.surface.rotation";

/// Returns true if the surface needs to be locked before pixel access.
/// # Safety `S` must point to a valid `Surface`.
pub unsafe fn MUSTLOCK(S: *mut Surface) -> bool {
    return ((*S).flags.0 & (1u32 << (SurfaceFlag::LOCK_NEEDED as u32))) != 0;
}

unsafe extern "C" {
    /// SDL C binding `SDL_CreateSurface`.
    #[link_name = "SDL_CreateSurface"]
    pub fn CreateSurface(width: c_int, height: c_int, format: PixelFormat) -> *mut Surface;
    /// SDL C binding `SDL_CreateSurfaceFrom`.
    #[link_name = "SDL_CreateSurfaceFrom"]
    pub fn CreateSurfaceFrom(
        width: c_int,
        height: c_int,
        format: PixelFormat,
        pixels: *mut c_void,
        pitch: c_int,
    ) -> *mut Surface;
    /// SDL C binding `SDL_DestroySurface`.
    #[link_name = "SDL_DestroySurface"]
    pub fn DestroySurface(surface: *mut Surface);
    /// SDL C binding `SDL_GetSurfaceProperties`.
    #[link_name = "SDL_GetSurfaceProperties"]
    pub fn GetSurfaceProperties(surface: *mut Surface) -> PropertiesID;
    /// SDL C binding `SDL_SetSurfaceColorspace`.
    #[link_name = "SDL_SetSurfaceColorspace"]
    pub fn SetSurfaceColorspace(surface: *mut Surface, colorspace: Colorspace) -> bool;
    /// SDL C binding `SDL_GetSurfaceColorspace`.
    #[link_name = "SDL_GetSurfaceColorspace"]
    pub fn GetSurfaceColorspace(surface: *mut Surface) -> Colorspace;
    /// SDL C binding `SDL_CreateSurfacePalette`.
    #[link_name = "SDL_CreateSurfacePalette"]
    pub fn CreateSurfacePalette(surface: *mut Surface) -> *mut Palette;
    /// SDL C binding `SDL_SetSurfacePalette`.
    #[link_name = "SDL_SetSurfacePalette"]
    pub fn SetSurfacePalette(surface: *mut Surface, palette: *mut Palette) -> bool;
    /// SDL C binding `SDL_GetSurfacePalette`.
    #[link_name = "SDL_GetSurfacePalette"]
    pub fn GetSurfacePalette(surface: *mut Surface) -> *mut Palette;
    /// SDL C binding `SDL_AddSurfaceAlternateImage`.
    #[link_name = "SDL_AddSurfaceAlternateImage"]
    pub fn AddSurfaceAlternateImage(surface: *mut Surface, image: *mut Surface) -> bool;
    /// SDL C binding `SDL_SurfaceHasAlternateImages`.
    #[link_name = "SDL_SurfaceHasAlternateImages"]
    pub fn SurfaceHasAlternateImages(surface: *mut Surface) -> bool;
    /// SDL C binding `SDL_GetSurfaceImages`.
    #[link_name = "SDL_GetSurfaceImages"]
    pub fn GetSurfaceImages(surface: *mut Surface, count: *mut c_int) -> *mut *mut Surface;
    /// SDL C binding `SDL_RemoveSurfaceAlternateImages`.
    #[link_name = "SDL_RemoveSurfaceAlternateImages"]
    pub fn RemoveSurfaceAlternateImages(surface: *mut Surface);
    /// SDL C binding `SDL_LockSurface`.
    #[link_name = "SDL_LockSurface"]
    pub fn LockSurface(surface: *mut Surface) -> bool;
    /// SDL C binding `SDL_UnlockSurface`.
    #[link_name = "SDL_UnlockSurface"]
    pub fn UnlockSurface(surface: *mut Surface);
    /// SDL C binding `SDL_LoadSurface_IO`.
    #[link_name = "SDL_LoadSurface_IO"]
    pub fn LoadSurface_IO(src: *mut IOStream, closeio: bool) -> *mut Surface;
    /// SDL C binding `SDL_LoadSurface`.
    #[link_name = "SDL_LoadSurface"]
    pub fn LoadSurface(file: *const c_char) -> *mut Surface;
    /// SDL C binding `SDL_LoadBMP_IO`.
    #[link_name = "SDL_LoadBMP_IO"]
    pub fn LoadBMP_IO(src: *mut IOStream, closeio: bool) -> *mut Surface;
    /// SDL C binding `SDL_LoadBMP`.
    #[link_name = "SDL_LoadBMP"]
    pub fn LoadBMP(file: *const c_char) -> *mut Surface;
    /// SDL C binding `SDL_SaveBMP_IO`.
    #[link_name = "SDL_SaveBMP_IO"]
    pub fn SaveBMP_IO(surface: *mut Surface, dst: *mut IOStream, closeio: bool) -> bool;
    /// SDL C binding `SDL_SaveBMP`.
    #[link_name = "SDL_SaveBMP"]
    pub fn SaveBMP(surface: *mut Surface, file: *const c_char) -> bool;
    /// SDL C binding `SDL_LoadPNG_IO`.
    #[link_name = "SDL_LoadPNG_IO"]
    pub fn LoadPNG_IO(src: *mut IOStream, closeio: bool) -> *mut Surface;
    /// SDL C binding `SDL_LoadPNG`.
    #[link_name = "SDL_LoadPNG"]
    pub fn LoadPNG(file: *const c_char) -> *mut Surface;
    /// SDL C binding `SDL_SavePNG_IO`.
    #[link_name = "SDL_SavePNG_IO"]
    pub fn SavePNG_IO(surface: *mut Surface, dst: *mut IOStream, closeio: bool) -> bool;
    /// SDL C binding `SDL_SavePNG`.
    #[link_name = "SDL_SavePNG"]
    pub fn SavePNG(surface: *mut Surface, file: *const c_char) -> bool;
    /// SDL C binding `SDL_SetSurfaceRLE`.
    #[link_name = "SDL_SetSurfaceRLE"]
    pub fn SetSurfaceRLE(surface: *mut Surface, enabled: bool) -> bool;
    /// SDL C binding `SDL_SurfaceHasRLE`.
    #[link_name = "SDL_SurfaceHasRLE"]
    pub fn SurfaceHasRLE(surface: *mut Surface) -> bool;
    /// SDL C binding `SDL_SetSurfaceColorKey`.
    #[link_name = "SDL_SetSurfaceColorKey"]
    pub fn SetSurfaceColorKey(surface: *mut Surface, enabled: bool, key: u32) -> bool;
    /// SDL C binding `SDL_SurfaceHasColorKey`.
    #[link_name = "SDL_SurfaceHasColorKey"]
    pub fn SurfaceHasColorKey(surface: *mut Surface) -> bool;
    /// SDL C binding `SDL_GetSurfaceColorKey`.
    #[link_name = "SDL_GetSurfaceColorKey"]
    pub fn GetSurfaceColorKey(surface: *mut Surface, key: *mut u32) -> bool;
    /// SDL C binding `SDL_SetSurfaceColorMod`.
    #[link_name = "SDL_SetSurfaceColorMod"]
    pub fn SetSurfaceColorMod(surface: *mut Surface, r: u8, g: u8, b: u8) -> bool;
    /// SDL C binding `SDL_GetSurfaceColorMod`.
    #[link_name = "SDL_GetSurfaceColorMod"]
    pub fn GetSurfaceColorMod(surface: *mut Surface, r: *mut u8, g: *mut u8, b: *mut u8) -> bool;
    /// SDL C binding `SDL_SetSurfaceAlphaMod`.
    #[link_name = "SDL_SetSurfaceAlphaMod"]
    pub fn SetSurfaceAlphaMod(surface: *mut Surface, alpha: u8) -> bool;
    /// SDL C binding `SDL_GetSurfaceAlphaMod`.
    #[link_name = "SDL_GetSurfaceAlphaMod"]
    pub fn GetSurfaceAlphaMod(surface: *mut Surface, alpha: *mut u8) -> bool;
    /// SDL C binding `SDL_SetSurfaceBlendMode`.
    #[link_name = "SDL_SetSurfaceBlendMode"]
    pub fn SetSurfaceBlendMode(surface: *mut Surface, blendMode: BlendMode) -> bool;
    /// SDL C binding `SDL_GetSurfaceBlendMode`.
    #[link_name = "SDL_GetSurfaceBlendMode"]
    pub fn GetSurfaceBlendMode(surface: *mut Surface, blendMode: *mut BlendMode) -> bool;
    /// SDL C binding `SDL_SetSurfaceClipRect`.
    #[link_name = "SDL_SetSurfaceClipRect"]
    pub fn SetSurfaceClipRect(surface: *mut Surface, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetSurfaceClipRect`.
    #[link_name = "SDL_GetSurfaceClipRect"]
    pub fn GetSurfaceClipRect(surface: *mut Surface, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_FlipSurface`.
    #[link_name = "SDL_FlipSurface"]
    pub fn FlipSurface(surface: *mut Surface, flip: FlipMode) -> bool;
    /// SDL C binding `SDL_RotateSurface`.
    #[link_name = "SDL_RotateSurface"]
    pub fn RotateSurface(surface: *mut Surface, angle: f32) -> *mut Surface;
    /// SDL C binding `SDL_DuplicateSurface`.
    #[link_name = "SDL_DuplicateSurface"]
    pub fn DuplicateSurface(surface: *mut Surface) -> *mut Surface;
    /// SDL C binding `SDL_ScaleSurface`.
    #[link_name = "SDL_ScaleSurface"]
    pub fn ScaleSurface(
        surface: *mut Surface,
        width: c_int,
        height: c_int,
        scaleMode: ScaleMode,
    ) -> *mut Surface;
    /// SDL C binding `SDL_ConvertSurface`.
    #[link_name = "SDL_ConvertSurface"]
    pub fn ConvertSurface(surface: *mut Surface, format: PixelFormat) -> *mut Surface;
    /// SDL C binding `SDL_ConvertSurfaceAndColorspace`.
    #[link_name = "SDL_ConvertSurfaceAndColorspace"]
    pub fn ConvertSurfaceAndColorspace(
        surface: *mut Surface,
        format: PixelFormat,
        palette: *mut Palette,
        colorspace: Colorspace,
        props: PropertiesID,
    ) -> *mut Surface;
    /// SDL C binding `SDL_ConvertPixels`.
    #[link_name = "SDL_ConvertPixels"]
    pub fn ConvertPixels(
        width: c_int,
        height: c_int,
        src_format: PixelFormat,
        src: *mut c_void,
        src_pitch: c_int,
        dst_format: PixelFormat,
        dst: *mut c_void,
        dst_pitch: c_int,
    ) -> bool;
    /// SDL C binding `SDL_ConvertPixelsAndColorspace`.
    #[link_name = "SDL_ConvertPixelsAndColorspace"]
    pub fn ConvertPixelsAndColorspace(
        width: c_int,
        height: c_int,
        src_format: PixelFormat,
        src_colorspace: Colorspace,
        src_properties: PropertiesID,
        src: *mut c_void,
        src_pitch: c_int,
        dst_format: PixelFormat,
        dst_colorspace: Colorspace,
        dst_properties: PropertiesID,
        dst: *mut c_void,
        dst_pitch: c_int,
    ) -> bool;
    /// SDL C binding `SDL_PremultiplyAlpha`.
    #[link_name = "SDL_PremultiplyAlpha"]
    pub fn PremultiplyAlpha(
        width: c_int,
        height: c_int,
        src_format: PixelFormat,
        src: *mut c_void,
        src_pitch: c_int,
        dst_format: PixelFormat,
        dst: *mut c_void,
        dst_pitch: c_int,
        linear: bool,
    ) -> bool;
    /// SDL C binding `SDL_PremultiplySurfaceAlpha`.
    #[link_name = "SDL_PremultiplySurfaceAlpha"]
    pub fn PremultiplySurfaceAlpha(surface: *mut Surface, linear: bool) -> bool;
    /// SDL C binding `SDL_ClearSurface`.
    #[link_name = "SDL_ClearSurface"]
    pub fn ClearSurface(surface: *mut Surface, r: f32, g: f32, b: f32, a: f32) -> bool;
    /// SDL C binding `SDL_FillSurfaceRect`.
    #[link_name = "SDL_FillSurfaceRect"]
    pub fn FillSurfaceRect(dst: *mut Surface, rect: *mut Rect, color: u32) -> bool;
    /// SDL C binding `SDL_FillSurfaceRects`.
    #[link_name = "SDL_FillSurfaceRects"]
    pub fn FillSurfaceRects(dst: *mut Surface, rects: *mut Rect, count: c_int, color: u32) -> bool;
    /// SDL C binding `SDL_BlitSurface`.
    #[link_name = "SDL_BlitSurface"]
    pub fn BlitSurface(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurfaceUnchecked`.
    #[link_name = "SDL_BlitSurfaceUnchecked"]
    pub fn BlitSurfaceUnchecked(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurfaceScaled`.
    #[link_name = "SDL_BlitSurfaceScaled"]
    pub fn BlitSurfaceScaled(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
        scaleMode: ScaleMode,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurfaceUncheckedScaled`.
    #[link_name = "SDL_BlitSurfaceUncheckedScaled"]
    pub fn BlitSurfaceUncheckedScaled(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
        scaleMode: ScaleMode,
    ) -> bool;
    /// SDL C binding `SDL_StretchSurface`.
    #[link_name = "SDL_StretchSurface"]
    pub fn StretchSurface(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
        scaleMode: ScaleMode,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurfaceTiled`.
    #[link_name = "SDL_BlitSurfaceTiled"]
    pub fn BlitSurfaceTiled(
        src: *mut Surface,
        srcrect: *mut Rect,
        dst: *mut Surface,
        dstrect: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurfaceTiledWithScale`.
    #[link_name = "SDL_BlitSurfaceTiledWithScale"]
    pub fn BlitSurfaceTiledWithScale(
        src: *mut Surface,
        srcrect: *mut Rect,
        scale: f32,
        scaleMode: ScaleMode,
        dst: *mut Surface,
        dstrect: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_BlitSurface9Grid`.
    #[link_name = "SDL_BlitSurface9Grid"]
    pub fn BlitSurface9Grid(
        src: *mut Surface,
        srcrect: *mut Rect,
        left_width: c_int,
        right_width: c_int,
        top_height: c_int,
        bottom_height: c_int,
        scale: f32,
        scaleMode: ScaleMode,
        dst: *mut Surface,
        dstrect: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_MapSurfaceRGB`.
    #[link_name = "SDL_MapSurfaceRGB"]
    pub fn MapSurfaceRGB(surface: *mut Surface, r: u8, g: u8, b: u8) -> u32;
    /// SDL C binding `SDL_MapSurfaceRGBA`.
    #[link_name = "SDL_MapSurfaceRGBA"]
    pub fn MapSurfaceRGBA(surface: *mut Surface, r: u8, g: u8, b: u8, a: u8) -> u32;
    /// SDL C binding `SDL_ReadSurfacePixel`.
    #[link_name = "SDL_ReadSurfacePixel"]
    pub fn ReadSurfacePixel(
        surface: *mut Surface,
        x: c_int,
        y: c_int,
        r: *mut u8,
        g: *mut u8,
        b: *mut u8,
        a: *mut u8,
    ) -> bool;
    /// SDL C binding `SDL_ReadSurfacePixelFloat`.
    #[link_name = "SDL_ReadSurfacePixelFloat"]
    pub fn ReadSurfacePixelFloat(
        surface: *mut Surface,
        x: c_int,
        y: c_int,
        r: *mut f32,
        g: *mut f32,
        b: *mut f32,
        a: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_WriteSurfacePixel`.
    #[link_name = "SDL_WriteSurfacePixel"]
    pub fn WriteSurfacePixel(
        surface: *mut Surface,
        x: c_int,
        y: c_int,
        r: u8,
        g: u8,
        b: u8,
        a: u8,
    ) -> bool;
    /// SDL C binding `SDL_WriteSurfacePixelFloat`.
    #[link_name = "SDL_WriteSurfacePixelFloat"]
    pub fn WriteSurfacePixelFloat(
        surface: *mut Surface,
        x: c_int,
        y: c_int,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) -> bool;
}
