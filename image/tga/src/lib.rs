//! # tga
//! The loader also handles color-mapped, grayscale and run-length encoded TGA data, plus optional TGA 2.0 footer/extension metadata.
//! Allocation arguments are replaced by owned vectors; the streaming context is reduced to a byte-slice window.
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
    Alpha_Key, Error, Image, Image_Metadata, New_TGA_Signature, Options, RGBA_Pixel, RGB_Pixel,
    TGA_Alpha_Kind, TGA_Data_Type, TGA_DateTime, TGA_Extension, TGA_Footer, TGA_Header, TGA_Info,
    TGA_Software_Version, TGA_Time,
};

/// Interleaving mask in the TGA image descriptor.
pub const IMAGE_DESCRIPTOR_INTERLEAVING_MASK: u8 = (1 << 6) | (1 << 7);
/// Right-to-left origin bit in the TGA image descriptor.
pub const IMAGE_DESCRIPTOR_RIGHT_MASK: u8 = 1 << 4;
/// Top-to-bottom origin bit in the TGA image descriptor.
pub const IMAGE_DESCRIPTOR_TOP_MASK: u8 = 1 << 5;

/// A byte-slice backed context matching the subset of `compress.Context` used by the TGA loader.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    /// Unread input bytes.
    pub window: &'a [u8],
    /// Complete input slice for footer/extension peeks.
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

