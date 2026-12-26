//! Safe RAII wrappers over the SDL3 GPU API.
#![allow(missing_docs)]
#![allow(clippy::arc_with_non_send_sync)]

use crate::get_error;
use crate::pixels::Color;
use crate::rect::Rect;
use crate::sdl3_gpu as raw;
use crate::video::Window;
use crate::{Error, VideoSubsystem};
use core::ffi::{c_void, CStr};
use core::fmt;
use core::marker::PhantomData;
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Flags
// ---------------------------------------------------------------------------

/// Bit flags describing which shader formats a device supports or can use.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShaderFormat(pub u32);

impl ShaderFormat {
    pub const INVALID: Self = Self(0);
    pub const PRIVATE: Self = Self(1 << 0);
    pub const SPIRV: Self = Self(1 << 1);
    pub const DXBC: Self = Self(1 << 2);
    pub const DXIL: Self = Self(1 << 3);
    pub const MSL: Self = Self(1 << 4);
    pub const METALLIB: Self = Self(1 << 5);
}

impl BitOr for ShaderFormat {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        return Self(self.0 | rhs.0);
    }
}

impl BitAnd for ShaderFormat {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        return Self(self.0 & rhs.0);
    }
}

impl BitOrAssign for ShaderFormat {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}

impl BitAndAssign for ShaderFormat {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}

impl Not for ShaderFormat {
    type Output = Self;

    fn not(self) -> Self::Output {
        return Self(!self.0);
    }
}

impl Default for ShaderFormat {
    fn default() -> Self {
        return Self::INVALID;
    }
}

impl fmt::Debug for ShaderFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_tuple("ShaderFormat").field(&self.0).finish();
    }
}

/// Bit flags describing how a texture will be used.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TextureUsage(pub raw::GPUTextureUsageFlags);

impl TextureUsage {
    pub const INVALID: Self = Self(raw::GPUTextureUsageFlags(0));
    pub const SAMPLER: Self = Self(raw::GPUTextureUsageFlags(1 << 0));
    pub const COLOR_TARGET: Self = Self(raw::GPUTextureUsageFlags(1 << 1));
    pub const DEPTH_STENCIL_TARGET: Self = Self(raw::GPUTextureUsageFlags(1 << 2));
    pub const GRAPHICS_STORAGE_READ: Self = Self(raw::GPUTextureUsageFlags(1 << 3));
    pub const COMPUTE_STORAGE_READ: Self = Self(raw::GPUTextureUsageFlags(1 << 4));
    pub const COMPUTE_STORAGE_WRITE: Self = Self(raw::GPUTextureUsageFlags(1 << 5));
    pub const COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE: Self =
        Self(raw::GPUTextureUsageFlags(1 << 6));
}

impl BitOr for TextureUsage {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUTextureUsageFlags(self.0 .0 | rhs.0 .0));
    }
}

impl BitAnd for TextureUsage {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUTextureUsageFlags(self.0 .0 & rhs.0 .0));
    }
}

impl BitOrAssign for TextureUsage {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 .0 |= rhs.0 .0;
        return;
    }
}

impl BitAndAssign for TextureUsage {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 .0 &= rhs.0 .0;
        return;
    }
}

impl Not for TextureUsage {
    type Output = Self;

    fn not(self) -> Self::Output {
        return Self(raw::GPUTextureUsageFlags(!self.0 .0));
    }
}

impl Default for TextureUsage {
    fn default() -> Self {
        return Self::INVALID;
    }
}

impl fmt::Debug for TextureUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_tuple("TextureUsage").field(&self.0 .0).finish();
    }
}

/// Bit flags describing how a buffer will be used.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BufferUsageFlags(pub raw::GPUBufferUsageFlags);

impl BufferUsageFlags {
    pub const INVALID: Self = Self(raw::GPUBufferUsageFlags(0));
    pub const VERTEX: Self = Self(raw::GPUBufferUsageFlags(1 << 0));
    pub const INDEX: Self = Self(raw::GPUBufferUsageFlags(1 << 1));
    pub const INDIRECT: Self = Self(raw::GPUBufferUsageFlags(1 << 2));
    pub const GRAPHICS_STORAGE_READ: Self = Self(raw::GPUBufferUsageFlags(1 << 3));
    pub const COMPUTE_STORAGE_READ: Self = Self(raw::GPUBufferUsageFlags(1 << 4));
    pub const COMPUTE_STORAGE_WRITE: Self = Self(raw::GPUBufferUsageFlags(1 << 5));
}

impl BitOr for BufferUsageFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUBufferUsageFlags(self.0 .0 | rhs.0 .0));
    }
}

impl BitAnd for BufferUsageFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUBufferUsageFlags(self.0 .0 & rhs.0 .0));
    }
}

impl BitOrAssign for BufferUsageFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 .0 |= rhs.0 .0;
        return;
    }
}

impl BitAndAssign for BufferUsageFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 .0 &= rhs.0 .0;
        return;
    }
}

impl Not for BufferUsageFlags {
    type Output = Self;

    fn not(self) -> Self::Output {
        return Self(raw::GPUBufferUsageFlags(!self.0 .0));
    }
}

impl Default for BufferUsageFlags {
    fn default() -> Self {
        return Self::INVALID;
    }
}

impl fmt::Debug for BufferUsageFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_tuple("BufferUsageFlags").field(&self.0 .0).finish();
    }
}

/// Bit flags selecting color channels for writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ColorComponentFlags(pub raw::GPUColorComponentFlags);

impl ColorComponentFlags {
    pub const INVALID: Self = Self(raw::GPUColorComponentFlags(0));
    pub const R: Self = Self(raw::GPUColorComponentFlags(1 << 0));
    pub const G: Self = Self(raw::GPUColorComponentFlags(1 << 1));
    pub const B: Self = Self(raw::GPUColorComponentFlags(1 << 2));
    pub const A: Self = Self(raw::GPUColorComponentFlags(1 << 3));
}

impl BitOr for ColorComponentFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUColorComponentFlags(self.0 .0 | rhs.0 .0));
    }
}

impl BitAnd for ColorComponentFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        return Self(raw::GPUColorComponentFlags(self.0 .0 & rhs.0 .0));
    }
}

impl BitOrAssign for ColorComponentFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 .0 |= rhs.0 .0;
        return;
    }
}

impl BitAndAssign for ColorComponentFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 .0 &= rhs.0 .0;
        return;
    }
}

impl Not for ColorComponentFlags {
    type Output = Self;

    fn not(self) -> Self::Output {
        return Self(raw::GPUColorComponentFlags(!self.0 .0));
    }
}

impl Default for ColorComponentFlags {
    fn default() -> Self {
        return Self::INVALID;
    }
}

impl fmt::Debug for ColorComponentFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f
            .debug_tuple("ColorComponentFlags")
            .field(&self.0 .0)
            .finish();
    }
}

// ---------------------------------------------------------------------------
// Raw enum aliases
// ---------------------------------------------------------------------------

pub type LoadOp = raw::GPULoadOp;
pub type StoreOp = raw::GPUStoreOp;
pub type IndexElementSize = raw::GPUIndexElementSize;
pub type TransferBufferUsage = raw::GPUTransferBufferUsage;

// ---------------------------------------------------------------------------
// Typed enums
// ---------------------------------------------------------------------------

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TextureFormat {
    #[default]
    Invalid = 0,
    A8Unorm = 1,
    R8Unorm = 2,
    R8g8Unorm = 3,
    R8g8b8a8Unorm = 4,
    R16Unorm = 5,
    R16g16Unorm = 6,
    R16g16b16a16Unorm = 7,
    R10g10b10a2Unorm = 8,
    B5g6r5Unorm = 9,
    B5g5r5a1Unorm = 10,
    B4g4r4a4Unorm = 11,
    B8g8r8a8Unorm = 12,
    Bc1RgbaUnorm = 13,
    Bc2RgbaUnorm = 14,
    Bc3RgbaUnorm = 15,
    Bc4RUnorm = 16,
    Bc5RgUnorm = 17,
    Bc7RgbaUnorm = 18,
    Bc6hRgbFloat = 19,
    Bc6hRgbUfloat = 20,
    R8Snorm = 21,
    R8g8Snorm = 22,
    R8g8b8a8Snorm = 23,
    R16Snorm = 24,
    R16g16Snorm = 25,
    R16g16b16a16Snorm = 26,
    R16Float = 27,
    R16g16Float = 28,
    R16g16b16a16Float = 29,
    R32Float = 30,
    R32g32Float = 31,
    R32g32b32a32Float = 32,
    R11g11b10Ufloat = 33,
    R8Uint = 34,
    R8g8Uint = 35,
    R8g8b8a8Uint = 36,
    R16Uint = 37,
    R16g16Uint = 38,
    R16g16b16a16Uint = 39,
    R32Uint = 40,
    R32g32Uint = 41,
    R32g32b32a32Uint = 42,
    R8Int = 43,
    R8g8Int = 44,
    R8g8b8a8Int = 45,
    R16Int = 46,
    R16g16Int = 47,
    R16g16b16a16Int = 48,
    R32Int = 49,
    R32g32Int = 50,
    R32g32b32a32Int = 51,
    R8g8b8a8UnormSrgb = 52,
    B8g8r8a8UnormSrgb = 53,
    Bc1RgbaUnormSrgb = 54,
    Bc2RgbaUnormSrgb = 55,
    Bc3RgbaUnormSrgb = 56,
    Bc7RgbaUnormSrgb = 57,
    D16Unorm = 58,
    D24Unorm = 59,
    D32Float = 60,
    D24UnormS8Uint = 61,
    D32FloatS8Uint = 62,
    Astc4x4Unorm = 63,
    Astc5x4Unorm = 64,
    Astc5x5Unorm = 65,
    Astc6x5Unorm = 66,
    Astc6x6Unorm = 67,
    Astc8x5Unorm = 68,
    Astc8x6Unorm = 69,
    Astc8x8Unorm = 70,
    Astc10x5Unorm = 71,
    Astc10x6Unorm = 72,
    Astc10x8Unorm = 73,
    Astc10x10Unorm = 74,
    Astc12x10Unorm = 75,
    Astc12x12Unorm = 76,
    Astc4x4UnormSrgb = 77,
    Astc5x4UnormSrgb = 78,
    Astc5x5UnormSrgb = 79,
    Astc6x5UnormSrgb = 80,
    Astc6x6UnormSrgb = 81,
    Astc8x5UnormSrgb = 82,
    Astc8x6UnormSrgb = 83,
    Astc8x8UnormSrgb = 84,
    Astc10x5UnormSrgb = 85,
    Astc10x6UnormSrgb = 86,
    Astc10x8UnormSrgb = 87,
    Astc10x10UnormSrgb = 88,
    Astc12x10UnormSrgb = 89,
    Astc12x12UnormSrgb = 90,
    Astc4x4Float = 91,
    Astc5x4Float = 92,
    Astc5x5Float = 93,
    Astc6x5Float = 94,
    Astc6x6Float = 95,
    Astc8x5Float = 96,
    Astc8x6Float = 97,
    Astc8x8Float = 98,
    Astc10x5Float = 99,
    Astc10x6Float = 100,
    Astc10x8Float = 101,
    Astc10x10Float = 102,
    Astc12x10Float = 103,
    Astc12x12Float = 104,
}

