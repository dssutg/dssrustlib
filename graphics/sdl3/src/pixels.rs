#![allow(missing_docs)]
//! Safe pixel formats, colors and palettes.

use crate::error::{get_error, Error};
use std::fmt;

/// Opaque alpha value.
pub const ALPHA_OPAQUE: u8 = 255;
/// Opaque alpha value as float.
pub const ALPHA_OPAQUE_FLOAT: f32 = 1.0;
/// Transparent alpha value.
pub const ALPHA_TRANSPARENT: u8 = 0;
/// Transparent alpha value as float.
pub const ALPHA_TRANSPARENT_FLOAT: f32 = 0.0;

/// A packed pixel format descriptor.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct PixelFormat {
    raw: crate::sdl3_pixels::PixelFormat,
}

impl PixelFormat {
    pub const UNKNOWN: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::UNKNOWN,
    };
    pub const INDEX1LSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX1LSB,
    };
    pub const INDEX1MSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX1MSB,
    };
    pub const INDEX2LSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX2LSB,
    };
    pub const INDEX2MSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX2MSB,
    };
    pub const INDEX4LSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX4LSB,
    };
    pub const INDEX4MSB: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX4MSB,
    };
    pub const INDEX8: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::INDEX8,
    };
    pub const RGB332: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB332,
    };
    pub const XRGB4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XRGB4444,
    };
    pub const XBGR4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XBGR4444,
    };
    pub const XRGB1555: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XRGB1555,
    };
    pub const XBGR1555: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XBGR1555,
    };
    pub const ARGB4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB4444,
    };
    pub const RGBA4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA4444,
    };
    pub const ABGR4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR4444,
    };
    pub const BGRA4444: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA4444,
    };
    pub const ARGB1555: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB1555,
    };
    pub const RGBA5551: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA5551,
    };
    pub const ABGR1555: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR1555,
    };
    pub const BGRA5551: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA5551,
    };
    pub const RGB565: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB565,
    };
    pub const BGR565: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGR565,
    };
    pub const RGB24: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB24,
    };
    pub const BGR24: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGR24,
    };
    pub const XRGB8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XRGB8888,
    };
    pub const RGBX8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBX8888,
    };
    pub const XBGR8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XBGR8888,
    };
    pub const BGRX8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRX8888,
    };
    pub const ARGB8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB8888,
    };
    pub const RGBA8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA8888,
    };
    pub const ABGR8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR8888,
    };
    pub const BGRA8888: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA8888,
    };
    pub const XRGB2101010: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XRGB2101010,
    };
    pub const XBGR2101010: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XBGR2101010,
    };
    pub const ARGB2101010: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB2101010,
    };
    pub const ABGR2101010: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR2101010,
    };
    pub const RGB48: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB48,
    };
    pub const BGR48: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGR48,
    };
    pub const RGBA64: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA64,
    };
    pub const ARGB64: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB64,
    };
    pub const BGRA64: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA64,
    };
    pub const ABGR64: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR64,
    };
    pub const RGB48_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB48_FLOAT,
    };
    pub const BGR48_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGR48_FLOAT,
    };
    pub const RGBA64_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA64_FLOAT,
    };
    pub const ARGB64_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB64_FLOAT,
    };
    pub const BGRA64_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA64_FLOAT,
    };
    pub const ABGR64_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR64_FLOAT,
    };
    pub const RGB96_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGB96_FLOAT,
    };
    pub const BGR96_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGR96_FLOAT,
    };
    pub const RGBA128_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA128_FLOAT,
    };
    pub const ARGB128_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB128_FLOAT,
    };
    pub const BGRA128_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA128_FLOAT,
    };
    pub const ABGR128_FLOAT: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR128_FLOAT,
    };
    pub const YV12: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::YV12,
    };
    pub const IYUV: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::IYUV,
    };
    pub const YUY2: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::YUY2,
    };
    pub const UYVY: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::UYVY,
    };
    pub const YVYU: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::YVYU,
    };
    pub const NV12: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::NV12,
    };
    pub const NV21: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::NV21,
    };
    pub const P010: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::P010,
    };
    pub const EXTERNAL_OES: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::EXTERNAL_OES,
    };
    pub const MJPG: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::MJPG,
    };
    pub const RGBA32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBA32,
    };
    pub const ARGB32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ARGB32,
    };
    pub const BGRA32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRA32,
    };
    pub const ABGR32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::ABGR32,
    };
    pub const RGBX32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::RGBX32,
    };
    pub const XRGB32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XRGB32,
    };
    pub const BGRX32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::BGRX32,
    };
    pub const XBGR32: PixelFormat = PixelFormat {
        raw: crate::sdl3_pixels::PixelFormat::XBGR32,
    };

    /// Wraps a raw pixel format value.
    pub const fn from_ll(raw: crate::sdl3_pixels::PixelFormat) -> PixelFormat {
        return PixelFormat { raw };
    }

    /// Returns the raw pixel format value.
    pub const fn into_raw(self) -> crate::sdl3_pixels::PixelFormat {
        return self.raw;
    }

    /// Returns the raw pixel format value.
    pub const fn raw(self) -> crate::sdl3_pixels::PixelFormat {
        return self.raw;
    }

    /// Returns detailed layout information for this format.
    #[doc(alias = "SDL_GetPixelFormatDetails")]
    pub fn details(&self) -> PixelFormatDetails {
        return compute_details(*self);
    }

    /// Returns the raw SDL pixel format details pointer.
    ///
    /// # Safety
    /// The returned pointer is owned by SDL and remains valid for the lifetime of the library.
    #[doc(alias = "SDL_GetPixelFormatDetails")]
    pub unsafe fn pixel_format_details(&self) -> *const crate::sdl3_pixels::PixelFormatDetails {
        return unsafe { crate::sdl3_pixels::GetPixelFormatDetails(self.raw) };
    }

    /// Builds a pixel format from channel masks.
    #[doc(alias = "SDL_GetPixelFormatForMasks")]
    pub fn from_masks(masks: PixelMasks) -> PixelFormat {
        let all = [
            PixelFormat::UNKNOWN,
            PixelFormat::INDEX1LSB,
            PixelFormat::INDEX1MSB,
            PixelFormat::INDEX2LSB,
            PixelFormat::INDEX2MSB,
            PixelFormat::INDEX4LSB,
            PixelFormat::INDEX4MSB,
            PixelFormat::INDEX8,
            PixelFormat::RGB332,
            PixelFormat::XRGB4444,
            PixelFormat::XBGR4444,
            PixelFormat::XRGB1555,
            PixelFormat::XBGR1555,
            PixelFormat::ARGB4444,
            PixelFormat::RGBA4444,
            PixelFormat::ABGR4444,
            PixelFormat::BGRA4444,
            PixelFormat::ARGB1555,
            PixelFormat::RGBA5551,
            PixelFormat::ABGR1555,
            PixelFormat::BGRA5551,
            PixelFormat::RGB565,
            PixelFormat::BGR565,
            PixelFormat::RGB24,
            PixelFormat::BGR24,
            PixelFormat::XRGB8888,
            PixelFormat::RGBX8888,
            PixelFormat::XBGR8888,
            PixelFormat::BGRX8888,
            PixelFormat::ARGB8888,
            PixelFormat::RGBA8888,
            PixelFormat::ABGR8888,
            PixelFormat::BGRA8888,
            PixelFormat::XRGB2101010,
            PixelFormat::XBGR2101010,
            PixelFormat::ARGB2101010,
            PixelFormat::ABGR2101010,
            PixelFormat::RGB48,
            PixelFormat::BGR48,
            PixelFormat::RGBA64,
            PixelFormat::ARGB64,
            PixelFormat::BGRA64,
            PixelFormat::ABGR64,
            PixelFormat::RGB48_FLOAT,
            PixelFormat::BGR48_FLOAT,
            PixelFormat::RGBA64_FLOAT,
            PixelFormat::ARGB64_FLOAT,
            PixelFormat::BGRA64_FLOAT,
            PixelFormat::ABGR64_FLOAT,
            PixelFormat::RGB96_FLOAT,
            PixelFormat::BGR96_FLOAT,
            PixelFormat::RGBA128_FLOAT,
            PixelFormat::ARGB128_FLOAT,
            PixelFormat::BGRA128_FLOAT,
            PixelFormat::ABGR128_FLOAT,
            PixelFormat::YV12,
            PixelFormat::IYUV,
            PixelFormat::YUY2,
            PixelFormat::UYVY,
            PixelFormat::YVYU,
            PixelFormat::NV12,
            PixelFormat::NV21,
            PixelFormat::P010,
            PixelFormat::EXTERNAL_OES,
            PixelFormat::MJPG,
            PixelFormat::RGBA32,
            PixelFormat::ARGB32,
            PixelFormat::BGRA32,
            PixelFormat::ABGR32,
            PixelFormat::RGBX32,
            PixelFormat::XRGB32,
            PixelFormat::BGRX32,
            PixelFormat::XBGR32,
        ];
        let mut index = 0usize;
        while index < all.len() {
            let candidate = all[index];
            let det = compute_details(candidate);
            if det.bits_per_pixel == masks.bpp
                && det.r_mask == masks.rmask
                && det.g_mask == masks.gmask
                && det.b_mask == masks.bmask
                && det.a_mask == masks.amask
            {
                return candidate;
            }
            index += 1;
        }
        return PixelFormat::UNKNOWN;
    }

    /// Extracts channel masks from this pixel format.
    #[doc(alias = "SDL_GetMasksForPixelFormat")]
    pub fn into_masks(self) -> Result<PixelMasks, Error> {
        let det = compute_details(self);
        if det.bits_per_pixel == 0 {
            return Err(Error("pixel format has no channel masks".to_owned()));
        }
        return Ok(PixelMasks {
            bpp: det.bits_per_pixel,
            rmask: det.r_mask,
            gmask: det.g_mask,
            bmask: det.b_mask,
            amask: det.a_mask,
        });
    }

    /// Calculates the total byte size of an image buffer for this format.
    pub fn byte_size_from_pitch_and_height(self, pitch: usize, height: usize) -> usize {
        return match self.raw {
            crate::sdl3_pixels::PixelFormat::YV12 | crate::sdl3_pixels::PixelFormat::IYUV => {
                pitch * height + 2 * ((pitch / 2) * (height / 2))
            }
            _ => pitch * height,
        };
    }

    /// Returns true for FourCC-coded formats.
    pub fn is_fourcc(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_FOURCC(self.raw);
    }

    /// Returns the number of bits per pixel.
    pub fn bits_per_pixel(self) -> u8 {
        return crate::sdl3_pixels::BITSPERPIXEL(self.raw) as u8;
    }

    /// Returns true for indexed formats.
    pub fn is_indexed(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_INDEXED(self.raw);
    }

    /// Returns true for packed formats.
    pub fn is_packed(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_PACKED(self.raw);
    }

    /// Returns true for array formats.
    pub fn is_array(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_ARRAY(self.raw);
    }

    /// Returns true for floating-point formats.
    pub fn is_float(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_FLOAT(self.raw);
    }

    /// Returns true for formats carrying an alpha channel.
    pub fn is_alpha(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_ALPHA(self.raw);
    }

    /// Returns true for 10-bit packed formats.
    pub fn is_10bit(self) -> bool {
        return crate::sdl3_pixels::ISPIXELFORMAT_10BIT(self.raw);
    }

    /// Returns the number of bytes per pixel.
    pub fn bytes_per_pixel(self) -> usize {
        let bits = self.bits_per_pixel() as usize;
        return (bits + 7) / 8;
    }
}

