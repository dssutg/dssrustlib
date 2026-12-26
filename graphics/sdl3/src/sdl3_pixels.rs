use crate::*;

/// SDL constant `ALPHA_OPAQUE`.
pub const ALPHA_OPAQUE: u8 = 255;

/// SDL constant `ALPHA_OPAQUE_FLOAT`.
pub const ALPHA_OPAQUE_FLOAT: f32 = 1.0;

/// SDL constant `ALPHA_TRANSPARENT`.
pub const ALPHA_TRANSPARENT: u8 = 0;

/// SDL constant `ALPHA_TRANSPARENT_FLOAT`.
pub const ALPHA_TRANSPARENT_FLOAT: f32 = 0.0;

/// SDL enum `PixelType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PixelType {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `INDEX1`.
    INDEX1 = 1,
    /// Enumerator `INDEX4`.
    INDEX4 = 2,
    /// Enumerator `INDEX8`.
    INDEX8 = 3,
    /// Enumerator `PACKED8`.
    PACKED8 = 4,
    /// Enumerator `PACKED16`.
    PACKED16 = 5,
    /// Enumerator `PACKED32`.
    PACKED32 = 6,
    /// Enumerator `ARRAYU8`.
    ARRAYU8 = 7,
    /// Enumerator `ARRAYU16`.
    ARRAYU16 = 8,
    /// Enumerator `ARRAYU32`.
    ARRAYU32 = 9,
    /// Enumerator `ARRAYF16`.
    ARRAYF16 = 10,
    /// Enumerator `ARRAYF32`.
    ARRAYF32 = 11,
    /// appended at the end for compatibility with sdl2-compat:
    INDEX2 = 12,
}

/// SDL enum `BitmapOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum BitmapOrder {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `ORDER_4321`.
    ORDER_4321 = 1,
    /// Enumerator `ORDER_1234`.
    ORDER_1234 = 2,
}

/// SDL enum `PackedOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PackedOrder {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `XRGB`.
    XRGB = 1,
    /// Enumerator `RGBX`.
    RGBX = 2,
    /// Enumerator `ARGB`.
    ARGB = 3,
    /// Enumerator `RGBA`.
    RGBA = 4,
    /// Enumerator `XBGR`.
    XBGR = 5,
    /// Enumerator `BGRX`.
    BGRX = 6,
    /// Enumerator `ABGR`.
    ABGR = 7,
    /// Enumerator `BGRA`.
    BGRA = 8,
}

/// SDL enum `ArrayOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ArrayOrder {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `RGB`.
    RGB = 1,
    /// Enumerator `RGBA`.
    RGBA = 2,
    /// Enumerator `ARGB`.
    ARGB = 3,
    /// Enumerator `BGR`.
    BGR = 4,
    /// Enumerator `BGRA`.
    BGRA = 5,
    /// Enumerator `ABGR`.
    ABGR = 6,
}

/// SDL enum `PackedLayout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PackedLayout {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `LAYOUT_332`.
    LAYOUT_332 = 1,
    /// Enumerator `LAYOUT_4444`.
    LAYOUT_4444 = 2,
    /// Enumerator `LAYOUT_1555`.
    LAYOUT_1555 = 3,
    /// Enumerator `LAYOUT_5551`.
    LAYOUT_5551 = 4,
    /// Enumerator `LAYOUT_565`.
    LAYOUT_565 = 5,
    /// Enumerator `LAYOUT_8888`.
    LAYOUT_8888 = 6,
    /// Enumerator `LAYOUT_2101010`.
    LAYOUT_2101010 = 7,
    /// Enumerator `LAYOUT_1010102`.
    LAYOUT_1010102 = 8,
}

