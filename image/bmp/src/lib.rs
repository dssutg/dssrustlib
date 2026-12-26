//! # bmp
//! The loader supports OS/2 v1 and Windows V3/V4/V5 headers, 1/2/4/8-bit palettes, 16/32-bit bitfields, 24-bit RGB, and RLE4 / RLE8 compression, including top-down images. The writer emits uncompressed 8-bit RGB or RGBA files.
//! Allocator arguments become owned vectors, header fields are read and written with explicit little-endian byte operations, and the streaming context is reduced to a byte-slice window.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::collapsible_if,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::len_zero,
    clippy::manual_div_ceil,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_swap,
    clippy::needless_late_init,
    clippy::needless_range_loop,
    clippy::needless_return,
    clippy::op_ref,
    clippy::ptr_arg,
    clippy::question_mark,
    clippy::redundant_field_names,
    clippy::redundant_pattern_matching,
    clippy::single_match,
    clippy::upper_case_acronyms
)]

#[allow(dead_code)]
mod image_base;

pub use image_base::{
    Alpha_Key, BMP_Compression, BMP_Error, BMP_Header, BMP_Info, BMP_Logical_Color_Space,
    BMP_Magic, BMP_Version, Error, Image, Image_Metadata, Options, RGBA_Pixel, RGB_Pixel,
};

/// Size of the BMP file header in bytes.
pub const FILE_HEADER_SIZE: usize = 14;
/// Size of the file header plus the leading info-size field.
pub const INFO_STUB_SIZE: usize = FILE_HEADER_SIZE + 4;

/// A byte-slice backed context matching the subset of `compress.Context` used by the BMP loader.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    /// Unread input bytes.
    pub window: &'a [u8],
    /// Complete input slice.
    pub original: &'a [u8],
    ///
    pub offset: usize,
}

/// Creates a memory context over a byte slice.
pub fn init_context_from_slice(data: &[u8]) -> Context<'_> {
    return Context {
        window: data,
        original: data,
        offset: 0,
    };
}

/// Decoded bit masks for 16- and 32-bit BMP samples.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bitmask {
    /// Channel masks in R, G, B, A order.
    pub mask: [u32; 4],
    /// Right-shift amount for each channel.
    pub shift: [u32; 4],
    /// Bit count for each channel.
    pub bits: [u32; 4],
}

fn read_u16_le(bytes: &[u8], offset: usize) -> u16 {
    return u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
}

fn read_i16_le(bytes: &[u8], offset: usize) -> i16 {
    return i16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    return u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]);
}

fn read_i32_le(bytes: &[u8], offset: usize) -> i32 {
    return i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]);
}

fn write_u16_le(bytes: &mut [u8], offset: usize, value: u16) {
    let data = value.to_le_bytes();
    bytes[offset] = data[0];
    bytes[offset + 1] = data[1];
    return;
}

fn write_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    let data = value.to_le_bytes();
    bytes[offset] = data[0];
    bytes[offset + 1] = data[1];
    bytes[offset + 2] = data[2];
    bytes[offset + 3] = data[3];
    return;
}

fn write_i32_le(bytes: &mut [u8], offset: usize, value: i32) {
    let data = value.to_le_bytes();
    bytes[offset] = data[0];
    bytes[offset + 1] = data[1];
    bytes[offset + 2] = data[2];
    bytes[offset + 3] = data[3];
    return;
}

fn parse_header_bytes(bytes: &[u8]) -> BMP_Header {
    let mut header = BMP_Header::default();
    header.magic = BMP_Magic(read_u16_le(bytes, 0));
    header.size = read_u32_le(bytes, 2);
    header._res1 = read_u16_le(bytes, 6);
    header._res2 = read_u16_le(bytes, 8);
    header.pixel_offset = read_u32_le(bytes, 10);
    header.info_size = BMP_Version(read_u32_le(bytes, 14));
    header.width = read_i32_le(bytes, 18);
    header.height = read_i32_le(bytes, 22);
    header.planes = read_u16_le(bytes, 26);
    header.bpp = read_u16_le(bytes, 28);
    header.compression = BMP_Compression(read_u32_le(bytes, 30));
    header.image_size = read_u32_le(bytes, 34);
    header.pels_per_meter = [read_u32_le(bytes, 38), read_u32_le(bytes, 42)];
    header.colors_used = read_u32_le(bytes, 46);
    header.colors_important = read_u32_le(bytes, 50);
    let mut i = 0usize;
    while i < 4 {
        header.masks[i] = read_u32_le(bytes, 54 + i * 4);
        i += 1;
    }
    header.colorspace = BMP_Logical_Color_Space(read_u32_le(bytes, 70));
    i = 0;
    while i < 3 {
        let mut j = 0usize;
        while j < 3 {
            header.endpoints[i][j] = read_u32_le(bytes, 74 + i * 12 + j * 4);
            j += 1;
        }
        i += 1;
    }
    i = 0;
    while i < 3 {
        header.gamma[i][0] = read_u16_le(bytes, 110 + i * 4);
        header.gamma[i][1] = read_u16_le(bytes, 112 + i * 4);
        i += 1;
    }
    header.intent = image_base::BMP_Gamut_Mapping_Intent(read_u32_le(bytes, 122));
    header.profile_data = read_u32_le(bytes, 126);
    header.profile_size = read_u32_le(bytes, 130);
    header.reserved = read_u32_le(bytes, 134);
    return header;
}

