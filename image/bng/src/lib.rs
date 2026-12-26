//! # bng
//! The BNG specification is at <https://bngformat.org>.
//! The implementation preserves the BNG table builder, bit reader/writer, YCoCg color transform, median predictor and zero-run coding so encoded streams match the reference byte for byte.
//! Allocation arguments become owned vectors; the streaming context is reduced to a slice-based window.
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
    Alpha_Key, BNG_Error, BNG_Header, BNG_Info, BNG_Magic, BNG_Raw_Flag, BNG_Version, Error, Image,
    Image_Metadata, Options, RGBA_Pixel, RGB_Pixel,
};

use std::sync::OnceLock;

/// Default BNG load options: premultiplied alpha.
pub const Default_Options: Options = Options {
    info: false,
    do_not_decompress_image: false,
    return_header: false,
    return_metadata: false,
    alpha_add_if_missing: false,
    alpha_drop_if_present: false,
    alpha_premultiply: true,
    blend_background: false,
    do_not_expand_grayscale: false,
    do_not_expand_indexed: false,
    do_not_expand_channels: false,
    ignore_duplicate_chunks: false,
    skip_corrupt_ancillary: false,
    qoi_all_channels_linear: false,
};

/// Maximum bit length of a BNG prefix code.
pub const MAX_CODE_LENGTH: usize = 12;
/// Number of BNG tokens.
pub const TOKEN_COUNT: usize = 144;
/// End-of-line token.
pub const TOKEN_EOL: usize = 131;
/// Maximum encodable zero-run length.
pub const MAX_RUN: usize = 8191;
/// Maximum padding bytes the decoder may synthesize.
pub const MAX_PAD_BYTES: usize = 16;
/// Maximum encoded body length.
pub const MAX_BODY_LENGTH: u32 = 0x7FFF_FFFF;

/// Prefix code lengths for every BNG token.
pub const CODE_LENGTHS: [u8; TOKEN_COUNT] = [
    3, 3, 3, 4, 4, 4, 4, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11,
    11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 11, 12, 7, 7,
    12, 11, 9, 4, 6, 7, 8, 9, 10, 10, 11, 12, 12, 12, 12,
];

/// Mask selecting the mantissa bit count from decode flags.
pub const DECODE_MANTISSA_MASK: u8 = 0x0F;
/// Flag marking a negative token value.
pub const DECODE_NEGATIVE: u8 = 0x10;
/// Flag marking a zero-run token.
pub const DECODE_RUN: u8 = 0x20;
/// Flag marking the end of a row.
pub const DECODE_END_OF_ROW: u8 = 0x40;

/// One entry in the BNG decode table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decode_Entry {
    /// Base magnitude.
    pub base: u16,
    /// Code length in bits.
    pub length: u8,
    /// Mantissa count, sign and run flags.
    pub flags: u8,
}

/// One entry in the BNG encode table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Encode_Entry {
    /// Prefix code bits.
    pub code: u16,
    /// Code length in bits.
    pub length: u8,
}

struct Tables {
    decode_table: [Decode_Entry; 1 << MAX_CODE_LENGTH],
    encode_table: [Encode_Entry; TOKEN_COUNT],
    residual_table: [u32; 256],
}

fn token_entry(token: usize, length: u8) -> Decode_Entry {
    let mut entry = Decode_Entry::default();
    entry.length = length;
    if token == 0 {
    } else if token < 127 {
        entry.base = ((token + 1) / 2) as u16;
        if token & 1 == 0 {
            entry.flags = DECODE_NEGATIVE;
        }
    } else if token < TOKEN_EOL {
        let k = token - 127;
        let exponent = 6 + k / 2;
        entry.base = (1u16) << (exponent as u32);
        entry.flags = exponent as u8;
        if k & 1 == 1 {
            entry.flags |= DECODE_NEGATIVE;
        }
    } else if token == TOKEN_EOL {
        entry.flags = DECODE_RUN | DECODE_END_OF_ROW;
    } else {
        let j = token - TOKEN_EOL;
        entry.base = (1u16) << (j as u32);
        entry.flags = (j as u8) | DECODE_RUN;
    }
    return entry;
}

