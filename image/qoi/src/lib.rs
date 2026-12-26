//! # qoi
//! The QOI specification is at <https://qoiformat.org>.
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
    Alpha_Key, Error, Image, Image_Metadata, Options, QOI_Color_Space, QOI_Header, QOI_Info,
    QOI_Magic, RGBA_Pixel, RGB_Pixel,
};

/// Opcode tags in the QOI stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum QOI_Opcode_Tag {
    /// 6-bit index into the color cache.
    INDEX = 0b0000_0000,
    /// Three 2-bit RGB differences biased by two.
    DIFF = 0b0100_0000,
    /// Green luma difference plus red/blue deltas.
    LUMA = 0b1000_0000,
    /// Run length biased by minus one.
    RUN = 0b1100_0000,
    /// Raw RGB pixel follows.
    RGB = 0b1111_1110,
    /// Raw RGBA pixel follows.
    RGBA = 0b1111_1111,
}

/// Mask selecting the two-bit opcode from a tag byte.
pub const QOI_Opcode_Mask: u8 = 0b1100_0000;
/// Mask selecting the six data bits from a tag byte.
pub const QOI_Data_Mask: u8 = 0b0011_1111;

/// Computes the QOI color-cache hash for an RGBA pixel.
pub fn qoi_hash(pixel: RGBA_Pixel) -> u8 {
    let i1 = (pixel.r as u16) * 3;
    let i2 = (pixel.g as u16) * 5;
    let i3 = (pixel.b as u16) * 7;
    let i4 = (pixel.a as u16) * 11;
    return ((i1 + i2 + i3 + i4) & 63) as u8;
}

/// A byte-slice backed context matching the subset of `compress.Context` used by the QOI loader.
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

/// Reads the QOI header from a byte slice, returning the header and decoded offset.
fn read_qoi_header(data: &[u8]) -> Result<(QOI_Header, usize), Error> {
    if data.len() < 14 {
        return Err(Error::Short_Buffer);
    }
    let header = QOI_Header {
        magic: u32::from_be_bytes([data[0], data[1], data[2], data[3]]),
        width: u32::from_be_bytes([data[4], data[5], data[6], data[7]]),
        height: u32::from_be_bytes([data[8], data[9], data[10], data[11]]),
        channels: data[12],
        color_space: QOI_Color_Space(data[13]),
    };
    return Ok((header, 14));
}

/// Writes a QOI header into `output`.
fn write_qoi_header(output: &mut Vec<u8>, header: &QOI_Header) {
    let magic = header.magic.to_be_bytes();
    let width = header.width.to_be_bytes();
    let height = header.height.to_be_bytes();
    output[0] = magic[0];
    output[1] = magic[1];
    output[2] = magic[2];
    output[3] = magic[3];
    output[4] = width[0];
    output[5] = width[1];
    output[6] = width[2];
    output[7] = width[3];
    output[8] = height[0];
    output[9] = height[1];
    output[10] = height[2];
    output[11] = height[3];
    output[12] = header.channels;
    output[13] = header.color_space.0;
    return;
}

