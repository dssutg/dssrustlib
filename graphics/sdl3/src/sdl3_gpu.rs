use crate::*;

/// SDL struct `GPUDevice`.
#[repr(C)]
pub struct GPUDevice {
    _private: [u8; 0],
}

/// SDL struct `GPUBuffer`.
#[repr(C)]
pub struct GPUBuffer {
    _private: [u8; 0],
}

/// SDL struct `GPUTransferBuffer`.
#[repr(C)]
pub struct GPUTransferBuffer {
    _private: [u8; 0],
}

/// SDL struct `GPUTexture`.
#[repr(C)]
pub struct GPUTexture {
    _private: [u8; 0],
}

/// SDL struct `GPUSampler`.
#[repr(C)]
pub struct GPUSampler {
    _private: [u8; 0],
}

/// SDL struct `GPUShader`.
#[repr(C)]
pub struct GPUShader {
    _private: [u8; 0],
}

/// SDL struct `GPUComputePipeline`.
#[repr(C)]
pub struct GPUComputePipeline {
    _private: [u8; 0],
}

/// SDL struct `GPUGraphicsPipeline`.
#[repr(C)]
pub struct GPUGraphicsPipeline {
    _private: [u8; 0],
}

/// SDL struct `GPUCommandBuffer`.
#[repr(C)]
pub struct GPUCommandBuffer {
    _private: [u8; 0],
}

/// SDL struct `GPURenderPass`.
#[repr(C)]
pub struct GPURenderPass {
    _private: [u8; 0],
}

/// SDL struct `GPUComputePass`.
#[repr(C)]
pub struct GPUComputePass {
    _private: [u8; 0],
}

/// SDL struct `GPUCopyPass`.
#[repr(C)]
pub struct GPUCopyPass {
    _private: [u8; 0],
}

/// SDL struct `GPUFence`.
#[repr(C)]
pub struct GPUFence {
    _private: [u8; 0],
}

/// SDL enum `GPUPrimitiveType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUPrimitiveType {
    /// Enumerator `TRIANGLELIST`.
    TRIANGLELIST = 0,
    /// A series of separate triangles.
    TRIANGLESTRIP = 1,
    /// A series of connected triangles.
    LINELIST = 2,
    /// A series of separate lines.
    LINESTRIP = 3,
    /// A series of connected lines.
    POINTLIST = 4,
}

/// SDL enum `GPULoadOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPULoadOp {
    /// Enumerator `LOAD`.
    LOAD = 0,
    /// The previous contents of the texture will be preserved.
    CLEAR = 1,
    /// The contents of the texture will be cleared to a color.
    DONT_CARE = 2,
}

/// SDL enum `GPUStoreOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUStoreOp {
    /// Enumerator `STORE`.
    STORE = 0,
    /// The contents generated during the render pass will be written to memory.
    DONT_CARE = 1,
    /// The contents generated during the render pass are not needed and may be discarded. The contents will be undefined.
    RESOLVE = 2,
    /// The multisample contents generated during the render pass will be resolved to a non-multisample texture. The contents in the multisample texture may then be discarded and will be undefined.
    RESOLVE_AND_STORE = 3,
}

/// SDL enum `GPUIndexElementSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUIndexElementSize {
    /// Enumerator `_16BIT`.
    _16BIT = 0,
    /// The index elements are 16-bit.
    _32BIT = 1,
}

/// SDL enum `GPUTextureFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUTextureFormat {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Unsigned Normalized Float Color Formats
    A8_UNORM = 1,
    /// Enumerator `R8_UNORM`.
    R8_UNORM = 2,
    /// Enumerator `R8G8_UNORM`.
    R8G8_UNORM = 3,
    /// Enumerator `R8G8B8A8_UNORM`.
    R8G8B8A8_UNORM = 4,
    /// Enumerator `R16_UNORM`.
    R16_UNORM = 5,
    /// Enumerator `R16G16_UNORM`.
    R16G16_UNORM = 6,
    /// Enumerator `R16G16B16A16_UNORM`.
    R16G16B16A16_UNORM = 7,
    /// Enumerator `R10G10B10A2_UNORM`.
    R10G10B10A2_UNORM = 8,
    /// Enumerator `B5G6R5_UNORM`.
    B5G6R5_UNORM = 9,
    /// Enumerator `B5G5R5A1_UNORM`.
    B5G5R5A1_UNORM = 10,
    /// Enumerator `B4G4R4A4_UNORM`.
    B4G4R4A4_UNORM = 11,
    /// Enumerator `B8G8R8A8_UNORM`.
    B8G8R8A8_UNORM = 12,
    /// Compressed Unsigned Normalized Float Color Formats
    BC1_RGBA_UNORM = 13,
    /// Enumerator `BC2_RGBA_UNORM`.
    BC2_RGBA_UNORM = 14,
    /// Enumerator `BC3_RGBA_UNORM`.
    BC3_RGBA_UNORM = 15,
    /// Enumerator `BC4_R_UNORM`.
    BC4_R_UNORM = 16,
    /// Enumerator `BC5_RG_UNORM`.
    BC5_RG_UNORM = 17,
    /// Enumerator `BC7_RGBA_UNORM`.
    BC7_RGBA_UNORM = 18,
    /// Compressed Signed Float Color Formats
    BC6H_RGB_FLOAT = 19,
    /// Compressed Unsigned Float Color Formats
    BC6H_RGB_UFLOAT = 20,
    /// Signed Normalized Float Color Formats
    R8_SNORM = 21,
    /// Enumerator `R8G8_SNORM`.
    R8G8_SNORM = 22,
    /// Enumerator `R8G8B8A8_SNORM`.
    R8G8B8A8_SNORM = 23,
    /// Enumerator `R16_SNORM`.
    R16_SNORM = 24,
    /// Enumerator `R16G16_SNORM`.
    R16G16_SNORM = 25,
    /// Enumerator `R16G16B16A16_SNORM`.
    R16G16B16A16_SNORM = 26,
    /// Signed Float Color Formats
    R16_FLOAT = 27,
    /// Enumerator `R16G16_FLOAT`.
    R16G16_FLOAT = 28,
    /// Enumerator `R16G16B16A16_FLOAT`.
    R16G16B16A16_FLOAT = 29,
    /// Enumerator `R32_FLOAT`.
    R32_FLOAT = 30,
    /// Enumerator `R32G32_FLOAT`.
    R32G32_FLOAT = 31,
    /// Enumerator `R32G32B32A32_FLOAT`.
    R32G32B32A32_FLOAT = 32,
    /// Unsigned Float Color Formats
    R11G11B10_UFLOAT = 33,
    /// Unsigned Integer Color Formats
    R8_UINT = 34,
    /// Enumerator `R8G8_UINT`.
    R8G8_UINT = 35,
    /// Enumerator `R8G8B8A8_UINT`.
    R8G8B8A8_UINT = 36,
    /// Enumerator `R16_UINT`.
    R16_UINT = 37,
    /// Enumerator `R16G16_UINT`.
    R16G16_UINT = 38,
    /// Enumerator `R16G16B16A16_UINT`.
    R16G16B16A16_UINT = 39,
    /// Enumerator `R32_UINT`.
    R32_UINT = 40,
    /// Enumerator `R32G32_UINT`.
    R32G32_UINT = 41,
    /// Enumerator `R32G32B32A32_UINT`.
    R32G32B32A32_UINT = 42,
    /// Signed Integer Color Formats
    R8_INT = 43,
    /// Enumerator `R8G8_INT`.
    R8G8_INT = 44,
    /// Enumerator `R8G8B8A8_INT`.
    R8G8B8A8_INT = 45,
    /// Enumerator `R16_INT`.
    R16_INT = 46,
    /// Enumerator `R16G16_INT`.
    R16G16_INT = 47,
    /// Enumerator `R16G16B16A16_INT`.
    R16G16B16A16_INT = 48,
    /// Enumerator `R32_INT`.
    R32_INT = 49,
    /// Enumerator `R32G32_INT`.
    R32G32_INT = 50,
    /// Enumerator `R32G32B32A32_INT`.
    R32G32B32A32_INT = 51,
    /// SRGB Unsigned Normalized Color Formats
    R8G8B8A8_UNORM_SRGB = 52,
    /// Enumerator `B8G8R8A8_UNORM_SRGB`.
    B8G8R8A8_UNORM_SRGB = 53,
    /// Compressed SRGB Unsigned Normalized Color Formats
    BC1_RGBA_UNORM_SRGB = 54,
    /// Enumerator `BC2_RGBA_UNORM_SRGB`.
    BC2_RGBA_UNORM_SRGB = 55,
    /// Enumerator `BC3_RGBA_UNORM_SRGB`.
    BC3_RGBA_UNORM_SRGB = 56,
    /// Enumerator `BC7_RGBA_UNORM_SRGB`.
    BC7_RGBA_UNORM_SRGB = 57,
    /// Depth Formats
    D16_UNORM = 58,
    /// Enumerator `D24_UNORM`.
    D24_UNORM = 59,
    /// Enumerator `D32_FLOAT`.
    D32_FLOAT = 60,
    /// Enumerator `D24_UNORM_S8_UINT`.
    D24_UNORM_S8_UINT = 61,
    /// Enumerator `D32_FLOAT_S8_UINT`.
    D32_FLOAT_S8_UINT = 62,
    /// Compressed ASTC Normalized Float Color Formats
    ASTC_4x4_UNORM = 63,
    /// Enumerator `ASTC_5x4_UNORM`.
    ASTC_5x4_UNORM = 64,
    /// Enumerator `ASTC_5x5_UNORM`.
    ASTC_5x5_UNORM = 65,
    /// Enumerator `ASTC_6x5_UNORM`.
    ASTC_6x5_UNORM = 66,
    /// Enumerator `ASTC_6x6_UNORM`.
    ASTC_6x6_UNORM = 67,
    /// Enumerator `ASTC_8x5_UNORM`.
    ASTC_8x5_UNORM = 68,
    /// Enumerator `ASTC_8x6_UNORM`.
    ASTC_8x6_UNORM = 69,
    /// Enumerator `ASTC_8x8_UNORM`.
    ASTC_8x8_UNORM = 70,
    /// Enumerator `ASTC_10x5_UNORM`.
    ASTC_10x5_UNORM = 71,
    /// Enumerator `ASTC_10x6_UNORM`.
    ASTC_10x6_UNORM = 72,
    /// Enumerator `ASTC_10x8_UNORM`.
    ASTC_10x8_UNORM = 73,
    /// Enumerator `ASTC_10x10_UNORM`.
    ASTC_10x10_UNORM = 74,
    /// Enumerator `ASTC_12x10_UNORM`.
    ASTC_12x10_UNORM = 75,
    /// Enumerator `ASTC_12x12_UNORM`.
    ASTC_12x12_UNORM = 76,
    /// Compressed SRGB ASTC Normalized Float Color Formats
    ASTC_4x4_UNORM_SRGB = 77,
    /// Enumerator `ASTC_5x4_UNORM_SRGB`.
    ASTC_5x4_UNORM_SRGB = 78,
    /// Enumerator `ASTC_5x5_UNORM_SRGB`.
    ASTC_5x5_UNORM_SRGB = 79,
    /// Enumerator `ASTC_6x5_UNORM_SRGB`.
    ASTC_6x5_UNORM_SRGB = 80,
    /// Enumerator `ASTC_6x6_UNORM_SRGB`.
    ASTC_6x6_UNORM_SRGB = 81,
    /// Enumerator `ASTC_8x5_UNORM_SRGB`.
    ASTC_8x5_UNORM_SRGB = 82,
    /// Enumerator `ASTC_8x6_UNORM_SRGB`.
    ASTC_8x6_UNORM_SRGB = 83,
    /// Enumerator `ASTC_8x8_UNORM_SRGB`.
    ASTC_8x8_UNORM_SRGB = 84,
    /// Enumerator `ASTC_10x5_UNORM_SRGB`.
    ASTC_10x5_UNORM_SRGB = 85,
    /// Enumerator `ASTC_10x6_UNORM_SRGB`.
    ASTC_10x6_UNORM_SRGB = 86,
    /// Enumerator `ASTC_10x8_UNORM_SRGB`.
    ASTC_10x8_UNORM_SRGB = 87,
    /// Enumerator `ASTC_10x10_UNORM_SRGB`.
    ASTC_10x10_UNORM_SRGB = 88,
    /// Enumerator `ASTC_12x10_UNORM_SRGB`.
    ASTC_12x10_UNORM_SRGB = 89,
    /// Enumerator `ASTC_12x12_UNORM_SRGB`.
    ASTC_12x12_UNORM_SRGB = 90,
    /// Compressed ASTC Signed Float Color Formats
    ASTC_4x4_FLOAT = 91,
    /// Enumerator `ASTC_5x4_FLOAT`.
    ASTC_5x4_FLOAT = 92,
    /// Enumerator `ASTC_5x5_FLOAT`.
    ASTC_5x5_FLOAT = 93,
    /// Enumerator `ASTC_6x5_FLOAT`.
    ASTC_6x5_FLOAT = 94,
    /// Enumerator `ASTC_6x6_FLOAT`.
    ASTC_6x6_FLOAT = 95,
    /// Enumerator `ASTC_8x5_FLOAT`.
    ASTC_8x5_FLOAT = 96,
    /// Enumerator `ASTC_8x6_FLOAT`.
    ASTC_8x6_FLOAT = 97,
    /// Enumerator `ASTC_8x8_FLOAT`.
    ASTC_8x8_FLOAT = 98,
    /// Enumerator `ASTC_10x5_FLOAT`.
    ASTC_10x5_FLOAT = 99,
    /// Enumerator `ASTC_10x6_FLOAT`.
    ASTC_10x6_FLOAT = 100,
    /// Enumerator `ASTC_10x8_FLOAT`.
    ASTC_10x8_FLOAT = 101,
    /// Enumerator `ASTC_10x10_FLOAT`.
    ASTC_10x10_FLOAT = 102,
    /// Enumerator `ASTC_12x10_FLOAT`.
    ASTC_12x10_FLOAT = 103,
    /// Enumerator `ASTC_12x12_FLOAT`.
    ASTC_12x12_FLOAT = 104,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GPUTextureUsageFlags(pub u32);