/// SDL enum `PixelFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PixelFormat {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `INDEX1LSB`.
    INDEX1LSB = 286261504,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX1, SDL_BITMAPORDER_4321, 0, 1, 0),
    INDEX1MSB = 287310080,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX1, SDL_BITMAPORDER_1234, 0, 1, 0),
    INDEX2LSB = 470811136,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX2, SDL_BITMAPORDER_4321, 0, 2, 0),
    INDEX2MSB = 471859712,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX2, SDL_BITMAPORDER_1234, 0, 2, 0),
    INDEX4LSB = 303039488,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX4, SDL_BITMAPORDER_4321, 0, 4, 0),
    INDEX4MSB = 304088064,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX4, SDL_BITMAPORDER_1234, 0, 4, 0),
    INDEX8 = 318769153,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_INDEX8, 0, 0, 8, 1),
    RGB332 = 336660481,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED8, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_332, 8, 1),
    XRGB4444 = 353504258,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_4444, 12, 2),
    XBGR4444 = 357698562,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XBGR, SDL_PACKEDLAYOUT_4444, 12, 2),
    XRGB1555 = 353570562,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_1555, 15, 2),
    XBGR1555 = 357764866,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XBGR, SDL_PACKEDLAYOUT_1555, 15, 2),
    ARGB4444 = 355602434,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_ARGB, SDL_PACKEDLAYOUT_4444, 16, 2),
    RGBA4444 = 356651010,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_RGBA, SDL_PACKEDLAYOUT_4444, 16, 2),
    ABGR4444 = 359796738,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_ABGR, SDL_PACKEDLAYOUT_4444, 16, 2),
    BGRA4444 = 360845314,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_BGRA, SDL_PACKEDLAYOUT_4444, 16, 2),
    ARGB1555 = 355667970,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_ARGB, SDL_PACKEDLAYOUT_1555, 16, 2),
    RGBA5551 = 356782082,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_RGBA, SDL_PACKEDLAYOUT_5551, 16, 2),
    ABGR1555 = 359862274,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_ABGR, SDL_PACKEDLAYOUT_1555, 16, 2),
    BGRA5551 = 360976386,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_BGRA, SDL_PACKEDLAYOUT_5551, 16, 2),
    RGB565 = 353701890,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_565, 16, 2),
    BGR565 = 357896194,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED16, SDL_PACKEDORDER_XBGR, SDL_PACKEDLAYOUT_565, 16, 2),
    RGB24 = 386930691,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU8, SDL_ARRAYORDER_RGB, 0, 24, 3),
    BGR24 = 390076419,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU8, SDL_ARRAYORDER_BGR, 0, 24, 3),
    XRGB8888 = 370546692,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_8888, 24, 4),
    RGBX8888 = 371595268,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_RGBX, SDL_PACKEDLAYOUT_8888, 24, 4),
    XBGR8888 = 374740996,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_XBGR, SDL_PACKEDLAYOUT_8888, 24, 4),
    BGRX8888 = 375789572,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_BGRX, SDL_PACKEDLAYOUT_8888, 24, 4),
    ARGB8888 = 372645892,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_ARGB, SDL_PACKEDLAYOUT_8888, 32, 4),
    RGBA8888 = 373694468,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_RGBA, SDL_PACKEDLAYOUT_8888, 32, 4),
    ABGR8888 = 376840196,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_ABGR, SDL_PACKEDLAYOUT_8888, 32, 4),
    BGRA8888 = 377888772,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_BGRA, SDL_PACKEDLAYOUT_8888, 32, 4),
    XRGB2101010 = 370614276,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_XRGB, SDL_PACKEDLAYOUT_2101010, 32, 4),
    XBGR2101010 = 374808580,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_XBGR, SDL_PACKEDLAYOUT_2101010, 32, 4),
    ARGB2101010 = 372711428,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_ARGB, SDL_PACKEDLAYOUT_2101010, 32, 4),
    ABGR2101010 = 376905732,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_PACKED32, SDL_PACKEDORDER_ABGR, SDL_PACKEDLAYOUT_2101010, 32, 4),
    RGB48 = 403714054,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_RGB, 0, 48, 6),
    BGR48 = 406859782,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_BGR, 0, 48, 6),
    RGBA64 = 404766728,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_RGBA, 0, 64, 8),
    ARGB64 = 405815304,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_ARGB, 0, 64, 8),
    BGRA64 = 407912456,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_BGRA, 0, 64, 8),
    ABGR64 = 408961032,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYU16, SDL_ARRAYORDER_ABGR, 0, 64, 8),
    RGB48_FLOAT = 437268486,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_RGB, 0, 48, 6),
    BGR48_FLOAT = 440414214,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_BGR, 0, 48, 6),
    RGBA64_FLOAT = 438321160,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_RGBA, 0, 64, 8),
    ARGB64_FLOAT = 439369736,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_ARGB, 0, 64, 8),
    BGRA64_FLOAT = 441466888,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_BGRA, 0, 64, 8),
    ABGR64_FLOAT = 442515464,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF16, SDL_ARRAYORDER_ABGR, 0, 64, 8),
    RGB96_FLOAT = 454057996,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_RGB, 0, 96, 12),
    BGR96_FLOAT = 457203724,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_BGR, 0, 96, 12),
    RGBA128_FLOAT = 455114768,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_RGBA, 0, 128, 16),
    ARGB128_FLOAT = 456163344,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_ARGB, 0, 128, 16),
    BGRA128_FLOAT = 458260496,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_BGRA, 0, 128, 16),
    ABGR128_FLOAT = 459309072,
    /// SDL_DEFINE_PIXELFORMAT(SDL_PIXELTYPE_ARRAYF32, SDL_ARRAYORDER_ABGR, 0, 128, 16),
    /// Planar mode: Y + V + U  (3 planes)
    YV12 = 842094169,
    /// SDL_DEFINE_PIXELFOURCC('Y', 'V', '1', '2'),
    /// Planar mode: Y + U + V  (3 planes)
    IYUV = 1448433993,
    /// SDL_DEFINE_PIXELFOURCC('I', 'Y', 'U', 'V'),
    /// Packed mode: Y0+U0+Y1+V0 (1 plane)
    YUY2 = 844715353,
    /// SDL_DEFINE_PIXELFOURCC('Y', 'U', 'Y', '2'),
    /// Packed mode: U0+Y0+V0+Y1 (1 plane)
    UYVY = 1498831189,
    /// SDL_DEFINE_PIXELFOURCC('U', 'Y', 'V', 'Y'),
    /// Packed mode: Y0+V0+Y1+U0 (1 plane)
    YVYU = 1431918169,
    /// SDL_DEFINE_PIXELFOURCC('Y', 'V', 'Y', 'U'),
    /// Planar mode: Y + U/V interleaved  (2 planes)
    NV12 = 842094158,
    /// SDL_DEFINE_PIXELFOURCC('N', 'V', '1', '2'),
    /// Planar mode: Y + V/U interleaved  (2 planes)
    NV21 = 825382478,
    /// SDL_DEFINE_PIXELFOURCC('N', 'V', '2', '1'),
    /// Planar mode: Y + U/V interleaved  (2 planes)
    P010 = 808530000,
    /// SDL_DEFINE_PIXELFOURCC('P', '0', '1', '0'),
    /// Android video texture format
    EXTERNAL_OES = 542328143,
    /// SDL_DEFINE_PIXELFOURCC('O', 'E', 'S', ' ')
    /// Motion JPEG
    MJPG = 1196444237,
}
impl PixelFormat {
    /// SDL_DEFINE_PIXELFOURCC('M', 'J', 'P', 'G')
    /// Aliases for RGBA byte arrays of color data, for the current platform
    #[cfg(target_endian = "little")]
    pub const RGBA32: Self = Self::ABGR8888;
    /// SDL_DEFINE_PIXELFOURCC('M', 'J', 'P', 'G')
    /// Aliases for RGBA byte arrays of color data, for the current platform
    #[cfg(target_endian = "big")]
    pub const RGBA32: Self = Self::RGBA8888;
    /// Enumerator `ARGB32`.
    #[cfg(target_endian = "little")]
    pub const ARGB32: Self = Self::BGRA8888;
    /// Enumerator `ARGB32`.
    #[cfg(target_endian = "big")]
    pub const ARGB32: Self = Self::ARGB8888;
    /// Enumerator `BGRA32`.
    #[cfg(target_endian = "little")]
    pub const BGRA32: Self = Self::ARGB8888;
    /// Enumerator `BGRA32`.
    #[cfg(target_endian = "big")]
    pub const BGRA32: Self = Self::BGRA8888;
    /// Enumerator `ABGR32`.
    #[cfg(target_endian = "little")]
    pub const ABGR32: Self = Self::RGBA8888;
    /// Enumerator `ABGR32`.
    #[cfg(target_endian = "big")]
    pub const ABGR32: Self = Self::ABGR8888;
    /// Enumerator `RGBX32`.
    #[cfg(target_endian = "little")]
    pub const RGBX32: Self = Self::XBGR8888;
    /// Enumerator `RGBX32`.
    #[cfg(target_endian = "big")]
    pub const RGBX32: Self = Self::RGBX8888;
    /// Enumerator `XRGB32`.
    #[cfg(target_endian = "little")]
    pub const XRGB32: Self = Self::BGRX8888;
    /// Enumerator `XRGB32`.
    #[cfg(target_endian = "big")]
    pub const XRGB32: Self = Self::XRGB8888;
    /// Enumerator `BGRX32`.
    #[cfg(target_endian = "little")]
    pub const BGRX32: Self = Self::XRGB8888;
    /// Enumerator `BGRX32`.
    #[cfg(target_endian = "big")]
    pub const BGRX32: Self = Self::BGRX8888;
    /// Enumerator `XBGR32`.
    #[cfg(target_endian = "little")]
    pub const XBGR32: Self = Self::RGBX8888;
    /// Enumerator `XBGR32`.
    #[cfg(target_endian = "big")]
    pub const XBGR32: Self = Self::XBGR8888;
}