impl TextureFormat {
    pub fn from_raw(value: raw::GPUTextureFormat) -> Self {
        return match value {
            raw::GPUTextureFormat::INVALID => Self::Invalid,
            raw::GPUTextureFormat::A8_UNORM => Self::A8Unorm,
            raw::GPUTextureFormat::R8_UNORM => Self::R8Unorm,
            raw::GPUTextureFormat::R8G8_UNORM => Self::R8g8Unorm,
            raw::GPUTextureFormat::R8G8B8A8_UNORM => Self::R8g8b8a8Unorm,
            raw::GPUTextureFormat::R16_UNORM => Self::R16Unorm,
            raw::GPUTextureFormat::R16G16_UNORM => Self::R16g16Unorm,
            raw::GPUTextureFormat::R16G16B16A16_UNORM => Self::R16g16b16a16Unorm,
            raw::GPUTextureFormat::R10G10B10A2_UNORM => Self::R10g10b10a2Unorm,
            raw::GPUTextureFormat::B5G6R5_UNORM => Self::B5g6r5Unorm,
            raw::GPUTextureFormat::B5G5R5A1_UNORM => Self::B5g5r5a1Unorm,
            raw::GPUTextureFormat::B4G4R4A4_UNORM => Self::B4g4r4a4Unorm,
            raw::GPUTextureFormat::B8G8R8A8_UNORM => Self::B8g8r8a8Unorm,
            raw::GPUTextureFormat::BC1_RGBA_UNORM => Self::Bc1RgbaUnorm,
            raw::GPUTextureFormat::BC2_RGBA_UNORM => Self::Bc2RgbaUnorm,
            raw::GPUTextureFormat::BC3_RGBA_UNORM => Self::Bc3RgbaUnorm,
            raw::GPUTextureFormat::BC4_R_UNORM => Self::Bc4RUnorm,
            raw::GPUTextureFormat::BC5_RG_UNORM => Self::Bc5RgUnorm,
            raw::GPUTextureFormat::BC7_RGBA_UNORM => Self::Bc7RgbaUnorm,
            raw::GPUTextureFormat::BC6H_RGB_FLOAT => Self::Bc6hRgbFloat,
            raw::GPUTextureFormat::BC6H_RGB_UFLOAT => Self::Bc6hRgbUfloat,
            raw::GPUTextureFormat::R8_SNORM => Self::R8Snorm,
            raw::GPUTextureFormat::R8G8_SNORM => Self::R8g8Snorm,
            raw::GPUTextureFormat::R8G8B8A8_SNORM => Self::R8g8b8a8Snorm,
            raw::GPUTextureFormat::R16_SNORM => Self::R16Snorm,
            raw::GPUTextureFormat::R16G16_SNORM => Self::R16g16Snorm,
            raw::GPUTextureFormat::R16G16B16A16_SNORM => Self::R16g16b16a16Snorm,
            raw::GPUTextureFormat::R16_FLOAT => Self::R16Float,
            raw::GPUTextureFormat::R16G16_FLOAT => Self::R16g16Float,
            raw::GPUTextureFormat::R16G16B16A16_FLOAT => Self::R16g16b16a16Float,
            raw::GPUTextureFormat::R32_FLOAT => Self::R32Float,
            raw::GPUTextureFormat::R32G32_FLOAT => Self::R32g32Float,
            raw::GPUTextureFormat::R32G32B32A32_FLOAT => Self::R32g32b32a32Float,
            raw::GPUTextureFormat::R11G11B10_UFLOAT => Self::R11g11b10Ufloat,
            raw::GPUTextureFormat::R8_UINT => Self::R8Uint,
            raw::GPUTextureFormat::R8G8_UINT => Self::R8g8Uint,
            raw::GPUTextureFormat::R8G8B8A8_UINT => Self::R8g8b8a8Uint,
            raw::GPUTextureFormat::R16_UINT => Self::R16Uint,
            raw::GPUTextureFormat::R16G16_UINT => Self::R16g16Uint,
            raw::GPUTextureFormat::R16G16B16A16_UINT => Self::R16g16b16a16Uint,
            raw::GPUTextureFormat::R32_UINT => Self::R32Uint,
            raw::GPUTextureFormat::R32G32_UINT => Self::R32g32Uint,
            raw::GPUTextureFormat::R32G32B32A32_UINT => Self::R32g32b32a32Uint,
            raw::GPUTextureFormat::R8_INT => Self::R8Int,
            raw::GPUTextureFormat::R8G8_INT => Self::R8g8Int,
            raw::GPUTextureFormat::R8G8B8A8_INT => Self::R8g8b8a8Int,
            raw::GPUTextureFormat::R16_INT => Self::R16Int,
            raw::GPUTextureFormat::R16G16_INT => Self::R16g16Int,
            raw::GPUTextureFormat::R16G16B16A16_INT => Self::R16g16b16a16Int,
            raw::GPUTextureFormat::R32_INT => Self::R32Int,
            raw::GPUTextureFormat::R32G32_INT => Self::R32g32Int,
            raw::GPUTextureFormat::R32G32B32A32_INT => Self::R32g32b32a32Int,
            raw::GPUTextureFormat::R8G8B8A8_UNORM_SRGB => Self::R8g8b8a8UnormSrgb,
            raw::GPUTextureFormat::B8G8R8A8_UNORM_SRGB => Self::B8g8r8a8UnormSrgb,
            raw::GPUTextureFormat::BC1_RGBA_UNORM_SRGB => Self::Bc1RgbaUnormSrgb,
            raw::GPUTextureFormat::BC2_RGBA_UNORM_SRGB => Self::Bc2RgbaUnormSrgb,
            raw::GPUTextureFormat::BC3_RGBA_UNORM_SRGB => Self::Bc3RgbaUnormSrgb,
            raw::GPUTextureFormat::BC7_RGBA_UNORM_SRGB => Self::Bc7RgbaUnormSrgb,
            raw::GPUTextureFormat::D16_UNORM => Self::D16Unorm,
            raw::GPUTextureFormat::D24_UNORM => Self::D24Unorm,
            raw::GPUTextureFormat::D32_FLOAT => Self::D32Float,
            raw::GPUTextureFormat::D24_UNORM_S8_UINT => Self::D24UnormS8Uint,
            raw::GPUTextureFormat::D32_FLOAT_S8_UINT => Self::D32FloatS8Uint,
            raw::GPUTextureFormat::ASTC_4x4_UNORM => Self::Astc4x4Unorm,
            raw::GPUTextureFormat::ASTC_5x4_UNORM => Self::Astc5x4Unorm,
            raw::GPUTextureFormat::ASTC_5x5_UNORM => Self::Astc5x5Unorm,
            raw::GPUTextureFormat::ASTC_6x5_UNORM => Self::Astc6x5Unorm,
            raw::GPUTextureFormat::ASTC_6x6_UNORM => Self::Astc6x6Unorm,
            raw::GPUTextureFormat::ASTC_8x5_UNORM => Self::Astc8x5Unorm,
            raw::GPUTextureFormat::ASTC_8x6_UNORM => Self::Astc8x6Unorm,
            raw::GPUTextureFormat::ASTC_8x8_UNORM => Self::Astc8x8Unorm,
            raw::GPUTextureFormat::ASTC_10x5_UNORM => Self::Astc10x5Unorm,
            raw::GPUTextureFormat::ASTC_10x6_UNORM => Self::Astc10x6Unorm,
            raw::GPUTextureFormat::ASTC_10x8_UNORM => Self::Astc10x8Unorm,
            raw::GPUTextureFormat::ASTC_10x10_UNORM => Self::Astc10x10Unorm,
            raw::GPUTextureFormat::ASTC_12x10_UNORM => Self::Astc12x10Unorm,
            raw::GPUTextureFormat::ASTC_12x12_UNORM => Self::Astc12x12Unorm,
            raw::GPUTextureFormat::ASTC_4x4_UNORM_SRGB => Self::Astc4x4UnormSrgb,
            raw::GPUTextureFormat::ASTC_5x4_UNORM_SRGB => Self::Astc5x4UnormSrgb,
            raw::GPUTextureFormat::ASTC_5x5_UNORM_SRGB => Self::Astc5x5UnormSrgb,
            raw::GPUTextureFormat::ASTC_6x5_UNORM_SRGB => Self::Astc6x5UnormSrgb,
            raw::GPUTextureFormat::ASTC_6x6_UNORM_SRGB => Self::Astc6x6UnormSrgb,
            raw::GPUTextureFormat::ASTC_8x5_UNORM_SRGB => Self::Astc8x5UnormSrgb,
            raw::GPUTextureFormat::ASTC_8x6_UNORM_SRGB => Self::Astc8x6UnormSrgb,
            raw::GPUTextureFormat::ASTC_8x8_UNORM_SRGB => Self::Astc8x8UnormSrgb,
            raw::GPUTextureFormat::ASTC_10x5_UNORM_SRGB => Self::Astc10x5UnormSrgb,
            raw::GPUTextureFormat::ASTC_10x6_UNORM_SRGB => Self::Astc10x6UnormSrgb,
            raw::GPUTextureFormat::ASTC_10x8_UNORM_SRGB => Self::Astc10x8UnormSrgb,
            raw::GPUTextureFormat::ASTC_10x10_UNORM_SRGB => Self::Astc10x10UnormSrgb,
            raw::GPUTextureFormat::ASTC_12x10_UNORM_SRGB => Self::Astc12x10UnormSrgb,
            raw::GPUTextureFormat::ASTC_12x12_UNORM_SRGB => Self::Astc12x12UnormSrgb,
            raw::GPUTextureFormat::ASTC_4x4_FLOAT => Self::Astc4x4Float,
            raw::GPUTextureFormat::ASTC_5x4_FLOAT => Self::Astc5x4Float,
            raw::GPUTextureFormat::ASTC_5x5_FLOAT => Self::Astc5x5Float,
            raw::GPUTextureFormat::ASTC_6x5_FLOAT => Self::Astc6x5Float,
            raw::GPUTextureFormat::ASTC_6x6_FLOAT => Self::Astc6x6Float,
            raw::GPUTextureFormat::ASTC_8x5_FLOAT => Self::Astc8x5Float,
            raw::GPUTextureFormat::ASTC_8x6_FLOAT => Self::Astc8x6Float,
            raw::GPUTextureFormat::ASTC_8x8_FLOAT => Self::Astc8x8Float,
            raw::GPUTextureFormat::ASTC_10x5_FLOAT => Self::Astc10x5Float,
            raw::GPUTextureFormat::ASTC_10x6_FLOAT => Self::Astc10x6Float,
            raw::GPUTextureFormat::ASTC_10x8_FLOAT => Self::Astc10x8Float,
            raw::GPUTextureFormat::ASTC_10x10_FLOAT => Self::Astc10x10Float,
            raw::GPUTextureFormat::ASTC_12x10_FLOAT => Self::Astc12x10Float,
            raw::GPUTextureFormat::ASTC_12x12_FLOAT => Self::Astc12x12Float,
        };
    }

    pub fn to_raw(self) -> raw::GPUTextureFormat {
        return match self {
            Self::Invalid => raw::GPUTextureFormat::INVALID,
            Self::A8Unorm => raw::GPUTextureFormat::A8_UNORM,
            Self::R8Unorm => raw::GPUTextureFormat::R8_UNORM,
            Self::R8g8Unorm => raw::GPUTextureFormat::R8G8_UNORM,
            Self::R8g8b8a8Unorm => raw::GPUTextureFormat::R8G8B8A8_UNORM,
            Self::R16Unorm => raw::GPUTextureFormat::R16_UNORM,
            Self::R16g16Unorm => raw::GPUTextureFormat::R16G16_UNORM,
            Self::R16g16b16a16Unorm => raw::GPUTextureFormat::R16G16B16A16_UNORM,
            Self::R10g10b10a2Unorm => raw::GPUTextureFormat::R10G10B10A2_UNORM,
            Self::B5g6r5Unorm => raw::GPUTextureFormat::B5G6R5_UNORM,
            Self::B5g5r5a1Unorm => raw::GPUTextureFormat::B5G5R5A1_UNORM,
            Self::B4g4r4a4Unorm => raw::GPUTextureFormat::B4G4R4A4_UNORM,
            Self::B8g8r8a8Unorm => raw::GPUTextureFormat::B8G8R8A8_UNORM,
            Self::Bc1RgbaUnorm => raw::GPUTextureFormat::BC1_RGBA_UNORM,
            Self::Bc2RgbaUnorm => raw::GPUTextureFormat::BC2_RGBA_UNORM,
            Self::Bc3RgbaUnorm => raw::GPUTextureFormat::BC3_RGBA_UNORM,
            Self::Bc4RUnorm => raw::GPUTextureFormat::BC4_R_UNORM,
            Self::Bc5RgUnorm => raw::GPUTextureFormat::BC5_RG_UNORM,
            Self::Bc7RgbaUnorm => raw::GPUTextureFormat::BC7_RGBA_UNORM,
            Self::Bc6hRgbFloat => raw::GPUTextureFormat::BC6H_RGB_FLOAT,
            Self::Bc6hRgbUfloat => raw::GPUTextureFormat::BC6H_RGB_UFLOAT,
            Self::R8Snorm => raw::GPUTextureFormat::R8_SNORM,
            Self::R8g8Snorm => raw::GPUTextureFormat::R8G8_SNORM,
            Self::R8g8b8a8Snorm => raw::GPUTextureFormat::R8G8B8A8_SNORM,
            Self::R16Snorm => raw::GPUTextureFormat::R16_SNORM,
            Self::R16g16Snorm => raw::GPUTextureFormat::R16G16_SNORM,
            Self::R16g16b16a16Snorm => raw::GPUTextureFormat::R16G16B16A16_SNORM,
            Self::R16Float => raw::GPUTextureFormat::R16_FLOAT,
            Self::R16g16Float => raw::GPUTextureFormat::R16G16_FLOAT,
            Self::R16g16b16a16Float => raw::GPUTextureFormat::R16G16B16A16_FLOAT,
            Self::R32Float => raw::GPUTextureFormat::R32_FLOAT,
            Self::R32g32Float => raw::GPUTextureFormat::R32G32_FLOAT,
            Self::R32g32b32a32Float => raw::GPUTextureFormat::R32G32B32A32_FLOAT,
            Self::R11g11b10Ufloat => raw::GPUTextureFormat::R11G11B10_UFLOAT,
            Self::R8Uint => raw::GPUTextureFormat::R8_UINT,
            Self::R8g8Uint => raw::GPUTextureFormat::R8G8_UINT,
            Self::R8g8b8a8Uint => raw::GPUTextureFormat::R8G8B8A8_UINT,
            Self::R16Uint => raw::GPUTextureFormat::R16_UINT,
            Self::R16g16Uint => raw::GPUTextureFormat::R16G16_UINT,
            Self::R16g16b16a16Uint => raw::GPUTextureFormat::R16G16B16A16_UINT,
            Self::R32Uint => raw::GPUTextureFormat::R32_UINT,
            Self::R32g32Uint => raw::GPUTextureFormat::R32G32_UINT,
            Self::R32g32b32a32Uint => raw::GPUTextureFormat::R32G32B32A32_UINT,
            Self::R8Int => raw::GPUTextureFormat::R8_INT,
            Self::R8g8Int => raw::GPUTextureFormat::R8G8_INT,
            Self::R8g8b8a8Int => raw::GPUTextureFormat::R8G8B8A8_INT,
            Self::R16Int => raw::GPUTextureFormat::R16_INT,
            Self::R16g16Int => raw::GPUTextureFormat::R16G16_INT,
            Self::R16g16b16a16Int => raw::GPUTextureFormat::R16G16B16A16_INT,
            Self::R32Int => raw::GPUTextureFormat::R32_INT,
            Self::R32g32Int => raw::GPUTextureFormat::R32G32_INT,
            Self::R32g32b32a32Int => raw::GPUTextureFormat::R32G32B32A32_INT,
            Self::R8g8b8a8UnormSrgb => raw::GPUTextureFormat::R8G8B8A8_UNORM_SRGB,
            Self::B8g8r8a8UnormSrgb => raw::GPUTextureFormat::B8G8R8A8_UNORM_SRGB,
            Self::Bc1RgbaUnormSrgb => raw::GPUTextureFormat::BC1_RGBA_UNORM_SRGB,
            Self::Bc2RgbaUnormSrgb => raw::GPUTextureFormat::BC2_RGBA_UNORM_SRGB,
            Self::Bc3RgbaUnormSrgb => raw::GPUTextureFormat::BC3_RGBA_UNORM_SRGB,
            Self::Bc7RgbaUnormSrgb => raw::GPUTextureFormat::BC7_RGBA_UNORM_SRGB,
            Self::D16Unorm => raw::GPUTextureFormat::D16_UNORM,
            Self::D24Unorm => raw::GPUTextureFormat::D24_UNORM,
            Self::D32Float => raw::GPUTextureFormat::D32_FLOAT,
            Self::D24UnormS8Uint => raw::GPUTextureFormat::D24_UNORM_S8_UINT,
            Self::D32FloatS8Uint => raw::GPUTextureFormat::D32_FLOAT_S8_UINT,
            Self::Astc4x4Unorm => raw::GPUTextureFormat::ASTC_4x4_UNORM,
            Self::Astc5x4Unorm => raw::GPUTextureFormat::ASTC_5x4_UNORM,
            Self::Astc5x5Unorm => raw::GPUTextureFormat::ASTC_5x5_UNORM,
            Self::Astc6x5Unorm => raw::GPUTextureFormat::ASTC_6x5_UNORM,
            Self::Astc6x6Unorm => raw::GPUTextureFormat::ASTC_6x6_UNORM,
            Self::Astc8x5Unorm => raw::GPUTextureFormat::ASTC_8x5_UNORM,
            Self::Astc8x6Unorm => raw::GPUTextureFormat::ASTC_8x6_UNORM,
            Self::Astc8x8Unorm => raw::GPUTextureFormat::ASTC_8x8_UNORM,
            Self::Astc10x5Unorm => raw::GPUTextureFormat::ASTC_10x5_UNORM,
            Self::Astc10x6Unorm => raw::GPUTextureFormat::ASTC_10x6_UNORM,
            Self::Astc10x8Unorm => raw::GPUTextureFormat::ASTC_10x8_UNORM,
            Self::Astc10x10Unorm => raw::GPUTextureFormat::ASTC_10x10_UNORM,
            Self::Astc12x10Unorm => raw::GPUTextureFormat::ASTC_12x10_UNORM,
            Self::Astc12x12Unorm => raw::GPUTextureFormat::ASTC_12x12_UNORM,
            Self::Astc4x4UnormSrgb => raw::GPUTextureFormat::ASTC_4x4_UNORM_SRGB,
            Self::Astc5x4UnormSrgb => raw::GPUTextureFormat::ASTC_5x4_UNORM_SRGB,
            Self::Astc5x5UnormSrgb => raw::GPUTextureFormat::ASTC_5x5_UNORM_SRGB,
            Self::Astc6x5UnormSrgb => raw::GPUTextureFormat::ASTC_6x5_UNORM_SRGB,
            Self::Astc6x6UnormSrgb => raw::GPUTextureFormat::ASTC_6x6_UNORM_SRGB,
            Self::Astc8x5UnormSrgb => raw::GPUTextureFormat::ASTC_8x5_UNORM_SRGB,
            Self::Astc8x6UnormSrgb => raw::GPUTextureFormat::ASTC_8x6_UNORM_SRGB,
            Self::Astc8x8UnormSrgb => raw::GPUTextureFormat::ASTC_8x8_UNORM_SRGB,
            Self::Astc10x5UnormSrgb => raw::GPUTextureFormat::ASTC_10x5_UNORM_SRGB,
            Self::Astc10x6UnormSrgb => raw::GPUTextureFormat::ASTC_10x6_UNORM_SRGB,
            Self::Astc10x8UnormSrgb => raw::GPUTextureFormat::ASTC_10x8_UNORM_SRGB,
            Self::Astc10x10UnormSrgb => raw::GPUTextureFormat::ASTC_10x10_UNORM_SRGB,
            Self::Astc12x10UnormSrgb => raw::GPUTextureFormat::ASTC_12x10_UNORM_SRGB,
            Self::Astc12x12UnormSrgb => raw::GPUTextureFormat::ASTC_12x12_UNORM_SRGB,
            Self::Astc4x4Float => raw::GPUTextureFormat::ASTC_4x4_FLOAT,
            Self::Astc5x4Float => raw::GPUTextureFormat::ASTC_5x4_FLOAT,
            Self::Astc5x5Float => raw::GPUTextureFormat::ASTC_5x5_FLOAT,
            Self::Astc6x5Float => raw::GPUTextureFormat::ASTC_6x5_FLOAT,
            Self::Astc6x6Float => raw::GPUTextureFormat::ASTC_6x6_FLOAT,
            Self::Astc8x5Float => raw::GPUTextureFormat::ASTC_8x5_FLOAT,
            Self::Astc8x6Float => raw::GPUTextureFormat::ASTC_8x6_FLOAT,
            Self::Astc8x8Float => raw::GPUTextureFormat::ASTC_8x8_FLOAT,
            Self::Astc10x5Float => raw::GPUTextureFormat::ASTC_10x5_FLOAT,
            Self::Astc10x6Float => raw::GPUTextureFormat::ASTC_10x6_FLOAT,
            Self::Astc10x8Float => raw::GPUTextureFormat::ASTC_10x8_FLOAT,
            Self::Astc10x10Float => raw::GPUTextureFormat::ASTC_10x10_FLOAT,
            Self::Astc12x10Float => raw::GPUTextureFormat::ASTC_12x10_FLOAT,
            Self::Astc12x12Float => raw::GPUTextureFormat::ASTC_12x12_FLOAT,
        };
    }
}