fn serialize_header(header: &BMP_Header) -> [u8; 138] {
    let mut bytes = [0u8; 138];
    write_u16_le(&mut bytes, 0, header.magic.0);
    write_u32_le(&mut bytes, 2, header.size);
    write_u16_le(&mut bytes, 6, header._res1);
    write_u16_le(&mut bytes, 8, header._res2);
    write_u32_le(&mut bytes, 10, header.pixel_offset);
    write_u32_le(&mut bytes, 14, header.info_size.0);
    write_i32_le(&mut bytes, 18, header.width);
    write_i32_le(&mut bytes, 22, header.height);
    write_u16_le(&mut bytes, 26, header.planes);
    write_u16_le(&mut bytes, 28, header.bpp);
    write_u32_le(&mut bytes, 30, header.compression.0);
    write_u32_le(&mut bytes, 34, header.image_size);
    write_u32_le(&mut bytes, 38, header.pels_per_meter[0]);
    write_u32_le(&mut bytes, 42, header.pels_per_meter[1]);
    write_u32_le(&mut bytes, 46, header.colors_used);
    write_u32_le(&mut bytes, 50, header.colors_important);
    let mut i = 0usize;
    while i < 4 {
        write_u32_le(&mut bytes, 54 + i * 4, header.masks[i]);
        i += 1;
    }
    write_u32_le(&mut bytes, 70, header.colorspace.0);
    i = 0;
    while i < 3 {
        let mut j = 0usize;
        while j < 3 {
            write_u32_le(&mut bytes, 74 + i * 12 + j * 4, header.endpoints[i][j]);
            j += 1;
        }
        i += 1;
    }
    i = 0;
    while i < 3 {
        write_u16_le(&mut bytes, 110 + i * 4, header.gamma[i][0]);
        write_u16_le(&mut bytes, 112 + i * 4, header.gamma[i][1]);
        i += 1;
    }
    write_u32_le(&mut bytes, 122, header.intent.0);
    write_u32_le(&mut bytes, 126, header.profile_data);
    write_u32_le(&mut bytes, 130, header.profile_size);
    write_u32_le(&mut bytes, 134, header.reserved);
    return bytes;
}

fn is_os2(version: BMP_Version) -> bool {
    return version == BMP_Version::OS2_v1 || version == BMP_Version::OS2_v2;
}

fn align2_internal(width: isize) -> isize {
    let mut stride = width;
    if width & 1 != 0 {
        stride += 2 - (width & 1);
    }
    return stride;
}

fn align4_internal(width: isize) -> isize {
    let mut stride = width;
    if width & 3 != 0 {
        stride += 4 - (width & 3);
    }
    return stride;
}

/// Rounds a width up to an even stride.
pub fn align2(width: isize) -> isize {
    return align2_internal(width);
}

/// Rounds a width up to a four-byte stride.
pub fn align4(width: isize) -> isize {
    return align4_internal(width);
}

fn skip_space_bytes(data: &[u8], position: &mut usize, bytes_to_skip: isize) -> Result<(), Error> {
    if bytes_to_skip < 0 {
        return Err(Error::Corrupt);
    }
    let skip = bytes_to_skip as usize;
    if data.len() - *position < skip {
        return Err(Error::Short_Buffer);
    }
    *position += skip;
    return Ok(());
}

fn read_bytes<'a>(data: &'a [u8], position: &mut usize, count: usize) -> Result<&'a [u8], Error> {
    if data.len() - *position < count {
        return Err(Error::Short_Buffer);
    }
    let start = *position;
    *position += count;
    return Ok(&data[start..start + count]);
}

fn read_palette_entry(data: &[u8], position: &mut usize, size: usize) -> Result<RGBA_Pixel, Error> {
    let bytes = match read_bytes(data, position, size) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if size == 3 {
        return Ok(RGBA_Pixel {
            r: bytes[0],
            g: bytes[1],
            b: bytes[2],
            a: 0,
        });
    }
    return Ok(RGBA_Pixel {
        r: bytes[0],
        g: bytes[1],
        b: bytes[2],
        a: bytes[3],
    });
}

