//! PNG decoding: chunk stream parsing, scanline defiltering and post-processing.
//! Allocators are replaced by owned vectors.

use std::vec::Vec;

use crate::compress;
use crate::image::{
    self, Alpha_Key, Image, Options, PNG_Chunk, PNG_Chunk_Header, PNG_Chunk_Type, PNG_Color_Type,
    PNG_Info, PNG_Interlace_Method, Which_File_Type, PNG_IHDR, PNG_IHDR_SIZE,
};
use crate::png_common::*;

/// Decodes a PNG image from an in-memory byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let mut ctx = compress::init_context_from_slice(data);
    let result = load_from_context(&mut ctx, options);
    compress::destroy_context(&mut ctx);
    return result;
}

/// Decodes a PNG image from a file path.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(v) => v,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Reads exactly `len` bytes from a compression context.
fn read_exact(ctx: &mut compress::Context, len: usize) -> Result<Vec<u8>, Error> {
    let mut buf = vec![0u8; len];
    let err = compress::read_slice(ctx, &mut buf);
    if err != compress::IoError::None {
        return Err(map_io_error(err));
    }
    return Ok(buf);
}

/// Ensures at least `need` bytes are buffered and returns them.
fn peek_bytes(ctx: &mut compress::Context, need: usize) -> Option<Vec<u8>> {
    if ctx.window_len() < need {
        let err = compress::refill_window(ctx, need);
        if err != compress::IoError::None {
            return None;
        }
    }
    let mut out = Vec::with_capacity(need);
    let mut i = 0usize;
    while i < need {
        out.push(ctx.window()[i]);
        i += 1;
    }
    return Some(out);
}

fn peek_chunk_header(ctx: &mut compress::Context) -> Option<PNG_Chunk_Header> {
    let bytes = match peek_bytes(ctx, 8) {
        Some(v) => v,
        None => return None,
    };
    return Some(PNG_Chunk_Header {
        length: read_u32be(&bytes, 0),
        r#type: PNG_Chunk_Type(read_u32be(&bytes, 4)),
    });
}

fn has_trailing_data(ctx: &mut compress::Context) -> bool {
    if ctx.window_len() > 0 {
        return true;
    }
    if compress::is_memory_context(ctx) {
        return false;
    }
    let err = compress::refill_window(ctx, 1);
    return err == compress::IoError::None;
}

/// Reads and validates a 13-byte `IHDR` chunk from `ctx`.
pub fn read_header(ctx: &mut compress::Context) -> Result<PNG_IHDR, Error> {
    let c = match read_chunk(ctx) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if c.data.len() != PNG_IHDR_SIZE {
        return Err(Error::IHDR_Corrupt);
    }
    let header = ihdr_from_bytes(&c.data);
    let valid = validate_ihdr(header);
    if valid != Error::None {
        return Err(valid);
    }
    return Ok(header);
}

/// Reads one PNG chunk from `ctx` and verifies its CRC-32.
pub fn read_chunk(ctx: &mut compress::Context) -> Result<PNG_Chunk, Error> {
    let header_bytes = match read_exact(ctx, 8) {
        Ok(v) => v,
        Err(_) => return Err(Error::Stream_Too_Short),
    };
    let header = PNG_Chunk_Header {
        length: read_u32be(&header_bytes, 0),
        r#type: PNG_Chunk_Type(read_u32be(&header_bytes, 4)),
    };
    if header.length as u64 > max_chunk_payload(header.r#type) {
        if header.r#type == PNG_Chunk_Type::IDAT {
            return Err(Error::IDAT_Size_Too_Large);
        }
        return Err(Error::Invalid_Chunk_Length);
    }
    let data = match read_exact(ctx, header.length as usize) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let crc_bytes = match read_exact(ctx, 4) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let stored_crc = read_u32be(&crc_bytes, 0);
    let type_bytes = header.r#type.bytes();
    let mut computed = crate::checksum::crc32(&type_bytes, 0);
    computed = crate::checksum::crc32(&data, computed);
    if stored_crc != computed {
        return Err(Error::Checksum_Failed);
    }
    return Ok(PNG_Chunk {
        header,
        data,
        crc: stored_crc,
    });
}

/// Reads an ancillary chunk, optionally skipping one with a bad CRC.
pub fn read_ancillary_chunk(
    ctx: &mut compress::Context,
    chunk_type: PNG_Chunk_Type,
    skip_corrupt: bool,
) -> Result<Option<PNG_Chunk>, Error> {
    match read_chunk(ctx) {
        Ok(c) => return Ok(Some(c)),
        Err(err) => {
            if skip_corrupt && err == Error::Checksum_Failed && chunk_type.bytes()[0] & 0x20 != 0 {
                return Ok(None);
            }
            return Err(err);
        }
    }
}

/// Returns a deep copy of a chunk with its payload owned.
pub fn copy_chunk(src: &PNG_Chunk) -> Result<PNG_Chunk, Error> {
    if src.header.length as usize != src.data.len() {
        return Err(Error::Invalid_Chunk_Length);
    }
    return Ok(PNG_Chunk {
        header: src.header,
        data: src.data.clone(),
        crc: src.crc,
    });
}

/// Deep-copies a chunk and appends it to `list`.
pub fn append_chunk(list: &mut Vec<PNG_Chunk>, src: &PNG_Chunk) -> Result<(), Error> {
    if src.header.length as usize != src.data.len() {
        return Err(Error::Invalid_Chunk_Length);
    }
    let copy = match copy_chunk(src) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    list.push(copy);
    return Ok(());
}

/// Returns the four-character name of a chunk type.
pub fn chunk_type_to_name(chunk_type: PNG_Chunk_Type) -> String {
    return chunk_type.name();
}

