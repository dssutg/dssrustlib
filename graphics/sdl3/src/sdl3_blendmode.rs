use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BlendMode(pub u32);
impl BlendMode {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for BlendMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for BlendMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for BlendMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for BlendMode {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for BlendMode {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for BlendMode {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for BlendMode {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `BlendModeFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum BlendModeFlag {
    /// log2(0x00000001)
    BLEND = 0,
    /// log2(0x00000010)
    BLEND_PREMULTIPLIED = 4,
    /// log2(0x00000002)
    ADD = 1,
    /// log2(0x00000020)
    ADD_PREMULTIPLIED = 5,
    /// log2(0x00000004)
    MOD = 2,
    /// log2(0x00000008)
    MUL = 3,
}

/// no blending: dstRGBA = srcRGBA
pub const BLENDMODE_NONE: BlendMode = BlendMode(0);

/// alpha blending: dstRGB = (srcRGB * srcA) + (dstRGB * (1-srcA)), dstA = srcA + (dstA * (1-srcA))
pub const BLENDMODE_BLEND: BlendMode = BlendMode(1);

/// pre-multiplied alpha blending: dstRGBA = srcRGBA + (dstRGBA * (1-srcA))
pub const BLENDMODE_BLEND_PREMULTIPLIED: BlendMode = BlendMode(16);

/// additive blending: dstRGB = (srcRGB * srcA) + dstRGB, dstA = dstA
pub const BLENDMODE_ADD: BlendMode = BlendMode(2);

/// pre-multiplied additive blending: dstRGB = srcRGB + dstRGB, dstA = dstA
pub const BLENDMODE_ADD_PREMULTIPLIED: BlendMode = BlendMode(32);

/// color modulate: dstRGB = srcRGB * dstRGB, dstA = dstA
pub const BLENDMODE_MOD: BlendMode = BlendMode(4);

/// color multiply: dstRGB = (srcRGB * dstRGB) + (dstRGB * (1-srcA)), dstA = dstA
pub const BLENDMODE_MUL: BlendMode = BlendMode(8);

/// SDL constant `BLENDMODE_INVALID`.
pub const BLENDMODE_INVALID: BlendMode = BlendMode(2147483647);

/// SDL enum `BlendOperation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum BlendOperation {
    /// dst + src: supported by all renderers
    ADD = 1,
    /// src - dst : supported by D3D, OpenGL, OpenGLES, and Vulkan
    SUBTRACT = 2,
    /// dst - src : supported by D3D, OpenGL, OpenGLES, and Vulkan
    REV_SUBTRACT = 3,
    /// min(dst, src) : supported by D3D, OpenGL, OpenGLES, and Vulkan
    MINIMUM = 4,
    /// max(dst, src) : supported by D3D, OpenGL, OpenGLES, and Vulkan
    MAXIMUM = 5,
}

/// SDL enum `BlendFactor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum BlendFactor {
    /// 0, 0, 0, 0
    ZERO = 1,
    /// 1, 1, 1, 1
    ONE = 2,
    /// srcR, srcG, srcB, srcA
    SRC_COLOR = 3,
    /// 1-srcR, 1-srcG, 1-srcB, 1-srcA
    ONE_MINUS_SRC_COLOR = 4,
    /// srcA, srcA, srcA, srcA
    SRC_ALPHA = 5,
    /// 1-srcA, 1-srcA, 1-srcA, 1-srcA
    ONE_MINUS_SRC_ALPHA = 6,
    /// dstR, dstG, dstB, dstA
    DST_COLOR = 7,
    /// 1-dstR, 1-dstG, 1-dstB, 1-dstA
    ONE_MINUS_DST_COLOR = 8,
    /// dstA, dstA, dstA, dstA
    DST_ALPHA = 9,
    /// 1-dstA, 1-dstA, 1-dstA, 1-dstA
    ONE_MINUS_DST_ALPHA = 10,
}

unsafe extern "C" {
    /// SDL C binding `SDL_ComposeCustomBlendMode`.
    #[link_name = "SDL_ComposeCustomBlendMode"]
    pub fn ComposeCustomBlendMode(
        srcColorFactor: BlendFactor,
        dstColorFactor: BlendFactor,
        colorOperation: BlendOperation,
        srcAlphaFactor: BlendFactor,
        dstAlphaFactor: BlendFactor,
        alphaOperation: BlendOperation,
    ) -> BlendMode;
}