fn build_tables() -> Tables {
    let mut tables = Tables {
        decode_table: [Decode_Entry::default(); 1 << MAX_CODE_LENGTH],
        encode_table: [Encode_Entry::default(); TOKEN_COUNT],
        residual_table: [0u32; 256],
    };
    let mut code: u32 = 0;
    let mut length: usize = 1;
    while length <= MAX_CODE_LENGTH {
        let mut token = 0usize;
        while token < TOKEN_COUNT {
            if CODE_LENGTHS[token] as usize == length {
                tables.encode_table[token] = Encode_Entry {
                    code: code as u16,
                    length: length as u8,
                };
                let entry = token_entry(token, length as u8);
                let shift = (MAX_CODE_LENGTH - length) as u32;
                let count = 1u32 << shift;
                let mut i = 0u32;
                while i < count {
                    let index = ((code << shift) | i) as usize;
                    tables.decode_table[index] = entry;
                    i += 1;
                }
                code += 1;
            }
            token += 1;
        }
        code <<= 1;
        length += 1;
    }
    let mut e = 1usize;
    while e < 256 {
        let value = (e as u8) as i8 as i32;
        let magnitude = if value < 0 { -value } else { value };
        let negative = if value < 0 { 1usize } else { 0usize };
        if magnitude <= 63 {
            let token = (2 * magnitude - 1) as usize + negative;
            let entry = tables.encode_table[token];
            tables.residual_table[e] = ((entry.length as u32) << 24) | (entry.code as u32);
        } else {
            let exponent = 31 - (magnitude as u32).leading_zeros() as i32;
            let token = (127 + 2 * (exponent - 6)) as usize + negative;
            let entry = tables.encode_table[token];
            let mantissa = (magnitude - (1 << exponent)) as u32;
            tables.residual_table[e] = ((entry.length as u32 + exponent as u32) << 24)
                | ((entry.code as u32) << (exponent as u32))
                | mantissa;
        }
        e += 1;
    }
    return tables;
}

fn tables() -> &'static Tables {
    static CELL: OnceLock<Tables> = OnceLock::new();
    match CELL.get() {
        Some(value) => return value,
        None => {
            let fresh = build_tables();
            let result = CELL.set(fresh);
            match result {
                Ok(()) => {}
                Err(_) => {}
            }
            match CELL.get() {
                Some(value) => return value,
                None => panic!("BNG tables unavailable"),
            }
        }
    }
}

struct Bit_Reader<'a> {
    data: &'a [u8],
    pos: usize,
    acc: u64,
    count: u32,
    pad: usize,
}

struct Bit_Writer<'a> {
    data: &'a mut [u8],
    pos: usize,
    acc: u64,
    count: u32,
    overflow: bool,
}

fn refill(reader: &mut Bit_Reader<'_>) -> bool {
    if reader.count >= 32 {
        return true;
    }
    if reader.pos + 8 <= reader.data.len() {
        let mut bytes = [0u8; 8];
        let mut i = 0usize;
        while i < 8 {
            bytes[i] = reader.data[reader.pos + i];
            i += 1;
        }
        let value = u64::from_be_bytes(bytes);
        reader.acc |= value >> reader.count;
        let take = (64 - reader.count) >> 3;
        reader.pos += take as usize;
        reader.count += take << 3;
        return true;
    }
    while reader.count <= 56 {
        let mut byte: u64 = 0;
        if reader.pos < reader.data.len() {
            byte = reader.data[reader.pos] as u64;
            reader.pos += 1;
        } else {
            reader.pad += 1;
            if reader.pad > MAX_PAD_BYTES {
                return false;
            }
        }
        reader.acc |= byte << (56 - reader.count);
        reader.count += 8;
    }
    return true;
}

