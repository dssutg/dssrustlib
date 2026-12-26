//! PNG encoding: scanline filtering, Adam7 interlacing and chunk assembly.
//! Allocators are replaced by owned vectors.

use std::vec::Vec;

use crate::common::{Deflate_Level, Strategy};
use crate::compress;
use crate::image::{
    self, Image, Options, PNG_Chunk, PNG_Chunk_Type, PNG_Color_Type, PNG_Interlace_Method,
    PNG_IHDR, PNG_IHDR_SIZE,
};
use crate::png_common::*;

///
const COMPRESS_OUTPUT_ALLOCATE_MAX: i64 = 4_294_967_296;

/// Encodes an `Image` as PNG into a byte vector.
pub fn save_to_buffer(
    output: &mut Vec<u8>,
    img: Option<&Image>,
    options: Options,
    level: Deflate_Level,
    filter: Filter_Strategy,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let result = save_to_buffer_inner(output, img, options, level, filter, save_options);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            output.clear();
            return Err(err);
        }
    }
}

fn save_to_buffer_inner(
    output: &mut Vec<u8>,
    img: Option<&Image>,
    _options: Options,
    level: Deflate_Level,
    filter: Filter_Strategy,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let image_ref = match img {
        Some(v) => v,
        None => return Err(Error::Invalid_Input_Image),
    };
    let validate = validate_save_image(Some(image_ref));
    if validate != Error::None {
        return Err(validate);
    }
    if !filter.is_valid() || !save_options.interlace_is_valid() {
        return Err(Error::Unsupported_Option);
    }
    if save_options.strategy.0 > Strategy::Fixed.0 {
        return Err(Error::Incompatible_Options);
    }
    let plan = match validate_save_plan(image_ref, save_options) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let filtered_len = match filtered_size(
        image_ref.width,
        image_ref.height,
        image_ref.channels,
        plan.bit_depth as i32,
        save_options.interlace,
    ) {
        Some(v) => v,
        None => return Err(Error::Image_Dimensions_Too_Large),
    };
    let bound = crate::deflate::compress_zlib_bound(filtered_len as isize);
    if bound < 0 || bound as i64 > COMPRESS_OUTPUT_ALLOCATE_MAX {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut filtered = vec![0u8; filtered_len];
    let filter_result = filter_image(
        &mut filtered,
        image_ref,
        filter,
        plan.bit_depth,
        plan.paletted,
        save_options.interlace,
    );
    match filter_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let header = make_ihdr(
        image_ref.width,
        image_ref.height,
        image_ref.channels,
        plan.bit_depth as i32,
        plan.paletted,
        save_options.interlace,
    );
    let idat_offset: usize = 8 + chunk_encoded_size(PNG_IHDR_SIZE) + plan.pre_idat_size as usize;
    let data_offset: usize = idat_offset + 8;
    let trailer_size: usize = 4 + plan.post_idat_size as usize + chunk_encoded_size(0);
    let total_bound: u64 = (data_offset as u64) + (bound as u64) + (trailer_size as u64);
    if total_bound > usize::MAX as u64 || total_bound as i64 > COMPRESS_OUTPUT_ALLOCATE_MAX {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    output.clear();
    output.resize(total_bound as usize, 0);
    let signature = PNG_SIGNATURE_BYTES;
    output[..8].copy_from_slice(&signature);
    let mut offset = 8usize;
    let header_bytes = ihdr_to_bytes(header);
    offset = write_chunk(output, offset, PNG_Chunk_Type::IHDR, &header_bytes);
    offset = write_save_chunk_bucket(output, offset, save_options.chunks, 0);
    offset = write_save_chunk_bucket(output, offset, save_options.chunks, 1);
    offset = write_save_chunk_bucket(output, offset, save_options.chunks, 2);
    let _ = offset;
    let mut state = crate::common::Deflate::default();
    let written_result = {
        let end = data_offset + bound as usize;
        if end > output.len() {
            return Err(Error::Image_Dimensions_Too_Large);
        }
        crate::deflate::compress_zlib_to_slice(
            &mut state,
            &mut output[data_offset..end],
            &filtered,
            level,
            compress::Options::default(),
            save_options.strategy,
        )
    };
    let written = match written_result {
        Ok(v) => v,
        Err(err) => return Err(map_compress_error(err)),
    };
    if written as u64 > max_chunk_payload(PNG_Chunk_Type::IDAT) {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    if !finish_chunk(output, idat_offset, written, PNG_Chunk_Type::IDAT) {
        return Err(Error::Invalid_Output);
    }
    offset = data_offset + written + 4;
    offset = write_save_chunk_bucket(output, offset, save_options.chunks, 3);
    let final_size = write_chunk(output, offset, PNG_Chunk_Type::IEND, &[]);
    output.truncate(final_size);
    return Ok(());
}

impl Save_Options<'_> {
    fn interlace_is_valid(&self) -> bool {
        return self.interlace == PNG_Interlace_Method::None
            || self.interlace == PNG_Interlace_Method::Adam7;
    }
}

/// Encodes an `Image` as PNG and writes it to a file.
pub fn save_to_file(
    output_path: &str,
    img: Option<&Image>,
    options: Options,
    level: Deflate_Level,
    filter: Filter_Strategy,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let mut out = Vec::new();
    match save_to_buffer(&mut out, img, options, level, filter, save_options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match std::fs::write(output_path, &out) {
        Ok(()) => return Ok(()),
        Err(_) => return Err(Error::Unable_To_Write_File),
    }
}

/// Builds a `PNG_IHDR` header for the given dimensions, format, and interlace mode.
pub fn make_ihdr(
    width: i32,
    height: i32,
    channels: i32,
    depth: i32,
    paletted: bool,
    interlace: PNG_Interlace_Method,
) -> PNG_IHDR {
    let color_type: PNG_Color_Type;
    if paletted {
        color_type = PNG_Color_Type(0)
            .union(PNG_Color_Type::Paletted)
            .union(PNG_Color_Type::Color);
    } else {
        color_type = match channels {
            1 => PNG_Color_Type(0),
            2 => PNG_Color_Type::Alpha,
            3 => PNG_Color_Type::Color,
            4 => PNG_Color_Type::Color.union(PNG_Color_Type::Alpha),
            _ => PNG_Color_Type(0),
        };
    }
    return PNG_IHDR {
        width: width as u32,
        height: height as u32,
        bit_depth: depth as u8,
        color_type,
        compression_method: 0,
        filter_method: 0,
        interlace_method: interlace,
    };
}

/// Returns the exact byte size of filtered scanlines (including filter bytes) before Deflate.
pub fn filtered_size(
    width: i32,
    height: i32,
    channels: i32,
    depth: i32,
    interlace: PNG_Interlace_Method,
) -> Option<usize> {
    let max_side: i32 = 0x7fff_ffff;
    if width <= 0
        || height <= 0
        || width > max_side
        || height > max_side
        || image::dimensions_too_large(width, height)
    {
        return None;
    }
    if channels < 1 || channels > 4 {
        return None;
    }
    if depth == 1 || depth == 2 || depth == 4 {
        if channels != 1 {
            return None;
        }
    } else if depth != 8 && depth != 16 {
        return None;
    }
    if interlace != PNG_Interlace_Method::None && interlace != PNG_Interlace_Method::Adam7 {
        return None;
    }
    if interlace == PNG_Interlace_Method::None {
        let row_stride: u64 = ((width as u64) * (channels as u64) * (depth as u64) + 7) >> 3;
        let total = (row_stride + 1) * (height as u64);
        if total > usize::MAX as u64 {
            return None;
        }
        return Some(total as usize);
    }
    let mut total: u64 = 0;
    let mut p = 0usize;
    while p < 7 {
        let pass_w = (width as i64 - ADAM7_X_ORIG[p] as i64 + ADAM7_X_SPACING[p] as i64 - 1)
            / ADAM7_X_SPACING[p] as i64;
        let pass_h = (height as i64 - ADAM7_Y_ORIG[p] as i64 + ADAM7_Y_SPACING[p] as i64 - 1)
            / ADAM7_Y_SPACING[p] as i64;
        if pass_w > 0 && pass_h > 0 {
            let row_stride: u64 = ((pass_w as u64) * (channels as u64) * (depth as u64) + 7) >> 3;
            let pass_total = (row_stride + 1) * (pass_h as u64);
            if pass_total > usize::MAX as u64 - total {
                return None;
            }
            total += pass_total;
        }
        p += 1;
    }
    return Some(total as usize);
}

/// Byte-swaps native-endian `u16` samples from `src` into big-endian samples in `dest`.
pub fn swap_16bit_to_be(dest: &mut [u8], src: &[u8]) {
    if dest.len() < src.len() || src.len() % 2 != 0 {
        return;
    }
    let count = src.len() / 2;
    let mut i = 0usize;
    while i < count {
        let off = i * 2;
        let value = u16::from_ne_bytes([src[off], src[off + 1]]);
        let bytes = value.to_be_bytes();
        dest[off] = bytes[0];
        dest[off + 1] = bytes[1];
        i += 1;
    }
    return;
}

/// Packs, byte-swaps (for 16-bit), optionally Adam7-interlaces, and filters `img` into `filtered`.
pub fn filter_image(
    filtered: &mut [u8],
    img: &Image,
    filter: Filter_Strategy,
    bit_depth: u8,
    paletted: bool,
    interlace: PNG_Interlace_Method,
) -> Result<(), Error> {
    let validate = validate_save_image(Some(img));
    if validate != Error::None {
        return Err(validate);
    }
    if !filter.is_valid()
        || (interlace != PNG_Interlace_Method::None && interlace != PNG_Interlace_Method::Adam7)
    {
        return Err(Error::Unsupported_Option);
    }
    let out_depth = if bit_depth != 0 {
        bit_depth as i32
    } else {
        img.depth
    };
    if !is_valid_save_depth(img.channels, img.depth, out_depth, paletted) {
        return Err(Error::Incompatible_Options);
    }
    if paletted && out_depth < 8 {
        let limit: u8 = 1u8 << (out_depth as u32);
        let mut i = 0usize;
        while i < img.pixels.len() {
            if img.pixels[i] >= limit {
                return Err(Error::Incompatible_Options);
            }
            i += 1;
        }
    }
    let expected_len =
        match filtered_size(img.width, img.height, img.channels, out_depth, interlace) {
            Some(v) => v,
            None => return Err(Error::Invalid_Output),
        };
    if filtered.len() != expected_len {
        return Err(Error::Invalid_Output);
    }
    if interlace == PNG_Interlace_Method::Adam7 {
        return filter_image_adam7(filtered, img, filter, out_depth, paletted);
    }
    if out_depth == 8 {
        return filter_scanlines(
            filtered,
            &img.pixels,
            img.width,
            img.height,
            img.channels,
            filter,
        );
    }
    if out_depth == 16 {
        let bytes_per_pixel = img.channels * 2;
        let row_stride = (img.width * bytes_per_pixel) as usize;
        let mut prev = vec![0u8; row_stride];
        let mut swap = vec![0u8; row_stride];
        let mut other = vec![0u8; row_stride];
        let mut dest_off = 0usize;
        let width = img.width as usize;
        let mut y = 0usize;
        while y < img.height as usize {
            let src_off = y * row_stride;
            swap_16bit_to_be(&mut swap, &img.pixels[src_off..src_off + row_stride]);
            let row_filter: Row_Filter;
            if filter.is_adaptive() {
                row_filter = filter_choose_unchecked(&swap, &prev, bytes_per_pixel as usize);
            } else {
                row_filter = Row_Filter(filter.0);
            }
            let _ = width;
            filter_row_unchecked(
                &mut filtered[dest_off..dest_off + row_stride + 1],
                &swap,
                &prev,
                bytes_per_pixel as usize,
                row_filter,
            );
            dest_off += row_stride + 1;
            std::mem::swap(&mut prev, &mut swap);
            std::mem::swap(&mut swap, &mut other);
            y += 1;
        }
        return Ok(());
    }
    let row_stride = ((img.width * out_depth + 7) >> 3) as usize;
    let mut prev = vec![0u8; row_stride];
    let mut cur = vec![0u8; row_stride];
    let mut other = vec![0u8; row_stride];
    let shift: u32 = if paletted { 0 } else { (8 - out_depth) as u32 };
    let mut dest_off = 0usize;
    let width = img.width as usize;
    let mut y = 0usize;
    while y < img.height as usize {
        let src_off = y * width;
        pack_sub8_row(
            &mut cur,
            &img.pixels[src_off..src_off + width],
            out_depth,
            shift,
        );
        let row_filter: Row_Filter;
        if filter.is_adaptive() {
            row_filter = filter_choose_unchecked(&cur, &prev, 1);
        } else {
            row_filter = Row_Filter(filter.0);
        }
        filter_row_unchecked(
            &mut filtered[dest_off..dest_off + row_stride + 1],
            &cur,
            &prev,
            1,
            row_filter,
        );
        dest_off += row_stride + 1;
        std::mem::swap(&mut prev, &mut cur);
        std::mem::swap(&mut cur, &mut other);
        y += 1;
    }
    return Ok(());
}

/// Filters packed byte-aligned scanlines into `filtered`, prefixing each row with its filter byte.
pub fn filter_scanlines(
    filtered: &mut [u8],
    scanlines: &[u8],
    width: i32,
    height: i32,
    bytes_per_pixel: i32,
    filter: Filter_Strategy,
) -> Result<(), Error> {
    if width <= 0 || height <= 0 || bytes_per_pixel <= 0 {
        return Err(Error::Invalid_Input_Image);
    }
    if !filter.is_valid() {
        return Err(Error::Unsupported_Option);
    }
    let row_stride_u64: u64 = (width as u64) * (bytes_per_pixel as u64);
    if row_stride_u64 > usize::MAX as u64
        || row_stride_u64 * (height as u64) != scanlines.len() as u64
    {
        return Err(Error::Invalid_Input_Image);
    }
    let row_stride = row_stride_u64 as usize;
    if (row_stride_u64 + 1) * (height as u64) != filtered.len() as u64 {
        return Err(Error::Invalid_Output);
    }
    let mut prev = vec![0u8; row_stride];
    let mut dest_off = 0usize;
    let mut y = 0usize;
    while y < height as usize {
        let current = &scanlines[y * row_stride..y * row_stride + row_stride];
        let row_filter: Row_Filter;
        if filter.is_adaptive() {
            row_filter = filter_choose_unchecked(current, &prev, bytes_per_pixel as usize);
        } else {
            row_filter = Row_Filter(filter.0);
        }
        filter_row_unchecked(
            &mut filtered[dest_off..dest_off + row_stride + 1],
            current,
            &prev,
            bytes_per_pixel as usize,
            row_filter,
        );
        dest_off += row_stride + 1;
        prev.copy_from_slice(current);
        y += 1;
    }
    return Ok(());
}

/// Applies a single PNG `Row_Filter` to `current` against `prev`.
pub fn filter_row(
    dest: &mut [u8],
    current: &[u8],
    prev: &[u8],
    bytes_per_pixel: i32,
    filter: Row_Filter,
) -> bool {
    if bytes_per_pixel <= 0
        || bytes_per_pixel as usize > current.len()
        || prev.len() < current.len()
        || dest.len() < current.len() + 1
        || !filter.is_valid()
    {
        return false;
    }
    filter_row_unchecked(dest, current, prev, bytes_per_pixel as usize, filter);
    return true;
}

/// Chooses the `Row_Filter` with the smallest sum of signed byte magnitudes.
pub fn filter_choose(current: &[u8], prev: &[u8], bytes_per_pixel: i32) -> Row_Filter {
    if bytes_per_pixel <= 0
        || bytes_per_pixel as usize > current.len()
        || prev.len() < current.len()
    {
        return Row_Filter::None;
    }
    return filter_choose_unchecked(current, prev, bytes_per_pixel as usize);
}

/// Computes the sum of signed byte magnitudes for every `Row_Filter`.
pub fn filter_row_costs(current: &[u8], prev: &[u8], bytes_per_pixel: i32) -> Option<[u32; 5]> {
    if bytes_per_pixel <= 0
        || bytes_per_pixel as usize > current.len()
        || prev.len() < current.len()
    {
        return None;
    }
    return Some(filter_row_costs_unchecked(
        current,
        prev,
        bytes_per_pixel as usize,
    ));
}

/// Returns the total on-wire byte length of a PNG chunk.
pub fn chunk_encoded_size(payload_len: usize) -> usize {
    return 8 + payload_len + 4;
}

/// Writes a chunk's length, type, and CRC-32 around payload bytes already in `buf`.
pub fn finish_chunk(
    buf: &mut [u8],
    offset: usize,
    length: usize,
    chunk_type: PNG_Chunk_Type,
) -> bool {
    if length > 0x7fff_ffff || offset as u64 + chunk_encoded_size(length) as u64 > buf.len() as u64
    {
        return false;
    }
    finish_chunk_unchecked(buf, offset, length, chunk_type);
    return true;
}

/// Copies `data` into `buf` at `offset` and writes the chunk header and CRC.
pub fn write_chunk(
    buf: &mut [u8],
    offset: usize,
    chunk_type: PNG_Chunk_Type,
    data: &[u8],
) -> usize {
    let length = data.len();
    if length > 0x7fff_ffff || offset as u64 + chunk_encoded_size(length) as u64 > buf.len() as u64
    {
        return offset;
    }
    if length > 0 {
        buf[offset + 8..offset + 8 + length].copy_from_slice(data);
    }
    finish_chunk_unchecked(buf, offset, length, chunk_type);
    return offset + chunk_encoded_size(length);
}

/// Assembles a complete PNG byte stream from a header, compressed `IDAT` payload, and chunk slices.
pub fn assemble(
    output: &mut Vec<u8>,
    header: PNG_IHDR,
    idat: &[u8],
    pre_idat: &[PNG_Chunk],
    post_idat: &[PNG_Chunk],
) -> Result<(), Error> {
    let validate = validate_ihdr(header);
    if validate != Error::None {
        return Err(validate);
    }
    if idat.len() as u64 > max_chunk_payload(PNG_Chunk_Type::IDAT) {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let mut set = save_chunk_set_new();
    let mut total_size: u64 = 8
        + chunk_encoded_size(PNG_IHDR_SIZE) as u64
        + chunk_encoded_size(idat.len()) as u64
        + chunk_encoded_size(0) as u64;
    let mut i = 0usize;
    while i < pre_idat.len() {
        match add_save_chunk(&mut set, &pre_idat[i]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        total_size += chunk_encoded_size(pre_idat[i].data.len()) as u64;
        i += 1;
    }
    i = 0;
    while i < post_idat.len() {
        match add_save_chunk(&mut set, &post_idat[i]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if save_chunk_bucket(post_idat[i].header.r#type) != 3 {
            return Err(Error::Incompatible_Options);
        }
        total_size += chunk_encoded_size(post_idat[i].data.len()) as u64;
        i += 1;
    }
    if has_duplicate_palette_names(pre_idat) {
        return Err(Error::Incompatible_Options);
    }
    let paletted = header.color_type.contains(PNG_Color_Type::Paletted);
    let mut channels: i32 = if header.color_type.contains(PNG_Color_Type::Color) && !paletted {
        3
    } else {
        1
    };
    if header.color_type.contains(PNG_Color_Type::Alpha) {
        channels += 1;
    }
    match validate_save_chunks(&set, channels, header.bit_depth as i32, paletted) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match check_saved_animation(&set, pre_idat, post_idat, header.width, header.height) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if total_size > usize::MAX as u64 {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    output.clear();
    output.resize(total_size as usize, 0);
    output[..8].copy_from_slice(&PNG_SIGNATURE_BYTES);
    let mut offset = 8usize;
    let header_bytes = ihdr_to_bytes(header);
    offset = write_chunk(output, offset, PNG_Chunk_Type::IHDR, &header_bytes);
    let mut bucket = 0usize;
    while bucket < 4 {
        offset = write_save_chunk_bucket(output, offset, pre_idat, bucket);
        bucket += 1;
    }
    offset = write_chunk(output, offset, PNG_Chunk_Type::IDAT, idat);
    let mut j = 0usize;
    while j < post_idat.len() {
        offset = write_chunk(
            output,
            offset,
            post_idat[j].header.r#type,
            &post_idat[j].data,
        );
        j += 1;
    }
    let _ = write_chunk(output, offset, PNG_Chunk_Type::IEND, &[]);
    return Ok(());
}

fn save_chunk_bucket(chunk_type: PNG_Chunk_Type) -> usize {
    if chunk_type == PNG_Chunk_Type::PLTE {
        return 1;
    }
    if chunk_type == PNG_Chunk_Type::cHRM
        || chunk_type == PNG_Chunk_Type::cICP
        || chunk_type == PNG_Chunk_Type::gAMA
        || chunk_type == PNG_Chunk_Type::iCCP
        || chunk_type == PNG_Chunk_Type::mDCV
        || chunk_type == PNG_Chunk_Type::cLLI
        || chunk_type == PNG_Chunk_Type::sBIT
        || chunk_type == PNG_Chunk_Type::sRGB
    {
        return 0;
    }
    if chunk_type == PNG_Chunk_Type::bKGD
        || chunk_type == PNG_Chunk_Type::hIST
        || chunk_type == PNG_Chunk_Type::tRNS
        || chunk_type == PNG_Chunk_Type::pHYs
        || chunk_type == PNG_Chunk_Type::sPLT
        || chunk_type == PNG_Chunk_Type::acTL
        || chunk_type == PNG_Chunk_Type::eXIf
    {
        return 2;
    }
    return 3;
}

fn write_save_chunk_bucket(
    buf: &mut [u8],
    mut offset: usize,
    chunks: &[PNG_Chunk],
    bucket: usize,
) -> usize {
    let mut i = 0usize;
    while i < chunks.len() {
        if save_chunk_bucket(chunks[i].header.r#type) == bucket {
            offset = write_chunk(buf, offset, chunks[i].header.r#type, &chunks[i].data);
        }
        i += 1;
    }
    return offset;
}

fn is_valid_save_depth(channels: i32, img_depth: i32, out_depth: i32, paletted: bool) -> bool {
    if paletted {
        if channels != 1 || img_depth != 8 {
            return false;
        }
        return out_depth == 1 || out_depth == 2 || out_depth == 4 || out_depth == 8;
    }
    if channels == 1 && img_depth == 8 {
        return out_depth == 1 || out_depth == 2 || out_depth == 4 || out_depth == 8;
    }
    return out_depth == img_depth;
}

struct Save_Chunk_Set {
    seen: Seen_Chunks,
    data: Vec<Option<Vec<u8>>>,
    icc_space: [u8; 4],
}

fn save_chunk_set_new() -> Save_Chunk_Set {
    let mut data: Vec<Option<Vec<u8>>> = Vec::with_capacity(20);
    let mut i = 0usize;
    while i < 20 {
        data.push(None);
        i += 1;
    }
    return Save_Chunk_Set {
        seen: Seen_Chunks::EMPTY,
        data,
        icc_space: [0u8; 4],
    };
}

struct Save_Plan {
    bit_depth: u8,
    paletted: bool,
    pre_idat_size: u64,
    post_idat_size: u64,
}

fn validate_save_plan(img: &Image, save_options: Save_Options<'_>) -> Result<Save_Plan, Error> {
    let mut set = save_chunk_set_new();
    let mut plan = Save_Plan {
        bit_depth: 0,
        paletted: false,
        pre_idat_size: 0,
        post_idat_size: 0,
    };
    let mut i = 0usize;
    while i < save_options.chunks.len() {
        match add_save_chunk(&mut set, &save_options.chunks[i]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let encoded = chunk_encoded_size(save_options.chunks[i].data.len()) as u64;
        if save_chunk_bucket(save_options.chunks[i].header.r#type) == 3 {
            plan.post_idat_size += encoded;
        } else {
            plan.pre_idat_size += encoded;
        }
        i += 1;
    }
    if has_duplicate_palette_names(save_options.chunks) {
        return Err(Error::Incompatible_Options);
    }
    let paletted = set.seen.contains(Seen_Chunk::PLTE) && img.channels == 1;
    let out_depth = if save_options.bit_depth != 0 {
        save_options.bit_depth as i32
    } else {
        img.depth
    };
    if !is_valid_save_depth(img.channels, img.depth, out_depth, paletted) {
        return Err(Error::Incompatible_Options);
    }
    match validate_save_chunks(&set, img.channels, out_depth, paletted) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match check_saved_animation(
        &set,
        &[],
        save_options.chunks,
        img.width as u32,
        img.height as u32,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if paletted {
        let plte_entries: usize = match &set.data[Seen_Chunk::PLTE as usize] {
            Some(v) => v.len() / 3,
            None => 0,
        };
        let hist: &[u8] = match &set.data[Seen_Chunk::hIST as usize] {
            Some(v) => v,
            None => &[],
        };
        let mut px = 0usize;
        while px < img.pixels.len() {
            let index = img.pixels[px] as usize;
            if index >= plte_entries {
                return Err(Error::Incompatible_Options);
            }
            if !hist.is_empty() && (hist[2 * index] | hist[2 * index + 1]) == 0 {
                return Err(Error::Incompatible_Options);
            }
            px += 1;
        }
    }
    plan.bit_depth = out_depth as u8;
    plan.paletted = paletted;
    return Ok(plan);
}

fn add_save_chunk(set: &mut Save_Chunk_Set, chunk: &PNG_Chunk) -> Result<(), Error> {
    let chunk_type = chunk.header.r#type;
    if !is_writable_chunk_type(chunk_type) {
        return Err(Error::Incompatible_Options);
    }
    if chunk.data.len() as u64 > max_chunk_payload(chunk_type) {
        return Err(Error::Invalid_Chunk_Length);
    }
    if !is_valid_chunk_data(chunk) {
        return Err(Error::Incompatible_Options);
    }
    if chunk_type == PNG_Chunk_Type::iCCP {
        let space = match read_icc_space(chunk) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        set.icc_space = space;
    }
    let mut tracked = chunk_slot(chunk_type);
    if chunk_type == PNG_Chunk_Type::PLTE {
        tracked = Some(Seen_Chunk::PLTE);
    }
    let slot = match tracked {
        Some(v) => v,
        None => return Ok(()),
    };
    if set.seen.contains(slot) && !chunk_rule(slot).repeatable {
        return Err(Error::Incompatible_Options);
    }
    set.seen.insert(slot);
    set.data[slot as usize] = Some(chunk.data.clone());
    return Ok(());
}

fn validate_save_chunks(
    set: &Save_Chunk_Set,
    channels: i32,
    depth: i32,
    paletted: bool,
) -> Result<(), Error> {
    let plte_entries: usize = match &set.data[Seen_Chunk::PLTE as usize] {
        Some(v) => v.len() / 3,
        None => 0,
    };
    if set.seen.contains(Seen_Chunk::PLTE) && !paletted && channels < 3 {
        return Err(Error::Incompatible_Options);
    }
    if paletted
        && (!set.seen.contains(Seen_Chunk::PLTE) || plte_entries > (1usize << (depth as u32)))
    {
        return Err(Error::Incompatible_Options);
    }
    let check_slots = [
        Seen_Chunk::tRNS,
        Seen_Chunk::bKGD,
        Seen_Chunk::sBIT,
        Seen_Chunk::hIST,
    ];
    let mut i = 0usize;
    while i < check_slots.len() {
        let slot = check_slots[i];
        if set.seen.contains(slot) {
            if let Some(data) = &set.data[slot as usize] {
                let err = check_against_header(slot, data, channels, depth, paletted, plte_entries);
                if err != Error::None {
                    return Err(Error::Incompatible_Options);
                }
            }
        }
        i += 1;
    }
    let sample_slots = [Seen_Chunk::tRNS, Seen_Chunk::bKGD];
    i = 0;
    while i < sample_slots.len() {
        let slot = sample_slots[i];
        if set.seen.contains(slot) && !paletted {
            if let Some(data) = &set.data[slot as usize] {
                if !is_valid_save_sample(data, channels, depth) {
                    return Err(Error::Incompatible_Options);
                }
            }
        }
        i += 1;
    }
    let expected_space: &[u8; 4] = if paletted || channels >= 3 {
        b"RGB "
    } else {
        b"GRAY"
    };
    if set.seen.contains(Seen_Chunk::iCCP) && set.icc_space != *expected_space {
        return Err(Error::Incompatible_Options);
    }
    if has_conflicting_chunks(set.seen) {
        return Err(Error::Incompatible_Options);
    }
    return Ok(());
}

fn is_valid_save_sample(sample: &[u8], channels: i32, depth: i32) -> bool {
    if channels <= 2 {
        if sample.len() != 2 {
            return false;
        }
        let value = read_u16be(sample, 0) as u64;
        return value < (1u64 << (depth as u32));
    }
    if sample.len() != 6 {
        return false;
    }
    if depth == 8 {
        let mut i = 0usize;
        while i < 3 {
            if read_u16be(sample, 2 * i) > 255 {
                return false;
            }
            i += 1;
        }
    }
    return true;
}

fn pack_sub8_row(dest: &mut [u8], src: &[u8], bit_depth: i32, shift: u32) {
    let pixels_per_byte = (8 / bit_depth) as usize;
    let full_bytes = src.len() / pixels_per_byte;
    let mut s = 0usize;
    if bit_depth == 4 {
        let mut b = 0usize;
        while b < full_bytes {
            dest[b] = ((src[s] >> shift) << 4) | (src[s + 1] >> shift);
            s += 2;
            b += 1;
        }
        if s < src.len() {
            dest[full_bytes] = (src[s] >> shift) << 4;
        }
    } else if bit_depth == 2 {
        let mut b = 0usize;
        while b < full_bytes {
            dest[b] = ((src[s] >> shift) << 6)
                | ((src[s + 1] >> shift) << 4)
                | ((src[s + 2] >> shift) << 2)
                | (src[s + 3] >> shift);
            s += 4;
            b += 1;
        }
        if s < src.len() {
            let mut acc: u8 = 0;
            let mut k = 0u32;
            while s < src.len() {
                acc |= (src[s] >> shift) << (6 - 2 * k);
                s += 1;
                k += 1;
            }
            dest[full_bytes] = acc;
        }
    } else if bit_depth == 1 {
        let mut b = 0usize;
        while b < full_bytes {
            dest[b] = ((src[s] >> shift) << 7)
                | ((src[s + 1] >> shift) << 6)
                | ((src[s + 2] >> shift) << 5)
                | ((src[s + 3] >> shift) << 4)
                | ((src[s + 4] >> shift) << 3)
                | ((src[s + 5] >> shift) << 2)
                | ((src[s + 6] >> shift) << 1)
                | (src[s + 7] >> shift);
            s += 8;
            b += 1;
        }
        if s < src.len() {
            let mut acc: u8 = 0;
            let mut k = 0u32;
            while s < src.len() {
                acc |= (src[s] >> shift) << (7 - k);
                s += 1;
                k += 1;
            }
            dest[full_bytes] = acc;
        }
    }
    return;
}

fn filter_image_adam7(
    filtered: &mut [u8],
    img: &Image,
    filter: Filter_Strategy,
    out_depth: i32,
    paletted: bool,
) -> Result<(), Error> {
    let src_bpp = img.channels * (img.depth / 8);
    let mut filter_bpp = (img.channels * out_depth) / 8;
    if filter_bpp < 1 {
        filter_bpp = 1;
    }
    let max_row_stride = ((img.width * img.channels * out_depth + 7) >> 3) as usize;
    let gather_size = if out_depth < 8 { img.width as usize } else { 0 };
    let scratch = vec![0u8; 3 * max_row_stride + gather_size];
    let _ = scratch.len();
    let shift: u32 = if paletted { 0 } else { (8 - out_depth) as u32 };
    let mut dest_off = 0usize;
    let width = img.width as usize;
    let height = img.height as usize;
    let mut pass = 0usize;
    while pass < 7 {
        let pass_w =
            (width + ADAM7_X_SPACING[pass] - 1 - ADAM7_X_ORIG[pass]) / ADAM7_X_SPACING[pass];
        let pass_h =
            (height + ADAM7_Y_SPACING[pass] - 1 - ADAM7_Y_ORIG[pass]) / ADAM7_Y_SPACING[pass];
        if pass_w == 0 || pass_h == 0 {
            pass += 1;
            continue;
        }
        let pass_stride = (pass_w * (img.channels as usize) * (out_depth as usize) + 7) >> 3;
        let mut prev = vec![0u8; pass_stride];
        let mut cur = vec![0u8; pass_stride];
        let mut other = vec![0u8; pass_stride];
        let mut gather = vec![0u8; gather_size];
        let x_orig = ADAM7_X_ORIG[pass];
        let y_orig = ADAM7_Y_ORIG[pass];
        let x_spacing = ADAM7_X_SPACING[pass];
        let y_spacing = ADAM7_Y_SPACING[pass];
        let mut py = 0usize;
        while py < pass_h {
            let sy = py * y_spacing + y_orig;
            let src_row_off = sy * width * (src_bpp as usize);
            let src_row = &img.pixels[src_row_off..];
            if out_depth < 8 {
                let mut px = 0usize;
                while px < pass_w {
                    gather[px] = src_row[px * x_spacing + x_orig];
                    px += 1;
                }
                pack_sub8_row(&mut cur, &gather[..pass_w], out_depth, shift);
            } else if out_depth == 8 {
                let mut px = 0usize;
                while px < pass_w {
                    let sx = (px * x_spacing + x_orig) * (src_bpp as usize);
                    cur[px * src_bpp as usize..px * src_bpp as usize + src_bpp as usize]
                        .copy_from_slice(&src_row[sx..sx + src_bpp as usize]);
                    px += 1;
                }
            } else {
                let mut px = 0usize;
                while px < pass_w {
                    let sx = (px * x_spacing + x_orig) * (src_bpp as usize);
                    let dst_off = px * src_bpp as usize;
                    swap_16bit_to_be(
                        &mut cur[dst_off..dst_off + src_bpp as usize],
                        &src_row[sx..sx + src_bpp as usize],
                    );
                    px += 1;
                }
            }
            let row_filter: Row_Filter;
            if filter.is_adaptive() {
                row_filter = filter_choose_unchecked(&cur, &prev, filter_bpp as usize);
            } else {
                row_filter = Row_Filter(filter.0);
            }
            filter_row_unchecked(
                &mut filtered[dest_off..dest_off + pass_stride + 1],
                &cur,
                &prev,
                filter_bpp as usize,
                row_filter,
            );
            dest_off += pass_stride + 1;
            std::mem::swap(&mut prev, &mut cur);
            std::mem::swap(&mut cur, &mut other);
            py += 1;
        }
        pass += 1;
    }
    return Ok(());
}

fn validate_save_image(img: Option<&Image>) -> Error {
    let img = match img {
        Some(v) => v,
        None => return Error::Invalid_Input_Image,
    };
    let max_side = 0x7fff_ffff;
    if img.width <= 0
        || img.height <= 0
        || img.width > max_side
        || img.height > max_side
        || image::dimensions_too_large(img.width, img.height)
    {
        return Error::Invalid_Image_Dimensions;
    }
    if img.channels < 1 || img.channels > 4 {
        return Error::Invalid_Number_Of_Channels;
    }
    if img.depth != 8 && img.depth != 16 {
        return Error::Invalid_Image_Depth;
    }
    let bytes_per_pixel = img.channels * (img.depth / 8);
    if (img.width as u64) * (bytes_per_pixel as u64) * (img.height as u64)
        != img.pixels.len() as u64
    {
        return Error::Invalid_Input_Image;
    }
    return Error::None;
}

fn finish_chunk_unchecked(
    buf: &mut [u8],
    offset: usize,
    length: usize,
    chunk_type: PNG_Chunk_Type,
) {
    let header_bytes = [
        ((length >> 24) & 0xff) as u8,
        ((length >> 16) & 0xff) as u8,
        ((length >> 8) & 0xff) as u8,
        (length & 0xff) as u8,
        chunk_type.bytes()[0],
        chunk_type.bytes()[1],
        chunk_type.bytes()[2],
        chunk_type.bytes()[3],
    ];
    buf[offset..offset + 8].copy_from_slice(&header_bytes);
    let type_bytes = chunk_type.bytes();
    let mut crc = crate::checksum::crc32(&type_bytes, 0);
    crc = crate::checksum::crc32(&buf[offset + 8..offset + 8 + length], crc);
    let crc_bytes = [
        ((crc >> 24) & 0xff) as u8,
        ((crc >> 16) & 0xff) as u8,
        ((crc >> 8) & 0xff) as u8,
        (crc & 0xff) as u8,
    ];
    buf[offset + 8 + length..offset + 12 + length].copy_from_slice(&crc_bytes);
    return;
}

fn filter_row_costs_unchecked(current: &[u8], prev: &[u8], bytes_per_pixel: usize) -> [u32; 5] {
    let mut costs = [0u32; 5];
    let mut i = 0usize;
    while i < current.len() {
        let left = if i >= bytes_per_pixel {
            current[i - bytes_per_pixel]
        } else {
            0
        };
        let up = prev[i];
        let up_left = if i >= bytes_per_pixel {
            prev[i - bytes_per_pixel]
        } else {
            0
        };
        filter_cost_add(&mut costs, current[i], left, up, up_left);
        i += 1;
    }
    return costs;
}

fn filter_choose_unchecked(current: &[u8], prev: &[u8], bytes_per_pixel: usize) -> Row_Filter {
    let costs = filter_row_costs_unchecked(current, prev, bytes_per_pixel);
    let mut best = Row_Filter::None;
    let mut filter: u8 = 1;
    while filter <= 4 {
        if costs[filter as usize] < costs[best.0 as usize] {
            best = Row_Filter(filter);
        }
        filter += 1;
    }
    return best;
}

fn filter_cost_add(costs: &mut [u32; 5], x: u8, left: u8, up: u8, up_left: u8) {
    costs[Row_Filter::None.0 as usize] += filter_magnitude(x);
    costs[Row_Filter::Sub.0 as usize] += filter_magnitude(x.wrapping_sub(left));
    costs[Row_Filter::Up.0 as usize] += filter_magnitude(x.wrapping_sub(up));
    let avg = ((left as u16 + up as u16) >> 1) as u8;
    costs[Row_Filter::Average.0 as usize] += filter_magnitude(x.wrapping_sub(avg));
    costs[Row_Filter::Paeth.0 as usize] +=
        filter_magnitude(x.wrapping_sub(filter_paeth_encode(left, up, up_left)));
    return;
}

fn filter_paeth_encode(left: u8, up: u8, up_left: u8) -> u8 {
    let aa: i16 = left as i16;
    let bb: i16 = up as i16;
    let cc: i16 = up_left as i16;
    let p = aa + bb - cc;
    let pa = (p - aa).abs();
    let pb = (p - bb).abs();
    let pc = (p - cc).abs();
    if pa <= pb && pa <= pc {
        return left;
    }
    if pb <= pc {
        return up;
    }
    return up_left;
}

fn filter_magnitude(v: u8) -> u32 {
    let neg = 0u8.wrapping_sub(v);
    if v < neg {
        return v as u32;
    }
    return neg as u32;
}

fn filter_row_unchecked(
    dest: &mut [u8],
    current: &[u8],
    prev: &[u8],
    bytes_per_pixel: usize,
    filter: Row_Filter,
) {
    dest[0] = filter.0;
    let mut i = 0usize;
    while i < current.len() {
        let left = if i >= bytes_per_pixel {
            current[i - bytes_per_pixel]
        } else {
            0
        };
        let up_left = if i >= bytes_per_pixel {
            prev[i - bytes_per_pixel]
        } else {
            0
        };
        let pred: u8;
        if filter == Row_Filter::None {
            pred = 0;
        } else if filter == Row_Filter::Sub {
            pred = left;
        } else if filter == Row_Filter::Up {
            pred = prev[i];
        } else if filter == Row_Filter::Average {
            pred = (((left as u16) + (prev[i] as u16)) >> 1) as u8;
        } else {
            pred = filter_paeth_encode(left, prev[i], up_left);
        }
        dest[i + 1] = current[i].wrapping_sub(pred);
        i += 1;
    }
    return;
}

fn check_saved_animation(
    set: &Save_Chunk_Set,
    pre_idat: &[PNG_Chunk],
    post_idat: &[PNG_Chunk],
    width: u32,
    height: u32,
) -> Result<(), Error> {
    let mut anim = Animation::default();
    if set.seen.contains(Seen_Chunk::acTL) {
        if let Some(data) = &set.data[Seen_Chunk::acTL as usize] {
            anim.frames = actl_frames(data);
        }
    }
    let mut i = 0usize;
    while i < pre_idat.len() {
        if pre_idat[i].header.r#type != PNG_Chunk_Type::acTL {
            let err = check_animation_chunk(&mut anim, &pre_idat[i], width, height, false);
            if err != Error::None {
                return Err(Error::Incompatible_Options);
            }
        }
        i += 1;
    }
    i = 0;
    while i < post_idat.len() {
        if post_idat[i].header.r#type != PNG_Chunk_Type::acTL {
            let err = check_animation_chunk(&mut anim, &post_idat[i], width, height, true);
            if err != Error::None {
                return Err(Error::Incompatible_Options);
            }
        }
        i += 1;
    }
    if check_animation_end(anim) != Error::None {
        return Err(Error::Incompatible_Options);
    }
    return Ok(());
}