impl TextureFormat {
    pub fn from_pixel_format(pixel_format: crate::pixels::PixelFormat) -> Self {
        let format = unsafe { raw::GetGPUTextureFormatFromPixelFormat(pixel_format.raw()) };
        return Self::from_raw(format);
    }
}

impl From<raw::GPUTextureFormat> for TextureFormat {
    fn from(value: raw::GPUTextureFormat) -> Self {
        return Self::from_raw(value);
    }
}

impl From<TextureFormat> for raw::GPUTextureFormat {
    fn from(value: TextureFormat) -> Self {
        return value.to_raw();
    }
}

impl From<crate::pixels::PixelFormat> for TextureFormat {
    fn from(value: crate::pixels::PixelFormat) -> Self {
        return Self::from_pixel_format(value);
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TextureType {
    #[default]
    _2D = 0,
    _2DArray = 1,
    _3D = 2,
    Cube = 3,
    CubeArray = 4,
}

impl TextureType {
    fn to_raw(self) -> raw::GPUTextureType {
        return match self {
            Self::_2D => raw::GPUTextureType::D2,
            Self::_2DArray => raw::GPUTextureType::D2_ARRAY,
            Self::_3D => raw::GPUTextureType::D3,
            Self::Cube => raw::GPUTextureType::CUBE,
            Self::CubeArray => raw::GPUTextureType::CUBE_ARRAY,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SampleCount {
    #[default]
    NoMultiSampling = 0,
    MSAA2x = 1,
    MSAA4x = 2,
    MSAA8x = 3,
}

impl SampleCount {
    fn to_raw(self) -> raw::GPUSampleCount {
        return match self {
            Self::NoMultiSampling => raw::GPUSampleCount::_1,
            Self::MSAA2x => raw::GPUSampleCount::_2,
            Self::MSAA4x => raw::GPUSampleCount::_4,
            Self::MSAA8x => raw::GPUSampleCount::_8,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ShaderStage {
    #[default]
    Vertex = 0,
    Fragment = 1,
}

impl ShaderStage {
    fn to_raw(self) -> raw::GPUShaderStage {
        return match self {
            Self::Vertex => raw::GPUShaderStage::VERTEX,
            Self::Fragment => raw::GPUShaderStage::FRAGMENT,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PrimitiveType {
    #[default]
    TriangleList = 0,
    TriangleStrip = 1,
    LineList = 2,
    LineStrip = 3,
    PointList = 4,
}

impl PrimitiveType {
    fn to_raw(self) -> raw::GPUPrimitiveType {
        return match self {
            Self::TriangleList => raw::GPUPrimitiveType::TRIANGLELIST,
            Self::TriangleStrip => raw::GPUPrimitiveType::TRIANGLESTRIP,
            Self::LineList => raw::GPUPrimitiveType::LINELIST,
            Self::LineStrip => raw::GPUPrimitiveType::LINESTRIP,
            Self::PointList => raw::GPUPrimitiveType::POINTLIST,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FillMode {
    #[default]
    Fill = 0,
    Line = 1,
}

impl FillMode {
    fn to_raw(self) -> raw::GPUFillMode {
        return match self {
            Self::Fill => raw::GPUFillMode::FILL,
            Self::Line => raw::GPUFillMode::LINE,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CullMode {
    #[default]
    None = 0,
    Front = 1,
    Back = 2,
}

impl CullMode {
    fn to_raw(self) -> raw::GPUCullMode {
        return match self {
            Self::None => raw::GPUCullMode::NONE,
            Self::Front => raw::GPUCullMode::FRONT,
            Self::Back => raw::GPUCullMode::BACK,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FrontFace {
    #[default]
    CounterClockwise = 0,
    Clockwise = 1,
}

impl FrontFace {
    fn to_raw(self) -> raw::GPUFrontFace {
        return match self {
            Self::CounterClockwise => raw::GPUFrontFace::COUNTER_CLOCKWISE,
            Self::Clockwise => raw::GPUFrontFace::CLOCKWISE,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CompareOp {
    #[default]
    Invalid = 0,
    Never = 1,
    Less = 2,
    Equal = 3,
    LessOrEqual = 4,
    Greater = 5,
    NotEqual = 6,
    GreaterOrEqual = 7,
    Always = 8,
}

impl CompareOp {
    fn to_raw(self) -> raw::GPUCompareOp {
        return match self {
            Self::Invalid => raw::GPUCompareOp::INVALID,
            Self::Never => raw::GPUCompareOp::NEVER,
            Self::Less => raw::GPUCompareOp::LESS,
            Self::Equal => raw::GPUCompareOp::EQUAL,
            Self::LessOrEqual => raw::GPUCompareOp::LESS_OR_EQUAL,
            Self::Greater => raw::GPUCompareOp::GREATER,
            Self::NotEqual => raw::GPUCompareOp::NOT_EQUAL,
            Self::GreaterOrEqual => raw::GPUCompareOp::GREATER_OR_EQUAL,
            Self::Always => raw::GPUCompareOp::ALWAYS,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum StencilOp {
    #[default]
    Invalid = 0,
    Keep = 1,
    Zero = 2,
    Replace = 3,
    IncrementAndClamp = 4,
    DecrementAndClamp = 5,
    Invert = 6,
    IncrementAndWrap = 7,
    DecrementAndWrap = 8,
}

impl StencilOp {
    fn to_raw(self) -> raw::GPUStencilOp {
        return match self {
            Self::Invalid => raw::GPUStencilOp::INVALID,
            Self::Keep => raw::GPUStencilOp::KEEP,
            Self::Zero => raw::GPUStencilOp::ZERO,
            Self::Replace => raw::GPUStencilOp::REPLACE,
            Self::IncrementAndClamp => raw::GPUStencilOp::INCREMENT_AND_CLAMP,
            Self::DecrementAndClamp => raw::GPUStencilOp::DECREMENT_AND_CLAMP,
            Self::Invert => raw::GPUStencilOp::INVERT,
            Self::IncrementAndWrap => raw::GPUStencilOp::INCREMENT_AND_WRAP,
            Self::DecrementAndWrap => raw::GPUStencilOp::DECREMENT_AND_WRAP,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VertexElementFormat {
    #[default]
    Invalid = 0,
    Int = 1,
    Int2 = 2,
    Int3 = 3,
    Int4 = 4,
    Uint = 5,
    Uint2 = 6,
    Uint3 = 7,
    Uint4 = 8,
    Float = 9,
    Float2 = 10,
    Float3 = 11,
    Float4 = 12,
    Byte2 = 13,
    Byte4 = 14,
    Ubyte2 = 15,
    Ubyte4 = 16,
    Byte2Norm = 17,
    Byte4Norm = 18,
    Ubyte2Norm = 19,
    Ubyte4Norm = 20,
    Short2 = 21,
    Short4 = 22,
    Ushort2 = 23,
    Ushort4 = 24,
    Short2Norm = 25,
    Short4Norm = 26,
    Ushort2Norm = 27,
    Ushort4Norm = 28,
    Half2 = 29,
    Half4 = 30,
}

impl VertexElementFormat {
    fn to_raw(self) -> raw::GPUVertexElementFormat {
        return match self {
            Self::Invalid => raw::GPUVertexElementFormat::INVALID,
            Self::Int => raw::GPUVertexElementFormat::INT,
            Self::Int2 => raw::GPUVertexElementFormat::INT2,
            Self::Int3 => raw::GPUVertexElementFormat::INT3,
            Self::Int4 => raw::GPUVertexElementFormat::INT4,
            Self::Uint => raw::GPUVertexElementFormat::UINT,
            Self::Uint2 => raw::GPUVertexElementFormat::UINT2,
            Self::Uint3 => raw::GPUVertexElementFormat::UINT3,
            Self::Uint4 => raw::GPUVertexElementFormat::UINT4,
            Self::Float => raw::GPUVertexElementFormat::FLOAT,
            Self::Float2 => raw::GPUVertexElementFormat::FLOAT2,
            Self::Float3 => raw::GPUVertexElementFormat::FLOAT3,
            Self::Float4 => raw::GPUVertexElementFormat::FLOAT4,
            Self::Byte2 => raw::GPUVertexElementFormat::BYTE2,
            Self::Byte4 => raw::GPUVertexElementFormat::BYTE4,
            Self::Ubyte2 => raw::GPUVertexElementFormat::UBYTE2,
            Self::Ubyte4 => raw::GPUVertexElementFormat::UBYTE4,
            Self::Byte2Norm => raw::GPUVertexElementFormat::BYTE2_NORM,
            Self::Byte4Norm => raw::GPUVertexElementFormat::BYTE4_NORM,
            Self::Ubyte2Norm => raw::GPUVertexElementFormat::UBYTE2_NORM,
            Self::Ubyte4Norm => raw::GPUVertexElementFormat::UBYTE4_NORM,
            Self::Short2 => raw::GPUVertexElementFormat::SHORT2,
            Self::Short4 => raw::GPUVertexElementFormat::SHORT4,
            Self::Ushort2 => raw::GPUVertexElementFormat::USHORT2,
            Self::Ushort4 => raw::GPUVertexElementFormat::USHORT4,
            Self::Short2Norm => raw::GPUVertexElementFormat::SHORT2_NORM,
            Self::Short4Norm => raw::GPUVertexElementFormat::SHORT4_NORM,
            Self::Ushort2Norm => raw::GPUVertexElementFormat::USHORT2_NORM,
            Self::Ushort4Norm => raw::GPUVertexElementFormat::USHORT4_NORM,
            Self::Half2 => raw::GPUVertexElementFormat::HALF2,
            Self::Half4 => raw::GPUVertexElementFormat::HALF4,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Filter {
    #[default]
    Nearest = 0,
    Linear = 1,
}

impl Filter {
    fn to_raw(self) -> raw::GPUFilter {
        return match self {
            Self::Nearest => raw::GPUFilter::NEAREST,
            Self::Linear => raw::GPUFilter::LINEAR,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SamplerMipmapMode {
    #[default]
    Nearest = 0,
    Linear = 1,
}

impl SamplerMipmapMode {
    fn to_raw(self) -> raw::GPUSamplerMipmapMode {
        return match self {
            Self::Nearest => raw::GPUSamplerMipmapMode::NEAREST,
            Self::Linear => raw::GPUSamplerMipmapMode::LINEAR,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SamplerAddressMode {
    #[default]
    Repeat = 0,
    MirroredRepeat = 1,
    ClampToEdge = 2,
}

impl SamplerAddressMode {
    fn to_raw(self) -> raw::GPUSamplerAddressMode {
        return match self {
            Self::Repeat => raw::GPUSamplerAddressMode::REPEAT,
            Self::MirroredRepeat => raw::GPUSamplerAddressMode::MIRRORED_REPEAT,
            Self::ClampToEdge => raw::GPUSamplerAddressMode::CLAMP_TO_EDGE,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VertexInputRate {
    #[default]
    Vertex = 0,
    Instance = 1,
}

impl VertexInputRate {
    fn to_raw(self) -> raw::GPUVertexInputRate {
        return match self {
            Self::Vertex => raw::GPUVertexInputRate::VERTEX,
            Self::Instance => raw::GPUVertexInputRate::INSTANCE,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BlendFactor {
    #[default]
    Invalid = 0,
    Zero = 1,
    One = 2,
    SrcColor = 3,
    OneMinusSrcColor = 4,
    DstColor = 5,
    OneMinusDstColor = 6,
    SrcAlpha = 7,
    OneMinusSrcAlpha = 8,
    DstAlpha = 9,
    OneMinusDstAlpha = 10,
    ConstantColor = 11,
    OneMinusConstantColor = 12,
    SrcAlphaSaturate = 13,
}

impl BlendFactor {
    fn to_raw(self) -> raw::GPUBlendFactor {
        return match self {
            Self::Invalid => raw::GPUBlendFactor::INVALID,
            Self::Zero => raw::GPUBlendFactor::ZERO,
            Self::One => raw::GPUBlendFactor::ONE,
            Self::SrcColor => raw::GPUBlendFactor::SRC_COLOR,
            Self::OneMinusSrcColor => raw::GPUBlendFactor::ONE_MINUS_SRC_COLOR,
            Self::DstColor => raw::GPUBlendFactor::DST_COLOR,
            Self::OneMinusDstColor => raw::GPUBlendFactor::ONE_MINUS_DST_COLOR,
            Self::SrcAlpha => raw::GPUBlendFactor::SRC_ALPHA,
            Self::OneMinusSrcAlpha => raw::GPUBlendFactor::ONE_MINUS_SRC_ALPHA,
            Self::DstAlpha => raw::GPUBlendFactor::DST_ALPHA,
            Self::OneMinusDstAlpha => raw::GPUBlendFactor::ONE_MINUS_DST_ALPHA,
            Self::ConstantColor => raw::GPUBlendFactor::CONSTANT_COLOR,
            Self::OneMinusConstantColor => raw::GPUBlendFactor::ONE_MINUS_CONSTANT_COLOR,
            Self::SrcAlphaSaturate => raw::GPUBlendFactor::SRC_ALPHA_SATURATE,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BlendOp {
    #[default]
    Invalid = 0,
    Add = 1,
    Subtract = 2,
    ReverseSubtract = 3,
    Min = 4,
    Max = 5,
}

impl BlendOp {
    fn to_raw(self) -> raw::GPUBlendOp {
        return match self {
            Self::Invalid => raw::GPUBlendOp::INVALID,
            Self::Add => raw::GPUBlendOp::ADD,
            Self::Subtract => raw::GPUBlendOp::SUBTRACT,
            Self::ReverseSubtract => raw::GPUBlendOp::REVERSE_SUBTRACT,
            Self::Min => raw::GPUBlendOp::MIN,
            Self::Max => raw::GPUBlendOp::MAX,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PresentMode {
    #[default]
    Vsync = 0,
    Immediate = 1,
    Mailbox = 2,
}

impl PresentMode {
    fn to_raw(self) -> raw::GPUPresentMode {
        return match self {
            Self::Vsync => raw::GPUPresentMode::VSYNC,
            Self::Immediate => raw::GPUPresentMode::IMMEDIATE,
            Self::Mailbox => raw::GPUPresentMode::MAILBOX,
        };
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SwapchainComposition {
    #[default]
    Sdr = 0,
    SdrLinear = 1,
    HdrExtendedLinear = 2,
    Hdr10St2084 = 3,
}

impl SwapchainComposition {
    fn to_raw(self) -> raw::GPUSwapchainComposition {
        return match self {
            Self::Sdr => raw::GPUSwapchainComposition::SDR,
            Self::SdrLinear => raw::GPUSwapchainComposition::SDR_LINEAR,
            Self::HdrExtendedLinear => raw::GPUSwapchainComposition::HDR_EXTENDED_LINEAR,
            Self::Hdr10St2084 => raw::GPUSwapchainComposition::HDR10_ST2084,
        };
    }
}

// ---------------------------------------------------------------------------
// Device
// ---------------------------------------------------------------------------

pub(super) struct DeviceContainer {
    raw: *mut raw::GPUDevice,
    _subsystem: VideoSubsystem,
}

impl DeviceContainer {
    pub(super) fn raw(&self) -> *mut raw::GPUDevice {
        return self.raw;
    }
}

impl Drop for DeviceContainer {
    fn drop(&mut self) {
        unsafe {
            raw::DestroyGPUDevice(self.raw);
        }
        return;
    }
}

/// A handle to an SDL3 GPU device.
#[derive(Clone)]
pub struct Device {
    inner: Arc<DeviceContainer>,
}

impl Device {
    pub fn raw(&self) -> *mut raw::GPUDevice {
        return self.inner.raw;
    }

    pub(super) fn device_container(&self) -> Arc<DeviceContainer> {
        return Arc::clone(&self.inner);
    }

    pub fn new(
        video: &VideoSubsystem,
        flags: ShaderFormat,
        debug_mode: bool,
    ) -> Result<Self, Error> {
        let raw_device = unsafe {
            raw::CreateGPUDevice(raw::GPUShaderFormat(flags.0), debug_mode, core::ptr::null())
        };
        return Self::from_new_raw(video, raw_device);
    }

    pub fn new_with_properties(
        video: &VideoSubsystem,
        properties: crate::properties::Properties,
    ) -> Result<Self, Error> {
        let raw_device = unsafe { raw::CreateGPUDeviceWithProperties(properties.raw()) };
        return Self::from_new_raw(video, raw_device);
    }

    fn from_new_raw(
        video: &VideoSubsystem,
        raw_device: *mut raw::GPUDevice,
    ) -> Result<Self, Error> {
        if raw_device.is_null() {
            return Err(get_error());
        }
        return Ok(Self {
            inner: Arc::new(DeviceContainer {
                raw: raw_device,
                _subsystem: video.clone(),
            }),
        });
    }

    pub fn with_window(self, window: &Window) -> Result<Self, Error> {
        let ok = unsafe { raw::ClaimWindowForGPUDevice(self.raw(), window.raw()) };
        if ok {
            return Ok(self);
        }
        return Err(get_error());
    }

    pub fn acquire_command_buffer(&self) -> Result<CommandBuffer, Error> {
        let raw_buffer = unsafe { raw::AcquireGPUCommandBuffer(self.raw()) };
        if raw_buffer.is_null() {
            return Err(get_error());
        }
        return Ok(CommandBuffer::new(raw_buffer, self.clone()));
    }

    pub fn create_shader(&self) -> ShaderBuilder<'_> {
        return ShaderBuilder::new(self);
    }

    pub fn create_buffer(&self) -> BufferBuilder<'_> {
        return BufferBuilder::new(self);
    }

    pub fn create_transfer_buffer(&self) -> TransferBufferBuilder<'_> {
        return TransferBufferBuilder::new(self);
    }

    pub fn create_sampler(&self, create_info: SamplerCreateInfo) -> Result<Sampler, Error> {
        let mut create_info = create_info;
        let raw_sampler = unsafe { raw::CreateGPUSampler(self.raw(), &mut create_info.inner) };
        if raw_sampler.is_null() {
            return Err(get_error());
        }
        return Ok(Sampler::new(self, raw_sampler));
    }

    pub fn create_texture(
        &self,
        create_info: TextureCreateInfo,
    ) -> Result<Texture<'static>, Error> {
        let mut create_info = create_info;
        let raw_texture = unsafe { raw::CreateGPUTexture(self.raw(), &mut create_info.inner) };
        if raw_texture.is_null() {
            return Err(get_error());
        }
        return Ok(Texture::new(self, raw_texture, &create_info.inner));
    }

    pub fn set_viewport(&self, render_pass: &RenderPass, viewport: Viewport) {
        let mut viewport = viewport;
        unsafe {
            raw::SetGPUViewport(render_pass.raw(), &mut viewport.inner);
        }
        return;
    }

    pub fn get_swapchain_texture_format(&self, window: &Window) -> TextureFormat {
        let format = unsafe { raw::GetGPUSwapchainTextureFormat(self.raw(), window.raw()) };
        return TextureFormat::from_raw(format);
    }

    #[track_caller]
    pub fn begin_render_pass(
        &self,
        command_buffer: &CommandBuffer,
        color_info: &[ColorTargetInfo],
        depth_stencil_target: Option<&DepthStencilTargetInfo>,
    ) -> Result<RenderPass, Error> {
        assert!(
            !color_info.is_empty() || depth_stencil_target.is_some(),
            "a render pass needs at least one color target or a depth stencil target"
        );
        for target in color_info {
            assert!(
                !target.inner.texture.is_null(),
                "ColorTargetInfo has no texture"
            );
        }
        if let Some(target) = depth_stencil_target {
            assert!(
                !target.inner.texture.is_null(),
                "DepthStencilTargetInfo has no texture"
            );
        }
        let color_ptr = color_info.as_ptr() as *mut raw::GPUColorTargetInfo;
        let depth_ptr = match depth_stencil_target {
            Some(target) => {
                &target.inner as *const raw::GPUDepthStencilTargetInfo
                    as *mut raw::GPUDepthStencilTargetInfo
            }
            None => core::ptr::null_mut(),
        };
        let pass = unsafe {
            raw::BeginGPURenderPass(
                command_buffer.raw(),
                color_ptr,
                color_info.len() as u32,
                depth_ptr,
            )
        };
        if pass.is_null() {
            return Err(get_error());
        }
        return Ok(RenderPass { inner: pass });
    }

    pub fn end_render_pass(&self, pass: RenderPass) {
        unsafe {
            raw::EndGPURenderPass(pass.inner);
        }
        return;
    }

    pub fn begin_copy_pass(&self, command_buffer: &CommandBuffer) -> Result<CopyPass, Error> {
        let pass = unsafe { raw::BeginGPUCopyPass(command_buffer.raw()) };
        if pass.is_null() {
            return Err(get_error());
        }
        return Ok(CopyPass { inner: pass });
    }

    pub fn end_copy_pass(&self, pass: CopyPass) {
        unsafe {
            raw::EndGPUCopyPass(pass.inner);
        }
        return;
    }

    pub fn begin_compute_pass(
        &self,
        command_buffer: &CommandBuffer,
        storage_texture_bindings: &[StorageTextureReadWriteBinding],
        storage_buffer_bindings: &[StorageBufferReadWriteBinding],
    ) -> Result<ComputePass, Error> {
        let pass = unsafe {
            raw::BeginGPUComputePass(
                command_buffer.raw(),
                storage_texture_bindings.as_ptr() as *mut raw::GPUStorageTextureReadWriteBinding,
                storage_texture_bindings.len() as u32,
                storage_buffer_bindings.as_ptr() as *mut raw::GPUStorageBufferReadWriteBinding,
                storage_buffer_bindings.len() as u32,
            )
        };
        if pass.is_null() {
            return Err(get_error());
        }
        return Ok(ComputePass { inner: pass });
    }

    pub fn end_compute_pass(&self, pass: ComputePass) {
        unsafe {
            raw::EndGPUComputePass(pass.inner);
        }
        return;
    }

    pub fn create_graphics_pipeline<'a>(&'a self) -> GraphicsPipelineBuilder<'a> {
        return GraphicsPipelineBuilder::new(self);
    }

    pub fn create_compute_pipeline<'a>(&'a self) -> ComputePipelineBuilder<'a> {
        return ComputePipelineBuilder::new(self);
    }

    pub fn wait_fences(&self, wait_all: bool, fences: &[Fence]) -> Result<(), Error> {
        let mut handles: Vec<*mut raw::GPUFence> = Vec::with_capacity(fences.len());
        for fence in fences {
            handles.push(fence.raw());
        }
        let ok = unsafe {
            raw::WaitForGPUFences(
                self.raw(),
                wait_all,
                handles.as_mut_ptr(),
                handles.len() as u32,
            )
        };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    pub fn get_shader_formats(&self) -> ShaderFormat {
        let formats = unsafe { raw::GetGPUShaderFormats(self.raw()) };
        return ShaderFormat(formats.0);
    }

    pub fn set_swapchain_parameters(
        &self,
        window: &Window,
        present_mode: PresentMode,
        swapchain_composition: SwapchainComposition,
    ) -> Result<(), Error> {
        let ok = unsafe {
            raw::SetGPUSwapchainParameters(
                self.raw(),
                window.raw(),
                swapchain_composition.to_raw(),
                present_mode.to_raw(),
            )
        };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    pub fn set_allowed_frames_in_flight(&self, allowed_frames_in_flight: u32) -> Result<(), Error> {
        let ok = unsafe { raw::SetGPUAllowedFramesInFlight(self.raw(), allowed_frames_in_flight) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }
}

/// A viewport rectangle and depth range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    inner: raw::GPUViewport,
}

impl Viewport {
    pub fn new(x: f32, y: f32, w: f32, h: f32, min_depth: f32, max_depth: f32) -> Self {
        return Self {
            inner: raw::GPUViewport {
                x,
                y,
                w,
                h,
                min_depth,
                max_depth,
            },
        };
    }

    pub fn raw(&self) -> *const raw::GPUViewport {
        return &self.inner;
    }
}

// ---------------------------------------------------------------------------
// Shaders
// ---------------------------------------------------------------------------

struct ShaderContainer {
    raw: *mut raw::GPUShader,
    device: Arc<DeviceContainer>,
}

impl Drop for ShaderContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUShader(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct Shader {
    inner: Arc<ShaderContainer>,
}

impl Shader {
    pub fn raw(&self) -> *mut raw::GPUShader {
        return self.inner.raw;
    }
}

pub struct ShaderBuilder<'a> {
    device: &'a Device,
    inner: raw::GPUShaderCreateInfo,
}

impl<'a> ShaderBuilder<'a> {
    pub(super) fn new(device: &'a Device) -> Self {
        return Self {
            device,
            inner: unsafe { core::mem::zeroed() },
        };
    }

    pub fn with_samplers(mut self, value: u32) -> Self {
        self.inner.num_samplers = value;
        return self;
    }

    pub fn with_storage_buffers(mut self, value: u32) -> Self {
        self.inner.num_storage_buffers = value;
        return self;
    }

    pub fn with_storage_textures(mut self, value: u32) -> Self {
        self.inner.num_storage_textures = value;
        return self;
    }

    pub fn with_uniform_buffers(mut self, value: u32) -> Self {
        self.inner.num_uniform_buffers = value;
        return self;
    }

    pub fn with_code(mut self, fmt: ShaderFormat, code: &'a [u8], stage: ShaderStage) -> Self {
        self.inner.format = raw::GPUShaderFormat(fmt.0);
        self.inner.code = code.as_ptr() as *mut u8;
        self.inner.code_size = code.len();
        self.inner.stage = stage.to_raw();
        return self;
    }

    pub fn with_entrypoint(mut self, entrypoint: &'a CStr) -> Self {
        self.inner.entrypoint = entrypoint.as_ptr();
        return self;
    }

    pub fn build(self) -> Result<Shader, Error> {
        let mut inner = self.inner;
        let raw_shader = unsafe { raw::CreateGPUShader(self.device.raw(), &mut inner) };
        if raw_shader.is_null() {
            return Err(get_error());
        }
        return Ok(Shader {
            inner: Arc::new(ShaderContainer {
                raw: raw_shader,
                device: self.device.device_container(),
            }),
        });
    }
}

// ---------------------------------------------------------------------------
// Buffers
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct BufferBinding {
    pub(super) inner: raw::GPUBufferBinding,
}

impl Default for BufferBinding {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl BufferBinding {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_buffer(mut self, buffer: &Buffer) -> Self {
        self.inner.buffer = buffer.raw();
        return self;
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.inner.offset = offset;
        return self;
    }
}

#[repr(C)]
pub struct BufferLocation {
    pub(super) inner: raw::GPUBufferLocation,
}

impl Default for BufferLocation {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl BufferLocation {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_buffer(mut self, buffer: &Buffer) -> Self {
        self.inner.buffer = buffer.raw();
        return self;
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.inner.offset = offset;
        return self;
    }
}

#[repr(C)]
pub struct TransferBufferLocation {
    pub(super) inner: raw::GPUTransferBufferLocation,
}

impl Default for TransferBufferLocation {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl TransferBufferLocation {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_transfer_buffer(mut self, transfer_buffer: &TransferBuffer) -> Self {
        self.inner.transfer_buffer = transfer_buffer.raw();
        return self;
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.inner.offset = offset;
        return self;
    }
}

#[repr(C)]
pub struct BufferRegion {
    pub(super) inner: raw::GPUBufferRegion,
}

impl Default for BufferRegion {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl BufferRegion {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_buffer(mut self, buffer: &Buffer) -> Self {
        self.inner.buffer = buffer.raw();
        return self;
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.inner.offset = offset;
        return self;
    }

    pub fn with_size(mut self, size: u32) -> Self {
        self.inner.size = size;
        return self;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexBufferDescription {
    inner: raw::GPUVertexBufferDescription,
}

impl Default for VertexBufferDescription {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl VertexBufferDescription {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_slot(mut self, value: u32) -> Self {
        self.inner.slot = value;
        return self;
    }

    pub fn with_pitch(mut self, value: u32) -> Self {
        self.inner.pitch = value;
        return self;
    }

    pub fn with_input_rate(mut self, value: VertexInputRate) -> Self {
        self.inner.input_rate = value.to_raw();
        return self;
    }

    pub fn with_instance_step_rate(mut self, value: u32) -> Self {
        self.inner.instance_step_rate = value;
        return self;
    }
}

struct BufferContainer {
    raw: *mut raw::GPUBuffer,
    device: Arc<DeviceContainer>,
}

impl Drop for BufferContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUBuffer(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct Buffer {
    inner: Arc<BufferContainer>,
    len: u32,
}

impl Buffer {
    pub fn raw(&self) -> *mut raw::GPUBuffer {
        return self.inner.raw;
    }

    pub fn len(&self) -> u32 {
        return self.len;
    }

    pub fn is_empty(&self) -> bool {
        return self.len == 0;
    }
}

pub struct BufferBuilder<'a> {
    device: &'a Device,
    inner: raw::GPUBufferCreateInfo,
}

impl<'a> BufferBuilder<'a> {
    pub(super) fn new(device: &'a Device) -> Self {
        return Self {
            device,
            inner: unsafe { core::mem::zeroed() },
        };
    }

    pub fn with_usage(mut self, value: BufferUsageFlags) -> Self {
        self.inner.usage = value.0;
        return self;
    }

    pub fn with_size(mut self, value: u32) -> Self {
        self.inner.size = value;
        return self;
    }

    pub fn build(self) -> Result<Buffer, Error> {
        let mut inner = self.inner;
        let raw_buffer = unsafe { raw::CreateGPUBuffer(self.device.raw(), &mut inner) };
        if raw_buffer.is_null() {
            return Err(get_error());
        }
        return Ok(Buffer {
            len: inner.size,
            inner: Arc::new(BufferContainer {
                raw: raw_buffer,
                device: self.device.device_container(),
            }),
        });
    }
}

pub struct BufferMemMap<'a, T> {
    device: &'a Device,
    transfer_buffer: &'a TransferBuffer,
    mem: *mut T,
}

impl<'a, T> BufferMemMap<'a, T>
where
    T: Copy,
{
    pub fn mem(&self) -> &[T] {
        let element_size = core::mem::size_of::<T>();
        if element_size == 0 {
            return &[];
        }
        let count = self.transfer_buffer.len() as usize / element_size;
        return unsafe { core::slice::from_raw_parts(self.mem, count) };
    }

    pub fn mem_mut(&mut self) -> &mut [T] {
        let element_size = core::mem::size_of::<T>();
        if element_size == 0 {
            return &mut [];
        }
        let count = self.transfer_buffer.len() as usize / element_size;
        return unsafe { core::slice::from_raw_parts_mut(self.mem, count) };
    }

    pub fn unmap(self) {
        unsafe {
            raw::UnmapGPUTransferBuffer(self.device.raw(), self.transfer_buffer.raw());
        }
        return;
    }
}

struct TransferBufferContainer {
    raw: *mut raw::GPUTransferBuffer,
    device: Arc<DeviceContainer>,
}

impl Drop for TransferBufferContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUTransferBuffer(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct TransferBuffer {
    inner: Arc<TransferBufferContainer>,
    len: u32,
}

impl TransferBuffer {
    pub fn raw(&self) -> *mut raw::GPUTransferBuffer {
        return self.inner.raw;
    }

    pub fn map<'a, T: Copy>(&'a self, device: &'a Device, cycle: bool) -> BufferMemMap<'a, T> {
        let mapped = unsafe { raw::MapGPUTransferBuffer(device.raw(), self.raw(), cycle) };
        return BufferMemMap {
            device,
            transfer_buffer: self,
            mem: mapped as *mut T,
        };
    }

    pub fn len(&self) -> u32 {
        return self.len;
    }

    pub fn is_empty(&self) -> bool {
        return self.len == 0;
    }
}

pub struct TransferBufferBuilder<'a> {
    device: &'a Device,
    inner: raw::GPUTransferBufferCreateInfo,
}

impl<'a> TransferBufferBuilder<'a> {
    pub(super) fn new(device: &'a Device) -> Self {
        return Self {
            device,
            inner: unsafe { core::mem::zeroed() },
        };
    }

    pub fn with_usage(mut self, value: TransferBufferUsage) -> Self {
        self.inner.usage = value;
        return self;
    }

    pub fn with_size(mut self, value: u32) -> Self {
        self.inner.size = value;
        return self;
    }

    pub fn build(self) -> Result<TransferBuffer, Error> {
        let mut inner = self.inner;
        let raw_buffer = unsafe { raw::CreateGPUTransferBuffer(self.device.raw(), &mut inner) };
        if raw_buffer.is_null() {
            return Err(get_error());
        }
        return Ok(TransferBuffer {
            len: inner.size,
            inner: Arc::new(TransferBufferContainer {
                raw: raw_buffer,
                device: self.device.device_container(),
            }),
        });
    }
}

// ---------------------------------------------------------------------------
// Textures and samplers
// ---------------------------------------------------------------------------

pub struct TextureTransferInfo {
    pub(super) inner: raw::GPUTextureTransferInfo,
}

impl Default for TextureTransferInfo {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl TextureTransferInfo {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_transfer_buffer(mut self, buffer: &TransferBuffer) -> Self {
        self.inner.transfer_buffer = buffer.raw();
        return self;
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.inner.offset = offset;
        return self;
    }

    pub fn with_pixels_per_row(mut self, value: u32) -> Self {
        self.inner.pixels_per_row = value;
        return self;
    }

    pub fn with_rows_per_layer(mut self, value: u32) -> Self {
        self.inner.rows_per_layer = value;
        return self;
    }
}

impl Default for TextureRegion<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            texture: None,
            _phantom: PhantomData,
        };
    }
}

#[derive(Clone, Copy)]
struct TextureBounds {
    width: u32,
    height: u32,
    layer_count_or_depth: u32,
    num_levels: u32,
    is_3d: bool,
}

fn mip_extent(size: u32, mip_level: u32) -> u32 {
    if mip_level >= 32 {
        return 1;
    }
    let value = size >> mip_level;
    if value == 0 {
        return 1;
    }
    return value;
}

fn range_fits(offset: u32, len: u32, size: u32) -> bool {
    let end = match offset.checked_add(len) {
        Some(value) => value,
        None => return false,
    };
    return end <= size;
}

#[repr(C)]
pub struct TextureRegion<'a> {
    pub(super) inner: raw::GPUTextureRegion,
    texture: Option<TextureBounds>,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> TextureRegion<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        self.texture = Some(TextureBounds {
            width: texture.width,
            height: texture.height,
            layer_count_or_depth: texture.layer_count_or_depth,
            num_levels: texture.num_levels,
            is_3d: texture.is_3d,
        });
        return self;
    }

    #[track_caller]
    pub(super) fn assert_in_bounds(&self) {
        let bounds = match self.texture {
            Some(value) => value,
            None => panic!("TextureRegion has no texture"),
        };
        let region = &self.inner;
        assert!(
            region.mip_level < bounds.num_levels,
            "mip level {} out of range for a texture with {} levels",
            region.mip_level,
            bounds.num_levels
        );
        let width = mip_extent(bounds.width, region.mip_level);
        let height = mip_extent(bounds.height, region.mip_level);
        assert!(
            range_fits(region.x, region.w, width) && range_fits(region.y, region.h, height),
            "region {}x{} at ({}, {}) doesn't fit in mip level {} ({}x{})",
            region.w,
            region.h,
            region.x,
            region.y,
            region.mip_level,
            width,
            height
        );
        if bounds.is_3d {
            let depth = mip_extent(bounds.layer_count_or_depth, region.mip_level);
            assert!(
                range_fits(region.z, region.d, depth),
                "depth range {}..{} doesn't fit in mip level {} (depth {})",
                region.z,
                region.z.saturating_add(region.d),
                region.mip_level,
                depth
            );
        } else {
            assert!(
                region.layer < bounds.layer_count_or_depth,
                "layer {} out of range for a texture with {} layers",
                region.layer,
                bounds.layer_count_or_depth
            );
        }
        return;
    }

    pub fn with_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.mip_level = mip_level;
        return self;
    }

    pub fn with_layer(mut self, layer: u32) -> Self {
        self.inner.layer = layer;
        return self;
    }

    pub fn with_x(mut self, x: u32) -> Self {
        self.inner.x = x;
        return self;
    }

    pub fn with_y(mut self, y: u32) -> Self {
        self.inner.y = y;
        return self;
    }

    pub fn with_z(mut self, z: u32) -> Self {
        self.inner.z = z;
        return self;
    }

    pub fn with_width(mut self, width: u32) -> Self {
        self.inner.w = width;
        return self;
    }

    pub fn with_height(mut self, height: u32) -> Self {
        self.inner.h = height;
        return self;
    }

    pub fn with_depth(mut self, depth: u32) -> Self {
        self.inner.d = depth;
        return self;
    }
}

#[repr(C)]
pub struct TextureLocation {
    pub(super) inner: raw::GPUTextureLocation,
}

impl Default for TextureLocation {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl TextureLocation {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        return self;
    }

    pub fn with_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.mip_level = mip_level;
        return self;
    }

    pub fn with_layer(mut self, layer: u32) -> Self {
        self.inner.layer = layer;
        return self;
    }

    pub fn with_x(mut self, x: u32) -> Self {
        self.inner.x = x;
        return self;
    }

    pub fn with_y(mut self, y: u32) -> Self {
        self.inner.y = y;
        return self;
    }

    pub fn with_z(mut self, z: u32) -> Self {
        self.inner.z = z;
        return self;
    }
}

pub struct SamplerCreateInfo {
    pub(super) inner: raw::GPUSamplerCreateInfo,
}

impl Default for SamplerCreateInfo {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl SamplerCreateInfo {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_min_filter(mut self, filter: Filter) -> Self {
        self.inner.min_filter = filter.to_raw();
        return self;
    }

    pub fn with_mag_filter(mut self, filter: Filter) -> Self {
        self.inner.mag_filter = filter.to_raw();
        return self;
    }

    pub fn with_mipmap_mode(mut self, mode: SamplerMipmapMode) -> Self {
        self.inner.mipmap_mode = mode.to_raw();
        return self;
    }

    pub fn with_address_mode_u(mut self, mode: SamplerAddressMode) -> Self {
        self.inner.address_mode_u = mode.to_raw();
        return self;
    }

    pub fn with_address_mode_v(mut self, mode: SamplerAddressMode) -> Self {
        self.inner.address_mode_v = mode.to_raw();
        return self;
    }

    pub fn with_address_mode_w(mut self, mode: SamplerAddressMode) -> Self {
        self.inner.address_mode_w = mode.to_raw();
        return self;
    }

    pub fn with_mip_lod_bias(mut self, value: f32) -> Self {
        self.inner.mip_lod_bias = value;
        return self;
    }

    pub fn with_max_anisotropy(mut self, value: f32) -> Self {
        self.inner.max_anisotropy = value;
        return self;
    }

    pub fn with_compare_op(mut self, value: CompareOp) -> Self {
        self.inner.compare_op = value.to_raw();
        return self;
    }

    pub fn with_min_lod(mut self, value: f32) -> Self {
        self.inner.min_lod = value;
        return self;
    }

    pub fn with_max_lod(mut self, value: f32) -> Self {
        self.inner.max_lod = value;
        return self;
    }

    pub fn with_enable_anisotropy(mut self, enable: bool) -> Self {
        self.inner.enable_anisotropy = enable;
        return self;
    }

    pub fn with_enable_compare(mut self, enable: bool) -> Self {
        self.inner.enable_compare = enable;
        return self;
    }
}

struct SamplerContainer {
    raw: *mut raw::GPUSampler,
    device: Arc<DeviceContainer>,
}

impl Drop for SamplerContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUSampler(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct Sampler {
    inner: Arc<SamplerContainer>,
}

impl Sampler {
    pub(super) fn new(device: &Device, raw_sampler: *mut raw::GPUSampler) -> Self {
        return Self {
            inner: Arc::new(SamplerContainer {
                raw: raw_sampler,
                device: device.device_container(),
            }),
        };
    }

    pub fn raw(&self) -> *mut raw::GPUSampler {
        return self.inner.raw;
    }
}

#[repr(C)]
pub struct TextureSamplerBinding<'a> {
    pub(super) inner: raw::GPUTextureSamplerBinding,
    _phantom: PhantomData<&'a ()>,
}

impl Default for TextureSamplerBinding<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _phantom: PhantomData,
        };
    }
}

impl<'a> TextureSamplerBinding<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        return self;
    }

    pub fn with_sampler(mut self, sampler: &'a Sampler) -> Self {
        self.inner.sampler = sampler.raw();
        return self;
    }
}

enum TextureContainer {
    UserManaged {
        raw: *mut raw::GPUTexture,
        device: Arc<DeviceContainer>,
    },
    SdlManaged {
        raw: *mut raw::GPUTexture,
    },
}

impl TextureContainer {
    fn raw(&self) -> *mut raw::GPUTexture {
        return match self {
            Self::UserManaged { raw, .. } => *raw,
            Self::SdlManaged { raw } => *raw,
        };
    }
}

impl Drop for TextureContainer {
    fn drop(&mut self) {
        match self {
            Self::UserManaged { raw, device } => unsafe {
                raw::ReleaseGPUTexture(device.raw(), *raw);
            },
            Self::SdlManaged { .. } => {}
        }
        return;
    }
}

#[derive(Clone)]
pub struct Texture<'a> {
    inner: Arc<TextureContainer>,
    width: u32,
    height: u32,
    layer_count_or_depth: u32,
    num_levels: u32,
    is_3d: bool,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> Texture<'a> {
    pub(super) fn new(
        device: &Device,
        raw_texture: *mut raw::GPUTexture,
        info: &raw::GPUTextureCreateInfo,
    ) -> Texture<'a> {
        return Texture {
            inner: Arc::new(TextureContainer::UserManaged {
                raw: raw_texture,
                device: device.device_container(),
            }),
            width: info.width,
            height: info.height,
            layer_count_or_depth: info.layer_count_or_depth,
            num_levels: info.num_levels,
            is_3d: info.r#type == raw::GPUTextureType::D3,
            _phantom: PhantomData,
        };
    }

    pub(super) fn new_sdl_managed(
        raw_texture: *mut raw::GPUTexture,
        width: u32,
        height: u32,
    ) -> Texture<'a> {
        return Texture {
            inner: Arc::new(TextureContainer::SdlManaged { raw: raw_texture }),
            width,
            height,
            layer_count_or_depth: 1,
            num_levels: 1,
            is_3d: false,
            _phantom: PhantomData,
        };
    }

    pub fn raw(&self) -> *mut raw::GPUTexture {
        return self.inner.raw();
    }

    pub fn width(&self) -> u32 {
        return self.width;
    }

    pub fn height(&self) -> u32 {
        return self.height;
    }

    pub fn layer_count_or_depth(&self) -> u32 {
        return self.layer_count_or_depth;
    }

    pub fn num_levels(&self) -> u32 {
        return self.num_levels;
    }
}

pub struct TextureCreateInfo {
    pub(super) inner: raw::GPUTextureCreateInfo,
}

impl Default for TextureCreateInfo {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl TextureCreateInfo {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_type(mut self, value: TextureType) -> Self {
        self.inner.r#type = value.to_raw();
        return self;
    }

    pub fn with_format(mut self, format: TextureFormat) -> Self {
        self.inner.format = format.to_raw();
        return self;
    }

    pub fn with_usage(mut self, value: TextureUsage) -> Self {
        self.inner.usage = value.0;
        return self;
    }

    pub fn with_width(mut self, value: u32) -> Self {
        self.inner.width = value;
        return self;
    }

    pub fn with_height(mut self, value: u32) -> Self {
        self.inner.height = value;
        return self;
    }

    pub fn with_layer_count_or_depth(mut self, value: u32) -> Self {
        self.inner.layer_count_or_depth = value;
        return self;
    }

    pub fn with_num_levels(mut self, value: u32) -> Self {
        self.inner.num_levels = value;
        return self;
    }

    pub fn with_sample_count(mut self, value: SampleCount) -> Self {
        self.inner.sample_count = value.to_raw();
        return self;
    }
}

// ---------------------------------------------------------------------------
// Graphics pipelines
// ---------------------------------------------------------------------------

pub struct GraphicsPipelineTargetInfo<'a> {
    pub(super) inner: raw::GPUGraphicsPipelineTargetInfo,
    _marker: PhantomData<&'a ()>,
}

impl Default for GraphicsPipelineTargetInfo<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _marker: PhantomData,
        };
    }
}

impl<'a> GraphicsPipelineTargetInfo<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_color_target_descriptions(mut self, value: &'a [ColorTargetDescription]) -> Self {
        self.inner.color_target_descriptions =
            value.as_ptr() as *mut raw::GPUColorTargetDescription;
        self.inner.num_color_targets = value.len() as u32;
        return self;
    }

    pub fn with_depth_stencil_format(mut self, value: TextureFormat) -> Self {
        self.inner.depth_stencil_format = value.to_raw();
        return self;
    }

    pub fn with_has_depth_stencil_target(mut self, value: bool) -> Self {
        self.inner.has_depth_stencil_target = value;
        return self;
    }
}

pub struct GraphicsPipelineBuilder<'a> {
    device: &'a Device,
    inner: raw::GPUGraphicsPipelineCreateInfo,
}

impl<'a> GraphicsPipelineBuilder<'a> {
    pub(super) fn new(device: &'a Device) -> Self {
        return Self {
            device,
            inner: unsafe { core::mem::zeroed() },
        };
    }

    pub fn with_fragment_shader(mut self, value: &'a Shader) -> Self {
        self.inner.fragment_shader = value.raw();
        return self;
    }

    pub fn with_vertex_shader(mut self, value: &'a Shader) -> Self {
        self.inner.vertex_shader = value.raw();
        return self;
    }

    pub fn with_primitive_type(mut self, value: PrimitiveType) -> Self {
        self.inner.primitive_type = value.to_raw();
        return self;
    }

    pub fn with_fill_mode(mut self, value: FillMode) -> Self {
        self.inner.rasterizer_state.fill_mode = value.to_raw();
        return self;
    }

    pub fn with_rasterizer_state(mut self, value: RasterizerState) -> Self {
        self.inner.rasterizer_state = value.inner;
        return self;
    }

    pub fn with_depth_stencil_state(mut self, value: DepthStencilState) -> Self {
        self.inner.depth_stencil_state = value.inner;
        return self;
    }

    pub fn with_multisample_state(mut self, value: MultisampleState) -> Self {
        self.inner.multisample_state = value.inner;
        return self;
    }

    pub fn with_vertex_input_state<'v>(
        self,
        value: VertexInputState<'v>,
    ) -> GraphicsPipelineBuilder<'v>
    where
        'a: 'v,
    {
        let mut inner = self.inner;
        inner.vertex_input_state = value.inner;
        return GraphicsPipelineBuilder {
            device: self.device,
            inner,
        };
    }

    pub fn with_target_info<'t>(
        self,
        value: GraphicsPipelineTargetInfo<'t>,
    ) -> GraphicsPipelineBuilder<'t>
    where
        'a: 't,
    {
        let mut inner = self.inner;
        inner.target_info = value.inner;
        return GraphicsPipelineBuilder {
            device: self.device,
            inner,
        };
    }

    pub fn build(self) -> Result<GraphicsPipeline, Error> {
        let mut inner = self.inner;
        let raw_pipeline = unsafe { raw::CreateGPUGraphicsPipeline(self.device.raw(), &mut inner) };
        if raw_pipeline.is_null() {
            return Err(get_error());
        }
        return Ok(GraphicsPipeline {
            inner: Arc::new(GraphicsPipelineContainer {
                raw: raw_pipeline,
                device: self.device.device_container(),
            }),
        });
    }
}

struct GraphicsPipelineContainer {
    raw: *mut raw::GPUGraphicsPipeline,
    device: Arc<DeviceContainer>,
}

impl Drop for GraphicsPipelineContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUGraphicsPipeline(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct GraphicsPipeline {
    inner: Arc<GraphicsPipelineContainer>,
}

impl GraphicsPipeline {
    pub fn raw(&self) -> *mut raw::GPUGraphicsPipeline {
        return self.inner.raw;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexAttribute {
    inner: raw::GPUVertexAttribute,
}

impl Default for VertexAttribute {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl VertexAttribute {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_location(mut self, value: u32) -> Self {
        self.inner.location = value;
        return self;
    }

    pub fn with_buffer_slot(mut self, value: u32) -> Self {
        self.inner.buffer_slot = value;
        return self;
    }

    pub fn with_format(mut self, value: VertexElementFormat) -> Self {
        self.inner.format = value.to_raw();
        return self;
    }

    pub fn with_offset(mut self, value: u32) -> Self {
        self.inner.offset = value;
        return self;
    }
}

#[repr(C)]
pub struct VertexInputState<'a> {
    pub(super) inner: raw::GPUVertexInputState,
    _marker: PhantomData<&'a ()>,
}

impl Default for VertexInputState<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _marker: PhantomData,
        };
    }
}

impl<'a> VertexInputState<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_vertex_buffer_descriptions(mut self, value: &'a [VertexBufferDescription]) -> Self {
        self.inner.vertex_buffer_descriptions =
            value.as_ptr() as *mut raw::GPUVertexBufferDescription;
        self.inner.num_vertex_buffers = value.len() as u32;
        return self;
    }

    pub fn with_vertex_attributes(mut self, value: &'a [VertexAttribute]) -> Self {
        self.inner.vertex_attributes = value.as_ptr() as *mut raw::GPUVertexAttribute;
        self.inner.num_vertex_attributes = value.len() as u32;
        return self;
    }
}

pub struct ColorTargetBlendState {
    pub(super) inner: raw::GPUColorTargetBlendState,
}

impl Default for ColorTargetBlendState {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl ColorTargetBlendState {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_src_color_blendfactor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.src_color_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_dst_color_blendfactor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.dst_color_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_color_blend_op(mut self, blend_op: BlendOp) -> Self {
        self.inner.color_blend_op = blend_op.to_raw();
        return self;
    }

    pub fn with_src_alpha_blendfactor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.src_alpha_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_dst_alpha_blendfactor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.dst_alpha_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_alpha_blend_op(mut self, blend_op: BlendOp) -> Self {
        self.inner.alpha_blend_op = blend_op.to_raw();
        return self;
    }

    pub fn with_color_write_mask(mut self, flags: ColorComponentFlags) -> Self {
        self.inner.color_write_mask = flags.0;
        return self;
    }

    pub fn with_enable_blend(mut self, enable: bool) -> Self {
        self.inner.enable_blend = enable;
        return self;
    }

    pub fn with_enable_color_write_mask(mut self, enable: bool) -> Self {
        self.inner.enable_color_write_mask = enable;
        return self;
    }

    pub fn with_src_color_blend_factor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.src_color_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_dst_color_blend_factor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.dst_color_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_src_alpha_blend_factor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.src_alpha_blendfactor = blend_factor.to_raw();
        return self;
    }

    pub fn with_dst_alpha_blend_factor(mut self, blend_factor: BlendFactor) -> Self {
        self.inner.dst_alpha_blendfactor = blend_factor.to_raw();
        return self;
    }
}

#[repr(C)]
pub struct ColorTargetDescription {
    pub(super) inner: raw::GPUColorTargetDescription,
}

impl Default for ColorTargetDescription {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl ColorTargetDescription {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_format(mut self, value: TextureFormat) -> Self {
        self.inner.format = value.to_raw();
        return self;
    }

    pub fn with_blend_state(mut self, value: ColorTargetBlendState) -> Self {
        self.inner.blend_state = value.inner;
        return self;
    }
}

pub struct RasterizerState {
    pub(super) inner: raw::GPURasterizerState,
}

impl Default for RasterizerState {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl RasterizerState {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_fill_mode(mut self, fill_mode: FillMode) -> Self {
        self.inner.fill_mode = fill_mode.to_raw();
        return self;
    }

    pub fn with_cull_mode(mut self, cull_mode: CullMode) -> Self {
        self.inner.cull_mode = cull_mode.to_raw();
        return self;
    }

    pub fn with_front_face(mut self, front_face: FrontFace) -> Self {
        self.inner.front_face = front_face.to_raw();
        return self;
    }

    pub fn with_depth_bias_constant_factor(mut self, value: f32) -> Self {
        self.inner.depth_bias_constant_factor = value;
        return self;
    }

    pub fn with_depth_bias_clamp(mut self, value: f32) -> Self {
        self.inner.depth_bias_clamp = value;
        return self;
    }

    pub fn with_depth_slope_factor(mut self, value: f32) -> Self {
        self.inner.depth_bias_slope_factor = value;
        return self;
    }

    pub fn with_depth_bias_slope_factor(mut self, value: f32) -> Self {
        self.inner.depth_bias_slope_factor = value;
        return self;
    }

    pub fn with_enable_depth_bias(mut self, value: bool) -> Self {
        self.inner.enable_depth_bias = value;
        return self;
    }

    pub fn with_enable_depth_clip(mut self, value: bool) -> Self {
        self.inner.enable_depth_clip = value;
        return self;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultisampleState {
    pub(super) inner: raw::GPUMultisampleState,
}

impl Default for MultisampleState {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl MultisampleState {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_sample_count(mut self, value: SampleCount) -> Self {
        self.inner.sample_count = value.to_raw();
        return self;
    }

    pub fn with_enable_alpha_to_coverage(mut self, value: bool) -> Self {
        self.inner.enable_alpha_to_coverage = value;
        return self;
    }
}

pub struct StencilOpState {
    pub(super) inner: raw::GPUStencilOpState,
}

impl Default for StencilOpState {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl StencilOpState {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_fail_op(mut self, value: StencilOp) -> Self {
        self.inner.fail_op = value.to_raw();
        return self;
    }

    pub fn with_pass_op(mut self, value: StencilOp) -> Self {
        self.inner.pass_op = value.to_raw();
        return self;
    }

    pub fn with_depth_fail_op(mut self, value: StencilOp) -> Self {
        self.inner.depth_fail_op = value.to_raw();
        return self;
    }

    pub fn with_compare_op(mut self, value: CompareOp) -> Self {
        self.inner.compare_op = value.to_raw();
        return self;
    }

    pub fn compare_op(mut self, value: CompareOp) -> Self {
        self.inner.compare_op = value.to_raw();
        return self;
    }
}

pub struct DepthStencilState {
    pub(super) inner: raw::GPUDepthStencilState,
}

impl Default for DepthStencilState {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl DepthStencilState {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_compare_op(mut self, value: CompareOp) -> Self {
        self.inner.compare_op = value.to_raw();
        return self;
    }

    pub fn with_back_stencil_state(mut self, value: StencilOpState) -> Self {
        self.inner.back_stencil_state = value.inner;
        return self;
    }

    pub fn with_front_stencil_state(mut self, value: StencilOpState) -> Self {
        self.inner.front_stencil_state = value.inner;
        return self;
    }

    pub fn with_compare_mask(mut self, value: u8) -> Self {
        self.inner.compare_mask = value;
        return self;
    }

    pub fn with_write_mask(mut self, value: u8) -> Self {
        self.inner.write_mask = value;
        return self;
    }

    pub fn with_enable_depth_test(mut self, value: bool) -> Self {
        self.inner.enable_depth_test = value;
        return self;
    }

    pub fn with_enable_depth_write(mut self, value: bool) -> Self {
        self.inner.enable_depth_write = value;
        return self;
    }

    pub fn with_enable_stencil_test(mut self, value: bool) -> Self {
        self.inner.enable_stencil_test = value;
        return self;
    }
}

#[repr(C)]
pub struct StorageBufferReadWriteBinding {
    pub(super) inner: raw::GPUStorageBufferReadWriteBinding,
}

impl Default for StorageBufferReadWriteBinding {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
        };
    }
}

impl StorageBufferReadWriteBinding {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_buffer(mut self, buffer: &Buffer) -> Self {
        self.inner.buffer = buffer.raw();
        return self;
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        return self;
    }
}

pub struct StorageTextureReadWriteBinding<'a> {
    pub(super) inner: raw::GPUStorageTextureReadWriteBinding,
    _marker: PhantomData<&'a ()>,
}

impl Default for StorageTextureReadWriteBinding<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _marker: PhantomData,
        };
    }
}

impl<'a> StorageTextureReadWriteBinding<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        return self;
    }

    pub fn with_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.mip_level = mip_level;
        return self;
    }

    pub fn with_layer(mut self, layer: u32) -> Self {
        self.inner.layer = layer;
        return self;
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        return self;
    }
}

// ---------------------------------------------------------------------------
// Compute pipelines
// ---------------------------------------------------------------------------

pub struct ComputePipelineBuilder<'a> {
    device: &'a Device,
    inner: raw::GPUComputePipelineCreateInfo,
}

impl<'a> ComputePipelineBuilder<'a> {
    pub(super) fn new(device: &'a Device) -> Self {
        return Self {
            device,
            inner: unsafe { core::mem::zeroed() },
        };
    }

    pub fn with_code(mut self, fmt: ShaderFormat, code: &'a [u8]) -> Self {
        self.inner.format = raw::GPUShaderFormat(fmt.0);
        self.inner.code = code.as_ptr() as *mut u8;
        self.inner.code_size = code.len();
        return self;
    }

    pub fn with_entrypoint(mut self, entrypoint: &'a CStr) -> Self {
        self.inner.entrypoint = entrypoint.as_ptr();
        return self;
    }

    pub fn with_readonly_storage_textures(mut self, value: u32) -> Self {
        self.inner.num_readonly_storage_textures = value;
        return self;
    }

    pub fn with_readonly_storage_buffers(mut self, value: u32) -> Self {
        self.inner.num_readonly_storage_buffers = value;
        return self;
    }

    pub fn with_readwrite_storage_textures(mut self, value: u32) -> Self {
        self.inner.num_readwrite_storage_textures = value;
        return self;
    }

    pub fn with_readwrite_storage_buffers(mut self, value: u32) -> Self {
        self.inner.num_readwrite_storage_buffers = value;
        return self;
    }

    pub fn with_uniform_buffers(mut self, value: u32) -> Self {
        self.inner.num_uniform_buffers = value;
        return self;
    }

    pub fn with_samplers(mut self, value: u32) -> Self {
        self.inner.num_samplers = value;
        return self;
    }

    pub fn with_thread_count(mut self, x: u32, y: u32, z: u32) -> Self {
        self.inner.threadcount_x = x;
        self.inner.threadcount_y = y;
        self.inner.threadcount_z = z;
        return self;
    }

    pub fn build(self) -> Result<ComputePipeline, Error> {
        let mut inner = self.inner;
        let raw_pipeline = unsafe { raw::CreateGPUComputePipeline(self.device.raw(), &mut inner) };
        if raw_pipeline.is_null() {
            return Err(get_error());
        }
        return Ok(ComputePipeline {
            inner: Arc::new(ComputePipelineContainer {
                raw: raw_pipeline,
                device: self.device.device_container(),
            }),
        });
    }
}

struct ComputePipelineContainer {
    raw: *mut raw::GPUComputePipeline,
    device: Arc<DeviceContainer>,
}

impl Drop for ComputePipelineContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUComputePipeline(self.device.raw(), self.raw);
        }
        return;
    }
}

#[derive(Clone)]
pub struct ComputePipeline {
    inner: Arc<ComputePipelineContainer>,
}

impl ComputePipeline {
    pub fn raw(&self) -> *mut raw::GPUComputePipeline {
        return self.inner.raw;
    }
}

// ---------------------------------------------------------------------------
// Passes and command buffers
// ---------------------------------------------------------------------------

fn to_fcolor(value: Color) -> crate::sdl3_pixels::FColor {
    return crate::sdl3_pixels::FColor {
        r: value.r as f32 / 255.0,
        g: value.g as f32 / 255.0,
        b: value.b as f32 / 255.0,
        a: value.a as f32 / 255.0,
    };
}

struct FenceContainer {
    raw: *mut raw::GPUFence,
    device: Arc<DeviceContainer>,
}

impl Drop for FenceContainer {
    fn drop(&mut self) {
        unsafe {
            raw::ReleaseGPUFence(self.device.raw(), self.raw);
        }
        return;
    }
}

pub struct Fence {
    inner: Arc<FenceContainer>,
}

impl Fence {
    pub(super) fn new(device: &Device, raw_fence: *mut raw::GPUFence) -> Self {
        return Self {
            inner: Arc::new(FenceContainer {
                raw: raw_fence,
                device: device.device_container(),
            }),
        };
    }

    pub fn raw(&self) -> *mut raw::GPUFence {
        return self.inner.raw;
    }

    pub fn query(&self, device: &Device) -> bool {
        return unsafe { raw::QueryGPUFence(device.raw(), self.inner.raw) };
    }
}

pub struct CommandBuffer {
    inner: *mut raw::GPUCommandBuffer,
    _device: Device,
}

impl CommandBuffer {
    pub(super) fn new(inner: *mut raw::GPUCommandBuffer, device: Device) -> Self {
        return Self {
            inner,
            _device: device,
        };
    }

    pub fn raw(&self) -> *mut raw::GPUCommandBuffer {
        return self.inner;
    }

    pub fn push_vertex_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            raw::PushGPUVertexUniformData(
                self.raw(),
                slot_index,
                data as *const T as *mut c_void,
                core::mem::size_of::<T>() as u32,
            );
        }
        return;
    }

    pub fn push_fragment_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            raw::PushGPUFragmentUniformData(
                self.raw(),
                slot_index,
                data as *const T as *mut c_void,
                core::mem::size_of::<T>() as u32,
            );
        }
        return;
    }

    pub fn push_compute_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            raw::PushGPUComputeUniformData(
                self.raw(),
                slot_index,
                data as *const T as *mut c_void,
                core::mem::size_of::<T>() as u32,
            );
        }
        return;
    }

    pub fn wait_and_acquire_swapchain_texture<'a>(
        &'a self,
        window: &Window,
    ) -> Result<Option<Texture<'a>>, Error> {
        let mut swapchain: *mut raw::GPUTexture = core::ptr::null_mut();
        let mut width = 0u32;
        let mut height = 0u32;
        let success = unsafe {
            raw::WaitAndAcquireGPUSwapchainTexture(
                self.raw(),
                window.raw(),
                &mut swapchain,
                &mut width,
                &mut height,
            )
        };
        if !success {
            return Err(get_error());
        }
        if swapchain.is_null() {
            return Ok(None);
        }
        return Ok(Some(Texture::new_sdl_managed(swapchain, width, height)));
    }

    pub fn acquire_swapchain_texture<'a>(
        &'a self,
        window: &Window,
    ) -> Result<Option<Texture<'a>>, Error> {
        let mut swapchain: *mut raw::GPUTexture = core::ptr::null_mut();
        let mut width = 0u32;
        let mut height = 0u32;
        let success = unsafe {
            raw::AcquireGPUSwapchainTexture(
                self.raw(),
                window.raw(),
                &mut swapchain,
                &mut width,
                &mut height,
            )
        };
        if !success {
            return Err(get_error());
        }
        if swapchain.is_null() {
            return Ok(None);
        }
        return Ok(Some(Texture::new_sdl_managed(swapchain, width, height)));
    }

    pub fn blit_texture(&self, blit_info: BlitInfo) {
        let mut info = blit_info;
        unsafe {
            raw::BlitGPUTexture(self.raw(), &mut info.inner);
        }
        return;
    }

    pub fn generate_mipmaps_for_texture(&self, texture: &Texture<'_>) {
        unsafe {
            raw::GenerateMipmapsForGPUTexture(self.raw(), texture.raw());
        }
        return;
    }

    pub fn submit(mut self) -> Result<(), Error> {
        let raw_command_buffer = self.inner;
        self.inner = core::ptr::null_mut();
        let ok = unsafe { raw::SubmitGPUCommandBuffer(raw_command_buffer) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    pub fn submit_and_acquire_fence(mut self, device: &Device) -> Result<Fence, Error> {
        let raw_command_buffer = self.inner;
        self.inner = core::ptr::null_mut();
        let fence = unsafe { raw::SubmitGPUCommandBufferAndAcquireFence(raw_command_buffer) };
        if fence.is_null() {
            return Err(get_error());
        }
        return Ok(Fence::new(device, fence));
    }

    pub fn cancel(mut self) {
        let raw_command_buffer = self.inner;
        self.inner = core::ptr::null_mut();
        if !raw_command_buffer.is_null() {
            unsafe {
                raw::CancelGPUCommandBuffer(raw_command_buffer);
            }
        }
        return;
    }
}

impl Drop for CommandBuffer {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe {
                raw::CancelGPUCommandBuffer(self.inner);
            }
        }
        return;
    }
}

#[repr(C)]
pub struct DepthStencilTargetInfo<'a> {
    pub(super) inner: raw::GPUDepthStencilTargetInfo,
    _phantom: PhantomData<&'a ()>,
}

impl Default for DepthStencilTargetInfo<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _phantom: PhantomData,
        };
    }
}

impl<'a> DepthStencilTargetInfo<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        return self;
    }

    pub fn with_clear_depth(mut self, clear_depth: f32) -> Self {
        self.inner.clear_depth = clear_depth;
        return self;
    }

    pub fn with_load_op(mut self, value: LoadOp) -> Self {
        self.inner.load_op = value;
        return self;
    }

    pub fn with_store_op(mut self, value: StoreOp) -> Self {
        self.inner.store_op = value;
        return self;
    }

    pub fn with_stencil_load_op(mut self, value: LoadOp) -> Self {
        self.inner.stencil_load_op = value;
        return self;
    }

    pub fn with_stencil_store_op(mut self, value: StoreOp) -> Self {
        self.inner.stencil_store_op = value;
        return self;
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        return self;
    }

    pub fn with_clear_stencil(mut self, clear_stencil: u8) -> Self {
        self.inner.clear_stencil = clear_stencil;
        return self;
    }

    pub fn with_mip_level(mut self, mip_level: u8) -> Self {
        self.inner.mip_level = mip_level;
        return self;
    }

    pub fn with_layer(mut self, layer: u8) -> Self {
        self.inner.layer = layer;
        return self;
    }
}

#[repr(C)]
pub struct ColorTargetInfo<'a> {
    pub(super) inner: raw::GPUColorTargetInfo,
    _phantom: PhantomData<&'a ()>,
}

impl Default for ColorTargetInfo<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _phantom: PhantomData,
        };
    }
}

impl<'a> ColorTargetInfo<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        return self;
    }

    pub fn with_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.mip_level = mip_level;
        return self;
    }