impl GPUTextureUsageFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GPUTextureUsageFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GPUTextureUsageFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GPUTextureUsageFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GPUTextureUsageFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GPUTextureUsageFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GPUTextureUsageFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GPUTextureUsageFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GPUTextureUsageFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GPUTextureUsageFlag {
    /// Texture supports sampling.
    SAMPLER = 0,
    /// Texture is a color render target.
    COLOR_TARGET = 1,
    /// Texture is a depth stencil target.
    DEPTH_STENCIL_TARGET = 2,
    /// Texture supports storage reads in graphics stages.
    GRAPHICS_STORAGE_READ = 3,
    /// Texture supports storage reads in the compute stage.
    COMPUTE_STORAGE_READ = 4,
    /// Texture supports storage writes in the compute stage.
    COMPUTE_STORAGE_WRITE = 5,
    /// Texture supports reads and writes in the same compute shader. This is NOT equivalent to READ | WRITE.
    COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE = 6,
}

/// SDL enum `GPUTextureType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUTextureType {
    /// Enumerator `D2`.
    D2 = 0,
    /// The texture is a 2-dimensional image.
    D2_ARRAY = 1,
    /// The texture is a 2-dimensional array image.
    D3 = 2,
    /// The texture is a 3-dimensional image.
    CUBE = 3,
    /// The texture is a cube image.
    CUBE_ARRAY = 4,
}

/// SDL enum `GPUSampleCount`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUSampleCount {
    /// Enumerator `_1`.
    _1 = 0,
    /// No multisampling.
    _2 = 1,
    /// MSAA 2x
    _4 = 2,
    /// MSAA 4x
    _8 = 3,
}

/// SDL enum `GPUCubeMapFace`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUCubeMapFace {
    /// Enumerator `POSITIVEX`.
    POSITIVEX = 0,
    /// Enumerator `NEGATIVEX`.
    NEGATIVEX = 1,
    /// Enumerator `POSITIVEY`.
    POSITIVEY = 2,
    /// Enumerator `NEGATIVEY`.
    NEGATIVEY = 3,
    /// Enumerator `POSITIVEZ`.
    POSITIVEZ = 4,
    /// Enumerator `NEGATIVEZ`.
    NEGATIVEZ = 5,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GPUBufferUsageFlags(pub u32);
impl GPUBufferUsageFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GPUBufferUsageFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GPUBufferUsageFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GPUBufferUsageFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GPUBufferUsageFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GPUBufferUsageFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GPUBufferUsageFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GPUBufferUsageFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GPUBufferUsageFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GPUBufferUsageFlag {
    /// Buffer is a vertex buffer.
    VERTEX = 0,
    /// Buffer is an index buffer.
    INDEX = 1,
    /// Buffer is an indirect buffer.
    INDIRECT = 2,
    /// Buffer supports storage reads in graphics stages.
    GRAPHICS_STORAGE_READ = 3,
    /// Buffer supports storage reads in the compute stage.
    COMPUTE_STORAGE_READ = 4,
    /// Buffer supports storage writes in the compute stage.
    COMPUTE_STORAGE_WRITE = 5,
}

/// SDL enum `GPUTransferBufferUsage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUTransferBufferUsage {
    /// Enumerator `UPLOAD`.
    UPLOAD = 0,
    /// Enumerator `DOWNLOAD`.
    DOWNLOAD = 1,
}

/// SDL enum `GPUShaderStage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUShaderStage {
    /// Enumerator `VERTEX`.
    VERTEX = 0,
    /// Enumerator `FRAGMENT`.
    FRAGMENT = 1,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GPUShaderFormat(pub u32);
impl GPUShaderFormat {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u32 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u32) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GPUShaderFormat {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GPUShaderFormat {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GPUShaderFormat {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GPUShaderFormat {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GPUShaderFormat {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GPUShaderFormat {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GPUShaderFormat {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GPUShaderFormatFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GPUShaderFormatFlag {
    /// Shaders for NDA'd platforms.
    PRIVATE = 0,
    /// SPIR-V shaders for Vulkan.
    SPIRV = 1,
    /// DXBC SM5_1 shaders for D3D12.
    DXBC = 2,
    /// DXIL SM6_0 shaders for D3D12.
    DXIL = 3,
    /// MSL shaders for Metal.
    MSL = 4,
    /// Precompiled metallib shaders for Metal.
    METALLIB = 5,
}

/// SDL constant `GPU_SHADERFORMAT_INVALID`.
pub const GPU_SHADERFORMAT_INVALID: GPUShaderFormat = GPUShaderFormat(0);

/// SDL enum `GPUVertexElementFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUVertexElementFormat {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// 32-bit Signed Integers
    INT = 1,
    /// Enumerator `INT2`.
    INT2 = 2,
    /// Enumerator `INT3`.
    INT3 = 3,
    /// Enumerator `INT4`.
    INT4 = 4,
    /// 32-bit Unsigned Integers
    UINT = 5,
    /// Enumerator `UINT2`.
    UINT2 = 6,
    /// Enumerator `UINT3`.
    UINT3 = 7,
    /// Enumerator `UINT4`.
    UINT4 = 8,
    /// 32-bit Floats
    FLOAT = 9,
    /// Enumerator `FLOAT2`.
    FLOAT2 = 10,
    /// Enumerator `FLOAT3`.
    FLOAT3 = 11,
    /// Enumerator `FLOAT4`.
    FLOAT4 = 12,
    /// 8-bit Signed Integers
    BYTE2 = 13,
    /// Enumerator `BYTE4`.
    BYTE4 = 14,
    /// 8-bit Unsigned Integers
    UBYTE2 = 15,
    /// Enumerator `UBYTE4`.
    UBYTE4 = 16,
    /// 8-bit Signed Normalized
    BYTE2_NORM = 17,
    /// Enumerator `BYTE4_NORM`.
    BYTE4_NORM = 18,
    /// 8-bit Unsigned Normalized
    UBYTE2_NORM = 19,
    /// Enumerator `UBYTE4_NORM`.
    UBYTE4_NORM = 20,
    /// 16-bit Signed Integers
    SHORT2 = 21,
    /// Enumerator `SHORT4`.
    SHORT4 = 22,
    /// 16-bit Unsigned Integers
    USHORT2 = 23,
    /// Enumerator `USHORT4`.
    USHORT4 = 24,
    /// 16-bit Signed Normalized
    SHORT2_NORM = 25,
    /// Enumerator `SHORT4_NORM`.
    SHORT4_NORM = 26,
    /// 16-bit Unsigned Normalized
    USHORT2_NORM = 27,
    /// Enumerator `USHORT4_NORM`.
    USHORT4_NORM = 28,
    /// 16-bit Floats
    HALF2 = 29,
    /// Enumerator `HALF4`.
    HALF4 = 30,
}

/// SDL enum `GPUVertexInputRate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUVertexInputRate {
    /// Enumerator `VERTEX`.
    VERTEX = 0,
    /// Attribute addressing is a function of the vertex index.
    INSTANCE = 1,
}

/// SDL enum `GPUFillMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUFillMode {
    /// Enumerator `FILL`.
    FILL = 0,
    /// Polygons will be rendered via rasterization.
    LINE = 1,
}

/// SDL enum `GPUCullMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUCullMode {
    /// Enumerator `NONE`.
    NONE = 0,
    /// No triangles are culled.
    FRONT = 1,
    /// Front-facing triangles are culled.
    BACK = 2,
}

/// SDL enum `GPUFrontFace`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUFrontFace {
    /// Enumerator `COUNTER_CLOCKWISE`.
    COUNTER_CLOCKWISE = 0,
    /// A triangle with counter-clockwise vertex winding will be considered front-facing.
    CLOCKWISE = 1,
}

/// SDL enum `GPUCompareOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUCompareOp {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `NEVER`.
    NEVER = 1,
    /// The comparison always evaluates false.
    LESS = 2,
    /// The comparison evaluates reference < test.
    EQUAL = 3,
    /// The comparison evaluates reference == test.
    LESS_OR_EQUAL = 4,
    /// The comparison evaluates reference <= test.
    GREATER = 5,
    /// The comparison evaluates reference > test.
    NOT_EQUAL = 6,
    /// The comparison evaluates reference != test.
    GREATER_OR_EQUAL = 7,
    /// The comparison evalutes reference >= test.
    ALWAYS = 8,
}

/// SDL enum `GPUStencilOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUStencilOp {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `KEEP`.
    KEEP = 1,
    /// Keeps the current value.
    ZERO = 2,
    /// Sets the value to 0.
    REPLACE = 3,
    /// Sets the value to reference.
    INCREMENT_AND_CLAMP = 4,
    /// Increments the current value and clamps to the maximum value.
    DECREMENT_AND_CLAMP = 5,
    /// Decrements the current value and clamps to 0.
    INVERT = 6,
    /// Bitwise-inverts the current value.
    INCREMENT_AND_WRAP = 7,
    /// Increments the current value and wraps back to 0.
    DECREMENT_AND_WRAP = 8,
}