/// Encodes an `Image` into a QOI byte buffer.
pub fn save_to_buffer(output: &mut Vec<u8>, img: &Image, options: Options) -> Result<(), Error> {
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
    let max_size = pixels * (img.channels + 1) + 14 + 8;
    if max_size < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    output.clear();
    output.resize(max_size as usize, 0);
    let header = QOI_Header {
        magic: QOI_Magic,
        width: img.width as u32,
        height: img.height as u32,
        channels: img.channels as u8,
        color_space: if options.qoi_all_channels_linear {
            QOI_Color_Space::Linear
        } else {
            QOI_Color_Space::sRGB
        },
    };
    write_qoi_header(output, &header);
    let mut written = 14usize;
    let mut seen = [RGBA_Pixel::default(); 64];
    let mut pix = RGBA_Pixel {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    let mut prev = pix;
    let mut input_offset = 0usize;
    let input_len = img.pixels.len();
    let mut run: u8 = 0;
    while input_offset < input_len {
        if img.channels == 4 {
            pix.r = img.pixels[input_offset];
            pix.g = img.pixels[input_offset + 1];
            pix.b = img.pixels[input_offset + 2];
            pix.a = img.pixels[input_offset + 3];
            input_offset += 4;
        } else {
            pix.r = img.pixels[input_offset];
            pix.g = img.pixels[input_offset + 1];
            pix.b = img.pixels[input_offset + 2];
            input_offset += 3;
        }
        if pix == prev {
            run = run.wrapping_add(1);
            if run == 62 || input_offset == input_len {
                output[written] = (QOI_Opcode_Tag::RUN as u8) | (run - 1);
                written += 1;
                run = 0;
            }
        } else {
            if run > 0 {
                output[written] = (QOI_Opcode_Tag::RUN as u8) | (run - 1);
                written += 1;
                run = 0;
            }
            let index = qoi_hash(pix) as usize;
            if seen[index] == pix {
                output[written] = (QOI_Opcode_Tag::INDEX as u8) | (index as u8);
                written += 1;
            } else {
                seen[index] = pix;
                if pix.a == prev.a {
                    let dr = pix.r.wrapping_sub(prev.r);
                    let dg = pix.g.wrapping_sub(prev.g);
                    let db = pix.b.wrapping_sub(prev.b);
                    let diff_r = dr.wrapping_add(2);
                    let diff_g = dg.wrapping_add(2);
                    let diff_b = db.wrapping_add(2);
                    let luma_r = dr.wrapping_sub(dg).wrapping_add(8);
                    let luma_g = dg.wrapping_add(32);
                    let luma_b = db.wrapping_sub(dg).wrapping_add(8);
                    if diff_r < 4 && diff_g < 4 && diff_b < 4 {
                        output[written] =
                            (QOI_Opcode_Tag::DIFF as u8) | (diff_r << 4) | (diff_g << 2) | diff_b;
                        written += 1;
                    } else if luma_r < 16 && luma_g < 64 && luma_b < 16 {
                        output[written] = (QOI_Opcode_Tag::LUMA as u8) | luma_g;
                        output[written + 1] = (luma_r << 4) | luma_b;
                        written += 2;
                    } else {
                        output[written] = QOI_Opcode_Tag::RGB as u8;
                        output[written + 1] = pix.r;
                        output[written + 2] = pix.g;
                        output[written + 3] = pix.b;
                        written += 4;
                    }
                } else {
                    output[written] = QOI_Opcode_Tag::RGBA as u8;
                    output[written + 1] = pix.r;
                    output[written + 2] = pix.g;
                    output[written + 3] = pix.b;
                    output[written + 4] = pix.a;
                    written += 5;
                }
            }
        }
        prev = pix;
    }
    output[written] = 0;
    output[written + 1] = 0;
    output[written + 2] = 0;
    output[written + 3] = 0;
    output[written + 4] = 0;
    output[written + 5] = 0;
    output[written + 6] = 0;
    output[written + 7] = 1;
    written += 8;
    output.truncate(written);
    return Ok(());
}

/// Decodes a QOI stream from a byte slice.
fn decode_qoi(data: &[u8], options: Options) -> Result<(Image, usize), Error> {
    let options = match image_base::normalize_options(options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let parsed = match read_qoi_header(data) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let header = parsed.0;
    let mut pos = parsed.1;
    if header.magic != QOI_Magic {
        return Err(Error::Invalid_Signature);
    }
    if header.channels != 3 && header.channels != 4 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if header.color_space != QOI_Color_Space::sRGB && header.color_space != QOI_Color_Space::Linear
    {
        return Err(Error::Invalid_Color_Space);
    }
    if header.width == 0 || header.height == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if (header.width as u64).wrapping_mul(header.height as u64) > image_base::MAX_DIMENSIONS {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut loaded = Image::default();
    loaded.which = image_base::Which_File_Type::QOI;
    if options.return_header || options.return_metadata {
        loaded.metadata = Image_Metadata::QOI(QOI_Info { header: header });
    }
    loaded.width = header.width as isize;
    loaded.height = header.height as isize;
    loaded.depth = 8;
    if options.do_not_decompress_image {
        loaded.channels = header.channels as isize;
        return Ok((loaded, pos));
    }
    if header.channels == 4 && options.alpha_drop_if_present && !options.alpha_premultiply {
        loaded.channels = 3;
    } else if header.channels == 3 && options.alpha_add_if_missing {
        loaded.channels = 4;
    } else {
        loaded.channels = header.channels as isize;
    }
    let bytes_needed =
        image_base::compute_buffer_size(loaded.width, loaded.height, loaded.channels, 8, 0);
    if bytes_needed < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    loaded.pixels = vec![0u8; bytes_needed as usize];
    let mut seen = [RGBA_Pixel::default(); 64];
    let mut pix = RGBA_Pixel {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    let mut out_pos = 0usize;
    let out_len = loaded.pixels.len();
    let loaded_channels = loaded.channels as usize;
    let mut decode_loop = true;
    while decode_loop && out_pos < out_len {
        if pos >= data.len() {
            return Err(Error::Short_Buffer);
        }
        let byte = data[pos];
        pos += 1;
        if byte == QOI_Opcode_Tag::RGB as u8 {
            if data.len() - pos < 3 {
                return Err(Error::Short_Buffer);
            }
            pix.r = data[pos];
            pix.g = data[pos + 1];
            pix.b = data[pos + 2];
            pos += 3;
            seen[qoi_hash(pix) as usize] = pix;
        } else if byte == QOI_Opcode_Tag::RGBA as u8 {
            if data.len() - pos < 4 {
                return Err(Error::Short_Buffer);
            }
            pix.r = data[pos];
            pix.g = data[pos + 1];
            pix.b = data[pos + 2];
            pix.a = data[pos + 3];
            pos += 4;
            seen[qoi_hash(pix) as usize] = pix;
        } else {
            let tag = byte & QOI_Opcode_Mask;
            if tag == QOI_Opcode_Tag::INDEX as u8 {
                pix = seen[(byte & 63) as usize];
            } else if tag == QOI_Opcode_Tag::DIFF as u8 {
                let diff_r = ((byte >> 4) & 3).wrapping_sub(2);
                let diff_g = ((byte >> 2) & 3).wrapping_sub(2);
                let diff_b = (byte & 3).wrapping_sub(2);
                pix.r = pix.r.wrapping_add(diff_r);
                pix.g = pix.g.wrapping_add(diff_g);
                pix.b = pix.b.wrapping_add(diff_b);
                seen[qoi_hash(pix) as usize] = pix;
            } else if tag == QOI_Opcode_Tag::LUMA as u8 {
                if pos >= data.len() {
                    return Err(Error::Short_Buffer);
                }
                let data2 = data[pos];
                pos += 1;
                let diff_g = (byte & 63).wrapping_sub(32);
                let diff_r = diff_g.wrapping_sub(8).wrapping_add((data2 >> 4) & 15);
                let diff_b = diff_g.wrapping_sub(8).wrapping_add(data2 & 15);
                pix.r = pix.r.wrapping_add(diff_r);
                pix.g = pix.g.wrapping_add(diff_g);
                pix.b = pix.b.wrapping_add(diff_b);
                seen[qoi_hash(pix) as usize] = pix;
            } else {
                let length = (byte & 63) as usize + 1;
                if length * loaded_channels > out_len - out_pos {
                    return Err(Error::Corrupt);
                }
                let mut run_index = 0usize;
                while run_index < length {
                    if loaded_channels == 4 {
                        loaded.pixels[out_pos] = pix.r;
                        loaded.pixels[out_pos + 1] = pix.g;
                        loaded.pixels[out_pos + 2] = pix.b;
                        loaded.pixels[out_pos + 3] = pix.a;
                    } else {
                        loaded.pixels[out_pos] = pix.r;
                        loaded.pixels[out_pos + 1] = pix.g;
                        loaded.pixels[out_pos + 2] = pix.b;
                    }
                    out_pos += loaded_channels;
                    run_index += 1;
                }
                decode_loop = true;
                continue;
            }
        }
        if loaded_channels == 4 {
            loaded.pixels[out_pos] = pix.r;
            loaded.pixels[out_pos + 1] = pix.g;
            loaded.pixels[out_pos + 2] = pix.b;
            loaded.pixels[out_pos + 3] = pix.a;
        } else {
            loaded.pixels[out_pos] = pix.r;
            loaded.pixels[out_pos + 1] = pix.g;
            loaded.pixels[out_pos + 2] = pix.b;
        }
        out_pos += loaded_channels;
    }
    if data.len() - pos < 8 {
        return Err(Error::Missing_Or_Corrupt_Trailer);
    }
    let trailer = u64::from_be_bytes([
        data[pos],
        data[pos + 1],
        data[pos + 2],
        data[pos + 3],
        data[pos + 4],
        data[pos + 5],
        data[pos + 6],
        data[pos + 7],
    ]);
    pos += 8;
    if trailer != 1 {
        return Err(Error::Missing_Or_Corrupt_Trailer);
    }
    if loaded.channels == 4 && options.alpha_premultiply {
        if options.alpha_drop_if_present {
            if !image_base::alpha_drop_if_present(&mut loaded, options, Alpha_Key::None) {
                return Err(Error::Post_Processing_Error);
            }
        } else if !image_base::premultiply_alpha(&mut loaded) {
            return Err(Error::Post_Processing_Error);
        }
    }
    return Ok((loaded, pos));
}

/// Decodes a QOI image from a byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let result = decode_qoi(data, options);
    match result {
        Ok(value) => return Ok(value.0),
        Err(err) => return Err(err),
    }
}

/// Decodes a QOI image from a byte-slice context, advancing its window.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let data = ctx.window;
    let result = decode_qoi(data, options);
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

/// Reads a QOI file from disk.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Writes an image as a QOI file.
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
mod qoi_test;