    pub fn with_layer_or_depth_plane(mut self, layer_or_depth_plane: u32) -> Self {
        self.inner.layer_or_depth_plane = layer_or_depth_plane;
        return self;
    }

    pub fn with_load_op(mut self, value: LoadOp) -> Self {
        self.inner.load_op = value;
        return self;
    }

    pub fn with_store_op(mut self, value: StoreOp) -> Self {
        self.inner.store_op = value;
        return self;
    }

    pub fn with_clear_color(mut self, value: Color) -> Self {
        self.inner.clear_color = to_fcolor(value);
        return self;
    }

    pub fn with_resolve_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.resolve_texture = texture.raw();
        return self;
    }

    pub fn with_resolve_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.resolve_mip_level = mip_level;
        return self;
    }

    pub fn with_resolve_layer(mut self, layer: u32) -> Self {
        self.inner.resolve_layer = layer;
        return self;
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        return self;
    }

    pub fn with_cycle_resolve_texture(mut self, cycle: bool) -> Self {
        self.inner.cycle_resolve_texture = cycle;
        return self;
    }
}

#[repr(C)]
pub struct BlitInfo<'a> {
    pub(super) inner: raw::GPUBlitInfo,
    _phantom: PhantomData<&'a ()>,
}

impl Default for BlitInfo<'_> {
    fn default() -> Self {
        return Self {
            inner: unsafe { core::mem::zeroed() },
            _phantom: PhantomData,
        };
    }
}