fn read_masks(data: &[u8], position: &mut usize, count: usize) -> Result<[u32; 4], Error> {
    let mut masks = [0u32; 4];
    let mut i = 0usize;
    while i < count {
        let bytes = match read_bytes(data, position, 4) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        masks[i] = read_u32_le(bytes, 0);
        i += 1;
    }
    return Ok(masks);
}

fn read_or_make_bit_masks(
    data: &[u8],
    position: &mut usize,
    info: &BMP_Header,
) -> Result<(Bitmask, isize), Error> {
    let compression = info.compression.0;
    if compression == BMP_Compression::RGB.0 {
        if info.bpp == 16 {
            return Ok((
                Bitmask {
                    mask: [31 << 10, 31 << 5, 31, 0],
                    shift: [10, 5, 0, 0],
                    bits: [5, 5, 5, 0],
                },
                4 * info.colors_used as isize,
            ));
        }
        if info.bpp == 32 {
            return Ok((
                Bitmask {
                    mask: [255 << 16, 255 << 8, 255, 255 << 24],
                    shift: [16, 8, 0, 24],
                    bits: [8, 8, 8, 8],
                },
                4 * info.colors_used as isize,
            ));
        }
        return Err(Error::Unsupported_BPP);
    }
    if compression != BMP_Compression::Bit_Fields.0
        && compression != BMP_Compression::Alpha_Bit_Fields.0
    {
        return Err(Error::Unsupported_Compression);
    }
    let mut bf = info.masks;
    let mut alpha_mask = false;
    let mut read: isize = 0;
    let version = info.info_size.0;
    if version >= 52 && version <= 124 {
        if version >= 56 {
            alpha_mask = true;
        }
    } else if version == 40 {
        if compression == BMP_Compression::Alpha_Bit_Fields.0 {
            let masks = match read_masks(data, position, 4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            bf = masks;
            alpha_mask = true;
            read = 16;
        } else {
            let masks = match read_masks(data, position, 3) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            bf[0] = masks[0];
            bf[1] = masks[1];
            bf[2] = masks[2];
            read = 12;
        }
    } else {
        return Err(Error::Bitfield_Version_Unhandled);
    }
    let mut res = Bitmask::default();
    if alpha_mask {
        res.mask = [bf[0], bf[1], bf[2], bf[3]];
        res.shift = [
            bf[0].trailing_zeros(),
            bf[1].trailing_zeros(),
            bf[2].trailing_zeros(),
            bf[3].trailing_zeros(),
        ];
        res.bits = [
            bf[0].count_ones(),
            bf[1].count_ones(),
            bf[2].count_ones(),
            bf[3].count_ones(),
        ];
    } else {
        res.mask = [bf[0], bf[1], bf[2], 0];
        res.shift = [
            bf[0].trailing_zeros(),
            bf[1].trailing_zeros(),
            bf[2].trailing_zeros(),
            0,
        ];
        res.bits = [
            bf[0].count_ones(),
            bf[1].count_ones(),
            bf[2].count_ones(),
            0,
        ];
    }
    let bit_count = res.bits[0] + res.bits[1] + res.bits[2] + res.bits[3];
    let mut err = Error::None;
    if bit_count > info.bpp as u32 {
        err = Error::Bitfield_Sum_Exceeds_BPP;
    }
    let overlapped = res.mask[0] | res.mask[1] | res.mask[2] | res.mask[3];
    if overlapped.count_ones() < bit_count {
        err = Error::Bitfield_Overlapped;
    }
    if err != Error::None {
        return Err(err);
    }
    return Ok((res, read));
}

fn scale_value(value: u32, mask: u32, shift: u32, bits: u32) -> u8 {
    if bits == 0 {
        return 0;
    }
    let v = (value & mask) >> shift;
    let mask_in = if bits >= 32 {
        u32::MAX
    } else {
        (1u32 << bits) - 1
    };
    return (v.wrapping_mul(255) / mask_in) as u8;
}

fn write_pixel_rgb(img: &mut Image, x: isize, y: isize, pixel: RGB_Pixel) -> Result<(), Error> {
    if x < 0 || y < 0 || x >= img.width || y >= img.height || img.channels < 3 {
        return Err(Error::Corrupt);
    }
    let index = ((img.height - y - 1) * img.width + x) as usize;
    if index * img.channels as usize + 2 >= img.pixels.len() {
        return Err(Error::Corrupt);
    }
    let base = index * img.channels as usize;
    img.pixels[base] = pixel.r;
    img.pixels[base + 1] = pixel.g;
    img.pixels[base + 2] = pixel.b;
    return Ok(());
}

fn write_pixel_rgba(img: &mut Image, x: isize, y: isize, pixel: RGBA_Pixel) -> Result<(), Error> {
    if x < 0 || y < 0 || x >= img.width || y >= img.height || img.channels != 4 {
        return Err(Error::Corrupt);
    }
    let index = ((img.height - y - 1) * img.width + x) as usize;
    if index * 4 + 3 >= img.pixels.len() {
        return Err(Error::Corrupt);
    }
    let base = index * 4;
    img.pixels[base] = pixel.r;
    img.pixels[base + 1] = pixel.g;
    img.pixels[base + 2] = pixel.b;
    img.pixels[base + 3] = pixel.a;
    return Ok(());
}

fn write_pixel_indexed(img: &mut Image, x: isize, y: isize, value: u8) -> Result<(), Error> {
    if x < 0 || y < 0 || x >= img.width || y >= img.height || img.channels != 1 {
        return Err(Error::Corrupt);
    }
    let index = ((img.height - y - 1) * img.width + x) as usize;
    if index >= img.pixels.len() {
        return Err(Error::Corrupt);
    }
    img.pixels[index] = value;
    return Ok(());
}

fn palette_to_rgb(pixel: &RGBA_Pixel) -> RGB_Pixel {
    return RGB_Pixel {
        r: pixel.b,
        g: pixel.g,
        b: pixel.r,
    };
}

fn decode_rgb(
    data: &[u8],
    position: &mut usize,
    img: &mut Image,
    info: &BMP_Header,
    bm: &Bitmask,
    bm_read: isize,
    keep_indexed: bool,
) -> Result<(), Error> {
    let mut pixel_offset = info.pixel_offset as isize - info.info_size.0 as isize - 14;
    let mut palette = [RGBA_Pixel::default(); 256];
    let mut colors_used: isize = if info.colors_used == 0 {
        if info.bpp >= 8 {
            256
        } else {
            1isize << info.bpp
        }
    } else {
        info.colors_used as isize
    };
    if colors_used > 256 {
        colors_used = 256;
    }
    let max_colors: isize = if info.info_size == BMP_Version::OS2_v1 {
        pixel_offset / 3
    } else {
        pixel_offset / 4
    };
    let max_colors = if max_colors < 0 { 0 } else { max_colors };
    if colors_used > max_colors {
        colors_used = max_colors;
    }
    let bpp = info.bpp;
    if bpp == 1 {
        let entry_size = if info.info_size == BMP_Version::OS2_v1 {
            3
        } else {
            4
        };
        let mut i = 0isize;
        while i < colors_used {
            palette[i as usize] = match read_palette_entry(data, position, entry_size) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            i += 1;
        }
        pixel_offset -= (entry_size as isize) * colors_used;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = ((img.width + 7) / 8) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let shift = 7 - (x & 7);
                let p = ((row[(x / 8) as usize] >> (shift as u32)) & 1) as usize;
                if keep_indexed {
                    let _ = write_pixel_indexed(img, x, y, p as u8);
                } else {
                    let _ = write_pixel_rgb(img, x, y, palette_to_rgb(&palette[p]));
                }
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 2 {
        let mut i = 0isize;
        while i < colors_used {
            palette[i as usize] = match read_palette_entry(data, position, 4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            i += 1;
        }
        pixel_offset -= 4 * colors_used;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = ((img.width + 3) / 4) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let shift = 6 - ((x & 3) << 1);
                let p = ((row[(x / 4) as usize] >> (shift as u32)) & 3) as usize;
                if keep_indexed {
                    let _ = write_pixel_indexed(img, x, y, p as u8);
                } else {
                    let _ = write_pixel_rgb(img, x, y, palette_to_rgb(&palette[p]));
                }
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 4 {
        let entry_size = if info.info_size == BMP_Version::OS2_v1 {
            3
        } else {
            4
        };
        let mut i = 0isize;
        while i < colors_used {
            palette[i as usize] = match read_palette_entry(data, position, entry_size) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            i += 1;
        }
        pixel_offset -= (entry_size as isize) * colors_used;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = ((img.width + 1) / 2) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let index = (x / 2) as usize;
                let p = if x & 1 == 0 {
                    (row[index] >> 4) & 0x0f
                } else {
                    row[index] & 0x0f
                } as usize;
                if keep_indexed {
                    let _ = write_pixel_indexed(img, x, y, p as u8);
                } else {
                    let _ = write_pixel_rgb(img, x, y, palette_to_rgb(&palette[p]));
                }
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 8 {
        let entry_size = if info.info_size == BMP_Version::OS2_v1 {
            3
        } else {
            4
        };
        let mut i = 0isize;
        while i < colors_used {
            palette[i as usize] = match read_palette_entry(data, position, entry_size) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            i += 1;
        }
        pixel_offset -= (entry_size as isize) * colors_used;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = align4_internal(img.width) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let p = row[x as usize] as usize;
                if keep_indexed {
                    let _ = write_pixel_indexed(img, x, y, row[x as usize]);
                } else {
                    let _ = write_pixel_rgb(img, x, y, palette_to_rgb(&palette[p]));
                }
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 16 {
        pixel_offset -= bm_read;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = align4_internal(img.width * 2) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let v = read_u16_le(row, (x * 2) as usize) as u32;
                let r = scale_value(v, bm.mask[0], bm.shift[0], bm.bits[0]);
                let g = scale_value(v, bm.mask[1], bm.shift[1], bm.bits[1]);
                let b = scale_value(v, bm.mask[2], bm.shift[2], bm.bits[2]);
                if img.channels == 4 {
                    let a = scale_value(v, bm.mask[3], bm.shift[3], bm.bits[3]);
                    let _ = write_pixel_rgba(
                        img,
                        x,
                        y,
                        RGBA_Pixel {
                            r: r,
                            g: g,
                            b: b,
                            a: a,
                        },
                    );
                } else {
                    let _ = write_pixel_rgb(img, x, y, RGB_Pixel { r: r, g: g, b: b });
                }
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 24 {
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = align4_internal(img.width * 3) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let base = (x * 3) as usize;
                let pixel = RGB_Pixel {
                    r: row[base + 2],
                    g: row[base + 1],
                    b: row[base],
                };
                let _ = write_pixel_rgb(img, x, y, pixel);
                x += 1;
            }
            y += 1;
        }
    } else if bpp == 32 {
        pixel_offset -= bm_read;
        match skip_space_bytes(data, position, pixel_offset) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let row_len = (img.width * 4) as usize;
        let mut y = 0isize;
        while y < img.height {
            let row = match read_bytes(data, position, row_len) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut x = 0isize;
            while x < img.width {
                let v = read_u32_le(row, (x * 4) as usize);
                let r = scale_value(v, bm.mask[0], bm.shift[0], bm.bits[0]);
                let g = scale_value(v, bm.mask[1], bm.shift[1], bm.bits[1]);
                let b = scale_value(v, bm.mask[2], bm.shift[2], bm.bits[2]);
                if img.channels == 4 {
                    let a = scale_value(v, bm.mask[3], bm.shift[3], bm.bits[3]);
                    let _ = write_pixel_rgba(
                        img,
                        x,
                        y,
                        RGBA_Pixel {
                            r: r,
                            g: g,
                            b: b,
                            a: a,
                        },
                    );
                } else {
                    let _ = write_pixel_rgb(img, x, y, RGB_Pixel { r: r, g: g, b: b });
                }
                x += 1;
            }
            y += 1;
        }
    } else {
        return Err(Error::Unsupported_BPP);
    }
    return Ok(());
}

fn decode_rle(
    data: &[u8],
    position: &mut usize,
    img: &mut Image,
    info: &BMP_Header,
    keep_indexed: bool,
) -> Result<(), Error> {
    let mut pixel_offset = info.pixel_offset as isize - info.info_size.0 as isize - 14;
    let mut palette = [RGBA_Pixel::default(); 256];
    let bpp = info.bpp;
    if bpp != 4 && bpp != 8 {
        return Err(Error::Unsupported_BPP);
    }
    let colors_used: usize;
    if bpp == 4 {
        let count = if info.colors_used > 0 {
            info.colors_used as isize
        } else {
            16
        };
        colors_used = if count > 16 { 16 } else { count as usize };
    } else {
        let count = if info.colors_used > 0 {
            info.colors_used as isize
        } else {
            256
        };
        colors_used = if count > 256 { 256 } else { count as usize };
    }
    let mut i = 0usize;
    while i < colors_used {
        palette[i] = match read_palette_entry(data, position, 4) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        pixel_offset -= 4;
        i += 1;
    }
    match skip_space_bytes(data, position, pixel_offset) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if info.size < info.pixel_offset {
        return Err(Error::Corrupt);
    }
    let pixel_size = (info.size - info.pixel_offset) as usize;
    if pixel_size > (isize::MAX as usize) - 4 {
        return Err(Error::Corrupt);
    }
    if data.len() - *position < pixel_size {
        return Err(Error::Corrupt);
    }
    let mut rle_data = vec![0u8; pixel_size + 4];
    rle_data[0..pixel_size].copy_from_slice(&data[*position..*position + pixel_size]);
    *position += pixel_size;
    let mut y: isize = 0;
    let mut x: isize = 0;
    let mut index = 0usize;
    loop {
        if rle_data.len() - index < 2 {
            return Err(Error::Corrupt);
        }
        if rle_data[index] > 0 {
            let count = rle_data[index] as usize;
            let next = rle_data[index + 1];
            let mut c = 0usize;
            while c < count {
                let val: u8;
                if bpp == 4 {
                    if c & 1 == 1 {
                        val = next & 0x0f;
                    } else {
                        val = (next >> 4) & 0x0f;
                    }
                } else {
                    val = next;
                }
                if keep_indexed {
                    let _ = write_pixel_indexed(img, x, y, val);
                } else {
                    let _ = write_pixel_rgb(img, x, y, palette_to_rgb(&palette[val as usize]));
                }
                x += 1;
                c += 1;
            }
            index += 2;
        } else {
            let escape = rle_data[index + 1];
            if escape == 0 {
                x = 0;
                y += 1;
                index += 2;
            } else if escape == 1 {
                return Ok(());
            } else if escape == 2 {
                if rle_data.len() - index < 4 {
                    return Err(Error::Corrupt);
                }
                x += rle_data[index + 2] as isize;
                y += rle_data[index + 3] as isize;
                index += 4;
            } else {
                let run_length = escape as usize;
                let aligned: usize;
                if bpp == 4 {
                    let a4 = ((run_length + 3) / 4) * 4;
                    aligned = (a4 >> 1) + 2;
                    if index + aligned >= rle_data.len() {
                        return Err(Error::Corrupt);
                    }
                    let mut c = 0usize;
                    while c < run_length {
                        let mut val = rle_data[index + 2 + c / 2];
                        if c & 1 == 1 {
                            val &= 0x0f;
                        } else {
                            val >>= 4;
                        }
                        if keep_indexed {
                            let _ = write_pixel_indexed(img, x, y, val);
                        } else {
                            let _ =
                                write_pixel_rgb(img, x, y, palette_to_rgb(&palette[val as usize]));
                        }
                        x += 1;
                        c += 1;
                    }
                } else {
                    let a2 = if run_length & 1 != 0 {
                        run_length + 1
                    } else {
                        run_length
                    };
                    aligned = a2 + 2;
                    if index + aligned >= rle_data.len() {
                        return Err(Error::Corrupt);
                    }
                    let mut c = 0usize;
                    while c < run_length {
                        let val = rle_data[index + 2 + c];
                        if keep_indexed {
                            let _ = write_pixel_indexed(img, x, y, val);
                        } else {
                            let _ =
                                write_pixel_rgb(img, x, y, palette_to_rgb(&palette[val as usize]));
                        }
                        x += 1;
                        c += 1;
                    }
                }
                index += aligned;
            }
        }
    }
}

fn decode_bmp(data: &[u8], options: Options) -> Result<(Image, usize), Error> {
    let options = match image_base::normalize_options(options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if data.len() < INFO_STUB_SIZE {
        return Err(Error::Short_Buffer);
    }
    let mut info_buf = [0u8; 138];
    info_buf[0..INFO_STUB_SIZE].copy_from_slice(&data[0..INFO_STUB_SIZE]);
    let stub = parse_header_bytes(&info_buf);
    if stub.magic != BMP_Magic::Bitmap {
        let magics = [
            BMP_Magic::Bitmap,
            BMP_Magic::OS2_Bitmap_Array,
            BMP_Magic::OS2_Icon,
            BMP_Magic::OS2_Color_Icon,
            BMP_Magic::OS2_Pointer,
            BMP_Magic::OS2_Color_Pointer,
        ];
        let mut i = 0usize;
        while i < magics.len() {
            if stub.magic == magics[i] {
                return Err(Error::Unsupported_OS2_File);
            }
            i += 1;
        }
        return Err(Error::Invalid_Signature);
    }
    let mut pos = INFO_STUB_SIZE;
    let mut info: BMP_Header;
    let version = stub.info_size.0;
    if version == BMP_Version::OS2_v1.0 {
        if data.len() - pos < 8 {
            return Err(Error::Short_Buffer);
        }
        let os2 = &data[pos..pos + 8];
        pos += 8;
        info = parse_header_bytes(&info_buf);
        info.width = read_i16_le(os2, 0) as i32;
        info.height = read_i16_le(os2, 2) as i32;
        info.planes = read_u16_le(os2, 4);
        info.bpp = read_u16_le(os2, 6);
        if info.bpp != 1 && info.bpp != 4 && info.bpp != 8 && info.bpp != 24 {
            return Err(Error::Unsupported_BPP);
        }
    } else if version >= 16 && version <= 124 {
        let to_read = (version - 4) as usize;
        if to_read > 120 {
            return Err(Error::Unsupported_BMP_Version);
        }
        if data.len() - pos < to_read {
            return Err(Error::Short_Buffer);
        }
        info_buf[INFO_STUB_SIZE..INFO_STUB_SIZE + to_read]
            .copy_from_slice(&data[pos..pos + to_read]);
        pos += to_read;
        info = parse_header_bytes(&info_buf);
    } else {
        return Err(Error::Unsupported_BMP_Version);
    }
    let w = (info.width as i64).unsigned_abs();
    let h = (info.height as i64).unsigned_abs();
    if w == 0 || h == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if w.wrapping_mul(h) > image_base::MAX_DIMENSIONS {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut bm = Bitmask::default();
    let mut bm_read: isize = 0;
    let mut has_alpha = false;
    let mut is_indexed = false;
    let compression = info.compression.0;
    if compression == BMP_Compression::Bit_Fields.0
        || compression == BMP_Compression::Alpha_Bit_Fields.0
    {
        if info.bpp == 16 || info.bpp == 32 {
            let result = match read_or_make_bit_masks(data, &mut pos, &info) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            bm = result.0;
            bm_read = result.1;
            has_alpha = bm.bits[3] > 0;
        } else if is_os2(info.info_size) {
            return Err(Error::Unsupported_Compression);
        } else {
            return Err(Error::Unsupported_BPP);
        }
    } else if compression == BMP_Compression::RGB.0 {
        if info.bpp == 1 || info.bpp == 2 || info.bpp == 4 || info.bpp == 8 {
            is_indexed = true;
        } else if info.bpp == 16 || info.bpp == 32 {
            let result = match read_or_make_bit_masks(data, &mut pos, &info) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            bm = result.0;
            bm_read = result.1;
        } else if info.bpp == 24 {
        } else {
            return Err(Error::Unsupported_BPP);
        }
    } else if compression == BMP_Compression::RLE4.0 {
        if info.bpp != 4 {
            return Err(Error::Unsupported_BPP);
        }
        is_indexed = true;
    } else if compression == BMP_Compression::RLE8.0 {
        if info.bpp != 8 {
            return Err(Error::Unsupported_BPP);
        }
        is_indexed = true;
    } else {
        return Err(Error::Unsupported_Compression);
    }
    let mut loaded = Image::default();
    loaded.which = image_base::Which_File_Type::BMP;
    loaded.width = w as isize;
    loaded.height = h as isize;
    loaded.depth = 8;
    if options.return_header || options.return_metadata {
        loaded.metadata = Image_Metadata::BMP(BMP_Info { info: info });
    }
    let keep_indexed = is_indexed && options.do_not_expand_indexed;
    loaded.channels = if keep_indexed {
        1
    } else if has_alpha {
        4
    } else {
        3
    };
    if options.do_not_decompress_image {
        return Ok((loaded, pos));
    }
    let bytes_needed = loaded.width * loaded.height * loaded.channels;
    if bytes_needed < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    loaded.pixels = vec![0u8; bytes_needed as usize];
    if compression == BMP_Compression::Bit_Fields.0
        || compression == BMP_Compression::Alpha_Bit_Fields.0
        || compression == BMP_Compression::RGB.0
    {
        match decode_rgb(
            data,
            &mut pos,
            &mut loaded,
            &info,
            &bm,
            bm_read,
            keep_indexed,
        ) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    } else if compression == BMP_Compression::RLE4.0 || compression == BMP_Compression::RLE8.0 {
        match decode_rle(data, &mut pos, &mut loaded, &info, keep_indexed) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    } else {
        return Err(Error::Unsupported_Compression);
    }
    if info.height < 0 {
        let row_bytes = (loaded.width * loaded.channels) as usize;
        let height = loaded.height as usize;
        let mut y = 0usize;
        while y < height / 2 {
            let top = y * row_bytes;
            let bottom = (height - y - 1) * row_bytes;
            let mut x = 0usize;
            while x < row_bytes {
                let temp = loaded.pixels[top + x];
                loaded.pixels[top + x] = loaded.pixels[bottom + x];
                loaded.pixels[bottom + x] = temp;
                x += 1;
            }
            y += 1;
        }
    }
    if options.alpha_drop_if_present {
        if !image_base::alpha_drop_if_present(&mut loaded, options, Alpha_Key::None) {
            return Err(Error::Post_Processing_Error);
        }
    } else if options.alpha_premultiply && (loaded.channels == 2 || loaded.channels == 4) {
        if !image_base::premultiply_alpha(&mut loaded) {
            return Err(Error::Post_Processing_Error);
        }
    } else if options.alpha_add_if_missing && (loaded.channels == 1 || loaded.channels == 3) {
        if !image_base::alpha_add_if_missing(&mut loaded, Alpha_Key::None) {
            return Err(Error::Out_Of_Memory);
        }
    }
    return Ok((loaded, pos));
}

/// Decodes a BMP image from a byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let result = decode_bmp(data, options);
    match result {
        Ok(value) => return Ok(value.0),
        Err(err) => return Err(err),
    }
}

/// Decodes a BMP image from a byte-slice context, advancing its window.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let data = ctx.window;
    let result = decode_bmp(data, options);
    match result {
        Ok(value) => {
            let consumed = value.1;
            ctx.window = &ctx.window[consumed..];
            ctx.offset += consumed;
            return Ok(value.0);
        }
        Err(err) => return Err(err),
    }
}

/// Reads a BMP file from disk.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Encodes an image into a BMP byte buffer.
pub fn save_to_buffer(output: &mut Vec<u8>, img: &Image, _options: Options) -> Result<(), Error> {
    if img.width <= 0 || img.height <= 0 || image_base::dimensions_too_large(img.width, img.height)
    {
        return Err(Error::Invalid_Input_Image);
    }
    let pixels = img.width * img.height;
    if img.depth != 8 || img.channels < 3 || img.channels > 4 {
        return Err(Error::Invalid_Input_Image);
    }
    if img.channels * pixels != img.pixels.len() as isize {
        return Err(Error::Invalid_Input_Image);
    }
    let header_version = if img.channels == 4 {
        BMP_Version::V4
    } else {
        BMP_Version::V3
    };
    let header_size = header_version.0;
    let total_header_size = header_size + 14;
    let pixel_count_bytes = align4_internal(img.width * img.channels) * img.height;
    let mut header = BMP_Header::default();
    header.magic = BMP_Magic::Bitmap;
    header.size = total_header_size + pixel_count_bytes as u32;
    header._res1 = 0;
    header._res2 = 0;
    header.pixel_offset = total_header_size;
    header.info_size = header_version;
    header.width = img.width as i32;
    header.height = img.height as i32;
    header.planes = 1;
    header.bpp = (8 * img.channels) as u16;
    header.compression = if img.channels == 4 {
        BMP_Compression::Bit_Fields
    } else {
        BMP_Compression::RGB
    };
    header.image_size = pixel_count_bytes as u32;
    header.pels_per_meter = [2835, 2835];
    header.colors_used = 0;
    header.colors_important = 0;
    if img.channels == 4 {
        header.masks = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000];
        header.colorspace = BMP_Logical_Color_Space::sRGB;
    } else {
        header.masks = [0; 4];
        header.colorspace = BMP_Logical_Color_Space::CALIBRATED_RGB;
    }
    output.clear();
    output.resize(header.size as usize, 0);
    let header_bytes = serialize_header(&header);
    let written = total_header_size as usize;
    output[0..written].copy_from_slice(&header_bytes[0..written]);
    let width = img.width as usize;
    let height = img.height as usize;
    if img.channels == 3 {
        let row_bytes = width * 3;
        let row_padded = align4_internal(row_bytes as isize) as usize;
        let mut y = 0usize;
        while y < height {
            let row_offset = row_padded * (height - y - 1) + written;
            let mut x = 0usize;
            while x < width {
                let src = (y * width + x) * 3;
                output[row_offset + x * 3] = img.pixels[src + 2];
                output[row_offset + x * 3 + 1] = img.pixels[src + 1];
                output[row_offset + x * 3 + 2] = img.pixels[src];
                x += 1;
            }
            let mut p = row_bytes;
            while p < row_padded {
                output[row_offset + p] = 0;
                p += 1;
            }
            y += 1;
        }
    } else {
        let row_bytes = width * 4;
        let mut y = 0usize;
        while y < height {
            let row_offset = row_bytes * (height - y - 1) + written;
            let mut x = 0usize;
            while x < width {
                let src = (y * width + x) * 4;
                output[row_offset + x * 4] = img.pixels[src + 2];
                output[row_offset + x * 4 + 1] = img.pixels[src + 1];
                output[row_offset + x * 4 + 2] = img.pixels[src];
                output[row_offset + x * 4 + 3] = img.pixels[src + 3];
                x += 1;
            }
            y += 1;
        }
    }
    return Ok(());
}

/// Writes an image as a BMP file.
pub fn save_to_file(filename: &str, img: &Image, options: Options) -> Result<(), Error> {
    let mut data = Vec::new();
    match save_to_buffer(&mut data, img, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match std::fs::write(filename, &data) {
        Ok(()) => return Ok(()),
        Err(_) => return Err(Error::Unable_To_Write_File),
    }
}

/// Clears an image after use.
pub fn destroy(img: &mut Image) {
    img.pixels.clear();
    img.metadata = Image_Metadata::None;
    return;
}

#[cfg(test)]
mod bmp_test;