/// SDL enum `GPUBlendOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUBlendOp {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `ADD`.
    ADD = 1,
    /// (source * source_factor) + (destination * destination_factor)
    SUBTRACT = 2,
    /// (source * source_factor) - (destination * destination_factor)
    REVERSE_SUBTRACT = 3,
    /// (destination * destination_factor) - (source * source_factor)
    MIN = 4,
    /// min(source, destination)
    MAX = 5,
}

/// SDL enum `GPUBlendFactor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUBlendFactor {
    /// Enumerator `INVALID`.
    INVALID = 0,
    /// Enumerator `ZERO`.
    ZERO = 1,
    /// 0
    ONE = 2,
    /// 1
    SRC_COLOR = 3,
    /// source color
    ONE_MINUS_SRC_COLOR = 4,
    /// 1 - source color
    DST_COLOR = 5,
    /// destination color
    ONE_MINUS_DST_COLOR = 6,
    /// 1 - destination color
    SRC_ALPHA = 7,
    /// source alpha
    ONE_MINUS_SRC_ALPHA = 8,
    /// 1 - source alpha
    DST_ALPHA = 9,
    /// destination alpha
    ONE_MINUS_DST_ALPHA = 10,
    /// 1 - destination alpha
    CONSTANT_COLOR = 11,
    /// blend constant
    ONE_MINUS_CONSTANT_COLOR = 12,
    /// 1 - blend constant
    SRC_ALPHA_SATURATE = 13,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GPUColorComponentFlags(pub u8);
impl GPUColorComponentFlags {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u8 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u8) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for GPUColorComponentFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for GPUColorComponentFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for GPUColorComponentFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for GPUColorComponentFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for GPUColorComponentFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for GPUColorComponentFlags {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for GPUColorComponentFlags {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `GPUColorComponentFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GPUColorComponentFlag {
    /// the red component
    R = 0,
    /// the green component
    G = 1,
    /// the blue component
    B = 2,
    /// the alpha component
    A = 3,
}

/// SDL enum `GPUFilter`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUFilter {
    /// Enumerator `NEAREST`.
    NEAREST = 0,
    /// Point filtering.
    LINEAR = 1,
}

/// SDL enum `GPUSamplerMipmapMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUSamplerMipmapMode {
    /// Enumerator `NEAREST`.
    NEAREST = 0,
    /// Point filtering.
    LINEAR = 1,
}

/// SDL enum `GPUSamplerAddressMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUSamplerAddressMode {
    /// Enumerator `REPEAT`.
    REPEAT = 0,
    /// Specifies that the coordinates will wrap around.
    MIRRORED_REPEAT = 1,
    /// Specifies that the coordinates will wrap around mirrored.
    CLAMP_TO_EDGE = 2,
}

/// SDL enum `GPUPresentMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUPresentMode {
    /// Enumerator `VSYNC`.
    VSYNC = 0,
    /// Enumerator `IMMEDIATE`.
    IMMEDIATE = 1,
    /// Enumerator `MAILBOX`.
    MAILBOX = 2,
}

/// SDL enum `GPUSwapchainComposition`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GPUSwapchainComposition {
    /// Enumerator `SDR`.
    SDR = 0,
    /// Enumerator `SDR_LINEAR`.
    SDR_LINEAR = 1,
    /// Enumerator `HDR_EXTENDED_LINEAR`.
    HDR_EXTENDED_LINEAR = 2,
    /// Enumerator `HDR10_ST2084`.
    HDR10_ST2084 = 3,
}

/// SDL struct `GPUViewport`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUViewport {
    /// The left offset of the viewport.
    pub x: f32,
    /// The top offset of the viewport.
    pub y: f32,
    /// The width of the viewport.
    pub w: f32,
    /// The height of the viewport.
    pub h: f32,
    /// The minimum depth of the viewport.
    pub min_depth: f32,
    /// The maximum depth of the viewport.
    pub max_depth: f32,
}

/// SDL struct `GPUTextureTransferInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTextureTransferInfo {
    /// The transfer buffer used in the transfer operation.
    pub transfer_buffer: *mut GPUTransferBuffer,
    /// The starting byte of the image data in the transfer buffer.
    pub offset: u32,
    /// The number of pixels from one row to the next.
    pub pixels_per_row: u32,
    /// The number of rows from one layer/depth-slice to the next.
    pub rows_per_layer: u32,
}

/// SDL struct `GPUTransferBufferLocation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTransferBufferLocation {
    /// The transfer buffer used in the transfer operation.
    pub transfer_buffer: *mut GPUTransferBuffer,
    /// The starting byte of the buffer data in the transfer buffer.
    pub offset: u32,
}

/// SDL struct `GPUTextureLocation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTextureLocation {
    /// The texture used in the copy operation.
    pub texture: *mut GPUTexture,
    /// The mip level index of the location.
    pub mip_level: u32,
    /// The layer index of the location.
    pub layer: u32,
    /// The left offset of the location.
    pub x: u32,
    /// The top offset of the location.
    pub y: u32,
    /// The front offset of the location.
    pub z: u32,
}

/// SDL struct `GPUTextureRegion`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTextureRegion {
    /// The texture used in the copy operation.
    pub texture: *mut GPUTexture,
    /// The mip level index to transfer.
    pub mip_level: u32,
    /// The layer index to transfer.
    pub layer: u32,
    /// The left offset of the region.
    pub x: u32,
    /// The top offset of the region.
    pub y: u32,
    /// The front offset of the region.
    pub z: u32,
    /// The width of the region.
    pub w: u32,
    /// The height of the region.
    pub h: u32,
    /// The depth of the region.
    pub d: u32,
}

/// SDL struct `GPUBlitRegion`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBlitRegion {
    /// The texture.
    pub texture: *mut GPUTexture,
    /// The mip level index of the region.
    pub mip_level: u32,
    /// The layer index or depth plane of the region. This value is treated as a layer index on 2D array and cube textures, and as a depth plane on 3D textures.
    pub layer_or_depth_plane: u32,
    /// The left offset of the region.
    pub x: u32,
    /// The top offset of the region.
    pub y: u32,
    /// The width of the region.
    pub w: u32,
    /// The height of the region.
    pub h: u32,
}

/// SDL struct `GPUBufferLocation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBufferLocation {
    /// The buffer.
    pub buffer: *mut GPUBuffer,
    /// The starting byte within the buffer.
    pub offset: u32,
}

/// SDL struct `GPUBufferRegion`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBufferRegion {
    /// The buffer.
    pub buffer: *mut GPUBuffer,
    /// The starting byte within the buffer.
    pub offset: u32,
    /// The size in bytes of the region.
    pub size: u32,
}

/// SDL struct `GPUIndirectDrawCommand`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUIndirectDrawCommand {
    /// The number of vertices to draw.
    pub num_vertices: u32,
    /// The number of instances to draw.
    pub num_instances: u32,
    /// The index of the first vertex to draw.
    pub first_vertex: u32,
    /// The ID of the first instance to draw.
    pub first_instance: u32,
}

/// SDL struct `GPUIndexedIndirectDrawCommand`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUIndexedIndirectDrawCommand {
    /// The number of indices to draw per instance.
    pub num_indices: u32,
    /// The number of instances to draw.
    pub num_instances: u32,
    /// The base index within the index buffer.
    pub first_index: u32,
    /// The value added to the vertex index before indexing into the vertex buffer.
    pub vertex_offset: i32,
    /// The ID of the first instance to draw.
    pub first_instance: u32,
}

/// SDL struct `GPUIndirectDispatchCommand`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUIndirectDispatchCommand {
    /// The number of local workgroups to dispatch in the X dimension.
    pub groupcount_x: u32,
    /// The number of local workgroups to dispatch in the Y dimension.
    pub groupcount_y: u32,
    /// The number of local workgroups to dispatch in the Z dimension.
    pub groupcount_z: u32,
}