fn read_u16_le(bytes: &[u8], offset: usize) -> u16 {
    return u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    return u32::from_le_bytes([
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

fn parse_header(bytes: &[u8]) -> TGA_Header {
    return TGA_Header {
        id_length: bytes[0],
        color_map_type: bytes[1],
        data_type_code: TGA_Data_Type(bytes[2]),
        color_map_origin: read_u16_le(bytes, 3),
        color_map_length: read_u16_le(bytes, 5),
        color_map_depth: bytes[7],
        origin: [read_u16_le(bytes, 8), read_u16_le(bytes, 10)],
        dimensions: [read_u16_le(bytes, 12), read_u16_le(bytes, 14)],
        bits_per_pixel: bytes[16],
        image_descriptor: bytes[17],
    };
}

fn write_header(output: &mut [u8], header: &TGA_Header) {
    output[0] = header.id_length;
    output[1] = header.color_map_type;
    output[2] = header.data_type_code.0;
    write_u16_le(output, 3, header.color_map_origin);
    write_u16_le(output, 5, header.color_map_length);
    output[7] = header.color_map_depth;
    write_u16_le(output, 8, header.origin[0]);
    write_u16_le(output, 10, header.origin[1]);
    write_u16_le(output, 12, header.dimensions[0]);
    write_u16_le(output, 14, header.dimensions[1]);
    output[16] = header.bits_per_pixel;
    output[17] = header.image_descriptor;
    return;
}

fn parse_footer(bytes: &[u8]) -> TGA_Footer {
    let mut footer = TGA_Footer::default();
    footer.extension_area_offset = read_u32_le(bytes, 0);
    footer.developer_directory_offset = read_u32_le(bytes, 4);
    let mut i = 0usize;
    while i < 18 {
        footer.signature[i] = bytes[8 + i];
        i += 1;
    }
    return footer;
}

fn parse_extension(bytes: &[u8]) -> TGA_Extension {
    let mut ext = TGA_Extension::default();
    ext.extension_size = read_u16_le(bytes, 0);
    let mut i = 0usize;
    while i < 41 {
        ext.author_name[i] = bytes[2 + i];
        i += 1;
    }
    i = 0;
    while i < 324 {
        ext.author_comments[i] = bytes[43 + i];
        i += 1;
    }
    ext.datetime.month = read_u16_le(bytes, 367);
    ext.datetime.day = read_u16_le(bytes, 369);
    ext.datetime.year = read_u16_le(bytes, 371);
    ext.datetime.hour = read_u16_le(bytes, 373);
    ext.datetime.minute = read_u16_le(bytes, 375);
    ext.datetime.second = read_u16_le(bytes, 377);
    i = 0;
    while i < 41 {
        ext.job_name[i] = bytes[379 + i];
        i += 1;
    }
    ext.job_time.hour = read_u16_le(bytes, 420);
    ext.job_time.minute = read_u16_le(bytes, 422);
    ext.job_time.second = read_u16_le(bytes, 424);
    i = 0;
    while i < 41 {
        ext.software_id[i] = bytes[426 + i];
        i += 1;
    }
    ext.software_version.number = read_u16_le(bytes, 467);
    ext.software_version.letter = bytes[469];
    i = 0;
    while i < 4 {
        ext.key_color[i] = bytes[470 + i];
        i += 1;
    }
    ext.aspect_ratio[0] = read_u16_le(bytes, 474);
    ext.aspect_ratio[1] = read_u16_le(bytes, 476);
    ext.gamma[0] = read_u16_le(bytes, 478);
    ext.gamma[1] = read_u16_le(bytes, 480);
    ext.color_correction_offset = read_u32_le(bytes, 482);
    ext.postage_stamp_offset = read_u32_le(bytes, 486);
    ext.scanline_offset = read_u32_le(bytes, 490);
    ext.attributes = TGA_Alpha_Kind(bytes[494]);
    return ext;
}

fn string_from_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for byte in bytes {
        out.push(*byte as char);
    }
    return out;
}

fn channel_layout(
    dest_depth: isize,
    color_mapped: bool,
    black_white: bool,
) -> std::option::Option<(isize, isize)> {
    if dest_depth == 8 {
        return Some((1, 1));
    }
    if dest_depth == 15 || dest_depth == 16 {
        return Some((if color_mapped { 1 } else { 2 }, 3));
    }
    if dest_depth == 24 {
        return Some((if color_mapped || black_white { 1 } else { 3 }, 3));
    }
    if dest_depth == 32 {
        return Some((if color_mapped { 1 } else { 4 }, 4));
    }
    return None;
}

fn decode_tga(data: &[u8], original: &[u8], options: Options) -> Result<(Image, usize), Error> {
    let options = match image_base::normalize_options(options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut footer = TGA_Footer::default();
    let mut have_footer = false;
    let mut extension = TGA_Extension::default();
    let mut have_extension = false;
    let filesize = original.len();
    if options.return_metadata && filesize >= 18 + 26 {
        let footer_start = filesize - 26;
        let parsed_footer = parse_footer(&original[footer_start..filesize]);
        if &parsed_footer.signature == New_TGA_Signature {
            have_footer = true;
            footer = parsed_footer;
            let ext_offset = footer.extension_area_offset as usize;
            if ext_offset <= filesize && filesize - ext_offset > 495 {
                let parsed_ext = parse_extension(&original[ext_offset..ext_offset + 495]);
                if parsed_ext.extension_size == 495 {
                    have_extension = true;
                    extension = parsed_ext;
                }
            }
        }
    }
    if data.len() < 18 {
        return Err(Error::Short_Buffer);
    }
    let header = parse_header(&data[0..18]);
    let mut pos = 18usize;
    let mut rle_encoding = false;
    let mut color_mapped = false;
    let mut black_white = false;
    let mut dest_depth = header.bits_per_pixel as isize;
    if header.data_type_code == TGA_Data_Type::Compressed_RGB {
        rle_encoding = true;
    } else if header.data_type_code == TGA_Data_Type::Uncompressed_RGB {
    } else if header.data_type_code == TGA_Data_Type::Uncompressed_Black_White {
        black_white = true;
        dest_depth = if options.do_not_expand_grayscale {
            8
        } else {
            24
        };
    } else if header.data_type_code == TGA_Data_Type::Uncompressed_Color_Mapped {
        color_mapped = true;
    } else if header.data_type_code == TGA_Data_Type::Compressed_Color_Mapped {
        color_mapped = true;
        rle_encoding = true;
    } else if header.data_type_code == TGA_Data_Type::Compressed_Black_White {
        black_white = true;
        rle_encoding = true;
        dest_depth = if options.do_not_expand_grayscale {
            8
        } else {
            24
        };
    } else {
        return Err(Error::Unsupported_Format);
    }
    if color_mapped {
        if header.color_map_type != 1 {
            return Err(Error::Unsupported_Format);
        }
        dest_depth = header.color_map_depth as isize;
        if header.bits_per_pixel != 8
            || header.color_map_origin != 0
            || header.color_map_length > 256
        {
            return Err(Error::Unsupported_Format);
        }
    }
    let layout = match channel_layout(dest_depth, color_mapped, black_white) {
        Some(value) => value,
        None => return Err(Error::Unsupported_Format),
    };
    let src_channels = layout.0;
    let mut dest_channels = layout.1;
    if color_mapped && options.do_not_expand_indexed {
        dest_channels = 1;
    }
    if header.image_descriptor & IMAGE_DESCRIPTOR_INTERLEAVING_MASK != 0 {
        return Err(Error::Unsupported_Format);
    }
    if header.dimensions[0] == 0 || header.dimensions[1] == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if (header.dimensions[0] as u64).wrapping_mul(header.dimensions[1] as u64)
        > image_base::MAX_DIMENSIONS
    {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut loaded = Image::default();
    loaded.which = image_base::Which_File_Type::TGA;
    loaded.channels = dest_channels;
    loaded.depth = 8;
    loaded.width = header.dimensions[0] as isize;
    loaded.height = header.dimensions[1] as isize;
    let id_length = header.id_length as usize;
    if id_length > data.len() - pos {
        return Err(Error::Corrupt);
    }
    let id_bytes = &data[pos..pos + id_length];
    pos += id_length;
    let mut image_id_bytes = id_bytes;
    if options.return_metadata {
        let mut end = image_id_bytes.len();
        while end > 0 && image_id_bytes[end - 1] == 0 {
            end -= 1;
        }
        image_id_bytes = &image_id_bytes[0..end];
    }
    if options.return_header || options.return_metadata {
        let mut info = TGA_Info::default();
        info.header = header;
        if options.return_metadata {
            info.image_id = string_from_bytes(image_id_bytes);
            if have_footer {
                info.footer = Some(footer);
            }
            if have_extension {
                info.extension = Some(extension);
            }
        }
        loaded.metadata = Image_Metadata::TGA(info);
    }
    if options.do_not_decompress_image {
        if black_white {
            loaded.channels = 1;
        }
        return Ok((loaded, pos));
    }
    let mut color_map = Vec::new();
    if color_mapped {
        let length = header.color_map_length as usize;
        color_map = vec![RGBA_Pixel::default(); length];
        let mut i = 0usize;
        while i < length {
            if header.color_map_depth == 15 || header.color_map_depth == 16 {
                if data.len() - pos < 2 {
                    return Err(Error::Corrupt);
                }
                color_map[i] = RGBA_Pixel {
                    r: data[pos],
                    g: data[pos + 1],
                    b: 255,
                    a: 255,
                };
                pos += 2;
            } else if header.color_map_depth == 24 {
                if data.len() - pos < 3 {
                    return Err(Error::Corrupt);
                }
                color_map[i] = RGBA_Pixel {
                    r: data[pos],
                    g: data[pos + 1],
                    b: data[pos + 2],
                    a: 255,
                };
                pos += 3;
            } else if header.color_map_depth == 32 {
                if data.len() - pos < 4 {
                    return Err(Error::Corrupt);
                }
                color_map[i] = RGBA_Pixel {
                    r: data[pos],
                    g: data[pos + 1],
                    b: data[pos + 2],
                    a: data[pos + 3],
                };
                pos += 4;
            } else {
                return Err(Error::Unsupported_Format);
            }
            i += 1;
        }
    }
    let bytes_needed = loaded.channels * loaded.width * loaded.height;
    if bytes_needed < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    loaded.pixels = vec![0u8; bytes_needed as usize];
    let origin_is_top = header.image_descriptor & IMAGE_DESCRIPTOR_TOP_MASK != 0;
    let origin_is_left = header.image_descriptor & IMAGE_DESCRIPTOR_RIGHT_MASK == 0;
    let mut rle_repetition_count: i32 = 0;
    let mut read_pixel = true;
    let mut is_packet_rle = false;
    let mut pixel = RGBA_Pixel::default();
    let stride = loaded.width * loaded.channels;
    let mut line: isize = if origin_is_top { 0 } else { loaded.height - 1 };
    let mut row = 0isize;
    while row < loaded.height {
        let mut offset: isize = line * stride
            + if origin_is_left {
                0
            } else {
                stride - loaded.channels
            };
        let mut x = 0isize;
        while x < loaded.width {
            if rle_encoding {
                if rle_repetition_count == 0 {
                    if pos >= data.len() {
                        return Err(Error::Corrupt);
                    }
                    let command = data[pos];
                    pos += 1;
                    is_packet_rle = (command >> 7) != 0;
                    rle_repetition_count = 1 + (command & 0x7F) as i32;
                    read_pixel = true;
                } else if !is_packet_rle {
                    read_pixel = rle_repetition_count > 0;
                } else {
                    read_pixel = false;
                }
            }
            if read_pixel {
                if data.len() - pos < src_channels as usize {
                    return Err(Error::Corrupt);
                }
                let mut src = [0u8; 4];
                let mut s = 0usize;
                while s < src_channels as usize {
                    src[s] = data[pos + s];
                    s += 1;
                }
                pos += src_channels as usize;
                if src_channels == 1 {
                    if black_white {
                        pixel = RGBA_Pixel {
                            r: src[0],
                            g: src[0],
                            b: src[0],
                            a: 255,
                        };
                    } else if options.do_not_expand_indexed {
                        pixel = RGBA_Pixel {
                            r: src[0],
                            g: 0,
                            b: 0,
                            a: 255,
                        };
                    } else {
                        if src[0] as usize >= color_map.len() {
                            return Err(Error::Corrupt);
                        }
                        if header.color_map_depth == 24 || header.color_map_depth == 32 {
                            let lut = color_map[src[0] as usize];
                            pixel = RGBA_Pixel {
                                r: lut.b,
                                g: lut.g,
                                b: lut.r,
                                a: lut.a,
                            };
                        } else if header.color_map_depth == 15 || header.color_map_depth == 16 {
                            let lut = color_map[src[0] as usize];
                            let v = (lut.r as u16) | ((lut.g as u16) << 8);
                            let b = ((v & 31) << 3) as u8;
                            let g = (((v >> 5) & 31) << 3) as u8;
                            let r = (((v >> 10) & 31) << 3) as u8;
                            pixel = RGBA_Pixel {
                                r: r,
                                g: g,
                                b: b,
                                a: 255,
                            };
                        }
                    }
                } else if src_channels == 2 {
                    let v = (src[0] as u16) | ((src[1] as u16) << 8);
                    let b = ((v & 31) << 3) as u8;
                    let g = (((v >> 5) & 31) << 3) as u8;
                    let r = (((v >> 10) & 31) << 3) as u8;
                    pixel = RGBA_Pixel {
                        r: r,
                        g: g,
                        b: b,
                        a: 255,
                    };
                } else if src_channels == 3 {
                    pixel = RGBA_Pixel {
                        r: src[2],
                        g: src[1],
                        b: src[0],
                        a: 255,
                    };
                } else if src_channels == 4 {
                    pixel = RGBA_Pixel {
                        r: src[2],
                        g: src[1],
                        b: src[0],
                        a: src[3],
                    };
                } else {
                    return Err(Error::Corrupt);
                }
            }
            if offset < 0 {
                return Err(Error::Corrupt);
            }
            let start = offset as usize;
            let count = loaded.channels as usize;
            if start + count > loaded.pixels.len() {
                return Err(Error::Corrupt);
            }
            loaded.pixels[start] = pixel.r;
            if count > 1 {
                loaded.pixels[start + 1] = pixel.g;
            }
            if count > 2 {
                loaded.pixels[start + 2] = pixel.b;
            }
            if count > 3 {
                loaded.pixels[start + 3] = pixel.a;
            }
            offset += if origin_is_left {
                loaded.channels
            } else {
                -loaded.channels
            };
            rle_repetition_count -= 1;
            x += 1;
        }
        line += if origin_is_top { 1 } else { -1 };
        row += 1;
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

/// Decodes a TGA image from a byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let result = decode_tga(data, data, options);
    match result {
        Ok(value) => return Ok(value.0),
        Err(err) => return Err(err),
    }
}

/// Decodes a TGA image from a byte-slice context, advancing its window.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let data = ctx.window;
    let original = ctx.original;
    let result = decode_tga(data, original, options);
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

/// Reads a TGA file from disk.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Encodes an image into a TGA byte buffer.
pub fn save_to_buffer(output: &mut Vec<u8>, img: &Image, _options: Options) -> Result<(), Error> {
    if img.width <= 0
        || img.height <= 0
        || img.width > 65535
        || img.height > 65535
        || image_base::dimensions_too_large(img.width, img.height)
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
    let necessary = pixels * img.channels + 18;
    if necessary < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    output.clear();
    output.resize(necessary as usize, 0);
    let header = TGA_Header {
        data_type_code: TGA_Data_Type::Uncompressed_RGB,
        dimensions: [img.width as u16, img.height as u16],
        bits_per_pixel: (img.depth * img.channels) as u8,
        image_descriptor: 1 << 5,
        ..TGA_Header::default()
    };
    write_header(&mut output[0..18], &header);
    let count = pixels as usize;
    let mut i = 0usize;
    if img.channels == 3 {
        while i < count {
            output[18 + i * 3] = img.pixels[i * 3 + 2];
            output[18 + i * 3 + 1] = img.pixels[i * 3 + 1];
            output[18 + i * 3 + 2] = img.pixels[i * 3];
            i += 1;
        }
    } else {
        while i < count {
            output[18 + i * 4] = img.pixels[i * 4 + 2];
            output[18 + i * 4 + 1] = img.pixels[i * 4 + 1];
            output[18 + i * 4 + 2] = img.pixels[i * 4];
            output[18 + i * 4 + 3] = img.pixels[i * 4 + 3];
            i += 1;
        }
    }
    return Ok(());
}

/// Writes an image as a TGA file.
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
mod tga_test;