/// SDL enum `ColorType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ColorType {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `RGB`.
    RGB = 1,
    /// Enumerator `YCBCR`.
    YCBCR = 2,
}

/// SDL enum `ColorRange`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ColorRange {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Narrow range, e.g. 16-235 for 8-bit RGB and luma, and 16-240 for 8-bit chroma
    LIMITED = 1,
    /// Full range, e.g. 0-255 for 8-bit RGB and luma, and 1-255 for 8-bit chroma
    FULL = 2,
}

/// SDL enum `ColorPrimaries`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ColorPrimaries {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// ITU-R BT.709-6
    BT709 = 1,
    /// Enumerator `UNSPECIFIED`.
    UNSPECIFIED = 2,
    /// ITU-R BT.470-6 System M
    BT470M = 4,
    /// ITU-R BT.470-6 System B, G / ITU-R BT.601-7 625
    BT470BG = 5,
    /// ITU-R BT.601-7 525, SMPTE 170M
    BT601 = 6,
    /// SMPTE 240M, functionally the same as SDL_COLOR_PRIMARIES_BT601
    SMPTE240 = 7,
    /// Generic film (color filters using Illuminant C)
    GENERIC_FILM = 8,
    /// ITU-R BT.2020-2 / ITU-R BT.2100-0
    BT2020 = 9,
    /// SMPTE ST 428-1
    XYZ = 10,
    /// SMPTE RP 431-2
    SMPTE431 = 11,
    /// SMPTE EG 432-1 / DCI P3
    SMPTE432 = 12,
    /// EBU Tech. 3213-E
    EBU3213 = 22,
    /// Enumerator `CUSTOM`.
    CUSTOM = 31,
}

/// SDL enum `TransferCharacteristics`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TransferCharacteristics {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Rec. ITU-R BT.709-6 / ITU-R BT1361
    BT709 = 1,
    /// Enumerator `UNSPECIFIED`.
    UNSPECIFIED = 2,
    /// ITU-R BT.470-6 System M / ITU-R BT1700 625 PAL & SECAM
    GAMMA22 = 4,
    /// ITU-R BT.470-6 System B, G
    GAMMA28 = 5,
    /// SMPTE ST 170M / ITU-R BT.601-7 525 or 625
    BT601 = 6,
    /// SMPTE ST 240M
    SMPTE240 = 7,
    /// Enumerator `LINEAR`.
    LINEAR = 8,
    /// Enumerator `LOG100`.
    LOG100 = 9,
    /// Enumerator `LOG100_SQRT10`.
    LOG100_SQRT10 = 10,
    /// IEC 61966-2-4
    IEC61966 = 11,
    /// ITU-R BT1361 Extended Colour Gamut
    BT1361 = 12,
    /// IEC 61966-2-1 (sRGB or sYCC)
    SRGB = 13,
    /// ITU-R BT2020 for 10-bit system
    BT2020_10BIT = 14,
    /// ITU-R BT2020 for 12-bit system
    BT2020_12BIT = 15,
    /// SMPTE ST 2084 for 10-, 12-, 14- and 16-bit systems
    PQ = 16,
    /// SMPTE ST 428-1
    SMPTE428 = 17,
    /// ARIB STD-B67, known as "hybrid log-gamma" (HLG)
    HLG = 18,
    /// Enumerator `CUSTOM`.
    CUSTOM = 31,
}