/// Evaluates the PNG Paeth predictor over three neighbour bytes.
pub fn filter_paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let a: i16 = left as i16;
    let b: i16 = up as i16;
    let c: i16 = up_left as i16;
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        return left;
    }
    if pb <= pc {
        return up;
    }
    return up_left;
}

/// Defilters inflated `IDAT` scanlines into `img.pixels`.
pub fn defilter(
    img: &mut Image,
    filter_bytes: &[u8],
    header: &PNG_IHDR,
    _options: Options,
) -> Result<(), Error> {
    let mut input = filter_bytes;
    let width = header.width as i32;
    let height = header.height as i32;
    let channels = img.channels;
    let depth = header.bit_depth as i32;
    let rescale = !header.color_type.contains(PNG_Color_Type::Color);
    let bytes_per_channel: i32 = if depth == 16 { 2 } else { 1 };
    let output_depth: i32 = if depth == 16 { 16 } else { 8 };
    let num_bytes = image::compute_buffer_size(width, height, channels, output_depth, 0);
    if num_bytes < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    img.pixels.clear();
    img.pixels.resize(num_bytes as usize, 0);
    if header.interlace_method != PNG_Interlace_Method::Adam7 {
        let mut params = Filter_Params {
            src: input,
            dest: &mut img.pixels,
            width,
            height,
            channels,
            depth,
            rescale,
        };
        let ok: bool;
        if depth == 8 {
            ok = defilter_8(&mut params);
        } else if depth < 8 {
            ok = defilter_less_than_8(&mut params);
            img.depth = 8;
        } else {
            ok = defilter_16(&mut params);
        }
        if !ok {
            return Err(Error::Unknown_Filter_Method);
        }
    } else {
        let width_usize = width as usize;
        let height_usize = height as usize;
        let channels_usize = channels as usize;
        let mut pass = 0usize;
        while pass < 7 {
            let x = (width_usize + ADAM7_X_SPACING[pass] - 1 - ADAM7_X_ORIG[pass])
                / ADAM7_X_SPACING[pass];
            let y = (height_usize + ADAM7_Y_SPACING[pass] - 1 - ADAM7_Y_ORIG[pass])
                / ADAM7_Y_SPACING[pass];
            if x > 0 && y > 0 {
                let temp_len = image::compute_buffer_size(
                    x as i32,
                    y as i32,
                    channels,
                    if depth == 16 { 16 } else { 8 },
                    0,
                );
                if temp_len < 0 {
                    return Err(Error::Unable_To_Allocate_Or_Resize);
                }
                let mut temp = vec![0u8; temp_len as usize];
                let mut params = Filter_Params {
                    src: input,
                    dest: &mut temp,
                    width: x as i32,
                    height: y as i32,
                    channels,
                    depth,
                    rescale,
                };
                let ok: bool;
                if depth == 8 {
                    ok = defilter_8(&mut params);
                } else if depth < 8 {
                    ok = defilter_less_than_8(&mut params);
                    img.depth = 8;
                } else {
                    ok = defilter_16(&mut params);
                }
                if !ok {
                    return Err(Error::Unknown_Filter_Method);
                }
                let mut t = 0usize;
                let mut j = 0usize;
                while j < y {
                    let mut i = 0usize;
                    while i < x {
                        let out_y = j * ADAM7_Y_SPACING[pass] + ADAM7_Y_ORIG[pass];
                        let out_x = i * ADAM7_X_SPACING[pass] + ADAM7_X_ORIG[pass];
                        let out_off =
                            out_y * width_usize * channels_usize * bytes_per_channel as usize
                                + out_x * channels_usize * bytes_per_channel as usize;
                        let mut z = 0usize;
                        while z < channels_usize * bytes_per_channel as usize {
                            img.pixels[out_off + z] = temp[t + z];
                            z += 1;
                        }
                        t += channels_usize * bytes_per_channel as usize;
                        i += 1;
                    }
                    j += 1;
                }
                let stride = image::compute_buffer_size(x as i32, y as i32, channels, depth, 1);
                if stride < 0 || stride as usize > input.len() {
                    return Err(Error::Unknown_Filter_Method);
                }
                input = &input[stride as usize..];
            }
            pass += 1;
        }
    }
    if img.depth == 16 && cfg!(target_endian = "little") {
        let mut i = 0usize;
        while i + 1 < img.pixels.len() {
            let a = img.pixels[i];
            img.pixels[i] = img.pixels[i + 1];
            img.pixels[i + 1] = a;
            i += 2;
        }
    }
    return Ok(());
}

/// Defilters 8-bit PNG scanlines from `params.src` into `params.dest`.
pub fn defilter_8(params: &mut Filter_Params<'_>) -> bool {
    if params.width <= 0 || params.height <= 0 || params.channels <= 0 {
        return false;
    }
    let row_stride_128: i128 = (params.channels as i128) * (params.width as i128);
    if (params.src.len() as i128) < (row_stride_128 + 1) * (params.height as i128)
        || (params.dest.len() as i128) < row_stride_128 * (params.height as i128)
    {
        return false;
    }
    let row_stride = row_stride_128 as usize;
    return defilter_rows(
        params.dest,
        params.src,
        row_stride,
        params.height as usize,
        params.channels as usize,
        0,
        row_stride,
    );
}