fn decode_row(reader: &mut Bit_Reader<'_>, residuals: &mut [u8]) -> Result<(), Error> {
    let width = residuals.len();
    let mut i = 0usize;
    while i < width {
        residuals[i] = 0;
        i += 1;
    }
    let table = tables();
    let mut x = 0usize;
    while x < width {
        if reader.count < 32 {
            if !refill(reader) {
                return Err(Error::Body_Ends_Too_Early);
            }
        }
        let entry = table.decode_table[(reader.acc >> (64 - MAX_CODE_LENGTH)) as usize];
        let mantissa = (entry.flags & DECODE_MANTISSA_MASK) as u32;
        reader.acc <<= entry.length as u32;
        let value = (entry.base as i32) + (((reader.acc >> 1) >> (63 - mantissa)) as i32);
        reader.acc <<= mantissa;
        reader.count -= entry.length as u32 + mantissa;
        let negative = ((entry.flags >> 4) & 1) as i32;
        let signed = if negative == 1 { -value } else { value };
        let run = (entry.flags & DECODE_RUN) != 0;
        let remain = width - x;
        residuals[x] = if run { 0 } else { signed as u8 };
        let mut advance = if run { value as usize } else { 1 };
        if (entry.flags & DECODE_END_OF_ROW) != 0 {
            advance = remain;
        }
        let step = if advance < remain { advance } else { remain };
        x += step;
    }
    return Ok(());
}

fn med(left: u8, top: u8, top_left: u8) -> u8 {
    let lo = if left < top { left as i32 } else { top as i32 };
    let hi = if left > top { left as i32 } else { top as i32 };
    let g = left as i32 + top as i32 - top_left as i32;
    let clamped = if g < lo {
        lo
    } else if g > hi {
        hi
    } else {
        g
    };
    return clamped as u8;
}

fn reconstruct_row(cur: &mut [u8], prv: &[u8], residuals: &[u8], first_row: bool) {
    let width = cur.len();
    if first_row {
        let mut left: u8 = 0;
        let mut x = 0usize;
        while x < width {
            left = left.wrapping_add(residuals[x]);
            cur[x] = left;
            x += 1;
        }
        return;
    }
    cur[0] = prv[0].wrapping_add(residuals[0]);
    let mut x = 1usize;
    while x < width {
        cur[x] = med(cur[x - 1], prv[x], prv[x - 1]).wrapping_add(residuals[x]);
        x += 1;
    }
    return;
}

fn read_pixel(src: &[u8], x: usize, channels: isize) -> RGBA_Pixel {
    if channels == 4 {
        return RGBA_Pixel {
            r: src[4 * x],
            g: src[4 * x + 1],
            b: src[4 * x + 2],
            a: src[4 * x + 3],
        };
    }
    return RGBA_Pixel {
        r: src[3 * x],
        g: src[3 * x + 1],
        b: src[3 * x + 2],
        a: 255,
    };
}

fn rgba_to_ycocg(dst: &mut [Vec<u8>; 4], src: &[u8], channels: isize) {
    let width = dst[0].len();
    let mut x = 0usize;
    while x < width {
        let pixel = read_pixel(src, x, channels);
        let co = pixel.r.wrapping_sub(pixel.b);
        let t = pixel.b.wrapping_add(((co as i8) >> 1) as u8);
        let cg = pixel.g.wrapping_sub(t);
        dst[0][x] = t.wrapping_add(((cg as i8) >> 1) as u8);
        dst[1][x] = co;
        dst[2][x] = cg;
        dst[3][x] = pixel.a;
        x += 1;
    }
    return;
}

fn ycocg_to_rgba(dst: &mut [u8], src: &[Vec<u8>; 4]) {
    let width = src[0].len();
    let mut x = 0usize;
    while x < width {
        let co = src[1][x];
        let cg = src[2][x];
        let t = src[0][x].wrapping_sub(((cg as i8) >> 1) as u8);
        let b = t.wrapping_sub(((co as i8) >> 1) as u8);
        dst[4 * x] = b.wrapping_add(co);
        dst[4 * x + 1] = cg.wrapping_add(t);
        dst[4 * x + 2] = b;
        dst[4 * x + 3] = src[3][x];
        x += 1;
    }
    return;
}