/// SDL enum `MatrixCoefficients`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MatrixCoefficients {
    /// Enumerator `IDENTITY`.
    IDENTITY = 0,
    /// ITU-R BT.709-6
    BT709 = 1,
    /// Enumerator `UNSPECIFIED`.
    UNSPECIFIED = 2,
    /// US FCC Title 47
    FCC = 4,
    /// ITU-R BT.470-6 System B, G / ITU-R BT.601-7 625, functionally the same as SDL_MATRIX_COEFFICIENTS_BT601
    BT470BG = 5,
    /// ITU-R BT.601-7 525
    BT601 = 6,
    /// SMPTE 240M
    SMPTE240 = 7,
    /// Enumerator `YCGCO`.
    YCGCO = 8,
    /// ITU-R BT.2020-2 non-constant luminance
    BT2020_NCL = 9,
    /// ITU-R BT.2020-2 constant luminance
    BT2020_CL = 10,
    /// SMPTE ST 2085
    SMPTE2085 = 11,
    /// Enumerator `CHROMA_DERIVED_NCL`.
    CHROMA_DERIVED_NCL = 12,
    /// Enumerator `CHROMA_DERIVED_CL`.
    CHROMA_DERIVED_CL = 13,
    /// ITU-R BT.2100-0 ICTCP
    ICTCP = 14,
    /// Enumerator `CUSTOM`.
    CUSTOM = 31,
}

/// SDL enum `ChromaLocation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ChromaLocation {
    /// RGB, no chroma sampling
    NONE = 0,
    /// In MPEG-2, MPEG-4, and AVC, Cb and Cr are taken on midpoint of the left-edge of the 2x2 square. In other words, they have the same horizontal location as the top-left pixel, but is shifted one-half pixel down vertically.
    LEFT = 1,
    /// In JPEG/JFIF, H.261, and MPEG-1, Cb and Cr are taken at the center of the 2x2 square. In other words, they are offset one-half pixel to the right and one-half pixel down compared to the top-left pixel.
    CENTER = 2,
    /// In HEVC for BT.2020 and BT.2100 content (in particular on Blu-rays), Cb and Cr are sampled at the same location as the group's top-left Y pixel ("co-sited", "co-located").
    TOPLEFT = 3,
}

/// SDL enum `Colorspace`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Colorspace {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// sRGB is a gamma corrected colorspace, and the default colorspace for SDL rendering and 8-bit RGB surfaces
    /// Equivalent to DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
    SRGB = 301991328,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_RGB, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT709, SDL_TRANSFER_CHARACTERISTICS_SRGB, SDL_MATRIX_COEFFICIENTS_IDENTITY, SDL_CHROMA_LOCATION_NONE),
    /// This is a linear colorspace and the default colorspace for floating point surfaces. On Windows this is the scRGB colorspace, and on Apple platforms this is kCGColorSpaceExtendedLinearSRGB for EDR content
    /// Equivalent to DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709
    SRGB_LINEAR = 301991168,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_RGB, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT709, SDL_TRANSFER_CHARACTERISTICS_LINEAR, SDL_MATRIX_COEFFICIENTS_IDENTITY, SDL_CHROMA_LOCATION_NONE),
    /// HDR10 is a non-linear HDR colorspace and the default colorspace for 10-bit surfaces
    /// Equivalent to DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
    HDR10 = 301999616,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_RGB, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT2020, SDL_TRANSFER_CHARACTERISTICS_PQ, SDL_MATRIX_COEFFICIENTS_IDENTITY, SDL_CHROMA_LOCATION_NONE),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_FULL_G22_NONE_P709_X601
    JPEG = 570426566,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT709, SDL_TRANSFER_CHARACTERISTICS_BT601, SDL_MATRIX_COEFFICIENTS_BT601, SDL_CHROMA_LOCATION_NONE),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P601
    BT601_LIMITED = 554703046,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_LIMITED, SDL_COLOR_PRIMARIES_BT601, SDL_TRANSFER_CHARACTERISTICS_BT601, SDL_MATRIX_COEFFICIENTS_BT601, SDL_CHROMA_LOCATION_LEFT),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P601
    BT601_FULL = 571480262,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT601, SDL_TRANSFER_CHARACTERISTICS_BT601, SDL_MATRIX_COEFFICIENTS_BT601, SDL_CHROMA_LOCATION_LEFT),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709
    BT709_LIMITED = 554697761,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_LIMITED, SDL_COLOR_PRIMARIES_BT709, SDL_TRANSFER_CHARACTERISTICS_BT709, SDL_MATRIX_COEFFICIENTS_BT709, SDL_CHROMA_LOCATION_LEFT),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709
    BT709_FULL = 571474977,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT709, SDL_TRANSFER_CHARACTERISTICS_BT709, SDL_MATRIX_COEFFICIENTS_BT709, SDL_CHROMA_LOCATION_LEFT),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P2020
    BT2020_LIMITED = 554706441,
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_LIMITED, SDL_COLOR_PRIMARIES_BT2020, SDL_TRANSFER_CHARACTERISTICS_PQ, SDL_MATRIX_COEFFICIENTS_BT2020_NCL, SDL_CHROMA_LOCATION_LEFT),
    /// Equivalent to DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P2020
    BT2020_FULL = 571483657,
}
impl Colorspace {
    /// SDL_DEFINE_COLORSPACE(SDL_COLOR_TYPE_YCBCR, SDL_COLOR_RANGE_FULL, SDL_COLOR_PRIMARIES_BT2020, SDL_TRANSFER_CHARACTERISTICS_PQ, SDL_MATRIX_COEFFICIENTS_BT2020_NCL, SDL_CHROMA_LOCATION_LEFT),
    /// The default colorspace for RGB surfaces if no colorspace is specified
    pub const RGB_DEFAULT: Self = Self::SRGB;
    /// The default colorspace for YUV surfaces if no colorspace is specified
    pub const YUV_DEFAULT: Self = Self::BT601_LIMITED;
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Color {
    /// `r` component.
    pub r: u8,
    /// `g` component.
    pub g: u8,
    /// `b` component.
    pub b: u8,
    /// `a` component.
    pub a: u8,
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FColor {
    /// `r` component.
    pub r: f32,
    /// `g` component.
    pub g: f32,
    /// `b` component.
    pub b: f32,
    /// `a` component.
    pub a: f32,
}

/// SDL struct `Palette`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// number of elements in `colors`.
    pub ncolors: c_int,
    /// an array of colors, `ncolors` long.
    pub colors: *mut Color,
    /// internal use only, do not touch.
    pub version: u32,
    /// internal use only, do not touch.
    pub refcount: c_int,
}

/// SDL struct `PixelFormatDetails`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelFormatDetails {
    /// Field `format`.
    pub format: PixelFormat,
    /// Field `bits_per_pixel`.
    pub bits_per_pixel: u8,
    /// Field `bytes_per_pixel`.
    pub bytes_per_pixel: u8,
    ///
    pub _pad0: [u8; 2],
    /// Field `Rmask`.
    pub Rmask: u32,
    /// Field `Gmask`.
    pub Gmask: u32,
    /// Field `Bmask`.
    pub Bmask: u32,
    /// Field `Amask`.
    pub Amask: u32,
    /// Field `Rbits`.
    pub Rbits: u8,
    /// Field `Gbits`.
    pub Gbits: u8,
    /// Field `Bbits`.
    pub Bbits: u8,
    /// Field `Abits`.
    pub Abits: u8,
    /// Field `Rshift`.
    pub Rshift: u8,
    /// Field `Gshift`.
    pub Gshift: u8,
    /// Field `Bshift`.
    pub Bshift: u8,
    /// Field `Ashift`.
    pub Ashift: u8,
}