/// SDL struct `GPUSamplerCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUSamplerCreateInfo {
    /// The minification filter to apply to lookups.
    pub min_filter: GPUFilter,
    /// The magnification filter to apply to lookups.
    pub mag_filter: GPUFilter,
    /// The mipmap filter to apply to lookups.
    pub mipmap_mode: GPUSamplerMipmapMode,
    /// The addressing mode for U coordinates outside [0, 1).
    pub address_mode_u: GPUSamplerAddressMode,
    /// The addressing mode for V coordinates outside [0, 1).
    pub address_mode_v: GPUSamplerAddressMode,
    /// The addressing mode for W coordinates outside [0, 1).
    pub address_mode_w: GPUSamplerAddressMode,
    /// The bias to be added to mipmap LOD calculation.
    pub mip_lod_bias: f32,
    /// The anisotropy value clamp used by the sampler. If enable_anisotropy is false, this is ignored.
    pub max_anisotropy: f32,
    /// The comparison operator to apply to fetched data before filtering.
    pub compare_op: GPUCompareOp,
    /// Clamps the minimum of the computed LOD value.
    pub min_lod: f32,
    /// Clamps the maximum of the computed LOD value.
    pub max_lod: f32,
    /// true to enable anisotropic filtering.
    pub enable_anisotropy: bool,
    /// true to enable comparison against a reference value during lookups.
    pub enable_compare: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUVertexBufferDescription`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUVertexBufferDescription {
    /// The binding slot of the vertex buffer.
    pub slot: u32,
    /// The byte pitch between consecutive elements of the vertex buffer.
    pub pitch: u32,
    /// Whether attribute addressing is a function of the vertex index or instance index.
    pub input_rate: GPUVertexInputRate,
    /// Reserved for future use. Must be set to 0.
    pub instance_step_rate: u32,
}

/// SDL struct `GPUVertexAttribute`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUVertexAttribute {
    /// The shader input location index.
    pub location: u32,
    /// The binding slot of the associated vertex buffer.
    pub buffer_slot: u32,
    /// The size and type of the attribute data.
    pub format: GPUVertexElementFormat,
    /// The byte offset of this attribute relative to the start of the vertex element.
    pub offset: u32,
}

/// SDL struct `GPUVertexInputState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUVertexInputState {
    /// A pointer to an array of vertex buffer descriptions.
    pub vertex_buffer_descriptions: *mut GPUVertexBufferDescription,
    /// The number of vertex buffer descriptions in the above array.
    pub num_vertex_buffers: u32,
    /// A pointer to an array of vertex attribute descriptions.
    pub vertex_attributes: *mut GPUVertexAttribute,
    /// The number of vertex attribute descriptions in the above array.
    pub num_vertex_attributes: u32,
}

/// SDL struct `GPUStencilOpState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUStencilOpState {
    /// The action performed on samples that fail the stencil test.
    pub fail_op: GPUStencilOp,
    /// The action performed on samples that pass the depth and stencil tests.
    pub pass_op: GPUStencilOp,
    /// The action performed on samples that pass the stencil test and fail the depth test.
    pub depth_fail_op: GPUStencilOp,
    /// The comparison operator used in the stencil test.
    pub compare_op: GPUCompareOp,
}