fn compute_residuals(res: &mut [u8], cur: &[u8], prv: &[u8], first_row: bool) {
    let width = cur.len();
    if first_row {
        res[0] = cur[0];
        let mut x = 1usize;
        while x < width {
            res[x] = cur[x].wrapping_sub(cur[x - 1]);
            x += 1;
        }
        return;
    }
    res[0] = cur[0].wrapping_sub(prv[0]);
    let mut x = 1usize;
    while x < width {
        res[x] = cur[x].wrapping_sub(med(cur[x - 1], prv[x], prv[x - 1]));
        x += 1;
    }
    return;
}

fn put_bits(writer: &mut Bit_Writer<'_>, code: u32, length: u32) {
    writer.acc = (writer.acc << length) | (code as u64);
    writer.count += length;
    if writer.count >= 32 {
        writer.count -= 32;
        if writer.pos + 4 <= writer.data.len() {
            let value = ((writer.acc >> writer.count) as u32).to_be_bytes();
            writer.data[writer.pos] = value[0];
            writer.data[writer.pos + 1] = value[1];
            writer.data[writer.pos + 2] = value[2];
            writer.data[writer.pos + 3] = value[3];
        } else {
            writer.overflow = true;
        }
        writer.pos += 4;
    }
    return;
}

fn put_token(writer: &mut Bit_Writer<'_>, token: usize) {
    let entry = tables().encode_table[token];
    put_bits(writer, entry.code as u32, entry.length as u32);
    return;
}

fn flush(writer: &mut Bit_Writer<'_>) {
    while writer.count >= 8 {
        writer.count -= 8;
        if writer.pos < writer.data.len() {
            writer.data[writer.pos] = (writer.acc >> writer.count) as u8;
        } else {
            writer.overflow = true;
        }
        writer.pos += 1;
    }
    if writer.count > 0 {
        if writer.pos < writer.data.len() {
            writer.data[writer.pos] = (writer.acc << (8 - writer.count)) as u8;
        } else {
            writer.overflow = true;
        }
        writer.pos += 1;
        writer.count = 0;
    }
    return;
}

fn encode_row(writer: &mut Bit_Writer<'_>, residuals: &[u8]) {
    let width = residuals.len();
    let table = tables();
    let mut x = 0usize;
    while x < width {
        let e = residuals[x];
        if e != 0 {
            let entry = table.residual_table[e as usize];
            put_bits(writer, entry & 0xFF_FFFF, entry >> 24);
            x += 1;
            continue;
        }
        let mut run = 1usize;
        let mut scanning = true;
        while scanning && x + run + 8 <= width {
            let mut bytes = [0u8; 8];
            let mut i = 0usize;
            while i < 8 {
                bytes[i] = residuals[x + run + i];
                i += 1;
            }
            let value = u64::from_le_bytes(bytes);
            if value != 0 {
                run += (value.trailing_zeros() as usize) >> 3;
                scanning = false;
            } else {
                run += 8;
            }
        }
        while x + run < width && residuals[x + run] == 0 {
            run += 1;
        }
        if x + run == width {
            put_token(writer, TOKEN_EOL);
            return;
        }
        if run == 1 {
            put_token(writer, 0);
            x += 1;
            continue;
        }
        if run > MAX_RUN {
            run = MAX_RUN;
        }
        let exponent = 31 - (run as u32).leading_zeros() as usize;
        put_token(writer, TOKEN_EOL + exponent);
        put_bits(writer, (run - (1usize << exponent)) as u32, exponent as u32);
        x += run;
    }
    return;
}

fn unpremultiply(pixels: &mut [u8]) {
    let mut i = 0usize;
    while i < pixels.len() {
        let a = pixels[i + 3] as u32;
        if a != 0 && a != 255 {
            let mut c = 0usize;
            while c < 3 {
                let value = ((pixels[i + c] as u32) * 255 + a / 2) / a;
                pixels[i + c] = if value > 255 { 255 } else { value as u8 };
                c += 1;
            }
        }
        i += 4;
    }
    return;
}