fn color_type_from_raw(value: u32) -> ColorType {
    return match value {
        0x0 => ColorType::UNKNOWN,
        0x1 => ColorType::RGB,
        0x2 => ColorType::YCBCR,
        _ => ColorType::UNKNOWN,
    };
}
fn packed_order_from_raw(value: u32) -> PackedOrder {
    return match value {
        0x0 => PackedOrder::NONE,
        0x1 => PackedOrder::XRGB,
        0x2 => PackedOrder::RGBX,
        0x3 => PackedOrder::ARGB,
        0x4 => PackedOrder::RGBA,
        0x5 => PackedOrder::XBGR,
        0x6 => PackedOrder::BGRX,
        0x7 => PackedOrder::ABGR,
        0x8 => PackedOrder::BGRA,
        _ => PackedOrder::NONE,
    };
}
fn array_order_from_raw(value: u32) -> ArrayOrder {
    return match value {
        0x0 => ArrayOrder::NONE,
        0x1 => ArrayOrder::RGB,
        0x2 => ArrayOrder::RGBA,
        0x3 => ArrayOrder::ARGB,
        0x4 => ArrayOrder::BGR,
        0x5 => ArrayOrder::BGRA,
        0x6 => ArrayOrder::ABGR,
        _ => ArrayOrder::NONE,
    };
}
fn packed_layout_from_raw(value: u32) -> PackedLayout {
    return match value {
        0x0 => PackedLayout::NONE,
        0x1 => PackedLayout::LAYOUT_332,
        0x2 => PackedLayout::LAYOUT_4444,
        0x3 => PackedLayout::LAYOUT_1555,
        0x4 => PackedLayout::LAYOUT_5551,
        0x5 => PackedLayout::LAYOUT_565,
        0x6 => PackedLayout::LAYOUT_8888,
        0x7 => PackedLayout::LAYOUT_2101010,
        0x8 => PackedLayout::LAYOUT_1010102,
        _ => PackedLayout::NONE,
    };
}
fn pixel_type_from_raw(value: u32) -> PixelType {
    return match value {
        0x0 => PixelType::UNKNOWN,
        0x1 => PixelType::INDEX1,
        0x2 => PixelType::INDEX4,
        0x3 => PixelType::INDEX8,
        0x4 => PixelType::PACKED8,
        0x5 => PixelType::PACKED16,
        0x6 => PixelType::PACKED32,
        0x7 => PixelType::ARRAYU8,
        0x8 => PixelType::ARRAYU16,
        0x9 => PixelType::ARRAYU32,
        0xa => PixelType::ARRAYF16,
        0xb => PixelType::ARRAYF32,
        0xc => PixelType::INDEX2,
        _ => PixelType::UNKNOWN,
    };
}
fn color_range_from_raw(value: u32) -> ColorRange {
    return match value {
        0x0 => ColorRange::UNKNOWN,
        0x1 => ColorRange::LIMITED,
        0x2 => ColorRange::FULL,
        _ => ColorRange::UNKNOWN,
    };
}
fn chroma_from_raw(value: u32) -> ChromaLocation {
    return match value {
        0x0 => ChromaLocation::NONE,
        0x1 => ChromaLocation::LEFT,
        0x2 => ChromaLocation::CENTER,
        0x3 => ChromaLocation::TOPLEFT,
        _ => ChromaLocation::NONE,
    };
}
fn primaries_from_raw(value: u32) -> ColorPrimaries {
    return match value {
        0x0 => ColorPrimaries::UNKNOWN,
        0x1 => ColorPrimaries::BT709,
        0x2 => ColorPrimaries::UNSPECIFIED,
        0x4 => ColorPrimaries::BT470M,
        0x5 => ColorPrimaries::BT470BG,
        0x6 => ColorPrimaries::BT601,
        0x7 => ColorPrimaries::SMPTE240,
        0x8 => ColorPrimaries::GENERIC_FILM,
        0x9 => ColorPrimaries::BT2020,
        0xa => ColorPrimaries::XYZ,
        0xb => ColorPrimaries::SMPTE431,
        0xc => ColorPrimaries::SMPTE432,
        0x16 => ColorPrimaries::EBU3213,
        0x1f => ColorPrimaries::CUSTOM,
        _ => ColorPrimaries::UNKNOWN,
    };
}
fn transfer_from_raw(value: u32) -> TransferCharacteristics {
    return match value {
        0x0 => TransferCharacteristics::UNKNOWN,
        0x1 => TransferCharacteristics::BT709,
        0x2 => TransferCharacteristics::UNSPECIFIED,
        0x4 => TransferCharacteristics::GAMMA22,
        0x5 => TransferCharacteristics::GAMMA28,
        0x6 => TransferCharacteristics::BT601,
        0x7 => TransferCharacteristics::SMPTE240,
        0x8 => TransferCharacteristics::LINEAR,
        0x9 => TransferCharacteristics::LOG100,
        0xa => TransferCharacteristics::LOG100_SQRT10,
        0xb => TransferCharacteristics::IEC61966,
        0xc => TransferCharacteristics::BT1361,
        0xd => TransferCharacteristics::SRGB,
        0xe => TransferCharacteristics::BT2020_10BIT,
        0xf => TransferCharacteristics::BT2020_12BIT,
        0x10 => TransferCharacteristics::PQ,
        0x11 => TransferCharacteristics::SMPTE428,
        0x12 => TransferCharacteristics::HLG,
        0x1f => TransferCharacteristics::CUSTOM,
        _ => TransferCharacteristics::UNKNOWN,
    };
}
fn matrix_from_raw(value: u32) -> MatrixCoefficients {
    return match value {
        0x0 => MatrixCoefficients::IDENTITY,
        0x1 => MatrixCoefficients::BT709,
        0x2 => MatrixCoefficients::UNSPECIFIED,
        0x4 => MatrixCoefficients::FCC,
        0x5 => MatrixCoefficients::BT470BG,
        0x6 => MatrixCoefficients::BT601,
        0x7 => MatrixCoefficients::SMPTE240,
        0x8 => MatrixCoefficients::YCGCO,
        0x9 => MatrixCoefficients::BT2020_NCL,
        0xa => MatrixCoefficients::BT2020_CL,
        0xb => MatrixCoefficients::SMPTE2085,
        0xc => MatrixCoefficients::CHROMA_DERIVED_NCL,
        0xd => MatrixCoefficients::CHROMA_DERIVED_CL,
        0xe => MatrixCoefficients::ICTCP,
        0x1f => MatrixCoefficients::CUSTOM,
        _ => MatrixCoefficients::IDENTITY,
    };
}
fn colorspace_from_raw(value: i32) -> Colorspace {
    return match value {
        0x0 => Colorspace::UNKNOWN,
        0x120005a0 => Colorspace::SRGB,
        0x12000500 => Colorspace::SRGB_LINEAR,
        0x12002600 => Colorspace::HDR10,
        0x220004c6 => Colorspace::JPEG,
        0x211018c6 => Colorspace::BT601_LIMITED,
        0x221018c6 => Colorspace::BT601_FULL,
        0x21100421 => Colorspace::BT709_LIMITED,
        0x22100421 => Colorspace::BT709_FULL,
        0x21102609 => Colorspace::BT2020_LIMITED,
        0x22102609 => Colorspace::BT2020_FULL,
        _ => Colorspace::UNKNOWN,
    };
}
fn pixel_format_from_raw(value: i32) -> PixelFormat {
    return match value {
        0x0 => PixelFormat::UNKNOWN,
        0x11100100 => PixelFormat::INDEX1LSB,
        0x11200100 => PixelFormat::INDEX1MSB,
        0x1c100200 => PixelFormat::INDEX2LSB,
        0x1c200200 => PixelFormat::INDEX2MSB,
        0x12100400 => PixelFormat::INDEX4LSB,
        0x12200400 => PixelFormat::INDEX4MSB,
        0x13000801 => PixelFormat::INDEX8,
        0x14110801 => PixelFormat::RGB332,
        0x15120c02 => PixelFormat::XRGB4444,
        0x15520c02 => PixelFormat::XBGR4444,
        0x15130f02 => PixelFormat::XRGB1555,
        0x15530f02 => PixelFormat::XBGR1555,
        0x15321002 => PixelFormat::ARGB4444,
        0x15421002 => PixelFormat::RGBA4444,
        0x15721002 => PixelFormat::ABGR4444,
        0x15821002 => PixelFormat::BGRA4444,
        0x15331002 => PixelFormat::ARGB1555,
        0x15441002 => PixelFormat::RGBA5551,
        0x15731002 => PixelFormat::ABGR1555,
        0x15841002 => PixelFormat::BGRA5551,
        0x15151002 => PixelFormat::RGB565,
        0x15551002 => PixelFormat::BGR565,
        0x17101803 => PixelFormat::RGB24,
        0x17401803 => PixelFormat::BGR24,
        0x16161804 => PixelFormat::XRGB8888,
        0x16261804 => PixelFormat::RGBX8888,
        0x16561804 => PixelFormat::XBGR8888,
        0x16661804 => PixelFormat::BGRX8888,
        0x16362004 => PixelFormat::ARGB8888,
        0x16462004 => PixelFormat::RGBA8888,
        0x16762004 => PixelFormat::ABGR8888,
        0x16862004 => PixelFormat::BGRA8888,
        0x16172004 => PixelFormat::XRGB2101010,
        0x16572004 => PixelFormat::XBGR2101010,
        0x16372004 => PixelFormat::ARGB2101010,
        0x16772004 => PixelFormat::ABGR2101010,
        0x18103006 => PixelFormat::RGB48,
        0x18403006 => PixelFormat::BGR48,
        0x18204008 => PixelFormat::RGBA64,
        0x18304008 => PixelFormat::ARGB64,
        0x18504008 => PixelFormat::BGRA64,
        0x18604008 => PixelFormat::ABGR64,
        0x1a103006 => PixelFormat::RGB48_FLOAT,
        0x1a403006 => PixelFormat::BGR48_FLOAT,
        0x1a204008 => PixelFormat::RGBA64_FLOAT,
        0x1a304008 => PixelFormat::ARGB64_FLOAT,
        0x1a504008 => PixelFormat::BGRA64_FLOAT,
        0x1a604008 => PixelFormat::ABGR64_FLOAT,
        0x1b10600c => PixelFormat::RGB96_FLOAT,
        0x1b40600c => PixelFormat::BGR96_FLOAT,
        0x1b208010 => PixelFormat::RGBA128_FLOAT,
        0x1b308010 => PixelFormat::ARGB128_FLOAT,
        0x1b508010 => PixelFormat::BGRA128_FLOAT,
        0x1b608010 => PixelFormat::ABGR128_FLOAT,
        0x32315659 => PixelFormat::YV12,
        0x56555949 => PixelFormat::IYUV,
        0x32595559 => PixelFormat::YUY2,
        0x59565955 => PixelFormat::UYVY,
        0x55595659 => PixelFormat::YVYU,
        0x3231564e => PixelFormat::NV12,
        0x3132564e => PixelFormat::NV21,
        0x30313050 => PixelFormat::P010,
        0x2053454f => PixelFormat::EXTERNAL_OES,
        0x47504a4d => PixelFormat::MJPG,
        _ => PixelFormat::UNKNOWN,
    };
}
/// Builds a FourCC pixel format value (`DEFINE_PIXELFOURCC`).
pub fn DEFINE_PIXELFOURCC(A: u8, B: u8, C: u8, D: u8) -> u32 {
    return FOURCC(A, B, C, D);
}
/// Packs a pixel format descriptor (`DEFINE_PIXELFORMAT`).
pub fn DEFINE_PIXELFORMAT(
    pixel_type: PixelType,
    order: PackedOrder,
    layout: PackedLayout,
    bits: u32,
    bytes: u32,
) -> PixelFormat {
    let raw = (1u32 << 28)
        | ((pixel_type as u32) << 24)
        | ((order as u32) << 20)
        | ((layout as u32) << 16)
        | (bits << 8)
        | bytes;
    return pixel_format_from_raw(raw as i32);
}
/// Extracts the FourCC/flag bit from a pixel format.
pub fn PIXELFLAG(format: PixelFormat) -> u32 {
    return ((format as u32) >> 28) & 0x0F;
}
/// Extracts the pixel type field from a pixel format.
pub fn PIXELTYPE(format: PixelFormat) -> PixelType {
    return pixel_type_from_raw(((format as u32) >> 24) & 0x0F);
}
/// Extracts the packed order field from a pixel format.
pub fn PIXELORDER(format: PixelFormat) -> PackedOrder {
    return packed_order_from_raw(((format as u32) >> 20) & 0x0F);
}
/// Extracts the packed layout field from a pixel format.
pub fn PIXELLAYOUT(format: PixelFormat) -> PackedLayout {
    return packed_layout_from_raw(((format as u32) >> 16) & 0x0F);
}
/// Extracts the array order field from a pixel format.
pub fn PIXELARRAYORDER(format: PixelFormat) -> ArrayOrder {
    return array_order_from_raw(((format as u32) >> 20) & 0x0F);
}
/// Returns the number of bits per pixel, or 0 for FourCC formats.
pub fn BITSPERPIXEL(format: PixelFormat) -> u32 {
    if ISPIXELFORMAT_FOURCC(format) {
        return 0;
    }
    return ((format as u32) >> 8) & 0xFF;
}
/// Returns true when `format` is an indexed pixel format.
pub fn ISPIXELFORMAT_INDEXED(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_FOURCC(format) {
        return false;
    }
    let t = PIXELTYPE(format);
    return t == PixelType::INDEX1
        || t == PixelType::INDEX2
        || t == PixelType::INDEX4
        || t == PixelType::INDEX8;
}
/// Returns true when `format` is a packed pixel format.
pub fn ISPIXELFORMAT_PACKED(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_FOURCC(format) {
        return false;
    }
    let t = PIXELTYPE(format);
    return t == PixelType::PACKED8 || t == PixelType::PACKED16 || t == PixelType::PACKED32;
}
/// Returns true when `format` is an array pixel format.
pub fn ISPIXELFORMAT_ARRAY(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_FOURCC(format) {
        return false;
    }
    let t = PIXELTYPE(format);
    return t == PixelType::ARRAYU8
        || t == PixelType::ARRAYU16
        || t == PixelType::ARRAYU32
        || t == PixelType::ARRAYF16
        || t == PixelType::ARRAYF32;
}
/// Returns true when `format` is a 10-bit packed format.
pub fn ISPIXELFORMAT_10BIT(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_FOURCC(format) {
        return false;
    }
    return PIXELTYPE(format) == PixelType::PACKED32
        && PIXELLAYOUT(format) == PackedLayout::LAYOUT_2101010;
}
/// Returns true when `format` is a floating-point pixel format.
pub fn ISPIXELFORMAT_FLOAT(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_FOURCC(format) {
        return false;
    }
    let t = PIXELTYPE(format);
    return t == PixelType::ARRAYF16 || t == PixelType::ARRAYF32;
}
/// Returns true when `format` carries an alpha channel.
pub fn ISPIXELFORMAT_ALPHA(format: PixelFormat) -> bool {
    if ISPIXELFORMAT_PACKED(format) {
        let o = PIXELORDER(format);
        if o == PackedOrder::ARGB
            || o == PackedOrder::RGBA
            || o == PackedOrder::ABGR
            || o == PackedOrder::BGRA
        {
            return true;
        }
    }
    if ISPIXELFORMAT_ARRAY(format) {
        let o = PIXELARRAYORDER(format);
        if o == ArrayOrder::ARGB
            || o == ArrayOrder::RGBA
            || o == ArrayOrder::ABGR
            || o == ArrayOrder::BGRA
        {
            return true;
        }
    }
    return false;
}
/// Returns true when `format` is a FourCC-coded format.
pub fn ISPIXELFORMAT_FOURCC(format: PixelFormat) -> bool {
    return (format as i32) != 0 && PIXELFLAG(format) != 1;
}
/// Packs a colorspace descriptor (`DEFINE_COLORSPACE`).
pub fn DEFINE_COLORSPACE(
    color_type: ColorType,
    range: ColorRange,
    primaries: ColorPrimaries,
    transfer: TransferCharacteristics,
    matrix_: MatrixCoefficients,
    chroma: ChromaLocation,
) -> Colorspace {
    let raw = ((color_type as u32) << 28)
        | ((range as u32) << 24)
        | ((chroma as u32) << 20)
        | ((primaries as u32) << 10)
        | ((transfer as u32) << 5)
        | (matrix_ as u32);
    return colorspace_from_raw(raw as i32);
}
/// Extracts the color type from a colorspace.
pub fn COLORSPACETYPE(cspace: Colorspace) -> ColorType {
    return color_type_from_raw(((cspace as u32) >> 28) & 0x0F);
}
/// Extracts the color range from a colorspace.
pub fn COLORSPACERANGE(cspace: Colorspace) -> ColorRange {
    return color_range_from_raw(((cspace as u32) >> 24) & 0x0F);
}
/// Extracts the chroma location from a colorspace.
pub fn COLORSPACECHROMA(cspace: Colorspace) -> ChromaLocation {
    return chroma_from_raw(((cspace as u32) >> 20) & 0x0F);
}
/// Extracts the color primaries from a colorspace.
pub fn COLORSPACEPRIMARIES(cspace: Colorspace) -> ColorPrimaries {
    return primaries_from_raw(((cspace as u32) >> 10) & 0x1F);
}
/// Extracts the transfer characteristics from a colorspace.
pub fn COLORSPACETRANSFER(cspace: Colorspace) -> TransferCharacteristics {
    return transfer_from_raw(((cspace as u32) >> 5) & 0x1F);
}
/// Extracts the matrix coefficients from a colorspace.
pub fn COLORSPACEMATRIX(cspace: Colorspace) -> MatrixCoefficients {
    return matrix_from_raw((cspace as u32) & 0x1F);
}
/// Returns true when the colorspace uses BT.601 matrix coefficients.
pub fn ISCOLORSPACE_MATRIX_BT601(cspace: Colorspace) -> bool {
    let m = COLORSPACEMATRIX(cspace);
    return m == MatrixCoefficients::BT601 || m == MatrixCoefficients::BT470BG;
}
/// Returns true when the colorspace uses BT.709 matrix coefficients.
pub fn ISCOLORSPACE_MATRIX_BT709(cspace: Colorspace) -> bool {
    return COLORSPACEMATRIX(cspace) == MatrixCoefficients::BT709;
}
/// Returns true when the colorspace uses BT.2020 NCL matrix coefficients.
pub fn ISCOLORSPACE_MATRIX_BT2020_NCL(cspace: Colorspace) -> bool {
    return COLORSPACEMATRIX(cspace) == MatrixCoefficients::BT2020_NCL;
}
/// Returns true when the colorspace is not full range.
pub fn ISCOLORSPACE_LIMITED_RANGE(cspace: Colorspace) -> bool {
    return COLORSPACERANGE(cspace) != ColorRange::FULL;
}
/// Returns true when the colorspace is full range.
pub fn ISCOLORSPACE_FULL_RANGE(cspace: Colorspace) -> bool {
    return COLORSPACERANGE(cspace) == ColorRange::FULL;
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetPixelFormatName`.
    #[link_name = "SDL_GetPixelFormatName"]
    pub fn GetPixelFormatName(format: PixelFormat) -> *const c_char;
    /// SDL C binding `SDL_GetMasksForPixelFormat`.
    #[link_name = "SDL_GetMasksForPixelFormat"]
    pub fn GetMasksForPixelFormat(
        format: PixelFormat,
        bpp: *mut c_int,
        Rmask: *mut u32,
        Gmask: *mut u32,
        Bmask: *mut u32,
        Amask: *mut u32,
    ) -> bool;
    /// SDL C binding `SDL_GetPixelFormatForMasks`.
    #[link_name = "SDL_GetPixelFormatForMasks"]
    pub fn GetPixelFormatForMasks(
        bpp: c_int,
        Rmask: u32,
        Gmask: u32,
        Bmask: u32,
        Amask: u32,
    ) -> PixelFormat;
    /// SDL C binding `SDL_GetPixelFormatDetails`.
    #[link_name = "SDL_GetPixelFormatDetails"]
    pub fn GetPixelFormatDetails(format: PixelFormat) -> *mut PixelFormatDetails;
    /// SDL C binding `SDL_CreatePalette`.
    #[link_name = "SDL_CreatePalette"]
    pub fn CreatePalette(ncolors: c_int) -> *mut Palette;
    /// SDL C binding `SDL_SetPaletteColors`.
    #[link_name = "SDL_SetPaletteColors"]
    pub fn SetPaletteColors(
        palette: *mut Palette,
        colors: *mut Color,
        firstcolor: c_int,
        ncolors: c_int,
    ) -> bool;
    /// SDL C binding `SDL_DestroyPalette`.
    #[link_name = "SDL_DestroyPalette"]
    pub fn DestroyPalette(palette: *mut Palette);
    /// SDL C binding `SDL_MapRGB`.
    #[link_name = "SDL_MapRGB"]
    pub fn MapRGB(
        format: *mut PixelFormatDetails,
        palette: *mut Palette,
        r: u8,
        g: u8,
        b: u8,
    ) -> u32;
    /// SDL C binding `SDL_MapRGBA`.
    #[link_name = "SDL_MapRGBA"]
    pub fn MapRGBA(
        format: *mut PixelFormatDetails,
        palette: *mut Palette,
        r: u8,
        g: u8,
        b: u8,
        a: u8,
    ) -> u32;
    /// SDL C binding `SDL_GetRGB`.
    #[link_name = "SDL_GetRGB"]
    pub fn GetRGB(
        pixelvalue: u32,
        format: *mut PixelFormatDetails,
        palette: *mut Palette,
        r: *mut u8,
        g: *mut u8,
        b: *mut u8,
    );
    /// SDL C binding `SDL_GetRGBA`.
    #[link_name = "SDL_GetRGBA"]
    pub fn GetRGBA(
        pixelvalue: u32,
        format: *mut PixelFormatDetails,
        palette: *mut Palette,
        r: *mut u8,
        g: *mut u8,
        b: *mut u8,
        a: *mut u8,
    );
}