impl<'a> BlitInfo<'a> {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn with_source_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.source.texture = texture.raw();
        return self;
    }

    pub fn with_source_mip(mut self, mip_level: u32) -> Self {
        self.inner.source.mip_level = mip_level;
        return self;
    }

    pub fn with_source_region(
        mut self,
        layer_or_depth: u32,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Self {
        self.inner.source.layer_or_depth_plane = layer_or_depth;
        self.inner.source.x = x;
        self.inner.source.y = y;
        self.inner.source.w = width;
        self.inner.source.h = height;
        return self;
    }

    pub fn with_destination_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.destination.texture = texture.raw();
        return self;
    }

    pub fn with_destination_mip(mut self, mip_level: u32) -> Self {
        self.inner.destination.mip_level = mip_level;
        return self;
    }

    pub fn with_destination_region(
        mut self,
        layer_or_depth: u32,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Self {
        self.inner.destination.layer_or_depth_plane = layer_or_depth;
        self.inner.destination.x = x;
        self.inner.destination.y = y;
        self.inner.destination.w = width;
        self.inner.destination.h = height;
        return self;
    }

    pub fn with_load_op(mut self, load_op: LoadOp) -> Self {
        self.inner.load_op = load_op;
        return self;
    }

    pub fn with_clear_color(mut self, clear_color: Color) -> Self {
        self.inner.clear_color = to_fcolor(clear_color);
        return self;
    }

    pub fn with_flip_mode(mut self, flip_mode: crate::sdl3_surface::FlipMode) -> Self {
        self.inner.flip_mode = flip_mode;
        return self;
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.inner.filter = filter.to_raw();
        return self;
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        return self;
    }
}

