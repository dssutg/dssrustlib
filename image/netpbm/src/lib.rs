//! # netpbm
//! Formats:
//! - PBM (P1, P4): Portable Bit Map, 1 channel. - PGM (P2, P5): Portable Gray Map, 1 channel, 8 or 16 bits. - PPM (P3, P6): Portable Pixel Map, 3 channels, 8 or 16 bits. - PAM (P7): Portable Arbitrary Map, arbitrary channels, 8 or 16 bits. - PFM (Pf, PF): Portable Float Map, 1 or 3 channels, 32-bit floats.
//! Allocator arguments become owned vectors, and the streaming context is reduced to a byte-slice window.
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
    Alpha_Key, Error, Image, Image_Metadata, Netpbm_Error, Netpbm_Format, Netpbm_Header,
    Netpbm_Info, Options,
};

///
pub type Format = Netpbm_Format;
///
pub type Header = Netpbm_Header;
///
pub type Info = Netpbm_Info;
///
pub type Format_Error = Netpbm_Error;

///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Formats(pub u16);

/// Portable bit map formats: P1 and P4.
pub const PBM: Formats = Formats((1 << 0) | (1 << 3));
/// Portable gray map formats: P2 and P5.
pub const PGM: Formats = Formats((1 << 1) | (1 << 4));
/// Portable pixel map formats: P3 and P6.
pub const PPM: Formats = Formats((1 << 2) | (1 << 5));
/// All PNM formats: P1 through P6.
pub const PNM: Formats = Formats((1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5));
/// Portable arbitrary map format: P7.
pub const PAM: Formats = Formats(1 << 6);
/// Portable float map formats: Pf and PF.
pub const PFM: Formats = Formats((1 << 7) | (1 << 8));
/// ASCII formats: P1, P2 and P3.
pub const ASCII: Formats = Formats((1 << 0) | (1 << 1) | (1 << 2));
/// Binary formats: P4, P5, P6, P7, Pf and PF.
pub const BINARY: Formats =
    Formats((1 << 3) | (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8));

/// Returns true when a format is a member of a format set.
pub fn format_in(format: Format, formats: Formats) -> bool {
    let bit = 1u16 << (format as u16);
    return (formats.0 & bit) != 0;
}

/// A byte-slice backed context matching the subset of `compress.Context` used by the Netpbm loader.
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

fn is_space_byte(value: u8) -> bool {
    return value == b' '
        || value == b'\t'
        || value == b'\n'
        || value == b'\r'
        || value == 0x0b
        || value == 0x0c;
}

fn trim_space_bytes(bytes: &[u8]) -> &[u8] {
    let mut start = 0usize;
    while start < bytes.len() && is_space_byte(bytes[start]) {
        start += 1;
    }
    let mut end = bytes.len();
    while end > start && is_space_byte(bytes[end - 1]) {
        end -= 1;
    }
    return &bytes[start..end];
}

fn fields_next<'a>(data: &'a [u8], position: &mut usize) -> std::option::Option<&'a [u8]> {
    let mut start = usize::MAX;
    let mut i = *position;
    while i < data.len() {
        if is_space_byte(data[i]) {
            if start != usize::MAX {
                *position = i;
                return Some(&data[start..i]);
            }
        } else if start == usize::MAX {
            start = i;
        }
        i += 1;
    }
    if start == usize::MAX {
        return None;
    }
    *position = data.len();
    return Some(&data[start..]);
}