impl fmt::Debug for PixelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "PixelFormat({:?})", self.raw);
    }
}

impl From<PixelFormat> for crate::sdl3_pixels::PixelFormat {
    fn from(value: PixelFormat) -> crate::sdl3_pixels::PixelFormat {
        return value.raw;
    }
}

impl TryFrom<crate::sdl3_pixels::PixelFormat> for PixelFormat {
    type Error = Error;
    fn try_from(value: crate::sdl3_pixels::PixelFormat) -> Result<PixelFormat, Error> {
        return Ok(PixelFormat::from_ll(value));
    }
}

impl From<i64> for PixelFormat {
    fn from(value: i64) -> PixelFormat {
        if value < i32::MIN as i64 || value > i32::MAX as i64 {
            return PixelFormat::UNKNOWN;
        }
        let polled = value as i32;
        let all = [
            PixelFormat::UNKNOWN,
            PixelFormat::INDEX1LSB,
            PixelFormat::INDEX1MSB,
            PixelFormat::INDEX2LSB,
            PixelFormat::INDEX2MSB,
            PixelFormat::INDEX4LSB,
            PixelFormat::INDEX4MSB,
            PixelFormat::INDEX8,
            PixelFormat::RGB332,
            PixelFormat::XRGB4444,
            PixelFormat::XBGR4444,
            PixelFormat::XRGB1555,
            PixelFormat::XBGR1555,
            PixelFormat::ARGB4444,
            PixelFormat::RGBA4444,
            PixelFormat::ABGR4444,
            PixelFormat::BGRA4444,
            PixelFormat::ARGB1555,
            PixelFormat::RGBA5551,
            PixelFormat::ABGR1555,
            PixelFormat::BGRA5551,
            PixelFormat::RGB565,
            PixelFormat::BGR565,
            PixelFormat::RGB24,
            PixelFormat::BGR24,
            PixelFormat::XRGB8888,
            PixelFormat::RGBX8888,
            PixelFormat::XBGR8888,
            PixelFormat::BGRX8888,
            PixelFormat::ARGB8888,
            PixelFormat::RGBA8888,
            PixelFormat::ABGR8888,
            PixelFormat::BGRA8888,
            PixelFormat::XRGB2101010,
            PixelFormat::XBGR2101010,
            PixelFormat::ARGB2101010,
            PixelFormat::ABGR2101010,
            PixelFormat::RGB48,
            PixelFormat::BGR48,
            PixelFormat::RGBA64,
            PixelFormat::ARGB64,
            PixelFormat::BGRA64,
            PixelFormat::ABGR64,
            PixelFormat::RGB48_FLOAT,
            PixelFormat::BGR48_FLOAT,
            PixelFormat::RGBA64_FLOAT,
            PixelFormat::ARGB64_FLOAT,
            PixelFormat::BGRA64_FLOAT,
            PixelFormat::ABGR64_FLOAT,
            PixelFormat::RGB96_FLOAT,
            PixelFormat::BGR96_FLOAT,
            PixelFormat::RGBA128_FLOAT,
            PixelFormat::ARGB128_FLOAT,
            PixelFormat::BGRA128_FLOAT,
            PixelFormat::ABGR128_FLOAT,
            PixelFormat::YV12,
            PixelFormat::IYUV,
            PixelFormat::YUY2,
            PixelFormat::UYVY,
            PixelFormat::YVYU,
            PixelFormat::NV12,
            PixelFormat::NV21,
            PixelFormat::P010,
            PixelFormat::EXTERNAL_OES,
            PixelFormat::MJPG,
            PixelFormat::RGBA32,
            PixelFormat::ARGB32,
            PixelFormat::BGRA32,
            PixelFormat::ABGR32,
            PixelFormat::RGBX32,
            PixelFormat::XRGB32,
            PixelFormat::BGRX32,
            PixelFormat::XBGR32,
        ];
        let mut index = 0usize;
        while index < all.len() {
            if all[index].raw as i32 == polled {
                return all[index];
            }
            index += 1;
        }
        return PixelFormat::UNKNOWN;
    }
}