pub struct RenderPass {
    pub(super) inner: *mut raw::GPURenderPass,
}

impl RenderPass {
    pub fn raw(&self) -> *mut raw::GPURenderPass {
        return self.inner;
    }

    pub fn bind_graphics_pipeline(&self, pipeline: &GraphicsPipeline) {
        unsafe {
            raw::BindGPUGraphicsPipeline(self.inner, pipeline.raw());
        }
        return;
    }

    pub fn bind_vertex_buffers(&self, first_slot: u32, bindings: &[BufferBinding]) {
        unsafe {
            raw::BindGPUVertexBuffers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *mut raw::GPUBufferBinding,
                bindings.len() as u32,
            );
        }
        return;
    }

    pub fn bind_vertex_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            raw::BindGPUVertexSamplers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *mut raw::GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
        return;
    }

    pub fn bind_vertex_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let mut handles: Vec<*mut raw::GPUBuffer> = Vec::with_capacity(storage_buffers.len());
        for buffer in storage_buffers {
            handles.push(buffer.raw());
        }
        unsafe {
            raw::BindGPUVertexStorageBuffers(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn bind_vertex_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let mut handles: Vec<*mut raw::GPUTexture> = Vec::with_capacity(storage_textures.len());
        for texture in storage_textures {
            handles.push(texture.raw());
        }
        unsafe {
            raw::BindGPUVertexStorageTextures(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn bind_index_buffer(&self, binding: &BufferBinding, index_element_size: IndexElementSize) {
        unsafe {
            raw::BindGPUIndexBuffer(
                self.raw(),
                &binding.inner as *const raw::GPUBufferBinding as *mut raw::GPUBufferBinding,
                index_element_size,
            );
        }
        return;
    }

    pub fn bind_fragment_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            raw::BindGPUFragmentSamplers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *mut raw::GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
        return;
    }

    pub fn bind_fragment_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let mut handles: Vec<*mut raw::GPUBuffer> = Vec::with_capacity(storage_buffers.len());
        for buffer in storage_buffers {
            handles.push(buffer.raw());
        }
        unsafe {
            raw::BindGPUFragmentStorageBuffers(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn bind_fragment_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let mut handles: Vec<*mut raw::GPUTexture> = Vec::with_capacity(storage_textures.len());
        for texture in storage_textures {
            handles.push(texture.raw());
        }
        unsafe {
            raw::BindGPUFragmentStorageTextures(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn draw_indexed_primitives(
        &self,
        num_indices: u32,
        num_instances: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        unsafe {
            raw::DrawGPUIndexedPrimitives(
                self.raw(),
                num_indices,
                num_instances,
                first_index,
                vertex_offset,
                first_instance,
            );
        }
        return;
    }

    pub fn draw_primitives(
        &self,
        num_vertices: usize,
        num_instances: usize,
        first_vertex: usize,
        first_instance: usize,
    ) {
        unsafe {
            raw::DrawGPUPrimitives(
                self.inner,
                num_vertices as u32,
                num_instances as u32,
                first_vertex as u32,
                first_instance as u32,
            );
        }
        return;
    }

    pub fn draw_primitives_indirect(&self, buffer: &Buffer, offset: u32, draw_count: u32) {
        unsafe {
            raw::DrawGPUPrimitivesIndirect(self.inner, buffer.raw(), offset, draw_count);
        }
        return;
    }

    pub fn draw_indexed_primitives_indirect(&self, buffer: &Buffer, offset: u32, draw_count: u32) {
        unsafe {
            raw::DrawGPUIndexedPrimitivesIndirect(self.inner, buffer.raw(), offset, draw_count);
        }
        return;
    }

    pub fn set_scissor(&self, scissor: Rect) {
        let mut raw_rect = crate::sdl3_rect::Rect {
            x: scissor.x(),
            y: scissor.y(),
            w: scissor.width() as i32,
            h: scissor.height() as i32,
        };
        unsafe {
            raw::SetGPUScissor(self.inner, &mut raw_rect);
        }
        return;
    }

    pub fn set_blend_constants(&self, color: Color) {
        unsafe {
            raw::SetGPUBlendConstants(self.inner, to_fcolor(color));
        }
        return;
    }

    pub fn set_stencil_reference(&self, reference: u8) {
        unsafe {
            raw::SetGPUStencilReference(self.inner, reference);
        }
        return;
    }
}

pub struct CopyPass {
    pub(super) inner: *mut raw::GPUCopyPass,
}

impl CopyPass {
    pub fn raw(&self) -> *mut raw::GPUCopyPass {
        return self.inner;
    }

    pub fn upload_to_gpu_buffer(
        &self,
        transfer_buf_location: TransferBufferLocation,
        buffer_region: BufferRegion,
        cycle: bool,
    ) {
        let mut source = transfer_buf_location.inner;
        let mut destination = buffer_region.inner;
        unsafe {
            raw::UploadToGPUBuffer(self.raw(), &mut source, &mut destination, cycle);
        }
        return;
    }

    #[track_caller]
    pub fn upload_to_gpu_texture(
        &self,
        source: TextureTransferInfo,
        destination: TextureRegion,
        cycle: bool,
    ) {
        destination.assert_in_bounds();
        let mut source_inner = source.inner;
        let mut destination_inner = destination.inner;
        unsafe {
            raw::UploadToGPUTexture(self.raw(), &mut source_inner, &mut destination_inner, cycle);
        }
        return;
    }

    pub fn copy_buffer_to_buffer(
        &self,
        source: BufferLocation,
        destination: BufferLocation,
        size: u32,
        cycle: bool,
    ) {
        let mut source_inner = source.inner;
        let mut destination_inner = destination.inner;
        unsafe {
            raw::CopyGPUBufferToBuffer(
                self.raw(),
                &mut source_inner,
                &mut destination_inner,
                size,
                cycle,
            );
        }
        return;
    }

    pub fn copy_texture_to_texture(
        &self,
        source: TextureLocation,
        destination: TextureLocation,
        width: u32,
        height: u32,
        depth: u32,
        cycle: bool,
    ) {
        let mut source_inner = source.inner;
        let mut destination_inner = destination.inner;
        unsafe {
            raw::CopyGPUTextureToTexture(
                self.raw(),
                &mut source_inner,
                &mut destination_inner,
                width,
                height,
                depth,
                cycle,
            );
        }
        return;
    }

    pub fn download_from_gpu_buffer(
        &self,
        source: BufferRegion,
        destination: TransferBufferLocation,
    ) {
        let mut source_inner = source.inner;
        let mut destination_inner = destination.inner;
        unsafe {
            raw::DownloadFromGPUBuffer(self.raw(), &mut source_inner, &mut destination_inner);
        }
        return;
    }

    #[track_caller]
    pub fn download_from_gpu_texture(
        &self,
        source: TextureRegion,
        destination: TextureTransferInfo,
    ) {
        source.assert_in_bounds();
        let mut source_inner = source.inner;
        let mut destination_inner = destination.inner;
        unsafe {
            raw::DownloadFromGPUTexture(self.raw(), &mut source_inner, &mut destination_inner);
        }
        return;
    }
}

pub struct ComputePass {
    pub(super) inner: *mut raw::GPUComputePass,
}

impl ComputePass {
    pub fn raw(&self) -> *mut raw::GPUComputePass {
        return self.inner;
    }

    pub fn bind_compute_pipeline(&self, pipeline: &ComputePipeline) {
        unsafe {
            raw::BindGPUComputePipeline(self.inner, pipeline.raw());
        }
        return;
    }

    pub fn bind_compute_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let mut handles: Vec<*mut raw::GPUBuffer> = Vec::with_capacity(storage_buffers.len());
        for buffer in storage_buffers {
            handles.push(buffer.raw());
        }
        unsafe {
            raw::BindGPUComputeStorageBuffers(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn bind_compute_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let mut handles: Vec<*mut raw::GPUTexture> = Vec::with_capacity(storage_textures.len());
        for texture in storage_textures {
            handles.push(texture.raw());
        }
        unsafe {
            raw::BindGPUComputeStorageTextures(
                self.inner,
                first_slot,
                handles.as_mut_ptr(),
                handles.len() as u32,
            );
        }
        return;
    }

    pub fn bind_compute_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            raw::BindGPUComputeSamplers(
                self.inner,
                first_slot,
                bindings.as_ptr() as *mut raw::GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
        return;
    }

    pub fn dispatch(&self, groupcount_x: u32, groupcount_y: u32, groupcount_z: u32) {
        unsafe {
            raw::DispatchGPUCompute(self.inner, groupcount_x, groupcount_y, groupcount_z);
        }
        return;
    }

    pub fn dispatch_indirect(&self, buffer: &Buffer, offset: u32) {
        unsafe {
            raw::DispatchGPUComputeIndirect(self.inner, buffer.raw(), offset);
        }
        return;
    }
}

#[cfg(test)]
#[path = "gpu_test.rs"]
mod gpu_test;