/// SDL struct `GPUColorTargetBlendState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUColorTargetBlendState {
    /// The value to be multiplied by the source RGB value.
    pub src_color_blendfactor: GPUBlendFactor,
    /// The value to be multiplied by the destination RGB value.
    pub dst_color_blendfactor: GPUBlendFactor,
    /// The blend operation for the RGB components.
    pub color_blend_op: GPUBlendOp,
    /// The value to be multiplied by the source alpha.
    pub src_alpha_blendfactor: GPUBlendFactor,
    /// The value to be multiplied by the destination alpha.
    pub dst_alpha_blendfactor: GPUBlendFactor,
    /// The blend operation for the alpha component.
    pub alpha_blend_op: GPUBlendOp,
    /// A bitmask specifying which of the RGBA components are enabled for writing. Writes to all channels if enable_color_write_mask is false.
    pub color_write_mask: GPUColorComponentFlags,
    /// Whether blending is enabled for the color target.
    pub enable_blend: bool,
    /// Whether the color write mask is enabled.
    pub enable_color_write_mask: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `GPUShaderCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUShaderCreateInfo {
    /// The size in bytes of the code pointed to.
    pub code_size: usize,
    /// A pointer to shader code.
    pub code: *mut u8,
    /// A pointer to a null-terminated UTF-8 string specifying the entry point function name for the shader.
    pub entrypoint: *const c_char,
    /// The format of the shader code.
    pub format: GPUShaderFormat,
    /// The stage the shader program corresponds to.
    pub stage: GPUShaderStage,
    /// The number of samplers defined in the shader.
    pub num_samplers: u32,
    /// The number of storage textures defined in the shader.
    pub num_storage_textures: u32,
    /// The number of storage buffers defined in the shader.
    pub num_storage_buffers: u32,
    /// The number of uniform buffers defined in the shader.
    pub num_uniform_buffers: u32,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUTextureCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTextureCreateInfo {
    /// The base dimensionality of the texture.
    pub r#type: GPUTextureType,
    /// The pixel format of the texture.
    pub format: GPUTextureFormat,
    /// How the texture is intended to be used by the client.
    pub usage: GPUTextureUsageFlags,
    /// The width of the texture.
    pub width: u32,
    /// The height of the texture.
    pub height: u32,
    /// The layer count or depth of the texture. This value is treated as a layer count on 2D array textures, and as a depth value on 3D textures.
    pub layer_count_or_depth: u32,
    /// The number of mip levels in the texture.
    pub num_levels: u32,
    /// The number of samples per texel. Only applies if the texture is used as a render target.
    pub sample_count: GPUSampleCount,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUBufferCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBufferCreateInfo {
    /// How the buffer is intended to be used by the client.
    pub usage: GPUBufferUsageFlags,
    /// The size in bytes of the buffer.
    pub size: u32,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUTransferBufferCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTransferBufferCreateInfo {
    /// How the transfer buffer is intended to be used by the client.
    pub usage: GPUTransferBufferUsage,
    /// The size in bytes of the transfer buffer.
    pub size: u32,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPURasterizerState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPURasterizerState {
    /// Whether polygons will be filled in or drawn as lines.
    pub fill_mode: GPUFillMode,
    /// The facing direction in which triangles will be culled.
    pub cull_mode: GPUCullMode,
    /// The vertex winding that will cause a triangle to be determined as front-facing.
    pub front_face: GPUFrontFace,
    /// A scalar factor controlling the depth value added to each fragment.
    pub depth_bias_constant_factor: f32,
    /// The maximum depth bias of a fragment.
    pub depth_bias_clamp: f32,
    /// A scalar factor applied to a fragment's slope in depth calculations.
    pub depth_bias_slope_factor: f32,
    /// true to bias fragment depth values.
    pub enable_depth_bias: bool,
    /// true to enable depth clip, false to enable depth clamp.
    pub enable_depth_clip: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `GPUMultisampleState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUMultisampleState {
    /// The number of samples to be used in rasterization.
    pub sample_count: GPUSampleCount,
    /// Reserved for future use. Must be set to 0.
    pub sample_mask: u32,
    /// Reserved for future use. Must be set to false.
    pub enable_mask: bool,
    /// true enables the alpha-to-coverage feature.
    pub enable_alpha_to_coverage: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `GPUDepthStencilState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUDepthStencilState {
    /// The comparison operator used for depth testing.
    pub compare_op: GPUCompareOp,
    /// The stencil op state for back-facing triangles.
    pub back_stencil_state: GPUStencilOpState,
    /// The stencil op state for front-facing triangles.
    pub front_stencil_state: GPUStencilOpState,
    /// Selects the bits of the stencil values participating in the stencil test.
    pub compare_mask: u8,
    /// Selects the bits of the stencil values updated by the stencil test.
    pub write_mask: u8,
    /// true enables the depth test.
    pub enable_depth_test: bool,
    /// true enables depth writes. Depth writes are always disabled when enable_depth_test is false.
    pub enable_depth_write: bool,
    /// true enables the stencil test.
    pub enable_stencil_test: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `GPUColorTargetDescription`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUColorTargetDescription {
    /// The pixel format of the texture to be used as a color target.
    pub format: GPUTextureFormat,
    /// The blend state to be used for the color target.
    pub blend_state: GPUColorTargetBlendState,
}

/// SDL struct `GPUGraphicsPipelineTargetInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUGraphicsPipelineTargetInfo {
    /// A pointer to an array of color target descriptions.
    pub color_target_descriptions: *mut GPUColorTargetDescription,
    /// The number of color target descriptions in the above array.
    pub num_color_targets: u32,
    /// The pixel format of the depth-stencil target. Ignored if has_depth_stencil_target is false.
    pub depth_stencil_format: GPUTextureFormat,
    /// true specifies that the pipeline uses a depth-stencil target.
    pub has_depth_stencil_target: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `GPUGraphicsPipelineCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUGraphicsPipelineCreateInfo {
    /// The vertex shader used by the graphics pipeline.
    pub vertex_shader: *mut GPUShader,
    /// The fragment shader used by the graphics pipeline.
    pub fragment_shader: *mut GPUShader,
    /// The vertex layout of the graphics pipeline.
    pub vertex_input_state: GPUVertexInputState,
    /// The primitive topology of the graphics pipeline.
    pub primitive_type: GPUPrimitiveType,
    /// The rasterizer state of the graphics pipeline.
    pub rasterizer_state: GPURasterizerState,
    /// The multisample state of the graphics pipeline.
    pub multisample_state: GPUMultisampleState,
    /// The depth-stencil state of the graphics pipeline.
    pub depth_stencil_state: GPUDepthStencilState,
    /// Formats and blend modes for the render targets of the graphics pipeline.
    pub target_info: GPUGraphicsPipelineTargetInfo,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUComputePipelineCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUComputePipelineCreateInfo {
    /// The size in bytes of the compute shader code pointed to.
    pub code_size: usize,
    /// A pointer to compute shader code.
    pub code: *mut u8,
    /// A pointer to a null-terminated UTF-8 string specifying the entry point function name for the shader.
    pub entrypoint: *const c_char,
    /// The format of the compute shader code.
    pub format: GPUShaderFormat,
    /// The number of samplers defined in the shader.
    pub num_samplers: u32,
    /// The number of readonly storage textures defined in the shader.
    pub num_readonly_storage_textures: u32,
    /// The number of readonly storage buffers defined in the shader.
    pub num_readonly_storage_buffers: u32,
    /// The number of read-write storage textures defined in the shader.
    pub num_readwrite_storage_textures: u32,
    /// The number of read-write storage buffers defined in the shader.
    pub num_readwrite_storage_buffers: u32,
    /// The number of uniform buffers defined in the shader.
    pub num_uniform_buffers: u32,
    /// The number of threads in the X dimension. This should match the value in the shader.
    pub threadcount_x: u32,
    /// The number of threads in the Y dimension. This should match the value in the shader.
    pub threadcount_y: u32,
    /// The number of threads in the Z dimension. This should match the value in the shader.
    pub threadcount_z: u32,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPUColorTargetInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUColorTargetInfo {
    /// The texture that will be used as a color target by a render pass.
    pub texture: *mut GPUTexture,
    /// The mip level to use as a color target.
    pub mip_level: u32,
    /// The layer index or depth plane to use as a color target. This value is treated as a layer index on 2D array and cube textures, and as a depth plane on 3D textures.
    pub layer_or_depth_plane: u32,
    /// The color to clear the color target to at the start of the render pass. Ignored if GPU_LOADOP_CLEAR is not used.
    pub clear_color: FColor,
    /// What is done with the contents of the color target at the beginning of the render pass.
    pub load_op: GPULoadOp,
    /// What is done with the results of the render pass.
    pub store_op: GPUStoreOp,
    /// The texture that will receive the results of a multisample resolve operation. Ignored if a RESOLVE* store_op is not used.
    pub resolve_texture: *mut GPUTexture,
    /// The mip level of the resolve texture to use for the resolve operation. Ignored if a RESOLVE* store_op is not used.
    pub resolve_mip_level: u32,
    /// The layer index of the resolve texture to use for the resolve operation. Ignored if a RESOLVE* store_op is not used.
    pub resolve_layer: u32,
    /// true cycles the texture if the texture is bound and load_op is not LOAD
    pub cycle: bool,
    /// true cycles the resolve texture if the resolve texture is bound. Ignored if a RESOLVE* store_op is not used.
    pub cycle_resolve_texture: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `GPUDepthStencilTargetInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUDepthStencilTargetInfo {
    /// The texture that will be used as the depth stencil target by the render pass.
    pub texture: *mut GPUTexture,
    /// The value to clear the depth component to at the beginning of the render pass. Ignored if GPU_LOADOP_CLEAR is not used.
    pub clear_depth: f32,
    /// What is done with the depth contents at the beginning of the render pass.
    pub load_op: GPULoadOp,
    /// What is done with the depth results of the render pass.
    pub store_op: GPUStoreOp,
    /// What is done with the stencil contents at the beginning of the render pass.
    pub stencil_load_op: GPULoadOp,
    /// What is done with the stencil results of the render pass.
    pub stencil_store_op: GPUStoreOp,
    /// true cycles the texture if the texture is bound and any load ops are not LOAD
    pub cycle: bool,
    /// The value to clear the stencil component to at the beginning of the render pass. Ignored if GPU_LOADOP_CLEAR is not used.
    pub clear_stencil: u8,
    /// The mip level to use as the depth stencil target.
    pub mip_level: u8,
    /// The layer index to use as the depth stencil target.
    pub layer: u8,
}

/// SDL struct `GPUBlitInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBlitInfo {
    /// The source region for the blit.
    pub source: GPUBlitRegion,
    /// The destination region for the blit.
    pub destination: GPUBlitRegion,
    /// What is done with the contents of the destination before the blit.
    pub load_op: GPULoadOp,
    /// The color to clear the destination region to before the blit. Ignored if load_op is not GPU_LOADOP_CLEAR.
    pub clear_color: FColor,
    /// The flip mode for the source region.
    pub flip_mode: FlipMode,
    /// The filter mode used when blitting.
    pub filter: GPUFilter,
    /// true cycles the destination texture if it is already bound.
    pub cycle: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `GPUBufferBinding`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUBufferBinding {
    /// The buffer to bind. Must have been created with GPU_BUFFERUSAGE_VERTEX for BindGPUVertexBuffers, or GPU_BUFFERUSAGE_INDEX for BindGPUIndexBuffer.
    pub buffer: *mut GPUBuffer,
    /// The starting byte of the data to bind in the buffer.
    pub offset: u32,
}

/// SDL struct `GPUTextureSamplerBinding`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUTextureSamplerBinding {
    /// The texture to bind. Must have been created with GPU_TEXTUREUSAGE_SAMPLER.
    pub texture: *mut GPUTexture,
    /// The sampler to bind.
    pub sampler: *mut GPUSampler,
}

/// SDL struct `GPUStorageBufferReadWriteBinding`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUStorageBufferReadWriteBinding {
    /// The buffer to bind. Must have been created with GPU_BUFFERUSAGE_COMPUTE_STORAGE_WRITE.
    pub buffer: *mut GPUBuffer,
    /// true cycles the buffer if it is already bound.
    pub cycle: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `GPUStorageTextureReadWriteBinding`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUStorageTextureReadWriteBinding {
    /// The texture to bind. Must have been created with GPU_TEXTUREUSAGE_COMPUTE_STORAGE_WRITE or GPU_TEXTUREUSAGE_COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE.
    pub texture: *mut GPUTexture,
    /// The mip level index to bind.
    pub mip_level: u32,
    /// The layer index to bind.
    pub layer: u32,
    /// true cycles the texture if it is already bound.
    pub cycle: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL constant `PROP_GPU_DEVICE_CREATE_DEBUGMODE_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_DEBUGMODE_BOOLEAN: &str = "SDL.gpu.device.create.debugmode";

/// SDL constant `PROP_GPU_DEVICE_CREATE_PREFERLOWPOWER_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_PREFERLOWPOWER_BOOLEAN: &str =
    "SDL.gpu.device.create.preferlowpower";

/// SDL constant `PROP_GPU_DEVICE_CREATE_VERBOSE_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_VERBOSE_BOOLEAN: &str = "SDL.gpu.device.create.verbose";

/// SDL constant `PROP_GPU_DEVICE_CREATE_NAME_STRING`.
pub const PROP_GPU_DEVICE_CREATE_NAME_STRING: &str = "SDL.gpu.device.create.name";

/// SDL constant `PROP_GPU_DEVICE_CREATE_FEATURE_CLIP_DISTANCE_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_FEATURE_CLIP_DISTANCE_BOOLEAN: &str =
    "SDL.gpu.device.create.feature.clip_distance";

/// SDL constant `PROP_GPU_DEVICE_CREATE_FEATURE_DEPTH_CLAMPING_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_FEATURE_DEPTH_CLAMPING_BOOLEAN: &str =
    "SDL.gpu.device.create.feature.depth_clamping";

/// SDL constant `PROP_GPU_DEVICE_CREATE_FEATURE_INDIRECT_DRAW_FIRST_INSTANCE_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_FEATURE_INDIRECT_DRAW_FIRST_INSTANCE_BOOLEAN: &str =
    "SDL.gpu.device.create.feature.indirect_draw_first_instance";

/// SDL constant `PROP_GPU_DEVICE_CREATE_FEATURE_ANISOTROPY_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_FEATURE_ANISOTROPY_BOOLEAN: &str =
    "SDL.gpu.device.create.feature.anisotropy";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_PRIVATE_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_PRIVATE_BOOLEAN: &str =
    "SDL.gpu.device.create.shaders.private";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_SPIRV_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_SPIRV_BOOLEAN: &str =
    "SDL.gpu.device.create.shaders.spirv";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_DXBC_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_DXBC_BOOLEAN: &str = "SDL.gpu.device.create.shaders.dxbc";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_DXIL_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_DXIL_BOOLEAN: &str = "SDL.gpu.device.create.shaders.dxil";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_MSL_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_MSL_BOOLEAN: &str = "SDL.gpu.device.create.shaders.msl";

/// SDL constant `PROP_GPU_DEVICE_CREATE_SHADERS_METALLIB_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_SHADERS_METALLIB_BOOLEAN: &str =
    "SDL.gpu.device.create.shaders.metallib";

/// SDL constant `PROP_GPU_DEVICE_CREATE_D3D12_ALLOW_FEWER_RESOURCE_SLOTS_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_D3D12_ALLOW_FEWER_RESOURCE_SLOTS_BOOLEAN: &str =
    "SDL.gpu.device.create.d3d12.allowtier1resourcebinding";

/// SDL constant `PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING`.
pub const PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING: &str =
    "SDL.gpu.device.create.d3d12.semantic";

/// SDL constant `PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER`.
pub const PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER: &str =
    "SDL.gpu.device.create.d3d12.agility_sdk_version";

/// SDL constant `PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING`.
pub const PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING: &str =
    "SDL.gpu.device.create.d3d12.agility_sdk_path";

/// SDL constant `PROP_GPU_DEVICE_CREATE_VULKAN_REQUIRE_HARDWARE_ACCELERATION_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_VULKAN_REQUIRE_HARDWARE_ACCELERATION_BOOLEAN: &str =
    "SDL.gpu.device.create.vulkan.requirehardwareacceleration";

/// SDL constant `PROP_GPU_DEVICE_CREATE_VULKAN_OPTIONS_POINTER`.
pub const PROP_GPU_DEVICE_CREATE_VULKAN_OPTIONS_POINTER: &str =
    "SDL.gpu.device.create.vulkan.options";

/// SDL constant `PROP_GPU_DEVICE_CREATE_METAL_ALLOW_MACFAMILY1_BOOLEAN`.
pub const PROP_GPU_DEVICE_CREATE_METAL_ALLOW_MACFAMILY1_BOOLEAN: &str =
    "SDL.gpu.device.create.metal.allowmacfamily1";

/// SDL struct `GPUVulkanOptions`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPUVulkanOptions {
    /// The Vulkan API version to request for the instance. Use Vulkan's VK_MAKE_VERSION or VK_MAKE_API_VERSION.
    pub vulkan_api_version: u32,
    /// Pointer to the first element of a chain of Vulkan feature structs. (Requires API version 1.1 or higher.)
    pub feature_list: *mut c_void,
    /// Pointer to a VkPhysicalDeviceFeatures struct to enable additional Vulkan 1.0 features.
    pub vulkan_10_physical_device_features: *mut c_void,
    /// Number of additional device extensions to require.
    pub device_extension_count: u32,
    /// Pointer to a list of additional device extensions to require.
    pub device_extension_names: *mut *const c_char,
    /// Number of additional instance extensions to require.
    pub instance_extension_count: u32,
    /// Pointer to a list of additional instance extensions to require.
    pub instance_extension_names: *mut *const c_char,
}

/// SDL constant `PROP_GPU_COMPUTEPIPELINE_CREATE_NAME_STRING`.
pub const PROP_GPU_COMPUTEPIPELINE_CREATE_NAME_STRING: &str = "SDL.gpu.computepipeline.create.name";

/// SDL constant `PROP_GPU_GRAPHICSPIPELINE_CREATE_NAME_STRING`.
pub const PROP_GPU_GRAPHICSPIPELINE_CREATE_NAME_STRING: &str =
    "SDL.gpu.graphicspipeline.create.name";

/// SDL constant `PROP_GPU_SAMPLER_CREATE_NAME_STRING`.
pub const PROP_GPU_SAMPLER_CREATE_NAME_STRING: &str = "SDL.gpu.sampler.create.name";

/// SDL constant `PROP_GPU_SHADER_CREATE_NAME_STRING`.
pub const PROP_GPU_SHADER_CREATE_NAME_STRING: &str = "SDL.gpu.shader.create.name";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_R_FLOAT`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_R_FLOAT: &str =
    "SDL.gpu.texture.create.d3d12.clear.r";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_G_FLOAT`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_G_FLOAT: &str =
    "SDL.gpu.texture.create.d3d12.clear.g";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_B_FLOAT`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_B_FLOAT: &str =
    "SDL.gpu.texture.create.d3d12.clear.b";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_A_FLOAT`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_A_FLOAT: &str =
    "SDL.gpu.texture.create.d3d12.clear.a";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_DEPTH_FLOAT`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_DEPTH_FLOAT: &str =
    "SDL.gpu.texture.create.d3d12.clear.depth";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_STENCIL_NUMBER`.
pub const PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_STENCIL_NUMBER: &str =
    "SDL.gpu.texture.create.d3d12.clear.stencil";

/// SDL constant `PROP_GPU_TEXTURE_CREATE_NAME_STRING`.
pub const PROP_GPU_TEXTURE_CREATE_NAME_STRING: &str = "SDL.gpu.texture.create.name";

/// SDL constant `PROP_GPU_BUFFER_CREATE_NAME_STRING`.
pub const PROP_GPU_BUFFER_CREATE_NAME_STRING: &str = "SDL.gpu.buffer.create.name";

/// SDL constant `PROP_GPU_TRANSFERBUFFER_CREATE_NAME_STRING`.
pub const PROP_GPU_TRANSFERBUFFER_CREATE_NAME_STRING: &str = "SDL.gpu.transferbuffer.create.name";

/// SDL constant `PROP_GPU_DEVICE_NAME_STRING`.
pub const PROP_GPU_DEVICE_NAME_STRING: &str = "SDL.gpu.device.name";

/// SDL constant `PROP_GPU_DEVICE_DRIVER_NAME_STRING`.
pub const PROP_GPU_DEVICE_DRIVER_NAME_STRING: &str = "SDL.gpu.device.driver_name";

/// SDL constant `PROP_GPU_DEVICE_DRIVER_VERSION_STRING`.
pub const PROP_GPU_DEVICE_DRIVER_VERSION_STRING: &str = "SDL.gpu.device.driver_version";

/// SDL constant `PROP_GPU_DEVICE_DRIVER_INFO_STRING`.
pub const PROP_GPU_DEVICE_DRIVER_INFO_STRING: &str = "SDL.gpu.device.driver_info";

unsafe extern "C" {
    /// SDL C binding `SDL_GPUSupportsShaderFormats`.
    #[link_name = "SDL_GPUSupportsShaderFormats"]
    pub fn GPUSupportsShaderFormats(format_flags: GPUShaderFormat, name: *const c_char) -> bool;
    /// SDL C binding `SDL_GPUSupportsProperties`.
    #[link_name = "SDL_GPUSupportsProperties"]
    pub fn GPUSupportsProperties(props: PropertiesID) -> bool;
    /// SDL C binding `SDL_CreateGPUDevice`.
    #[link_name = "SDL_CreateGPUDevice"]
    pub fn CreateGPUDevice(
        format_flags: GPUShaderFormat,
        debug_mode: bool,
        name: *const c_char,
    ) -> *mut GPUDevice;
    /// SDL C binding `SDL_CreateGPUDeviceWithProperties`.
    #[link_name = "SDL_CreateGPUDeviceWithProperties"]
    pub fn CreateGPUDeviceWithProperties(props: PropertiesID) -> *mut GPUDevice;
    /// SDL C binding `SDL_DestroyGPUDevice`.
    #[link_name = "SDL_DestroyGPUDevice"]
    pub fn DestroyGPUDevice(device: *mut GPUDevice);
    /// SDL C binding `SDL_GetNumGPUDrivers`.
    #[link_name = "SDL_GetNumGPUDrivers"]
    pub fn GetNumGPUDrivers() -> c_int;
    /// SDL C binding `SDL_GetGPUDriver`.
    #[link_name = "SDL_GetGPUDriver"]
    pub fn GetGPUDriver(index: c_int) -> *const c_char;
    /// SDL C binding `SDL_GetGPUDeviceDriver`.
    #[link_name = "SDL_GetGPUDeviceDriver"]
    pub fn GetGPUDeviceDriver(device: *mut GPUDevice) -> *const c_char;
    /// SDL C binding `SDL_GetGPUShaderFormats`.
    #[link_name = "SDL_GetGPUShaderFormats"]
    pub fn GetGPUShaderFormats(device: *mut GPUDevice) -> GPUShaderFormat;
    /// SDL C binding `SDL_GetGPUDeviceProperties`.
    #[link_name = "SDL_GetGPUDeviceProperties"]
    pub fn GetGPUDeviceProperties(device: *mut GPUDevice) -> PropertiesID;
    /// SDL C binding `SDL_CreateGPUComputePipeline`.
    #[link_name = "SDL_CreateGPUComputePipeline"]
    pub fn CreateGPUComputePipeline(
        device: *mut GPUDevice,
        createinfo: *mut GPUComputePipelineCreateInfo,
    ) -> *mut GPUComputePipeline;
    /// SDL C binding `SDL_CreateGPUGraphicsPipeline`.
    #[link_name = "SDL_CreateGPUGraphicsPipeline"]
    pub fn CreateGPUGraphicsPipeline(
        device: *mut GPUDevice,
        createinfo: *mut GPUGraphicsPipelineCreateInfo,
    ) -> *mut GPUGraphicsPipeline;
    /// SDL C binding `SDL_CreateGPUSampler`.
    #[link_name = "SDL_CreateGPUSampler"]
    pub fn CreateGPUSampler(
        device: *mut GPUDevice,
        createinfo: *mut GPUSamplerCreateInfo,
    ) -> *mut GPUSampler;
    /// SDL C binding `SDL_CreateGPUShader`.
    #[link_name = "SDL_CreateGPUShader"]
    pub fn CreateGPUShader(
        device: *mut GPUDevice,
        createinfo: *mut GPUShaderCreateInfo,
    ) -> *mut GPUShader;
    /// SDL C binding `SDL_CreateGPUTexture`.
    #[link_name = "SDL_CreateGPUTexture"]
    pub fn CreateGPUTexture(
        device: *mut GPUDevice,
        createinfo: *mut GPUTextureCreateInfo,
    ) -> *mut GPUTexture;
    /// SDL C binding `SDL_CreateGPUBuffer`.
    #[link_name = "SDL_CreateGPUBuffer"]
    pub fn CreateGPUBuffer(
        device: *mut GPUDevice,
        createinfo: *mut GPUBufferCreateInfo,
    ) -> *mut GPUBuffer;
    /// SDL C binding `SDL_CreateGPUTransferBuffer`.
    #[link_name = "SDL_CreateGPUTransferBuffer"]
    pub fn CreateGPUTransferBuffer(
        device: *mut GPUDevice,
        createinfo: *mut GPUTransferBufferCreateInfo,
    ) -> *mut GPUTransferBuffer;
    /// SDL C binding `SDL_SetGPUBufferName`.
    #[link_name = "SDL_SetGPUBufferName"]
    pub fn SetGPUBufferName(device: *mut GPUDevice, buffer: *mut GPUBuffer, text: *const c_char);
    /// SDL C binding `SDL_SetGPUTextureName`.
    #[link_name = "SDL_SetGPUTextureName"]
    pub fn SetGPUTextureName(device: *mut GPUDevice, texture: *mut GPUTexture, text: *const c_char);
    /// SDL C binding `SDL_InsertGPUDebugLabel`.
    #[link_name = "SDL_InsertGPUDebugLabel"]
    pub fn InsertGPUDebugLabel(command_buffer: *mut GPUCommandBuffer, text: *const c_char);
    /// SDL C binding `SDL_PushGPUDebugGroup`.
    #[link_name = "SDL_PushGPUDebugGroup"]
    pub fn PushGPUDebugGroup(command_buffer: *mut GPUCommandBuffer, name: *const c_char);
    /// SDL C binding `SDL_PopGPUDebugGroup`.
    #[link_name = "SDL_PopGPUDebugGroup"]
    pub fn PopGPUDebugGroup(command_buffer: *mut GPUCommandBuffer);
    /// SDL C binding `SDL_ReleaseGPUTexture`.
    #[link_name = "SDL_ReleaseGPUTexture"]
    pub fn ReleaseGPUTexture(device: *mut GPUDevice, texture: *mut GPUTexture);
    /// SDL C binding `SDL_ReleaseGPUSampler`.
    #[link_name = "SDL_ReleaseGPUSampler"]
    pub fn ReleaseGPUSampler(device: *mut GPUDevice, sampler: *mut GPUSampler);
    /// SDL C binding `SDL_ReleaseGPUBuffer`.
    #[link_name = "SDL_ReleaseGPUBuffer"]
    pub fn ReleaseGPUBuffer(device: *mut GPUDevice, buffer: *mut GPUBuffer);
    /// SDL C binding `SDL_ReleaseGPUTransferBuffer`.
    #[link_name = "SDL_ReleaseGPUTransferBuffer"]
    pub fn ReleaseGPUTransferBuffer(
        device: *mut GPUDevice,
        transfer_buffer: *mut GPUTransferBuffer,
    );
    /// SDL C binding `SDL_ReleaseGPUComputePipeline`.
    #[link_name = "SDL_ReleaseGPUComputePipeline"]
    pub fn ReleaseGPUComputePipeline(
        device: *mut GPUDevice,
        compute_pipeline: *mut GPUComputePipeline,
    );
    /// SDL C binding `SDL_ReleaseGPUShader`.
    #[link_name = "SDL_ReleaseGPUShader"]
    pub fn ReleaseGPUShader(device: *mut GPUDevice, shader: *mut GPUShader);
    /// SDL C binding `SDL_ReleaseGPUGraphicsPipeline`.
    #[link_name = "SDL_ReleaseGPUGraphicsPipeline"]
    pub fn ReleaseGPUGraphicsPipeline(
        device: *mut GPUDevice,
        graphics_pipeline: *mut GPUGraphicsPipeline,
    );
    /// SDL C binding `SDL_AcquireGPUCommandBuffer`.
    #[link_name = "SDL_AcquireGPUCommandBuffer"]
    pub fn AcquireGPUCommandBuffer(device: *mut GPUDevice) -> *mut GPUCommandBuffer;
    /// SDL C binding `SDL_PushGPUVertexUniformData`.
    #[link_name = "SDL_PushGPUVertexUniformData"]
    pub fn PushGPUVertexUniformData(
        command_buffer: *mut GPUCommandBuffer,
        slot_index: u32,
        data: *mut c_void,
        length: u32,
    );
    /// SDL C binding `SDL_PushGPUFragmentUniformData`.
    #[link_name = "SDL_PushGPUFragmentUniformData"]
    pub fn PushGPUFragmentUniformData(
        command_buffer: *mut GPUCommandBuffer,
        slot_index: u32,
        data: *mut c_void,
        length: u32,
    );
    /// SDL C binding `SDL_PushGPUComputeUniformData`.
    #[link_name = "SDL_PushGPUComputeUniformData"]
    pub fn PushGPUComputeUniformData(
        command_buffer: *mut GPUCommandBuffer,
        slot_index: u32,
        data: *mut c_void,
        length: u32,
    );
    /// SDL C binding `SDL_BeginGPURenderPass`.
    #[link_name = "SDL_BeginGPURenderPass"]
    pub fn BeginGPURenderPass(
        command_buffer: *mut GPUCommandBuffer,
        color_target_infos: *mut GPUColorTargetInfo,
        num_color_targets: u32,
        depth_stencil_target_info: *mut GPUDepthStencilTargetInfo,
    ) -> *mut GPURenderPass;
    /// SDL C binding `SDL_BindGPUGraphicsPipeline`.
    #[link_name = "SDL_BindGPUGraphicsPipeline"]
    pub fn BindGPUGraphicsPipeline(
        render_pass: *mut GPURenderPass,
        graphics_pipeline: *mut GPUGraphicsPipeline,
    );
    /// SDL C binding `SDL_SetGPUViewport`.
    #[link_name = "SDL_SetGPUViewport"]
    pub fn SetGPUViewport(render_pass: *mut GPURenderPass, viewport: *mut GPUViewport);
    /// SDL C binding `SDL_SetGPUScissor`.
    #[link_name = "SDL_SetGPUScissor"]
    pub fn SetGPUScissor(render_pass: *mut GPURenderPass, scissor: *mut Rect);
    /// SDL C binding `SDL_SetGPUBlendConstants`.
    #[link_name = "SDL_SetGPUBlendConstants"]
    pub fn SetGPUBlendConstants(render_pass: *mut GPURenderPass, blend_constants: FColor);
    /// SDL C binding `SDL_SetGPUStencilReference`.
    #[link_name = "SDL_SetGPUStencilReference"]
    pub fn SetGPUStencilReference(render_pass: *mut GPURenderPass, reference: u8);
    /// SDL C binding `SDL_BindGPUVertexBuffers`.
    #[link_name = "SDL_BindGPUVertexBuffers"]
    pub fn BindGPUVertexBuffers(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        bindings: *mut GPUBufferBinding,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUIndexBuffer`.
    #[link_name = "SDL_BindGPUIndexBuffer"]
    pub fn BindGPUIndexBuffer(
        render_pass: *mut GPURenderPass,
        binding: *mut GPUBufferBinding,
        index_element_size: GPUIndexElementSize,
    );
    /// SDL C binding `SDL_BindGPUVertexSamplers`.
    #[link_name = "SDL_BindGPUVertexSamplers"]
    pub fn BindGPUVertexSamplers(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        texture_sampler_bindings: *mut GPUTextureSamplerBinding,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUVertexStorageTextures`.
    #[link_name = "SDL_BindGPUVertexStorageTextures"]
    pub fn BindGPUVertexStorageTextures(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        storage_textures: *mut *mut GPUTexture,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUVertexStorageBuffers`.
    #[link_name = "SDL_BindGPUVertexStorageBuffers"]
    pub fn BindGPUVertexStorageBuffers(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        storage_buffers: *mut *mut GPUBuffer,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUFragmentSamplers`.
    #[link_name = "SDL_BindGPUFragmentSamplers"]
    pub fn BindGPUFragmentSamplers(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        texture_sampler_bindings: *mut GPUTextureSamplerBinding,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUFragmentStorageTextures`.
    #[link_name = "SDL_BindGPUFragmentStorageTextures"]
    pub fn BindGPUFragmentStorageTextures(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        storage_textures: *mut *mut GPUTexture,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUFragmentStorageBuffers`.
    #[link_name = "SDL_BindGPUFragmentStorageBuffers"]
    pub fn BindGPUFragmentStorageBuffers(
        render_pass: *mut GPURenderPass,
        first_slot: u32,
        storage_buffers: *mut *mut GPUBuffer,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_DrawGPUIndexedPrimitives`.
    #[link_name = "SDL_DrawGPUIndexedPrimitives"]
    pub fn DrawGPUIndexedPrimitives(
        render_pass: *mut GPURenderPass,
        num_indices: u32,
        num_instances: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    );
    /// SDL C binding `SDL_DrawGPUPrimitives`.
    #[link_name = "SDL_DrawGPUPrimitives"]
    pub fn DrawGPUPrimitives(
        render_pass: *mut GPURenderPass,
        num_vertices: u32,
        num_instances: u32,
        first_vertex: u32,
        first_instance: u32,
    );
    /// SDL C binding `SDL_DrawGPUPrimitivesIndirect`.
    #[link_name = "SDL_DrawGPUPrimitivesIndirect"]
    pub fn DrawGPUPrimitivesIndirect(
        render_pass: *mut GPURenderPass,
        buffer: *mut GPUBuffer,
        offset: u32,
        draw_count: u32,
    );
    /// SDL C binding `SDL_DrawGPUIndexedPrimitivesIndirect`.
    #[link_name = "SDL_DrawGPUIndexedPrimitivesIndirect"]
    pub fn DrawGPUIndexedPrimitivesIndirect(
        render_pass: *mut GPURenderPass,
        buffer: *mut GPUBuffer,
        offset: u32,
        draw_count: u32,
    );
    /// SDL C binding `SDL_EndGPURenderPass`.
    #[link_name = "SDL_EndGPURenderPass"]
    pub fn EndGPURenderPass(render_pass: *mut GPURenderPass);
    /// SDL C binding `SDL_BeginGPUComputePass`.
    #[link_name = "SDL_BeginGPUComputePass"]
    pub fn BeginGPUComputePass(
        command_buffer: *mut GPUCommandBuffer,
        storage_texture_bindings: *mut GPUStorageTextureReadWriteBinding,
        num_storage_texture_bindings: u32,
        storage_buffer_bindings: *mut GPUStorageBufferReadWriteBinding,
        num_storage_buffer_bindings: u32,
    ) -> *mut GPUComputePass;
    /// SDL C binding `SDL_BindGPUComputePipeline`.
    #[link_name = "SDL_BindGPUComputePipeline"]
    pub fn BindGPUComputePipeline(
        compute_pass: *mut GPUComputePass,
        compute_pipeline: *mut GPUComputePipeline,
    );
    /// SDL C binding `SDL_BindGPUComputeSamplers`.
    #[link_name = "SDL_BindGPUComputeSamplers"]
    pub fn BindGPUComputeSamplers(
        compute_pass: *mut GPUComputePass,
        first_slot: u32,
        texture_sampler_bindings: *mut GPUTextureSamplerBinding,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUComputeStorageTextures`.
    #[link_name = "SDL_BindGPUComputeStorageTextures"]
    pub fn BindGPUComputeStorageTextures(
        compute_pass: *mut GPUComputePass,
        first_slot: u32,
        storage_textures: *mut *mut GPUTexture,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_BindGPUComputeStorageBuffers`.
    #[link_name = "SDL_BindGPUComputeStorageBuffers"]
    pub fn BindGPUComputeStorageBuffers(
        compute_pass: *mut GPUComputePass,
        first_slot: u32,
        storage_buffers: *mut *mut GPUBuffer,
        num_bindings: u32,
    );
    /// SDL C binding `SDL_DispatchGPUCompute`.
    #[link_name = "SDL_DispatchGPUCompute"]
    pub fn DispatchGPUCompute(
        compute_pass: *mut GPUComputePass,
        groupcount_x: u32,
        groupcount_y: u32,
        groupcount_z: u32,
    );
    /// SDL C binding `SDL_DispatchGPUComputeIndirect`.
    #[link_name = "SDL_DispatchGPUComputeIndirect"]
    pub fn DispatchGPUComputeIndirect(
        compute_pass: *mut GPUComputePass,
        buffer: *mut GPUBuffer,
        offset: u32,
    );
    /// SDL C binding `SDL_EndGPUComputePass`.
    #[link_name = "SDL_EndGPUComputePass"]
    pub fn EndGPUComputePass(compute_pass: *mut GPUComputePass);
    /// SDL C binding `SDL_MapGPUTransferBuffer`.
    #[link_name = "SDL_MapGPUTransferBuffer"]
    pub fn MapGPUTransferBuffer(
        device: *mut GPUDevice,
        transfer_buffer: *mut GPUTransferBuffer,
        cycle: bool,
    ) -> *mut c_void;
    /// SDL C binding `SDL_UnmapGPUTransferBuffer`.
    #[link_name = "SDL_UnmapGPUTransferBuffer"]
    pub fn UnmapGPUTransferBuffer(device: *mut GPUDevice, transfer_buffer: *mut GPUTransferBuffer);
    /// SDL C binding `SDL_BeginGPUCopyPass`.
    #[link_name = "SDL_BeginGPUCopyPass"]
    pub fn BeginGPUCopyPass(command_buffer: *mut GPUCommandBuffer) -> *mut GPUCopyPass;
    /// SDL C binding `SDL_UploadToGPUTexture`.
    #[link_name = "SDL_UploadToGPUTexture"]
    pub fn UploadToGPUTexture(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUTextureTransferInfo,
        destination: *mut GPUTextureRegion,
        cycle: bool,
    );
    /// SDL C binding `SDL_UploadToGPUBuffer`.
    #[link_name = "SDL_UploadToGPUBuffer"]
    pub fn UploadToGPUBuffer(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUTransferBufferLocation,
        destination: *mut GPUBufferRegion,
        cycle: bool,
    );
    /// SDL C binding `SDL_CopyGPUTextureToTexture`.
    #[link_name = "SDL_CopyGPUTextureToTexture"]
    pub fn CopyGPUTextureToTexture(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUTextureLocation,
        destination: *mut GPUTextureLocation,
        w: u32,
        h: u32,
        d: u32,
        cycle: bool,
    );
    /// SDL C binding `SDL_CopyGPUBufferToBuffer`.
    #[link_name = "SDL_CopyGPUBufferToBuffer"]
    pub fn CopyGPUBufferToBuffer(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUBufferLocation,
        destination: *mut GPUBufferLocation,
        size: u32,
        cycle: bool,
    );
    /// SDL C binding `SDL_DownloadFromGPUTexture`.
    #[link_name = "SDL_DownloadFromGPUTexture"]
    pub fn DownloadFromGPUTexture(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUTextureRegion,
        destination: *mut GPUTextureTransferInfo,
    );
    /// SDL C binding `SDL_DownloadFromGPUBuffer`.
    #[link_name = "SDL_DownloadFromGPUBuffer"]
    pub fn DownloadFromGPUBuffer(
        copy_pass: *mut GPUCopyPass,
        source: *mut GPUBufferRegion,
        destination: *mut GPUTransferBufferLocation,
    );
    /// SDL C binding `SDL_EndGPUCopyPass`.
    #[link_name = "SDL_EndGPUCopyPass"]
    pub fn EndGPUCopyPass(copy_pass: *mut GPUCopyPass);
    /// SDL C binding `SDL_GenerateMipmapsForGPUTexture`.
    #[link_name = "SDL_GenerateMipmapsForGPUTexture"]
    pub fn GenerateMipmapsForGPUTexture(
        command_buffer: *mut GPUCommandBuffer,
        texture: *mut GPUTexture,
    );
    /// SDL C binding `SDL_BlitGPUTexture`.
    #[link_name = "SDL_BlitGPUTexture"]
    pub fn BlitGPUTexture(command_buffer: *mut GPUCommandBuffer, info: *mut GPUBlitInfo);
    /// SDL C binding `SDL_WindowSupportsGPUSwapchainComposition`.
    #[link_name = "SDL_WindowSupportsGPUSwapchainComposition"]
    pub fn WindowSupportsGPUSwapchainComposition(
        device: *mut GPUDevice,
        window: *mut Window,
        swapchain_composition: GPUSwapchainComposition,
    ) -> bool;
    /// SDL C binding `SDL_WindowSupportsGPUPresentMode`.
    #[link_name = "SDL_WindowSupportsGPUPresentMode"]
    pub fn WindowSupportsGPUPresentMode(
        device: *mut GPUDevice,
        window: *mut Window,
        present_mode: GPUPresentMode,
    ) -> bool;
    /// SDL C binding `SDL_ClaimWindowForGPUDevice`.
    #[link_name = "SDL_ClaimWindowForGPUDevice"]
    pub fn ClaimWindowForGPUDevice(device: *mut GPUDevice, window: *mut Window) -> bool;
    /// SDL C binding `SDL_ReleaseWindowFromGPUDevice`.
    #[link_name = "SDL_ReleaseWindowFromGPUDevice"]
    pub fn ReleaseWindowFromGPUDevice(device: *mut GPUDevice, window: *mut Window);
    /// SDL C binding `SDL_SetGPUSwapchainParameters`.
    #[link_name = "SDL_SetGPUSwapchainParameters"]
    pub fn SetGPUSwapchainParameters(
        device: *mut GPUDevice,
        window: *mut Window,
        swapchain_composition: GPUSwapchainComposition,
        present_mode: GPUPresentMode,
    ) -> bool;
    /// SDL C binding `SDL_SetGPUAllowedFramesInFlight`.
    #[link_name = "SDL_SetGPUAllowedFramesInFlight"]
    pub fn SetGPUAllowedFramesInFlight(
        device: *mut GPUDevice,
        allowed_frames_in_flight: u32,
    ) -> bool;
    /// SDL C binding `SDL_GetGPUSwapchainTextureFormat`.
    #[link_name = "SDL_GetGPUSwapchainTextureFormat"]
    pub fn GetGPUSwapchainTextureFormat(
        device: *mut GPUDevice,
        window: *mut Window,
    ) -> GPUTextureFormat;
    /// SDL C binding `SDL_AcquireGPUSwapchainTexture`.
    #[link_name = "SDL_AcquireGPUSwapchainTexture"]
    pub fn AcquireGPUSwapchainTexture(
        command_buffer: *mut GPUCommandBuffer,
        window: *mut Window,
        swapchain_texture: *mut *mut GPUTexture,
        swapchain_texture_width: *mut u32,
        swapchain_texture_height: *mut u32,
    ) -> bool;
    /// SDL C binding `SDL_WaitForGPUSwapchain`.
    #[link_name = "SDL_WaitForGPUSwapchain"]
    pub fn WaitForGPUSwapchain(device: *mut GPUDevice, window: *mut Window) -> bool;
    /// SDL C binding `SDL_WaitAndAcquireGPUSwapchainTexture`.
    #[link_name = "SDL_WaitAndAcquireGPUSwapchainTexture"]
    pub fn WaitAndAcquireGPUSwapchainTexture(
        command_buffer: *mut GPUCommandBuffer,
        window: *mut Window,
        swapchain_texture: *mut *mut GPUTexture,
        swapchain_texture_width: *mut u32,
        swapchain_texture_height: *mut u32,
    ) -> bool;
    /// SDL C binding `SDL_SubmitGPUCommandBuffer`.
    #[link_name = "SDL_SubmitGPUCommandBuffer"]
    pub fn SubmitGPUCommandBuffer(command_buffer: *mut GPUCommandBuffer) -> bool;
    /// SDL C binding `SDL_SubmitGPUCommandBufferAndAcquireFence`.
    #[link_name = "SDL_SubmitGPUCommandBufferAndAcquireFence"]
    pub fn SubmitGPUCommandBufferAndAcquireFence(
        command_buffer: *mut GPUCommandBuffer,
    ) -> *mut GPUFence;
    /// SDL C binding `SDL_CancelGPUCommandBuffer`.
    #[link_name = "SDL_CancelGPUCommandBuffer"]
    pub fn CancelGPUCommandBuffer(command_buffer: *mut GPUCommandBuffer) -> bool;
    /// SDL C binding `SDL_WaitForGPUIdle`.
    #[link_name = "SDL_WaitForGPUIdle"]
    pub fn WaitForGPUIdle(device: *mut GPUDevice) -> bool;
    /// SDL C binding `SDL_WaitForGPUFences`.
    #[link_name = "SDL_WaitForGPUFences"]
    pub fn WaitForGPUFences(
        device: *mut GPUDevice,
        wait_all: bool,
        fences: *mut *mut GPUFence,
        num_fences: u32,
    ) -> bool;
    /// SDL C binding `SDL_QueryGPUFence`.
    #[link_name = "SDL_QueryGPUFence"]
    pub fn QueryGPUFence(device: *mut GPUDevice, fence: *mut GPUFence) -> bool;
    /// SDL C binding `SDL_ReleaseGPUFence`.
    #[link_name = "SDL_ReleaseGPUFence"]
    pub fn ReleaseGPUFence(device: *mut GPUDevice, fence: *mut GPUFence);
    /// SDL C binding `SDL_GPUTextureFormatTexelBlockSize`.
    #[link_name = "SDL_GPUTextureFormatTexelBlockSize"]
    pub fn GPUTextureFormatTexelBlockSize(format: GPUTextureFormat) -> u32;
    /// SDL C binding `SDL_GPUTextureSupportsFormat`.
    #[link_name = "SDL_GPUTextureSupportsFormat"]
    pub fn GPUTextureSupportsFormat(
        device: *mut GPUDevice,
        format: GPUTextureFormat,
        r#type: GPUTextureType,
        usage: GPUTextureUsageFlags,
    ) -> bool;
    /// SDL C binding `SDL_GPUTextureSupportsSampleCount`.
    #[link_name = "SDL_GPUTextureSupportsSampleCount"]
    pub fn GPUTextureSupportsSampleCount(
        device: *mut GPUDevice,
        format: GPUTextureFormat,
        sample_count: GPUSampleCount,
    ) -> bool;
    /// SDL C binding `SDL_CalculateGPUTextureFormatSize`.
    #[link_name = "SDL_CalculateGPUTextureFormatSize"]
    pub fn CalculateGPUTextureFormatSize(
        format: GPUTextureFormat,
        width: u32,
        height: u32,
        depth_or_layer_count: u32,
    ) -> u32;
    /// SDL C binding `SDL_GetPixelFormatFromGPUTextureFormat`.
    #[link_name = "SDL_GetPixelFormatFromGPUTextureFormat"]
    pub fn GetPixelFormatFromGPUTextureFormat(format: GPUTextureFormat) -> PixelFormat;
    /// SDL C binding `SDL_GetGPUTextureFormatFromPixelFormat`.
    #[link_name = "SDL_GetGPUTextureFormatFromPixelFormat"]
    pub fn GetGPUTextureFormatFromPixelFormat(format: PixelFormat) -> GPUTextureFormat;
    /// SDL C binding `SDL_GDKSuspendGPU`.
    #[link_name = "SDL_GDKSuspendGPU"]
    pub fn GDKSuspendGPU(device: *mut GPUDevice);
    /// SDL C binding `SDL_GDKResumeGPU`.
    #[link_name = "SDL_GDKResumeGPU"]
    pub fn GDKResumeGPU(device: *mut GPUDevice);
}