/// Channel masks describing a pixel format.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct PixelMasks {
    /// Bits per pixel.
    pub bpp: u8,
    /// Red channel mask.
    pub rmask: u32,
    /// Green channel mask.
    pub gmask: u32,
    /// Blue channel mask.
    pub bmask: u32,
    /// Alpha channel mask.
    pub amask: u32,
}

/// Detailed information about a pixel format.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct PixelFormatDetails {
    /// Pixel format code.
    pub format: PixelFormat,
    /// Raw bits per pixel.
    pub bits_per_pixel: u8,
    /// Padded bytes per pixel.
    pub bytes_per_pixel: u8,
    /// Red mask.
    pub r_mask: u32,
    /// Green mask.
    pub g_mask: u32,
    /// Blue mask.
    pub b_mask: u32,
    /// Alpha mask.
    pub a_mask: u32,
    /// Number of red bits.
    pub r_bits: u8,
    /// Number of green bits.
    pub g_bits: u8,
    /// Number of blue bits.
    pub b_bits: u8,
    /// Number of alpha bits.
    pub a_bits: u8,
    /// Red shift.
    pub r_shift: u8,
    /// Green shift.
    pub g_shift: u8,
    /// Blue shift.
    pub b_shift: u8,
    /// Alpha shift.
    pub a_shift: u8,
}