/// Defilters 1-, 2-, or 4-bit single-channel scanlines into one byte per pixel.
pub fn defilter_less_than_8(params: &mut Filter_Params<'_>) -> bool {
    if params.width <= 0 || params.height <= 0 || params.channels != 1 {
        return false;
    }
    let depth = params.depth;
    if depth != 1 && depth != 2 && depth != 4 {
        return false;
    }
    let row_stride_in_128: i128 = ((params.width as i128) * (depth as i128) + 7) >> 3;
    let row_stride_out_128: i128 = params.width as i128;
    if (params.src.len() as i128) < (row_stride_in_128 + 1) * (params.height as i128)
        || (params.dest.len() as i128) < row_stride_out_128 * (params.height as i128)
    {
        return false;
    }
    let row_stride_in = row_stride_in_128 as usize;
    let row_stride_out = row_stride_out_128 as usize;
    let row_offset = row_stride_out - row_stride_in;
    if !defilter_rows(
        params.dest,
        params.src,
        row_stride_in,
        params.height as usize,
        1,
        row_offset,
        row_stride_out,
    ) {
        return false;
    }
    let scale: u8 = if params.rescale {
        depth_scale_table[depth as usize]
    } else {
        1
    };
    let mut y = 0usize;
    while y < params.height as usize {
        let row_base = y * row_stride_out;
        let packed_base = row_base + row_offset;
        let packed_len = row_stride_in;
        let mut packed_i = 0usize;
        let mut out_i = 0usize;
        while packed_i < packed_len {
            let c = params.dest[packed_base + packed_i];
            if depth == 4 {
                params.dest[row_base + out_i] = scale * (c >> 4);
                out_i += 1;
                if out_i < row_stride_out {
                    params.dest[row_base + out_i] = scale * (c & 15);
                    out_i += 1;
                }
            } else if depth == 2 {
                params.dest[row_base + out_i] = scale * (c >> 6);
                out_i += 1;
                if out_i < row_stride_out {
                    params.dest[row_base + out_i] = scale * ((c >> 4) & 3);
                    out_i += 1;
                }
                if out_i < row_stride_out {
                    params.dest[row_base + out_i] = scale * ((c >> 2) & 3);
                    out_i += 1;
                }
                if out_i < row_stride_out {
                    params.dest[row_base + out_i] = scale * (c & 3);
                    out_i += 1;
                }
            } else {
                let mut shift = 7i32;
                while shift >= 0 && out_i < row_stride_out {
                    params.dest[row_base + out_i] = scale * ((c >> (shift as u32)) & 1);
                    out_i += 1;
                    shift -= 1;
                }
            }
            packed_i += 1;
        }
        y += 1;
    }
    return true;
}

/// Defilters 16-bit PNG scanlines without endian swapping.
pub fn defilter_16(params: &mut Filter_Params<'_>) -> bool {
    if params.width <= 0 || params.height <= 0 || params.channels <= 0 {
        return false;
    }
    let stride_128: i128 = (params.channels as i128) * 2;
    let row_stride_128: i128 = (params.width as i128) * stride_128;
    if (params.src.len() as i128) < (row_stride_128 + 1) * (params.height as i128)
        || (params.dest.len() as i128) < row_stride_128 * (params.height as i128)
    {
        return false;
    }
    return defilter_rows(
        params.dest,
        params.src,
        row_stride_128 as usize,
        params.height as usize,
        stride_128 as usize,
        0,
        row_stride_128 as usize,
    );
}

fn defilter_rows(
    dest: &mut [u8],
    src: &[u8],
    row_stride: usize,
    height: usize,
    bytes_per_pixel: usize,
    dest_offset: usize,
    dest_pitch: usize,
) -> bool {
    if bytes_per_pixel == 0 || row_stride == 0 {
        return false;
    }
    let mut up = vec![0u8; row_stride];
    let mut src_pos = 0usize;
    let mut dest_base = dest_offset;
    let mut row = 0usize;
    while row < height {
        if src_pos >= src.len() || dest_base + row_stride > dest.len() {
            return false;
        }
        let filter_byte = src[src_pos];
        let filter = match row_filter_from_u8(filter_byte) {
            Some(v) => v,
            None => return false,
        };
        src_pos += 1;
        if src_pos + row_stride > src.len() {
            return false;
        }
        if filter == Row_Filter::None {
            let mut k = 0usize;
            while k < row_stride {
                dest[dest_base + k] = src[src_pos + k];
                k += 1;
            }
        } else if filter == Row_Filter::Sub {
            let mut k = 0usize;
            while k < row_stride {
                let left = if k >= bytes_per_pixel {
                    dest[dest_base + k - bytes_per_pixel]
                } else {
                    0u8
                };
                dest[dest_base + k] = src[src_pos + k].wrapping_add(left);
                k += 1;
            }
        } else if filter == Row_Filter::Up {
            let mut k = 0usize;
            while k < row_stride {
                dest[dest_base + k] = src[src_pos + k].wrapping_add(up[k]);
                k += 1;
            }
        } else if filter == Row_Filter::Average {
            let mut k = 0usize;
            while k < row_stride {
                let left = if k >= bytes_per_pixel {
                    dest[dest_base + k - bytes_per_pixel] as u16
                } else {
                    0u16
                };
                let avg = ((up[k] as u16 + left) >> 1) as u8;
                dest[dest_base + k] = src[src_pos + k].wrapping_add(avg);
                k += 1;
            }
        } else {
            let mut k = 0usize;
            while k < row_stride {
                let left = if k >= bytes_per_pixel {
                    dest[dest_base + k - bytes_per_pixel]
                } else {
                    0u8
                };
                let up_left = if k >= bytes_per_pixel {
                    up[k - bytes_per_pixel]
                } else {
                    0u8
                };
                let paeth = filter_paeth(left, up[k], up_left);
                dest[dest_base + k] = src[src_pos + k].wrapping_add(paeth);
                k += 1;
            }
        }
        let mut k = 0usize;
        while k < row_stride {
            up[k] = dest[dest_base + k];
            k += 1;
        }
        src_pos += row_stride;
        dest_base += dest_pitch;
        row += 1;
    }
    return true;
}