fn parse_int_bytes(bytes: &[u8]) -> std::option::Option<isize> {
    if bytes.len() == 0 {
        return None;
    }
    let mut i = 0usize;
    let mut negative = false;
    if bytes[0] == b'-' {
        negative = true;
        i = 1;
    } else if bytes[0] == b'+' {
        i = 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let mut base: isize = 10;
    if bytes[i] == b'0' && i + 1 < bytes.len() {
        let next = bytes[i + 1];
        if next == b'x' || next == b'X' {
            base = 16;
            i += 2;
        } else if next == b'o' || next == b'O' {
            base = 8;
            i += 2;
        } else if next == b'b' || next == b'B' {
            base = 2;
            i += 2;
        }
    }
    if i >= bytes.len() {
        return Some(0);
    }
    let mut value: i128 = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let digit: i128;
        if c >= b'0' && c <= b'9' {
            digit = (c - b'0') as i128;
        } else if c >= b'a' && c <= b'f' {
            digit = (c - b'a' + 10) as i128;
        } else if c >= b'A' && c <= b'F' {
            digit = (c - b'A' + 10) as i128;
        } else {
            return None;
        }
        if digit >= base as i128 {
            return None;
        }
        value = value * (base as i128) + digit;
        if value > (isize::MAX as i128) + 1 {
            return None;
        }
        i += 1;
    }
    if negative {
        value = -value;
    }
    if value > isize::MAX as i128 || value < isize::MIN as i128 {
        return None;
    }
    return Some(value as isize);
}

fn parse_f32_bytes(bytes: &[u8]) -> std::option::Option<f32> {
    if bytes.len() == 0 {
        return None;
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(value) => value,
        Err(_) => return None,
    };
    match text.parse::<f32>() {
        Ok(value) => return Some(value),
        Err(_) => return None,
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> std::option::Option<usize> {
    if needle.len() == 0 {
        return Some(0);
    }
    if haystack.len() < needle.len() {
        return None;
    }
    let mut i = 0usize;
    while i + needle.len() <= haystack.len() {
        let mut j = 0usize;
        let mut same = true;
        while j < needle.len() {
            if haystack[i + j] != needle[j] {
                same = false;
                break;
            }
            j += 1;
        }
        if same {
            return Some(i);
        }
        i += 1;
    }
    return None;
}

fn string_from_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for byte in bytes {
        out.push(*byte as char);
    }
    return out;
}

fn format_name(format: Format) -> &'static str {
    return match format {
        Format::P1 => "P1",
        Format::P2 => "P2",
        Format::P3 => "P3",
        Format::P4 => "P4",
        Format::P5 => "P5",
        Format::P6 => "P6",
        Format::P7 => "P7",
        Format::Pf => "Pf",
        Format::PF => "PF",
    };
}

fn parse_header_pnm(data: &[u8]) -> Result<(Header, usize), Error> {
    let mut header = Header::default();
    let second = data[1];
    if second == b'1' {
        header.format = Format::P1;
    } else if second == b'2' {
        header.format = Format::P2;
    } else if second == b'3' {
        header.format = Format::P3;
    } else if second == b'4' {
        header.format = Format::P4;
    } else if second == b'5' {
        header.format = Format::P5;
    } else {
        header.format = Format::P6;
    }
    let is_pbm = format_in(header.format, PBM);
    let field_count: usize = if is_pbm { 2 } else { 3 };
    let mut values = [0isize; 3];
    let mut length: usize = 2;
    let mut in_comment = false;
    let mut already_in_space = true;
    let mut current_field = 0usize;
    let mut index = 2usize;
    while index < data.len() {
        let d = data[index];
        index += 1;
        length += 1;
        if in_comment {
            if d == b'\r' || d == b'\n' {
                in_comment = false;
            }
            continue;
        } else if d == b'#' {
            in_comment = true;
            continue;
        }
        if is_space_byte(d) {
            if already_in_space {
                continue;
            }
            already_in_space = true;
            current_field += 1;
            if current_field == field_count {
                length += 1;
                break;
            }
        } else {
            already_in_space = false;
            if d < b'0' || d > b'9' {
                return Err(Error::Invalid_Header_Token_Character);
            }
            let val = (d - b'0') as isize;
            if values[current_field] > (isize::MAX - val) / 10 {
                return Err(Error::Invalid_Header_Value);
            }
            values[current_field] = values[current_field] * 10 + val;
        }
    }
    header.width = values[0];
    header.height = values[1];
    if is_pbm {
        header.maxval = 1;
    } else {
        header.maxval = values[2];
    }
    header.channels = if format_in(header.format, PPM) { 3 } else { 1 };
    header.depth = if header.maxval > 255 { 16 } else { 8 };
    if current_field < field_count {
        return Err(Error::Incomplete_Header);
    }
    if header.width < 1 || header.height < 1 || header.maxval < 1 || header.maxval > 65535 {
        return Err(Error::Invalid_Header_Value);
    }
    length -= 1;
    return Ok((header, length));
}