impl PixelFormatDetails {
    /// Copies details from a raw SDL structure.
    ///
    /// # Safety
    /// `details` must point to a valid SDL_PixelFormatDetails.
    pub unsafe fn from_ll(details: *const crate::sdl3_pixels::PixelFormatDetails) -> Self {
        let d = unsafe { *details };
        return PixelFormatDetails {
            format: PixelFormat::from_ll(d.format),
            bits_per_pixel: d.bits_per_pixel,
            bytes_per_pixel: d.bytes_per_pixel,
            r_mask: d.Rmask,
            g_mask: d.Gmask,
            b_mask: d.Bmask,
            a_mask: d.Amask,
            r_bits: d.Rbits,
            g_bits: d.Gbits,
            b_bits: d.Bbits,
            a_bits: d.Abits,
            r_shift: d.Rshift,
            g_shift: d.Gshift,
            b_shift: d.Bshift,
            a_shift: d.Ashift,
        };
    }
}

fn compute_details(format: PixelFormat) -> PixelFormatDetails {
    let raw_format = format.raw;
    let bits = crate::sdl3_pixels::BITSPERPIXEL(raw_format) as u8;
    let bytes = ((bits as u32) + 7) / 8;
    let mut out = PixelFormatDetails {
        format,
        bits_per_pixel: bits,
        bytes_per_pixel: bytes as u8,
        r_mask: 0,
        g_mask: 0,
        b_mask: 0,
        a_mask: 0,
        r_bits: 0,
        g_bits: 0,
        b_bits: 0,
        a_bits: 0,
        r_shift: 0,
        g_shift: 0,
        b_shift: 0,
        a_shift: 0,
    };
    if bits == 0 || crate::sdl3_pixels::ISPIXELFORMAT_FOURCC(raw_format) {
        return out;
    }
    let pixel_type = crate::sdl3_pixels::PIXELTYPE(raw_format);
    if crate::sdl3_pixels::ISPIXELFORMAT_PACKED(raw_format) {
        let order = crate::sdl3_pixels::PIXELORDER(raw_format);
        let layout = crate::sdl3_pixels::PIXELLAYOUT(raw_format);
        let mut widths = [0u32; 4];
        match layout {
            crate::sdl3_pixels::PackedLayout::LAYOUT_332 => {
                widths = [0, 3, 3, 2];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_4444 => {
                widths = [4, 4, 4, 4];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_1555 => {
                widths = [1, 5, 5, 5];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_5551 => {
                widths = [5, 5, 5, 1];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_565 => {
                widths = [0, 5, 6, 5];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_8888 => {
                widths = [8, 8, 8, 8];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_2101010 => {
                widths = [2, 10, 10, 10];
            }
            crate::sdl3_pixels::PackedLayout::LAYOUT_1010102 => {
                widths = [10, 10, 10, 2];
            }
            crate::sdl3_pixels::PackedLayout::NONE => {
                widths = [0, 0, 0, 0];
            }
        }
        let mut shift: i32 = 0;
        let mut index = 0usize;
        while index < 4 {
            shift += widths[index] as i32;
            index += 1;
        }
        let channels = match order {
            crate::sdl3_pixels::PackedOrder::XRGB => [0u8, 1, 2, 3],
            crate::sdl3_pixels::PackedOrder::RGBX => [1u8, 2, 3, 0],
            crate::sdl3_pixels::PackedOrder::ARGB => [4u8, 1, 2, 3],
            crate::sdl3_pixels::PackedOrder::RGBA => [1u8, 2, 3, 4],
            crate::sdl3_pixels::PackedOrder::XBGR => [0u8, 3, 2, 1],
            crate::sdl3_pixels::PackedOrder::BGRX => [3u8, 2, 1, 0],
            crate::sdl3_pixels::PackedOrder::ABGR => [4u8, 3, 2, 1],
            crate::sdl3_pixels::PackedOrder::BGRA => [3u8, 2, 1, 4],
            crate::sdl3_pixels::PackedOrder::NONE => [0u8, 0, 0, 0],
        };
        index = 0;
        while index < 4 {
            let width = widths[index];
            shift -= width as i32;
            if shift < 0 {
                shift = 0;
            }
            let mask = if width == 0 {
                0u32
            } else {
                ((1u64 << width) - 1) as u32
            };
            let channel = channels[index];
            if channel == 1 {
                out.r_mask = mask << (shift as u32);
                out.r_bits = width as u8;
                out.r_shift = shift as u8;
            } else if channel == 2 {
                out.g_mask = mask << (shift as u32);
                out.g_bits = width as u8;
                out.g_shift = shift as u8;
            } else if channel == 3 {
                out.b_mask = mask << (shift as u32);
                out.b_bits = width as u8;
                out.b_shift = shift as u8;
            } else if channel == 4 {
                out.a_mask = mask << (shift as u32);
                out.a_bits = width as u8;
                out.a_shift = shift as u8;
            }
            index += 1;
        }
        return out;
    }
    if crate::sdl3_pixels::ISPIXELFORMAT_ARRAY(raw_format) {
        let order = crate::sdl3_pixels::PIXELARRAYORDER(raw_format);
        let count: u32 = match order {
            crate::sdl3_pixels::ArrayOrder::NONE => 3,
            crate::sdl3_pixels::ArrayOrder::RGB => 3,
            crate::sdl3_pixels::ArrayOrder::RGBA => 4,
            crate::sdl3_pixels::ArrayOrder::ARGB => 4,
            crate::sdl3_pixels::ArrayOrder::BGR => 3,
            crate::sdl3_pixels::ArrayOrder::BGRA => 4,
            crate::sdl3_pixels::ArrayOrder::ABGR => 4,
        };
        let channel_bits = bits as u32 / count;
        let channels = match order {
            crate::sdl3_pixels::ArrayOrder::NONE => [1u8, 2, 3, 0],
            crate::sdl3_pixels::ArrayOrder::RGB => [1u8, 2, 3, 0],
            crate::sdl3_pixels::ArrayOrder::RGBA => [1u8, 2, 3, 4],
            crate::sdl3_pixels::ArrayOrder::ARGB => [4u8, 1, 2, 3],
            crate::sdl3_pixels::ArrayOrder::BGR => [3u8, 2, 1, 0],
            crate::sdl3_pixels::ArrayOrder::BGRA => [3u8, 2, 1, 4],
            crate::sdl3_pixels::ArrayOrder::ABGR => [4u8, 3, 2, 1],
        };
        let mask = if channel_bits >= 32 {
            u32::MAX
        } else {
            ((1u64 << channel_bits) - 1) as u32
        };
        let mut index = 0usize;
        while index < 4 {
            let shift = (index as u32) * channel_bits;
            if channel_bits == 0 || channel_bits > 32 || shift >= 32 {
                index += 1;
                continue;
            }
            let shifted_mask = mask << shift;
            let channel = channels[index];
            if channel == 1 {
                out.r_mask = shifted_mask;
                out.r_bits = channel_bits as u8;
                out.r_shift = shift as u8;
            } else if channel == 2 {
                out.g_mask = shifted_mask;
                out.g_bits = channel_bits as u8;
                out.g_shift = shift as u8;
            } else if channel == 3 {
                out.b_mask = shifted_mask;
                out.b_bits = channel_bits as u8;
                out.b_shift = shift as u8;
            } else if channel == 4 {
                out.a_mask = shifted_mask;
                out.a_bits = channel_bits as u8;
                out.a_shift = shift as u8;
            }
            index += 1;
        }
        return out;
    }
    if pixel_type == crate::sdl3_pixels::PixelType::INDEX8
        || pixel_type == crate::sdl3_pixels::PixelType::INDEX1
        || pixel_type == crate::sdl3_pixels::PixelType::INDEX2
        || pixel_type == crate::sdl3_pixels::PixelType::INDEX4
    {
        return out;
    }
    return out;
}

/// A color with 8-bit channels.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    /// Creates an opaque color.
    #[allow(non_snake_case)]
    pub const fn RGB(r: u8, g: u8, b: u8) -> Color {
        return Color { r, g, b, a: 0xff };
    }

    /// Creates a color with alpha.
    #[allow(non_snake_case)]
    pub const fn RGBA(r: u8, g: u8, b: u8, a: u8) -> Color {
        return Color { r, g, b, a };
    }

    /// Packs this color into a pixel value for `format`.
    #[doc(alias = "SDL_MapRGBA")]
    pub fn to_u32(self, format: &PixelFormat) -> u32 {
        let det = compute_details(*format);
        return map_channel(self.r, det.r_bits, det.r_shift)
            | map_channel(self.g, det.g_bits, det.g_shift)
            | map_channel(self.b, det.b_bits, det.b_shift)
            | map_channel(self.a, det.a_bits, det.a_shift);
    }

    /// Unpacks a pixel value for `format`.
    #[doc(alias = "SDL_GetRGBA")]
    pub fn from_u32(format: &PixelFormat, pixel: u32) -> Color {
        let det = compute_details(*format);
        let r = unmap_channel(pixel, det.r_bits, det.r_mask, det.r_shift, 0);
        let g = unmap_channel(pixel, det.g_bits, det.g_mask, det.g_shift, 0);
        let b = unmap_channel(pixel, det.b_bits, det.b_mask, det.b_shift, 0);
        let a = unmap_channel(pixel, det.a_bits, det.a_mask, det.a_shift, 255);
        return Color::RGBA(r, g, b, a);
    }

    /// Returns the color with every channel inverted.
    pub fn invert(self) -> Color {
        return Color::RGBA(255 - self.r, 255 - self.g, 255 - self.b, 255 - self.a);
    }

    /// Returns the RGB channels.
    pub const fn rgb(self) -> (u8, u8, u8) {
        return (self.r, self.g, self.b);
    }

    /// Returns the RGBA channels.
    pub const fn rgba(self) -> (u8, u8, u8, u8) {
        return (self.r, self.g, self.b, self.a);
    }

    /// Returns the raw binding color.
    pub const fn raw(self) -> crate::sdl3_pixels::Color {
        return crate::sdl3_pixels::Color {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        };
    }

    pub const WHITE: Color = Color::RGBA(255, 255, 255, 255);
    pub const BLACK: Color = Color::RGBA(0, 0, 0, 255);
    pub const GRAY: Color = Color::RGBA(128, 128, 128, 255);
    pub const GREY: Color = Color::GRAY;
    pub const RED: Color = Color::RGBA(255, 0, 0, 255);
    pub const GREEN: Color = Color::RGBA(0, 255, 0, 255);
    pub const BLUE: Color = Color::RGBA(0, 0, 255, 255);
    pub const MAGENTA: Color = Color::RGBA(255, 0, 255, 255);
    pub const YELLOW: Color = Color::RGBA(255, 255, 0, 255);
    pub const CYAN: Color = Color::RGBA(0, 255, 255, 255);
}

fn map_channel(value: u8, bits: u8, shift: u8) -> u32 {
    if bits == 0 {
        return 0;
    }
    if bits >= 8 {
        return ((value as u32) << (bits as u32 - 8)) << (shift as u32);
    }
    return ((value as u32) >> (8 - bits as u32)) << (shift as u32);
}

fn unmap_channel(pixel: u32, bits: u8, mask: u32, shift: u8, fallback: u8) -> u8 {
    if bits == 0 || mask == 0 {
        return fallback;
    }
    let raw = (pixel & mask) >> (shift as u32);
    if bits >= 8 {
        let shifted = raw >> (bits as u32 - 8);
        if shifted > 255 {
            return 255;
        }
        return shifted as u8;
    }
    let max = (1u32 << bits) - 1;
    let value = raw & max;
    return ((value << (8 - bits as u32)) & 0xFF) as u8;
}

impl From<Color> for crate::sdl3_pixels::Color {
    fn from(value: Color) -> crate::sdl3_pixels::Color {
        return value.raw();
    }
}

impl From<crate::sdl3_pixels::Color> for Color {
    fn from(value: crate::sdl3_pixels::Color) -> Color {
        return Color::RGBA(value.r, value.g, value.b, value.a);
    }
}

impl From<(u8, u8, u8)> for Color {
    fn from(value: (u8, u8, u8)) -> Color {
        return Color::RGB(value.0, value.1, value.2);
    }
}

impl From<(u8, u8, u8, u8)> for Color {
    fn from(value: (u8, u8, u8, u8)) -> Color {
        return Color::RGBA(value.0, value.1, value.2, value.3);
    }
}

/// A color with floating-point channels.
#[derive(Copy, Clone, PartialEq, Debug)]
#[repr(C)]
pub struct FColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl FColor {
    /// Creates an opaque floating-point color.
    #[allow(non_snake_case)]
    pub const fn RGB(r: f32, g: f32, b: f32) -> FColor {
        return FColor { r, g, b, a: 1.0 };
    }

    /// Creates a floating-point color with alpha.
    #[allow(non_snake_case)]
    pub const fn RGBA(r: f32, g: f32, b: f32, a: f32) -> FColor {
        return FColor { r, g, b, a };
    }

    /// Returns the color with every channel inverted.
    pub fn invert(self) -> FColor {
        return FColor::RGBA(1.0 - self.r, 1.0 - self.g, 1.0 - self.b, 1.0 - self.a);
    }

    pub const fn rgb(self) -> (f32, f32, f32) {
        return (self.r, self.g, self.b);
    }

    pub const fn rgba(self) -> (f32, f32, f32, f32) {
        return (self.r, self.g, self.b, self.a);
    }

    pub const fn raw(self) -> crate::sdl3_pixels::FColor {
        return crate::sdl3_pixels::FColor {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        };
    }

    pub const WHITE: FColor = FColor::RGBA(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: FColor = FColor::RGBA(0.0, 0.0, 0.0, 1.0);
    pub const GRAY: FColor = FColor::RGBA(0.5, 0.5, 0.5, 1.0);
    pub const GREY: FColor = FColor::GRAY;
    pub const RED: FColor = FColor::RGBA(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: FColor = FColor::RGBA(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: FColor = FColor::RGBA(0.0, 0.0, 1.0, 1.0);
    pub const MAGENTA: FColor = FColor::RGBA(1.0, 0.0, 1.0, 1.0);
    pub const YELLOW: FColor = FColor::RGBA(1.0, 1.0, 0.0, 1.0);
    pub const CYAN: FColor = FColor::RGBA(0.0, 1.0, 1.0, 1.0);
}

impl From<FColor> for crate::sdl3_pixels::FColor {
    fn from(value: FColor) -> crate::sdl3_pixels::FColor {
        return value.raw();
    }
}

impl From<crate::sdl3_pixels::FColor> for FColor {
    fn from(value: crate::sdl3_pixels::FColor) -> FColor {
        return FColor::RGBA(value.r, value.g, value.b, value.a);
    }
}

impl From<(f32, f32, f32)> for FColor {
    fn from(value: (f32, f32, f32)) -> FColor {
        return FColor::RGB(value.0, value.1, value.2);
    }
}

impl From<(f32, f32, f32, f32)> for FColor {
    fn from(value: (f32, f32, f32, f32)) -> FColor {
        return FColor::RGBA(value.0, value.1, value.2, value.3);
    }
}

impl From<Color> for FColor {
    fn from(value: Color) -> FColor {
        return FColor {
            r: value.r as f32 / 255.0,
            g: value.g as f32 / 255.0,
            b: value.b as f32 / 255.0,
            a: value.a as f32 / 255.0,
        };
    }
}

impl From<FColor> for Color {
    fn from(value: FColor) -> Color {
        let r = (value.r * 255.0).round().clamp(0.0, 255.0) as u8;
        let g = (value.g * 255.0).round().clamp(0.0, 255.0) as u8;
        let b = (value.b * 255.0).round().clamp(0.0, 255.0) as u8;
        let a = (value.a * 255.0).round().clamp(0.0, 255.0) as u8;
        return Color::RGBA(r, g, b, a);
    }
}

/// An owned SDL palette.
pub struct Palette {
    raw: *mut crate::sdl3_pixels::Palette,
}

impl Palette {
    /// Returns the raw SDL palette pointer.
    pub fn raw(&self) -> *mut crate::sdl3_pixels::Palette {
        return self.raw;
    }

    /// Wraps an existing raw palette pointer.
    ///
    /// # Safety
    /// `raw` must be a valid owned SDL palette pointer.
    pub unsafe fn from_raw(raw: *mut crate::sdl3_pixels::Palette) -> Palette {
        return Palette { raw };
    }

    /// Creates an empty palette with room for `capacity` colors.
    #[doc(alias = "SDL_CreatePalette")]
    pub fn new(capacity: usize) -> Result<Palette, Error> {
        let mut count = capacity;
        if count > i32::MAX as usize {
            count = i32::MAX as usize;
        }
        let raw = unsafe { crate::sdl3_pixels::CreatePalette(count as i32) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Palette { raw });
    }

    /// Creates a palette from the provided colors.
    #[doc(alias = "SDL_SetPaletteColors")]
    pub fn with_colors(colors: &[Color]) -> Result<Palette, Error> {
        let palette = match Palette::new(colors.len()) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        if colors.is_empty() {
            return Ok(palette);
        }
        let mut raw_colors = Vec::with_capacity(colors.len());
        let mut index = 0usize;
        while index < colors.len() {
            raw_colors.push(colors[index].raw());
            index += 1;
        }
        let ok = unsafe {
            crate::sdl3_pixels::SetPaletteColors(
                palette.raw,
                raw_colors.as_mut_ptr(),
                0,
                colors.len() as i32,
            )
        };
        if !ok {
            return Err(get_error());
        }
        return Ok(palette);
    }

    /// Returns the number of palette entries.
    pub fn len(&self) -> usize {
        if self.raw.is_null() {
            return 0;
        }
        return unsafe { (*self.raw).ncolors as usize };
    }

    /// Returns true if the palette has no entries.
    pub fn is_empty(&self) -> bool {
        return self.len() == 0;
    }
}

impl Drop for Palette {
    #[doc(alias = "SDL_DestroyPalette")]
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                crate::sdl3_pixels::DestroyPalette(self.raw);
            }
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_pack_round_trip() {
        let color = Color::RGBA(10, 20, 30, 40);
        let packed = color.to_u32(&PixelFormat::RGBA32);
        assert_eq!(
            Color::from_u32(&PixelFormat::RGBA32, packed),
            color,
            "RGBA32 round trip"
        );
    }

    #[test]
    fn color_helpers() {
        assert_eq!(Color::RGB(1, 2, 3).rgba(), (1, 2, 3, 255), "RGB alpha");
        assert_eq!(
            Color::RGB(1, 2, 3).invert(),
            Color::RGBA(254, 253, 252, 0),
            "invert channels"
        );
        assert_eq!(Color::RED.rgb(), (255, 0, 0), "red components");
    }

    #[test]
    fn pixel_format_details_are_pure() {
        let format = PixelFormat::RGB24;
        let details = format.details();
        assert_eq!(details.format, format, "format round trip");
        assert_eq!(details.bits_per_pixel, 24, "RGB24 bits");
        assert_eq!(details.bytes_per_pixel, 3, "RGB24 bytes");
        assert!(!format.is_alpha(), "RGB24 has no alpha");
        assert!(PixelFormat::RGBA32.is_alpha(), "RGBA32 has alpha");
    }

    #[test]
    fn pixel_format_masks_round_trip() {
        let format = PixelFormat::RGBA32;
        let masks = format.into_masks().unwrap();
        assert_eq!(masks.bpp, 32, "RGBA32 mask bpp");
        let rebuilt = PixelFormat::from_masks(masks);
        assert_eq!(rebuilt, format, "mask round trip");
    }
}