fn decode_idat(
    img: &mut Image,
    idat: &[u8],
    expected_size: i64,
    header: &PNG_IHDR,
    options: Options,
) -> Result<(), Error> {
    let mut buf = Vec::new();
    let result = crate::inflate::decompress_zlib(
        &mut buf,
        idat,
        expected_size as isize,
        compress::Options::default(),
    );
    match result {
        Ok(()) => {}
        Err(err) => {
            let mapped = map_compress_error(err);
            if mapped == Error::Size_Mismatch {
                return Err(Error::IDAT_Corrupt);
            }
            return Err(mapped);
        }
    }
    if expected_size != buf.len() as i64 {
        return Err(Error::IDAT_Corrupt);
    }
    return defilter(img, &buf, header, options);
}

fn make_trns_key(img: &Image, trns_data: &[u8]) -> Alpha_Key {
    if img.depth == 8 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return Alpha_Key::None;
            }
            return Alpha_Key::GA8([trns_data[1], 0]);
        }
        if trns_data.len() < 6 {
            return Alpha_Key::None;
        }
        return Alpha_Key::RGBA8([trns_data[1], trns_data[3], trns_data[5], 0]);
    }
    if img.depth == 16 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return Alpha_Key::None;
            }
            return Alpha_Key::GA16([read_u16be(trns_data, 0), 0]);
        }
        if trns_data.len() < 6 {
            return Alpha_Key::None;
        }
        return Alpha_Key::RGBA16([
            read_u16be(trns_data, 0),
            read_u16be(trns_data, 2),
            read_u16be(trns_data, 4),
            0,
        ]);
    }
    return Alpha_Key::None;
}

fn zero_trns_key(img: &mut Image, trns_data: &[u8]) {
    let pixels = (img.width as usize) * (img.height as usize);
    if img.depth == 8 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return;
            }
            let key = trns_data[1];
            let mut i = 0usize;
            while i < pixels {
                if img.pixels[i] == key {
                    img.pixels[i] = 0;
                }
                i += 1;
            }
        } else {
            if trns_data.len() < 6 {
                return;
            }
            let key = [trns_data[1], trns_data[3], trns_data[5]];
            let mut i = 0usize;
            while i < pixels {
                if img.pixels[i * 3] == key[0]
                    && img.pixels[i * 3 + 1] == key[1]
                    && img.pixels[i * 3 + 2] == key[2]
                {
                    img.pixels[i * 3] = 0;
                    img.pixels[i * 3 + 1] = 0;
                    img.pixels[i * 3 + 2] = 0;
                }
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return;
            }
            let key = read_u16be(trns_data, 0);
            let mut i = 0usize;
            while i < pixels {
                let v = image::read_u16_sample(&img.pixels, i);
                if v == key {
                    image::write_u16_sample(&mut img.pixels, i, 0);
                }
                i += 1;
            }
        } else {
            if trns_data.len() < 6 {
                return;
            }
            let key = [
                read_u16be(trns_data, 0),
                read_u16be(trns_data, 2),
                read_u16be(trns_data, 4),
            ];
            let mut i = 0usize;
            while i < pixels {
                let r = image::read_u16_sample(&img.pixels, i * 3);
                let g = image::read_u16_sample(&img.pixels, i * 3 + 1);
                let b = image::read_u16_sample(&img.pixels, i * 3 + 2);
                if r == key[0] && g == key[1] && b == key[2] {
                    image::write_u16_sample(&mut img.pixels, i * 3, 0);
                    image::write_u16_sample(&mut img.pixels, i * 3 + 1, 0);
                    image::write_u16_sample(&mut img.pixels, i * 3 + 2, 0);
                }
                i += 1;
            }
        }
    }
    return;
}

fn apply_trns_alpha(img: &mut Image, trns_data: &[u8], premultiply: bool) -> Result<(), Error> {
    let new_channels = img.channels + 1;
    let dest_size = image::compute_buffer_size(img.width, img.height, new_channels, img.depth, 0);
    if dest_size < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    let pixels = (img.width as usize) * (img.height as usize);
    let old = img.pixels.clone();
    let mut out = vec![0u8; dest_size as usize];
    if img.depth == 8 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return Err(Error::Invalid_Chunk_Data);
            }
            let key = trns_data[1];
            let mut i = 0usize;
            while i < pixels {
                let p = old[i];
                if p == key {
                    out[i * 2] = if premultiply { 0 } else { p };
                    out[i * 2 + 1] = 0;
                } else {
                    out[i * 2] = p;
                    out[i * 2 + 1] = 255;
                }
                i += 1;
            }
        } else {
            if trns_data.len() < 6 {
                return Err(Error::Invalid_Chunk_Data);
            }
            let key = [trns_data[1], trns_data[3], trns_data[5]];
            let mut i = 0usize;
            while i < pixels {
                let r = old[i * 3];
                let g = old[i * 3 + 1];
                let b = old[i * 3 + 2];
                if r == key[0] && g == key[1] && b == key[2] {
                    out[i * 4] = if premultiply { 0 } else { r };
                    out[i * 4 + 1] = if premultiply { 0 } else { g };
                    out[i * 4 + 2] = if premultiply { 0 } else { b };
                    out[i * 4 + 3] = 0;
                } else {
                    out[i * 4] = r;
                    out[i * 4 + 1] = g;
                    out[i * 4 + 2] = b;
                    out[i * 4 + 3] = 255;
                }
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if img.channels == 1 {
            if trns_data.len() < 2 {
                return Err(Error::Invalid_Chunk_Data);
            }
            let key = read_u16be(trns_data, 0);
            let mut i = 0usize;
            while i < pixels {
                let p = image::read_u16_sample(&old, i);
                if p == key {
                    image::write_u16_sample(&mut out, i * 2, if premultiply { 0 } else { p });
                    image::write_u16_sample(&mut out, i * 2 + 1, 0);
                } else {
                    image::write_u16_sample(&mut out, i * 2, p);
                    image::write_u16_sample(&mut out, i * 2 + 1, 65535);
                }
                i += 1;
            }
        } else {
            if trns_data.len() < 6 {
                return Err(Error::Invalid_Chunk_Data);
            }
            let key = [
                read_u16be(trns_data, 0),
                read_u16be(trns_data, 2),
                read_u16be(trns_data, 4),
            ];
            let mut i = 0usize;
            while i < pixels {
                let r = image::read_u16_sample(&old, i * 3);
                let g = image::read_u16_sample(&old, i * 3 + 1);
                let b = image::read_u16_sample(&old, i * 3 + 2);
                if r == key[0] && g == key[1] && b == key[2] {
                    image::write_u16_sample(&mut out, i * 4, if premultiply { 0 } else { r });
                    image::write_u16_sample(&mut out, i * 4 + 1, if premultiply { 0 } else { g });
                    image::write_u16_sample(&mut out, i * 4 + 2, if premultiply { 0 } else { b });
                    image::write_u16_sample(&mut out, i * 4 + 3, 0);
                } else {
                    image::write_u16_sample(&mut out, i * 4, r);
                    image::write_u16_sample(&mut out, i * 4 + 1, g);
                    image::write_u16_sample(&mut out, i * 4 + 2, b);
                    image::write_u16_sample(&mut out, i * 4 + 3, 65535);
                }
                i += 1;
            }
        }
    }
    img.pixels = out;
    img.channels = new_channels;
    return Ok(());
}