fn split_pam_line(line: &[u8]) -> (&[u8], &[u8]) {
    let mut i = 0usize;
    while i < line.len() && is_space_byte(line[i]) {
        i += 1;
    }
    let field_start = i;
    while i < line.len() && !is_space_byte(line[i]) {
        i += 1;
    }
    let field = &line[field_start..i];
    let value = trim_space_bytes(&line[i..]);
    return (field, value);
}

fn parse_header_pam(data: &[u8]) -> Result<(Header, usize), Error> {
    if data.len() < 3 || data[0] != b'P' || data[1] != b'7' || data[2] != b'\n' {
        return Err(Error::Invalid_Signature);
    }
    let mut header = Header::default();
    header.format = Format::P7;
    let end_index = match find_subslice(data, b"ENDHDR\n") {
        Some(value) => value,
        None => return Err(Error::Incomplete_Header),
    };
    let length = end_index + 7;
    let mut tupltype = Vec::new();
    let mut values = [0isize; 4];
    let mut line_start = 3usize;
    while line_start < end_index {
        let mut line_end = line_start;
        while line_end < end_index && data[line_end] != b'\n' {
            line_end += 1;
        }
        let mut line = &data[line_start..line_end];
        if line.len() > 0 && line[line.len() - 1] == b'\r' {
            line = &line[..line.len() - 1];
        }
        line_start = if line_end < end_index {
            line_end + 1
        } else {
            end_index
        };
        if line.len() == 0 || line[0] == b'#' {
            continue;
        }
        let split = split_pam_line(line);
        let field = split.0;
        let value = split.1;
        if field == b"TUPLTYPE" {
            if value.len() == 0 {
                return Err(Error::Invalid_Header_Value);
            }
            if tupltype.len() > 0 {
                tupltype.push(b' ');
            }
            tupltype.extend_from_slice(value);
            continue;
        }
        let target: usize;
        if field == b"WIDTH" {
            target = 0;
        } else if field == b"HEIGHT" {
            target = 1;
        } else if field == b"DEPTH" {
            target = 2;
        } else if field == b"MAXVAL" {
            target = 3;
        } else {
            continue;
        }
        if values[target] != 0 {
            return Err(Error::Duplicate_Header_Field);
        }
        let parsed = match parse_int_bytes(value) {
            Some(number) => number,
            None => return Err(Error::Invalid_Header_Value),
        };
        values[target] = parsed;
    }
    header.width = values[0];
    header.height = values[1];
    header.channels = values[2];
    header.maxval = values[3];
    header.depth = if header.maxval > 255 { 16 } else { 8 };
    if header.width < 1 || header.height < 1 || header.maxval < 1 || header.maxval > 65535 {
        return Err(Error::Invalid_Header_Value);
    }
    header.tupltype = string_from_bytes(&tupltype);
    return Ok((header, length));
}

fn parse_header_pfm(data: &[u8]) -> Result<(Header, usize), Error> {
    let mut header = Header::default();
    let mut position = 0usize;
    let first = match fields_next(data, &mut position) {
        Some(value) => value,
        None => return Err(Error::Invalid_Signature),
    };
    if first == b"Pf" {
        header.format = Format::Pf;
        header.channels = 1;
    } else if first == b"PF" {
        header.format = Format::PF;
        header.channels = 3;
    } else {
        return Err(Error::Invalid_Signature);
    }
    header.depth = 32;
    let width_field = match fields_next(data, &mut position) {
        Some(value) => value,
        None => return Err(Error::Incomplete_Header),
    };
    let width_value = match parse_int_bytes(width_field) {
        Some(value) => value,
        None => return Err(Error::Invalid_Header_Value),
    };
    header.width = width_value;
    let height_field = match fields_next(data, &mut position) {
        Some(value) => value,
        None => return Err(Error::Incomplete_Header),
    };
    let height_value = match parse_int_bytes(height_field) {
        Some(value) => value,
        None => return Err(Error::Invalid_Header_Value),
    };
    header.height = height_value;
    let scale_field = match fields_next(data, &mut position) {
        Some(value) => value,
        None => return Err(Error::Incomplete_Header),
    };
    let mut scale_value = match parse_f32_bytes(scale_field) {
        Some(value) => value,
        None => return Err(Error::Invalid_Header_Value),
    };
    if scale_value < 0.0 {
        header.little_endian = true;
        scale_value = -scale_value;
    }
    header.scale = scale_value;
    if position >= data.len() {
        return Err(Error::Incomplete_Header);
    }
    let length = position + 1;
    if header.width < 1 || header.height < 1 || header.scale == 0.0 {
        return Err(Error::Invalid_Header_Value);
    }
    return Ok((header, length));
}