fn decode_body(img: &mut Image, body: &[u8]) -> Result<(), Error> {
    let width = img.width as usize;
    let height = img.height as usize;
    let mut cur = [
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
    ];
    let mut prv = [
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
    ];
    let mut res = [
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
        vec![0u8; width],
    ];
    let mut reader = Bit_Reader {
        data: body,
        pos: 0,
        acc: 0,
        count: 0,
        pad: 0,
    };
    let mut y = 0usize;
    while y < height {
        let mut p = 0usize;
        while p < 4 {
            match decode_row(&mut reader, &mut res[p]) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            p += 1;
        }
        p = 0;
        while p < 4 {
            reconstruct_row(&mut cur[p], &prv[p], &res[p], y == 0);
            p += 1;
        }
        let start = y * width * 4;
        let end = start + width * 4;
        ycocg_to_rgba(&mut img.pixels[start..end], &cur);
        std::mem::swap(&mut cur, &mut prv);
        y += 1;
    }
    return Ok(());
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    return u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]);
}

fn write_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    let data = value.to_le_bytes();
    bytes[offset] = data[0];
    bytes[offset + 1] = data[1];
    bytes[offset + 2] = data[2];
    bytes[offset + 3] = data[3];
    return;
}

fn decode_bng(data: &[u8], options: Options) -> Result<(Image, usize), Error> {
    let options = match image_base::normalize_options(options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if data.len() < 20 {
        return Err(Error::Short_Buffer);
    }
    let mut header = BNG_Header::default();
    let mut i = 0usize;
    while i < 7 {
        header.magic[i] = data[i];
        i += 1;
    }
    header.version = data[7];
    header.width = read_u32_le(data, 8);
    header.height = read_u32_le(data, 12);
    header.stream_byte_count = read_u32_le(data, 16);
    if header.magic != BNG_Magic {
        return Err(Error::Invalid_Signature);
    }
    if header.version != BNG_Version {
        return Err(Error::Unsupported_Version);
    }
    if header.width == 0 || header.height == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if (header.width as u64).wrapping_mul(header.height as u64) > image_base::MAX_DIMENSIONS {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut loaded = Image::default();
    loaded.which = image_base::Which_File_Type::BNG;
    if options.return_header || options.return_metadata {
        loaded.metadata = Image_Metadata::BNG(BNG_Info { header: header });
    }
    loaded.width = header.width as isize;
    loaded.height = header.height as isize;
    loaded.channels = 4;
    loaded.depth = 8;
    if options.do_not_decompress_image {
        return Ok((loaded, 20));
    }
    let raw = (header.stream_byte_count & BNG_Raw_Flag) != 0;
    let body_length = (header.stream_byte_count & !BNG_Raw_Flag) as usize;
    if body_length > data.len() - 20 {
        return Err(Error::Body_Length_Exceeds_Input);
    }
    let body = &data[20..20 + body_length];
    let pixels = (loaded.width * loaded.height) as usize;
    if raw && body_length != 4 * pixels {
        return Err(Error::Invalid_Raw_Body_Length);
    }
    if !raw && body_length * 8 < loaded.height as usize {
        return Err(Error::Body_Ends_Too_Early);
    }
    loaded.pixels = vec![0u8; 4 * pixels];
    if raw {
        let mut p = 0usize;
        while p < pixels {
            loaded.pixels[4 * p] = body[4 * p + 2];
            loaded.pixels[4 * p + 1] = body[4 * p + 1];
            loaded.pixels[4 * p + 2] = body[4 * p];
            loaded.pixels[4 * p + 3] = body[4 * p + 3];
            p += 1;
        }
    } else {
        match decode_body(&mut loaded, body) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    if !options.alpha_premultiply {
        unpremultiply(&mut loaded.pixels);
    }
    if options.alpha_drop_if_present {
        let _ = image_base::alpha_drop_if_present(&mut loaded, Options::default(), Alpha_Key::None);
    }
    return Ok((loaded, 20 + body_length));
}

/// Decodes a BNG image from a byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let result = decode_bng(data, options);
    match result {
        Ok(value) => return Ok(value.0),
        Err(err) => return Err(err),
    }
}

/// A byte-slice backed context matching the subset of `compress.Context` used by the BNG loader.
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

/// Decodes a BNG image from a byte-slice context, advancing its window.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let data = ctx.window;
    let result = decode_bng(data, options);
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

/// Reads a BNG file from disk.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Encodes an image into a BNG byte buffer.
pub fn save_to_buffer(output: &mut Vec<u8>, img: &Image, _options: Options) -> Result<(), Error> {
    if img.depth != 8 || img.channels < 3 || img.channels > 4 {
        return Err(Error::Invalid_Input_Image);
    }
    let width = img.width;
    let height = img.height;
    if width <= 0 || height <= 0 {
        return Err(Error::Invalid_Input_Image);
    }
    if image_base::dimensions_too_large(width, height)
        || 4u64.wrapping_mul(width as u64).wrapping_mul(height as u64) > MAX_BODY_LENGTH as u64
    {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let pixels = width * height;
    if img.channels * pixels != img.pixels.len() as isize {
        return Err(Error::Invalid_Input_Image);
    }
    let raw_length = 4 * pixels;
    if raw_length < 0 {
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    let raw_length_usize = raw_length as usize;
    output.clear();
    output.resize(20 + raw_length_usize, 0);
    let width_usize = width as usize;
    let height_usize = height as usize;
    let mut cur = [
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
    ];
    let mut prv = [
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
    ];
    let mut res = [
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
        vec![0u8; width_usize],
    ];
    let mut body_length: usize;
    let overflow: bool;
    {
        let mut writer = Bit_Writer {
            data: &mut output[20..],
            pos: 0,
            acc: 0,
            count: 0,
            overflow: false,
        };
        let mut y = 0usize;
        while y < height_usize {
            let channels = img.channels;
            let row_start = y * width_usize * channels as usize;
            let row_end = row_start + width_usize * channels as usize;
            rgba_to_ycocg(&mut cur, &img.pixels[row_start..row_end], channels);
            let mut p = 0usize;
            while p < 4 {
                compute_residuals(&mut res[p], &cur[p], &prv[p], y == 0);
                encode_row(&mut writer, &res[p]);
                p += 1;
            }
            if writer.overflow {
                break;
            }
            std::mem::swap(&mut cur, &mut prv);
            y += 1;
        }
        flush(&mut writer);
        body_length = writer.pos;
        overflow = writer.overflow;
    }
    let mut stream_byte_count = body_length as u32;
    if overflow || body_length >= raw_length_usize {
        let mut y = 0usize;
        while y < height_usize {
            let channels = img.channels;
            let src_start = y * width_usize * channels as usize;
            let src = &img.pixels[src_start..src_start + width_usize * channels as usize];
            let dst_start = 20 + y * width_usize * 4;
            let mut x = 0usize;
            while x < width_usize {
                let pixel = read_pixel(src, x, channels);
                output[dst_start + 4 * x] = pixel.b;
                output[dst_start + 4 * x + 1] = pixel.g;
                output[dst_start + 4 * x + 2] = pixel.r;
                output[dst_start + 4 * x + 3] = pixel.a;
                x += 1;
            }
            y += 1;
        }
        body_length = raw_length_usize;
        stream_byte_count = (raw_length as u32) | BNG_Raw_Flag;
    }
    let mut header = BNG_Header::default();
    header.magic = BNG_Magic;
    header.version = BNG_Version;
    header.width = width as u32;
    header.height = height as u32;
    header.stream_byte_count = stream_byte_count;
    let mut i = 0usize;
    while i < 7 {
        output[i] = header.magic[i];
        i += 1;
    }
    output[7] = header.version;
    write_u32_le(output, 8, header.width);
    write_u32_le(output, 12, header.height);
    write_u32_le(output, 16, header.stream_byte_count);
    output.truncate(20 + body_length);
    return Ok(());
}

/// Writes an image as a BNG file.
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
mod bng_test;