fn post_process(
    img: &mut Image,
    header: &PNG_IHDR,
    pal: &PLTE,
    trns_data: &[u8],
    hist_data: &[u8],
    seen: Seen_Chunks,
    options: Options,
) -> Result<(), Error> {
    let mut opts = options;
    let seen_bkgd = seen.contains(Seen_Chunk::bKGD) && opts.contains(Options::blend_background);
    let seen_trns = seen.contains(Seen_Chunk::tRNS);
    if !seen_bkgd {
        opts = opts.without(Options::blend_background);
    }
    if header.color_type.contains(PNG_Color_Type::Paletted) {
        let pixels = (img.width as usize) * (img.height as usize);
        let mut i = 0usize;
        while i < pixels {
            let index = img.pixels[i];
            if index as u16 >= pal.used {
                return Err(Error::Invalid_Palette_Index);
            }
            if !hist_data.is_empty() {
                let off = 2 * index as usize;
                if off + 1 >= hist_data.len() || (hist_data[off] | hist_data[off + 1]) == 0 {
                    return Err(Error::Invalid_Chunk_Data);
                }
            }
            i += 1;
        }
        if opts.contains(Options::do_not_expand_indexed) {
            if opts.contains(Options::alpha_add_if_missing) {
                if !image::alpha_add_if_missing(img, Alpha_Key::None) {
                    return Err(Error::Out_Of_Memory);
                }
            }
            return Ok(());
        }
        let mut out_channels: i32 = if seen_trns || opts.contains(Options::alpha_add_if_missing) {
            4
        } else {
            3
        };
        if opts.contains(Options::alpha_drop_if_present) {
            out_channels = 3;
        }
        if seen_bkgd && !opts.contains(Options::alpha_add_if_missing) {
            out_channels = 3;
        }
        let dest_raw_size = image::compute_buffer_size(
            header.width as i32,
            header.height as i32,
            out_channels,
            8,
            0,
        );
        if dest_raw_size < 0 {
            return Err(Error::Unable_To_Allocate_Or_Resize);
        }
        let temp = img.pixels.clone();
        let mut out = vec![0u8; dest_raw_size as usize];
        img.channels = out_channels;
        let skip_trns = !seen_trns
            || (opts.contains(Options::alpha_drop_if_present)
                && !opts.contains(Options::alpha_premultiply)
                && !seen_bkgd);
        if skip_trns && out_channels == 3 {
            let mut idx = 0usize;
            while idx < temp.len() {
                let entry = pal.entries[temp[idx] as usize];
                out[idx * 3] = entry[0];
                out[idx * 3 + 1] = entry[1];
                out[idx * 3 + 2] = entry[2];
                idx += 1;
            }
        } else {
            let mut bg = [0u8, 0, 0];
            if seen_bkgd {
                if let Some(c16) = img.background {
                    bg = [
                        (c16[0] >> 8) as u8,
                        (c16[1] >> 8) as u8,
                        (c16[2] >> 8) as u8,
                    ];
                }
            }
            let premultiply = opts.contains(Options::alpha_premultiply);
            if out_channels == 3 {
                let mut idx = 0usize;
                while idx < temp.len() {
                    let orig = temp[idx] as usize;
                    let c = pal.entries[orig];
                    let a: u8 = if seen_trns && orig < trns_data.len() {
                        trns_data[orig]
                    } else {
                        255
                    };
                    let result: [u8; 3];
                    if seen_bkgd {
                        result = image::blend_pixel_u8(c, a, bg);
                    } else if premultiply {
                        result = image::blend_pixel_u8(c, a, [0, 0, 0]);
                    } else {
                        result = c;
                    }
                    out[idx * 3] = result[0];
                    out[idx * 3 + 1] = result[1];
                    out[idx * 3 + 2] = result[2];
                    idx += 1;
                }
            } else {
                let mut idx = 0usize;
                while idx < temp.len() {
                    let orig = temp[idx] as usize;
                    let mut c = pal.entries[orig];
                    let mut a: u8 = if seen_trns && orig < trns_data.len() {
                        trns_data[orig]
                    } else {
                        255
                    };
                    if seen_bkgd {
                        let blended = image::blend_pixel_u8(c, a, bg);
                        c = blended;
                        a = 255;
                    } else if premultiply {
                        c = image::blend_pixel_u8(c, a, [0, 0, 0]);
                    }
                    out[idx * 4] = c[0];
                    out[idx * 4 + 1] = c[1];
                    out[idx * 4 + 2] = c[2];
                    out[idx * 4 + 3] = a;
                    idx += 1;
                }
            }
        }
        img.pixels = out;
        return Ok(());
    }
    if seen_trns {
        let alpha_key = make_trns_key(img, trns_data);
        if seen_bkgd {
            if !image::blend_background(img, alpha_key) {
                return Err(Error::Post_Processing_Error);
            }
            if opts.contains(Options::alpha_add_if_missing) {
                if !image::alpha_add_if_missing(img, Alpha_Key::None) {
                    return Err(Error::Out_Of_Memory);
                }
            }
        } else if opts.contains(Options::alpha_drop_if_present) {
            if opts.contains(Options::alpha_premultiply) {
                zero_trns_key(img, trns_data);
            }
        } else {
            match apply_trns_alpha(img, trns_data, opts.contains(Options::alpha_premultiply)) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    } else if img.channels == 2 || img.channels == 4 {
        if seen_bkgd {
            if opts.contains(Options::alpha_add_if_missing) {
                if !image::blend_background(img, Alpha_Key::None) {
                    return Err(Error::Post_Processing_Error);
                }
            } else if !image::alpha_drop_if_present(img, opts, Alpha_Key::None) {
                return Err(Error::Post_Processing_Error);
            }
        } else if opts.contains(Options::alpha_drop_if_present) {
            if !image::alpha_drop_if_present(img, opts, Alpha_Key::None) {
                return Err(Error::Post_Processing_Error);
            }
        } else if opts.contains(Options::alpha_premultiply) {
            if !image::premultiply_alpha(img) {
                return Err(Error::Post_Processing_Error);
            }
        }
    } else if opts.contains(Options::alpha_add_if_missing) {
        if !image::alpha_add_if_missing(img, Alpha_Key::None) {
            return Err(Error::Out_Of_Memory);
        }
    }
    if !header.color_type.contains(PNG_Color_Type::Color)
        && !opts.contains(Options::do_not_expand_grayscale)
    {
        if !image::expand_grayscale(img) {
            return Err(Error::Out_Of_Memory);
        }
    }
    return Ok(());
}

/// Decodes a PNG image from a compression context.
pub fn load_from_context(ctx: &mut compress::Context, options: Options) -> Result<Image, Error> {
    let normalized = match image::normalize_options(options) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let options = normalized;
    let signature = match read_exact(ctx, 8) {
        Ok(v) => v,
        Err(_) => return Err(Error::Invalid_Signature),
    };
    if signature != PNG_SIGNATURE_BYTES {
        return Err(Error::Invalid_Signature);
    }
    let mut loaded_img = Image::default();
    loaded_img.which = Which_File_Type::PNG;
    let want_header =
        options.contains(Options::return_header) || options.contains(Options::return_metadata);
    if want_header {
        loaded_img.metadata = Some(PNG_Info::default());
    }
    let mut idat: Vec<u8> = Vec::new();
    let mut expected_size: i64 = 0;
    let mut idat_length: u64 = 0;
    let mut idat_chunk_count: usize = 0;
    let skip_corrupt = options.contains(Options::skip_corrupt_ancillary);
    let mut header = PNG_IHDR::default();
    let mut seen = Seen_Chunks::EMPTY;
    let mut first = true;
    let mut palette = PLTE::default();
    let mut trns: Option<PNG_Chunk> = None;
    let mut splt_names: Vec<String> = Vec::new();
    let mut anim = Animation::default();
    let mut hist_data: Vec<u8> = Vec::new();
    let mut final_image_channels: i32 = 0;
    let mut expected_size_computed = false;
    while !seen.contains(Seen_Chunk::IEND) {
        let ch = match peek_chunk_header(ctx) {
            Some(v) => v,
            None => return Err(Error::Stream_Too_Short),
        };
        let slot_opt = chunk_slot(ch.r#type);
        if let Some(slot) = slot_opt {
            let placement = check_chunk_placement(
                slot,
                seen,
                header.color_type.contains(PNG_Color_Type::Paletted),
            );
            if placement != Error::None {
                if !options.contains(Options::ignore_duplicate_chunks) {
                    return Err(placement);
                }
                let _skip = read_ancillary_chunk(ctx, ch.r#type, skip_corrupt);
                match _skip {
                    Ok(_) => {}
                    Err(err) => return Err(err),
                }
                first = false;
                continue;
            }
        }
        let t = ch.r#type;
        if t == PNG_Chunk_Type::IHDR {
            if seen.contains(Seen_Chunk::IHDR) || !first {
                return Err(Error::IHDR_Not_First_Chunk);
            }
            seen.insert(Seen_Chunk::IHDR);
            header = match read_header(ctx) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if header.color_type.contains(PNG_Color_Type::Paletted) {
                loaded_img.channels = 1;
                final_image_channels = 3;
                loaded_img.depth = 8;
            } else if header.color_type.contains(PNG_Color_Type::Color) {
                loaded_img.channels = 3;
                final_image_channels = 3;
                loaded_img.depth = header.bit_depth as i32;
            } else {
                loaded_img.channels = 1;
                final_image_channels = 1;
                loaded_img.depth = header.bit_depth as i32;
            }
            if header.color_type.contains(PNG_Color_Type::Alpha) {
                loaded_img.channels += 1;
                final_image_channels += 1;
            }
            if loaded_img.channels == 0 || loaded_img.depth == 0 {
                return Err(Error::IHDR_Corrupt);
            }
            loaded_img.width = header.width as i32;
            loaded_img.height = header.height as i32;
            if let Some(info) = loaded_img.metadata.as_mut() {
                info.header = header;
            }
            if options.contains(Options::return_header)
                && !options.contains(Options::return_metadata)
                && options.contains(Options::do_not_decompress_image)
            {
                return Ok(loaded_img);
            }
            let mut size: i64 = 0;
            if header.interlace_method != PNG_Interlace_Method::Adam7 {
                size = image::compute_buffer_size(
                    header.width as i32,
                    header.height as i32,
                    loaded_img.channels,
                    header.bit_depth as i32,
                    1,
                );
            } else {
                let mut p = 0usize;
                while p < 7 {
                    let x = ((header.width as i64) + ADAM7_X_SPACING[p] as i64
                        - ADAM7_X_ORIG[p] as i64
                        - 1)
                        / ADAM7_X_SPACING[p] as i64;
                    let y = ((header.height as i64) + ADAM7_Y_SPACING[p] as i64
                        - ADAM7_Y_ORIG[p] as i64
                        - 1)
                        / ADAM7_Y_SPACING[p] as i64;
                    if x > 0 && y > 0 {
                        size += image::compute_buffer_size(
                            x as i32,
                            y as i32,
                            loaded_img.channels,
                            header.bit_depth as i32,
                            1,
                        );
                    }
                    p += 1;
                }
            }
            expected_size = size;
            expected_size_computed = true;
        } else if t == PNG_Chunk_Type::PLTE {
            if seen.contains(Seen_Chunk::PLTE) {
                return Err(Error::Duplicate_Chunk);
            }
            let mut prior = Seen_Chunks::EMPTY;
            prior.insert(Seen_Chunk::tRNS);
            prior.insert(Seen_Chunk::bKGD);
            prior.insert(Seen_Chunk::hIST);
            if seen.intersects(prior) && !options.contains(Options::ignore_duplicate_chunks) {
                return Err(Error::Chunk_Out_Of_Order);
            }
            seen.insert(Seen_Chunk::PLTE);
            let ct = header.color_type.value();
            if seen.contains(Seen_Chunk::IDAT) || ct == 0 || ct == 4 {
                return Err(Error::PLTE_Encountered_Unexpectedly);
            }
            let c = match read_chunk(ctx) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if c.header.length == 0 || c.header.length % 3 != 0 || c.header.length > 768 {
                return Err(Error::PLTE_Invalid_Length);
            }
            if ct == 3 && (c.header.length / 3) > (1u32 << header.bit_depth) {
                return Err(Error::PLTE_Invalid_Length);
            }
            match crate::png_helpers::plte(&c) {
                Some(v) => palette = v,
                None => return Err(Error::PLTE_Invalid_Length),
            }
            if options.contains(Options::return_metadata) {
                if let Some(info) = loaded_img.metadata.as_mut() {
                    match append_chunk(&mut info.chunks, &c) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
        } else if t == PNG_Chunk_Type::IDAT {
            if !seen.contains(Seen_Chunk::IHDR) {
                return Err(Error::IHDR_Not_First_Chunk);
            }
            if has_conflicting_chunks(seen) {
                return Err(Error::Invalid_Chunk_Data);
            }
            if !options.contains(Options::return_metadata)
                && options.contains(Options::do_not_decompress_image)
            {
                loaded_img.channels = final_image_channels;
                return Ok(loaded_img);
            }
            if seen.contains(Seen_Chunk::IDAT) || idat_length > 0 {
                return Err(Error::IDAT_Must_Be_Contiguous);
            }
            if let Some(info) = loaded_img.metadata.as_mut() {
                info.pre_idat_chunk_count = info.chunks.len();
            }
            let mut next = t;
            while next == PNG_Chunk_Type::IDAT {
                let c = match read_chunk(ctx) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                idat.extend_from_slice(&c.data);
                idat_length += c.header.length as u64;
                idat_chunk_count += 1;
                if idat_length > MAX_IDAT_SIZE as u64 {
                    return Err(Error::IDAT_Size_Too_Large);
                }
                let peeked = match peek_chunk_header(ctx) {
                    Some(v) => v,
                    None => return Err(Error::Stream_Too_Short),
                };
                next = peeked.r#type;
            }
            if idat_length != idat.len() as u64 {
                return Err(Error::IDAT_Corrupt);
            }
            if let Some(info) = loaded_img.metadata.as_mut() {
                info.idat_size = idat_length;
                info.idat_chunk_count = idat_chunk_count;
            }
            seen.insert(Seen_Chunk::IDAT);
        } else if t == PNG_Chunk_Type::IEND {
            let c = match read_chunk(ctx) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if !c.data.is_empty() {
                return Err(Error::Invalid_Chunk_Length);
            }
            if has_trailing_data(ctx) {
                return Err(Error::Data_After_IEND);
            }
            seen.insert(Seen_Chunk::IEND);
        } else if t == PNG_Chunk_Type::bKGD {
            let c_opt = match read_ancillary_chunk(ctx, t, skip_corrupt) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let c = match c_opt {
                Some(v) => v,
                None => {
                    first = false;
                    continue;
                }
            };
            let check = check_against_header(
                Seen_Chunk::bKGD,
                &c.data,
                loaded_img.channels,
                header.bit_depth as i32,
                header.color_type.contains(PNG_Color_Type::Paletted),
                palette.used as usize,
            );
            if check != Error::None {
                return Err(check);
            }
            seen.insert(Seen_Chunk::bKGD);
            if options.contains(Options::return_metadata) {
                if let Some(info) = loaded_img.metadata.as_mut() {
                    match append_chunk(&mut info.chunks, &c) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            let ct = header.color_type.value();
            if ct == 3 {
                if c.data.is_empty() || c.data[0] as usize >= 256 {
                    return Err(Error::Invalid_Chunk_Data);
                }
                let col = palette.entries[c.data[0] as usize];
                loaded_img.background = Some([
                    ((col[0] as u16) << 8) | (col[0] as u16),
                    ((col[1] as u16) << 8) | (col[1] as u16),
                    ((col[2] as u16) << 8) | (col[2] as u16),
                ]);
            } else if ct == 0 || ct == 4 {
                if c.data.len() < 2 {
                    return Err(Error::BKGD_Invalid_Length);
                }
                let mut col = read_u16be(&c.data, 0);
                if header.bit_depth < 16 {
                    let mask: u16 = (1u16 << header.bit_depth) - 1;
                    let scale = depth_scale_table[header.bit_depth as usize];
                    let v8 = ((col & mask) as u8) * scale;
                    col = ((v8 as u16) << 8) | (v8 as u16);
                }
                loaded_img.background = Some([col, col, col]);
            } else if ct == 2 || ct == 6 {
                if c.data.len() < 6 {
                    return Err(Error::BKGD_Invalid_Length);
                }
                let mut r = read_u16be(&c.data, 0);
                let mut g = read_u16be(&c.data, 2);
                let mut b = read_u16be(&c.data, 4);
                if header.bit_depth == 8 {
                    r = ((r & 0xff) << 8) | (r & 0xff);
                    g = ((g & 0xff) << 8) | (g & 0xff);
                    b = ((b & 0xff) << 8) | (b & 0xff);
                }
                loaded_img.background = Some([r, g, b]);
            }
        } else if t == PNG_Chunk_Type::tRNS {
            let c_opt = match read_ancillary_chunk(ctx, t, skip_corrupt) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let mut c = match c_opt {
                Some(v) => v,
                None => {
                    first = false;
                    continue;
                }
            };
            let check = check_against_header(
                Seen_Chunk::tRNS,
                &c.data,
                loaded_img.channels,
                header.bit_depth as i32,
                header.color_type.contains(PNG_Color_Type::Paletted),
                palette.used as usize,
            );
            if check != Error::None {
                return Err(check);
            }
            seen.insert(Seen_Chunk::tRNS);
            if options.contains(Options::return_metadata) {
                if let Some(info) = loaded_img.metadata.as_mut() {
                    match append_chunk(&mut info.chunks, &c) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            final_image_channels += 1;
            if header.bit_depth < 8 && !header.color_type.contains(PNG_Color_Type::Paletted) {
                let scale = depth_scale_table[header.bit_depth as usize];
                if scale != 1 {
                    let mask: u16 = (1u16 << header.bit_depth) - 1;
                    let key = read_u16be(&c.data, 0) & mask;
                    let key_bytes = [0u8, key as u8 * scale];
                    c.data = key_bytes.to_vec();
                }
            }
            trns = Some(c);
        } else if t == PNG_Chunk_Type::CgBI {
            return Err(Error::Image_Does_Not_Adhere_to_Spec);
        } else {
            if t.bytes()[0] & 0x20 == 0 {
                return Err(Error::Unknown_Critical_Chunk);
            }
            if !is_valid_chunk_type(t) {
                return Err(Error::Invalid_Chunk_Data);
            }
            let c_opt = match read_ancillary_chunk(ctx, t, skip_corrupt) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let c = match c_opt {
                Some(v) => v,
                None => {
                    first = false;
                    continue;
                }
            };
            if !is_valid_chunk_data(&c) {
                return Err(Error::Invalid_Chunk_Data);
            }
            if let Some(slot) = slot_opt {
                let check = check_against_header(
                    slot,
                    &c.data,
                    loaded_img.channels,
                    header.bit_depth as i32,
                    header.color_type.contains(PNG_Color_Type::Paletted),
                    palette.used as usize,
                );
                if check != Error::None {
                    return Err(check);
                }
            }
            let anim_err = check_animation_chunk(
                &mut anim,
                &c,
                header.width,
                header.height,
                seen.contains(Seen_Chunk::IDAT),
            );
            if anim_err != Error::None {
                return Err(anim_err);
            }
            let color = header.color_type.contains(PNG_Color_Type::Color)
                || header.color_type.contains(PNG_Color_Type::Paletted);
            match check_compressed_payload(&c, color) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if t == PNG_Chunk_Type::hIST {
                hist_data = c.data.clone();
            }
            if t == PNG_Chunk_Type::sPLT {
                let split = match split_keyword(&c.data) {
                    Some(v) => v,
                    None => return Err(Error::Invalid_Chunk_Data),
                };
                let mut i = 0usize;
                while i < splt_names.len() {
                    if splt_names[i] == split.0 {
                        return Err(Error::Duplicate_Chunk);
                    }
                    i += 1;
                }
                splt_names.push(split.0);
            }
            if let Some(slot) = slot_opt {
                seen.insert(slot);
            }
            if options.contains(Options::return_metadata) {
                if let Some(info) = loaded_img.metadata.as_mut() {
                    match append_chunk(&mut info.chunks, &c) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
        }
        first = false;
    }
    let anim_end = check_animation_end(anim);
    if anim_end != Error::None {
        return Err(anim_end);
    }
    if options.contains(Options::do_not_decompress_image) {
        loaded_img.channels = final_image_channels;
        return Ok(loaded_img);
    }
    if !seen.contains(Seen_Chunk::IDAT) {
        return Err(Error::IDAT_Missing);
    }
    if header.color_type.contains(PNG_Color_Type::Paletted) && !seen.contains(Seen_Chunk::PLTE) {
        return Err(Error::PLTE_Missing);
    }
    if !expected_size_computed {
        expected_size = 0;
    }
    match decode_idat(&mut loaded_img, &idat, expected_size, &header, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let trns_bytes: &[u8] = match &trns {
        Some(c) => &c.data,
        None => &[],
    };
    match post_process(
        &mut loaded_img,
        &header,
        &palette,
        trns_bytes,
        &hist_data,
        seen,
        options,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(loaded_img);
}

/// Destroys a PNG `Image`; ownership makes this a no-op.
pub fn destroy(img: Option<Image>) {
    drop(img);
    return;
}