/// Parses a Netpbm header and returns it together with its byte length.
pub fn parse_header(data: &[u8]) -> Result<(Header, usize), Error> {
    if data.len() < 3 {
        return Err(Error::Incomplete_Header);
    }
    if data[0] == b'P' {
        let second = data[1];
        if second >= b'1' && second <= b'6' {
            return parse_header_pnm(data);
        }
        if second == b'7' {
            return parse_header_pam(data);
        }
        if second == b'F' || second == b'f' {
            return parse_header_pfm(data);
        }
    }
    return Err(Error::Invalid_Signature);
}

fn zeroed_vec(length: usize) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    match out.try_reserve_exact(length) {
        Ok(()) => {}
        Err(_) => return Err(Error::Unable_To_Allocate_Or_Resize),
    }
    out.resize(length, 0);
    return Ok(out);
}

fn decode_image(img: &mut Image, header: &Header, data: &[u8]) -> Result<(), Error> {
    img.width = header.width;
    img.height = header.height;
    img.channels = header.channels;
    img.depth = header.depth;
    let buffer_size =
        image_base::compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if buffer_size < 0 {
        return Err(Error::Buffer_Too_Small);
    }
    let buffer_len = buffer_size as usize;
    if header.format == Format::P4 {
        let needed = ((img.width + 7) / 8) * img.height;
        if (data.len() as isize) < needed {
            return Err(Error::Buffer_Too_Small);
        }
    } else if format_in(header.format, BINARY) {
        if data.len() < buffer_len {
            return Err(Error::Buffer_Too_Small);
        }
    }
    if format_in(header.format, ASCII) || header.format == Format::P4 {
        let mut pixels = Vec::with_capacity(buffer_len);
        pixels.clear();
        img.pixels = pixels;
    } else {
        img.pixels = match zeroed_vec(buffer_len) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    if header.format == Format::P4 {
        let width = img.width as usize;
        let mut index = 0usize;
        while index < data.len() {
            let d = data[index];
            let mut b = 1usize;
            while b <= 8 {
                let bit = 8 - b;
                let pix = (d >> (bit as u32)) & 1;
                img.pixels.push(pix);
                if width > 0 && img.pixels.len() % width == 0 {
                    break;
                }
                b += 1;
            }
            if img.pixels.len() == buffer_len {
                break;
            }
            index += 1;
        }
    } else if header.format == Format::P1 {
        let mut index = 0usize;
        while index < data.len() {
            let c = data[index];
            if c == b'0' || c == b'1' {
                img.pixels.push(c - b'0');
            }
            if img.pixels.len() == buffer_len {
                break;
            }
            index += 1;
        }
        if img.pixels.len() < buffer_len {
            return Err(Error::Buffer_Too_Small);
        }
    } else if header.format == Format::P2 || header.format == Format::P3 {
        let mut position = 0usize;
        while position < data.len() {
            let field = match fields_next(data, &mut position) {
                Some(value) => value,
                None => break,
            };
            let value = match parse_int_bytes(field) {
                Some(number) => number,
                None => return Err(Error::Invalid_Buffer_ASCII_Token),
            };
            if value > 65535 {
                return Err(Error::Invalid_Buffer_Value);
            }
            if img.depth == 8 {
                img.pixels.push(value as u8);
            } else if img.depth == 16 {
                let bytes = (value as u16).to_ne_bytes();
                img.pixels.push(bytes[0]);
                img.pixels.push(bytes[1]);
            }
            if img.pixels.len() == buffer_len {
                break;
            }
        }
        if img.pixels.len() < buffer_len {
            return Err(Error::Buffer_Too_Small);
        }
    } else if header.format == Format::P5
        || header.format == Format::P6
        || header.format == Format::P7
        || header.format == Format::Pf
        || header.format == Format::PF
    {
        img.pixels.copy_from_slice(&data[0..buffer_len]);
        if format_in(header.format, PFM) {
            let mut i = 0usize;
            while i < buffer_len {
                let value: f32;
                if header.little_endian {
                    value = f32::from_le_bytes([
                        img.pixels[i],
                        img.pixels[i + 1],
                        img.pixels[i + 2],
                        img.pixels[i + 3],
                    ]);
                } else {
                    value = f32::from_be_bytes([
                        img.pixels[i],
                        img.pixels[i + 1],
                        img.pixels[i + 2],
                        img.pixels[i + 3],
                    ]);
                }
                let native = value.to_ne_bytes();
                img.pixels[i] = native[0];
                img.pixels[i + 1] = native[1];
                img.pixels[i + 2] = native[2];
                img.pixels[i + 3] = native[3];
                i += 4;
            }
        } else if img.depth == 16 {
            let mut i = 0usize;
            while i < buffer_len {
                let value = u16::from_be_bytes([img.pixels[i], img.pixels[i + 1]]);
                let native = value.to_ne_bytes();
                img.pixels[i] = native[0];
                img.pixels[i + 1] = native[1];
                i += 2;
            }
        }
    }
    return Ok(());
}

fn load_internal(data: &[u8], options: Options) -> Result<Image, Error> {
    let options = match image_base::normalize_options(options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let parsed = match parse_header(data) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let header = parsed.0;
    let header_size = parsed.1;
    if (header.width as u64).wrapping_mul(header.height as u64) > image_base::MAX_DIMENSIONS {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut img = Image::default();
    img.which = image_base::Which_File_Type::NetPBM;
    if options.return_header || options.return_metadata {
        img.metadata = Image_Metadata::Netpbm(Netpbm_Info {
            header: header.clone(),
        });
    }
    img.width = header.width;
    img.height = header.height;
    img.channels = header.channels;
    img.depth = header.depth;
    if options.do_not_decompress_image {
        return Ok(img);
    }
    if header_size > data.len() {
        return Err(Error::Incomplete_Header);
    }
    let image_data = &data[header_size..];
    match decode_image(&mut img, &header, image_data) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if img.depth == 8 || img.depth == 16 {
        if (img.channels == 1 || img.channels == 2) && !options.do_not_expand_grayscale {
            if !image_base::expand_grayscale(&mut img) {
                return Err(Error::Out_Of_Memory);
            }
        }
        if options.alpha_drop_if_present {
            if !image_base::alpha_drop_if_present(&mut img, options, Alpha_Key::None) {
                return Err(Error::Post_Processing_Error);
            }
        } else if options.alpha_premultiply && (img.channels == 2 || img.channels == 4) {
            if !image_base::premultiply_alpha(&mut img) {
                return Err(Error::Post_Processing_Error);
            }
        } else if options.alpha_add_if_missing && (img.channels == 1 || img.channels == 3) {
            if !image_base::alpha_add_if_missing(&mut img, Alpha_Key::None) {
                return Err(Error::Out_Of_Memory);
            }
        }
    } else if img.depth == 32 {
        let pixel_count = (img.width * img.height) as usize;
        if img.channels == 1 && !options.do_not_expand_grayscale {
            let mut out = match zeroed_vec(pixel_count * 3 * 4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut i = 0usize;
            while i < pixel_count {
                let bytes = [
                    img.pixels[i * 4],
                    img.pixels[i * 4 + 1],
                    img.pixels[i * 4 + 2],
                    img.pixels[i * 4 + 3],
                ];
                let mut j = 0usize;
                while j < 3 {
                    let mut k = 0usize;
                    while k < 4 {
                        out[i * 12 + j * 4 + k] = bytes[k];
                        k += 1;
                    }
                    j += 1;
                }
                i += 1;
            }
            img.pixels = out;
            img.channels = 3;
        }
        if options.alpha_add_if_missing && (img.channels == 1 || img.channels == 3) {
            let new_channels = img.channels + 1;
            let mut out = match zeroed_vec(pixel_count * new_channels as usize * 4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut i = 0usize;
            while i < pixel_count {
                let mut c = 0usize;
                while c < img.channels as usize {
                    let src = (i * img.channels as usize + c) * 4;
                    let dst = i * new_channels as usize * 4 + c * 4;
                    out[dst] = img.pixels[src];
                    out[dst + 1] = img.pixels[src + 1];
                    out[dst + 2] = img.pixels[src + 2];
                    out[dst + 3] = img.pixels[src + 3];
                    c += 1;
                }
                let alpha = 1.0f32.to_ne_bytes();
                let dst = i * new_channels as usize * 4 + img.channels as usize * 4;
                out[dst] = alpha[0];
                out[dst + 1] = alpha[1];
                out[dst + 2] = alpha[2];
                out[dst + 3] = alpha[3];
                i += 1;
            }
            img.pixels = out;
            img.channels = new_channels;
        }
    }
    return Ok(img);
}

/// Decodes a Netpbm image from a byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    return load_internal(data, options);
}

/// Decodes a Netpbm image from a byte-slice context, consuming its window.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let data = ctx.window;
    let length = data.len();
    ctx.window = &ctx.original[ctx.original.len()..];
    ctx.offset += length;
    return load_from_bytes(data, options);
}

/// Reads a Netpbm file from disk.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

fn metadata_netpbm(metadata: &Image_Metadata) -> std::option::Option<&Netpbm_Info> {
    return match metadata {
        Image_Metadata::Netpbm(info) => Some(info),
        Image_Metadata::None => None,
        Image_Metadata::BNG(_) => None,
        Image_Metadata::PNG(_) => None,
        Image_Metadata::QOI(_) => None,
        Image_Metadata::TGA(_) => None,
        Image_Metadata::BMP(_) => None,
        Image_Metadata::JPEG(_) => None,
    };
}

fn metadata_netpbm_mut(metadata: &mut Image_Metadata) -> std::option::Option<&mut Netpbm_Info> {
    return match metadata {
        Image_Metadata::Netpbm(info) => Some(info),
        Image_Metadata::None => None,
        Image_Metadata::BNG(_) => None,
        Image_Metadata::PNG(_) => None,
        Image_Metadata::QOI(_) => None,
        Image_Metadata::TGA(_) => None,
        Image_Metadata::BMP(_) => None,
        Image_Metadata::JPEG(_) => None,
    };
}

/// Automatically selects a suitable Netpbm format for an image.
pub fn autoselect_pbm_format_from_image(
    img: &Image,
    prefer_binary: bool,
    force_black_and_white: bool,
    pfm_scale: f32,
) -> (Info, bool) {
    let mut res = Info::default();
    res.header.width = img.width;
    res.header.height = img.height;
    res.header.channels = img.channels;
    res.header.depth = img.depth;
    res.header.maxval = if img.depth == 8 { 255 } else { 65535 };
    res.header.little_endian = cfg!(target_endian = "little");
    if img.channels == 1 {
        if img.depth == 32 {
            res.header.format = Format::Pf;
            return (res, true);
        }
        if force_black_and_white {
            res.header.format = if prefer_binary {
                Format::P4
            } else {
                Format::P1
            };
            res.header.maxval = 1;
            return (res, true);
        }
        res.header.format = if prefer_binary {
            Format::P5
        } else {
            Format::P2
        };
        return (res, true);
    }
    if img.channels == 3 {
        if img.depth == 32 {
            res.header.format = Format::PF;
            return (res, true);
        }
        res.header.format = if prefer_binary {
            Format::P6
        } else {
            Format::P3
        };
        return (res, true);
    }
    if img.depth == 8 || img.depth == 16 {
        res.header.format = Format::P7;
        res.header.scale = pfm_scale;
        return (res, true);
    }
    return (Info::default(), false);
}

/// Encodes an image into a Netpbm byte buffer.
pub fn save_to_buffer(img: &Image, custom_info: Info) -> Result<Vec<u8>, Error> {
    if img.width <= 0 || img.height <= 0 || image_base::dimensions_too_large(img.width, img.height)
    {
        return Err(Error::Invalid_Input_Image);
    }
    let expected =
        image_base::compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if expected < 0 || (img.pixels.len() as isize) != expected {
        return Err(Error::Invalid_Input_Image);
    }
    let info: Info;
    if custom_info.header.width > 0 {
        info = custom_info;
    } else {
        match metadata_netpbm(&img.metadata) {
            Some(stored) => {
                info = stored.clone();
            }
            None => {
                let auto = autoselect_pbm_format_from_image(img, true, false, 1.0);
                if !auto.1 {
                    return Err(Error::Invalid_Input_Image);
                }
                info = auto.0;
            }
        }
    }
    let header = &info.header;
    let format = header.format;
    if (format_in(format, PBM) || format_in(format, PGM) || format == Format::Pf)
        && img.channels != 1
    {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if (format_in(format, PPM) || format == Format::PF) && img.channels != 3 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if format_in(format, PNM) || format_in(format, PAM) {
        if header.maxval <= 255 && img.depth != 8 {
            return Err(Error::Invalid_Image_Depth);
        }
        if header.maxval > 255 && header.maxval <= 65535 && img.depth != 16 {
            return Err(Error::Invalid_Image_Depth);
        }
    } else if format_in(format, PFM) && img.depth != 32 {
        return Err(Error::Invalid_Image_Depth);
    }
    let mut data = Vec::with_capacity(128);
    data.extend_from_slice(format_name(format).as_bytes());
    data.push(b'\n');
    if format_in(format, PNM) {
        let text = format!("{} {}\n", img.width, img.height);
        data.extend_from_slice(text.as_bytes());
        if !format_in(format, PBM) {
            let max_text = format!("{}\n", header.maxval);
            data.extend_from_slice(max_text.as_bytes());
        }
    } else if format_in(format, PAM) {
        if header.tupltype.len() > 0 {
            let text = format!(
                "WIDTH {}\nHEIGHT {}\nMAXVAL {}\nDEPTH {}\nTUPLTYPE {}\nENDHDR\n",
                img.width, img.height, header.maxval, img.channels, header.tupltype
            );
            data.extend_from_slice(text.as_bytes());
        } else {
            let text = format!(
                "WIDTH {}\nHEIGHT {}\nMAXVAL {}\nDEPTH {}\nENDHDR\n",
                img.width, img.height, header.maxval, img.channels
            );
            data.extend_from_slice(text.as_bytes());
        }
    } else if format_in(format, PFM) {
        let scale = if header.little_endian {
            -header.scale
        } else {
            header.scale
        };
        let text = format!("{} {}\n{:.3}\n", img.width, img.height, scale as f64);
        data.extend_from_slice(text.as_bytes());
    }
    if format == Format::P4 {
        let header_len = data.len();
        let p4_size = (img.width / 8 + 1) * img.height;
        data.reserve(header_len + p4_size as usize);
        let width = img.width as usize;
        let height = img.height as usize;
        let mut y = 0usize;
        while y < height {
            let mut b: u8 = 0;
            let mut x = 0usize;
            while x < width {
                let i = y * width + x;
                let bit = 7 - (x % 8) as u32;
                let v: u8 = if img.pixels[i] == 0 { 0 } else { 1 };
                b |= v << bit;
                if bit == 0 {
                    data.push(b);
                    b = 0;
                }
                x += 1;
            }
            if b != 0 {
                data.push(b);
            }
            y += 1;
        }
    } else if format == Format::P5
        || format == Format::P6
        || format == Format::P7
        || format == Format::Pf
        || format == Format::PF
    {
        let pixel_start = data.len();
        data.extend_from_slice(&img.pixels);
        if img.depth == 16 {
            let mut i = pixel_start;
            while i + 2 <= data.len() {
                let value = u16::from_ne_bytes([data[i], data[i + 1]]);
                let bytes = value.to_be_bytes();
                data[i] = bytes[0];
                data[i + 1] = bytes[1];
                i += 2;
            }
        } else if format_in(format, PFM) {
            if header.little_endian {
                let mut i = pixel_start;
                while i + 4 <= data.len() {
                    let value =
                        f32::from_ne_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
                    let bytes = value.to_le_bytes();
                    data[i] = bytes[0];
                    data[i + 1] = bytes[1];
                    data[i + 2] = bytes[2];
                    data[i + 3] = bytes[3];
                    i += 4;
                }
            } else {
                let mut i = pixel_start;
                while i + 4 <= data.len() {
                    let value =
                        f32::from_ne_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
                    let bytes = value.to_be_bytes();
                    data[i] = bytes[0];
                    data[i + 1] = bytes[1];
                    data[i + 2] = bytes[2];
                    data[i + 3] = bytes[3];
                    i += 4;
                }
            }
        }
    } else if format == Format::P1 {
        let width = img.width as usize;
        let height = img.height as usize;
        let mut y = 0usize;
        while y < height {
            let mut x = 0usize;
            while x < width {
                let i = y * width + x;
                if img.pixels[i] == 0 {
                    data.push(b'0');
                } else {
                    data.push(b'1');
                }
                x += 1;
            }
            data.push(b'\n');
            y += 1;
        }
    } else if format == Format::P2 || format == Format::P3 {
        let width = img.width as usize;
        let height = img.height as usize;
        let channels = img.channels as usize;
        let mut y = 0usize;
        if img.depth == 8 {
            while y < height {
                let mut x = 0usize;
                while x < width {
                    let i = y * width + x;
                    let mut c = 0usize;
                    while c < channels {
                        let j = i * channels + c;
                        let text = format!("{} ", img.pixels[j]);
                        data.extend_from_slice(text.as_bytes());
                        c += 1;
                    }
                    data.push(b'\n');
                    x += 1;
                }
                data.push(b'\n');
                y += 1;
            }
        } else if img.depth == 16 {
            while y < height {
                let mut x = 0usize;
                while x < width {
                    let i = y * width + x;
                    let mut c = 0usize;
                    while c < channels {
                        let j = i * channels + c;
                        let value = image_base::read_u16_ne(&img.pixels, j * 2);
                        let text = format!("{} ", value);
                        data.extend_from_slice(text.as_bytes());
                        c += 1;
                    }
                    data.push(b'\n');
                    x += 1;
                }
                data.push(b'\n');
                y += 1;
            }
        } else {
            return Err(Error::Invalid_Image_Depth);
        }
    } else {
        return Err(Error::Invalid_Format);
    }
    return Ok(data);
}

/// Writes an image as a Netpbm file.
pub fn save_to_file(filename: &str, img: &Image, custom_info: Info) -> Result<(), Error> {
    let data = match save_to_buffer(img, custom_info) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    match std::fs::write(filename, &data) {
        Ok(()) => return Ok(()),
        Err(_) => return Err(Error::Unable_To_Write_File),
    }
}

/// Frees format-specific header data.
pub fn header_destroy(header: &mut Header) {
    if header.format == Format::P7 && header.tupltype.len() > 0 {
        header.tupltype = String::new();
    }
    return;
}

/// Releases image pixel and metadata resources.
pub fn destroy(img: &mut Image) -> bool {
    img.pixels.clear();
    let is_netpbm = match metadata_netpbm(&img.metadata) {
        Some(_) => true,
        None => false,
    };
    if !is_netpbm {
        return false;
    }
    match metadata_netpbm_mut(&mut img.metadata) {
        Some(info) => {
            header_destroy(&mut info.header);
        }
        None => {}
    }
    img.metadata = Image_Metadata::None;
    return true;
}

#[cfg(test)]
mod netpbm_test;
