//! JPEG encoding: baseline, extended, progressive, lossless, arithmetic and optimized Huffman output.
//! SIMD and preallocated raw-output fast paths are replaced by safe scalar output into an owned byte vector.

use std::vec::Vec;

use crate::image::{
    self, Image, JPEG_Color_Space, JPEG_Entropy_Coding, JPEG_Lossless_Predictor, JPEG_Marker,
    JPEG_Profile, JPEG_Segment, JPEG_Subsampling, Options,
};
use crate::jpeg_common::*;

/// Encodes an image as JPEG into a byte vector.
pub fn save_to_buffer(
    output: &mut Vec<u8>,
    img: Option<&Image>,
    options: Options,
    quality: i32,
    subsampling: JPEG_Subsampling,
    profile: JPEG_Profile,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let result = save_to_buffer_inner(
        output,
        img,
        options,
        quality,
        subsampling,
        profile,
        save_options,
    );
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
    quality: i32,
    subsampling: JPEG_Subsampling,
    profile: JPEG_Profile,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let image_ref = match img {
        Some(v) => v,
        None => return Err(Error::Invalid_Input_Image),
    };
    let img = image_ref;
    if img.width <= 0
        || img.height <= 0
        || img.width > SAVE_MAX_DIMENSION
        || img.height > SAVE_MAX_DIMENSION
        || image::dimensions_too_large(img.width, img.height)
    {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if img.channels < 1 || img.channels > 4 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if quality < 1 || quality > 100 || subsampling.value() > JPEG_Subsampling::S420.value() {
        return Err(Error::Unsupported_Option);
    }
    if profile.value() > JPEG_Profile::Lossless.value()
        || save_options.entropy_coding.value() > JPEG_Entropy_Coding::Arithmetic.value()
        || save_options.lossless_predictor.value() > JPEG_Lossless_Predictor::Best.value()
    {
        return Err(Error::Unsupported_Option);
    }
    if save_options.entropy_coding == JPEG_Entropy_Coding::Arithmetic
        && profile == JPEG_Profile::Baseline
    {
        return Err(Error::Unsupported_Option);
    }
    match validate_extra_segments(save_options.extra_segments) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let lossless = profile == JPEG_Profile::Lossless;
    if img.depth != 8 && !(img.depth == 16 && profile != JPEG_Profile::Baseline) {
        return Err(Error::Invalid_Image_Depth);
    }
    if (img.width as i64) * (img.height as i64) * (img.channels as i64) * ((img.depth / 8) as i64)
        != img.pixels.len() as i64
    {
        return Err(Error::Invalid_Input_Image);
    }
    let space: JPEG_Color_Space;
    match save_options.color_space {
        Some(v) => space = v,
        None => {
            if lossless {
                space = if img.channels <= 2 {
                    JPEG_Color_Space::Gray
                } else {
                    JPEG_Color_Space::RGB
                };
            } else {
                space = if img.channels <= 2 {
                    JPEG_Color_Space::Gray
                } else {
                    JPEG_Color_Space::YCbCr
                };
            }
        }
    }
    if space.value() > JPEG_Color_Space::YCCK.value() {
        return Err(Error::Invalid_Color_Space);
    }
    if space == JPEG_Color_Space::Gray {
    } else if space == JPEG_Color_Space::Gray_Alpha {
        if img.channels != 2 && img.channels != 4 {
            return Err(Error::Invalid_Color_Space);
        }
    } else if space == JPEG_Color_Space::YCbCr || space == JPEG_Color_Space::RGB {
        if img.channels < 3 {
            return Err(Error::Invalid_Color_Space);
        }
    } else if space == JPEG_Color_Space::CMYK || space == JPEG_Color_Space::YCCK {
        if img.channels != 4 {
            return Err(Error::Invalid_Color_Space);
        }
    }
    if lossless {
        if space == JPEG_Color_Space::YCbCr || space == JPEG_Color_Space::YCCK {
            return Err(Error::Unsupported_Option);
        }
        if space == JPEG_Color_Space::Gray {
            if img.channels > 2 {
                return Err(Error::Unsupported_Option);
            }
        } else if space == JPEG_Color_Space::Gray_Alpha {
            if img.channels != 2 {
                return Err(Error::Unsupported_Option);
            }
        }
    }
    let mut e = Encoder::default();
    e.lossless = lossless;
    e.precision = if lossless {
        img.depth
    } else if img.depth == 16 {
        12
    } else {
        8
    };
    e.progressive = profile == JPEG_Profile::Progressive;
    e.arithmetic = save_options.entropy_coding == JPEG_Entropy_Coding::Arithmetic;
    e.store = e.progressive
        || save_options.entropy_coding == JPEG_Entropy_Coding::Huffman_Optimized
        || e.precision == 12
        || e.arithmetic;
    e.color_space = space;
    e.width = img.width;
    e.height = img.height;
    e.restart_rows = save_options.restart_interval_rows as i32;
    save_setup_components(&mut e, img, subsampling);
    save_setup_quantization(&mut e, quality);
    e.output.clear();
    e.pos = 0;
    save_marker(&mut e, JPEG_Marker::SOI);
    save_metadata(&mut e);
    match save_extra_segments(&mut e, save_options.extra_segments) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if lossless {
        save_frame(&mut e, profile);
        save_lossless(&mut e, img, save_options.lossless_predictor);
        match save_finish(&mut e) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        *output = e.output;
        return Ok(());
    }
    save_quantization_tables(&mut e);
    save_frame(&mut e, profile);
    if !e.store {
        let full_scan = Scan {
            count: e.component_count,
            components: [0, 1, 2, 3],
            ss: 0,
            se: (COEFFICIENT_COUNT as i32) - 1,
            ah: 0,
            al: 0,
        };
        save_restart_interval(&mut e, full_scan);
        save_standard_tables(&mut e);
        save_scan_header(&mut e, full_scan);
        save_transform(&mut e, img);
        if e.failed {
            return Err(Error::Unable_To_Allocate_Or_Resize);
        }
        save_flush_bits(&mut e);
    } else {
        save_transform(&mut e, img);
        if e.failed {
            return Err(Error::Unable_To_Allocate_Or_Resize);
        }
        save_write_stored_scans(&mut e);
    }
    match save_finish(&mut e) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    *output = e.output;
    return Ok(());
}

/// Encodes decoded DCT coefficients into a JPEG byte vector.
pub fn save_coefficients_to_buffer(
    output: &mut Vec<u8>,
    dct: Option<&DCT_Image>,
    profile: JPEG_Profile,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let dct_ref = match dct {
        Some(v) => v,
        None => return Err(Error::Invalid_Input_Image),
    };
    let dct = dct_ref;
    if dct.width <= 0
        || dct.height <= 0
        || dct.width > SAVE_MAX_DIMENSION
        || dct.height > SAVE_MAX_DIMENSION
        || image::dimensions_too_large(dct.width, dct.height)
    {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if dct.component_count < 1 || dct.component_count > MAX_COMPONENTS as i32 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if dct.hmax < 1
        || dct.hmax > 4
        || dct.vmax < 1
        || dct.vmax > 4
        || dct.mcux <= 0
        || dct.mcuy <= 0
    {
        return Err(Error::Invalid_Input_Image);
    }
    if profile == JPEG_Profile::Lossless
        || profile.value() > JPEG_Profile::Lossless.value()
        || save_options.entropy_coding.value() > JPEG_Entropy_Coding::Arithmetic.value()
    {
        return Err(Error::Unsupported_Option);
    }
    if save_options.entropy_coding == JPEG_Entropy_Coding::Arithmetic
        && profile == JPEG_Profile::Baseline
    {
        return Err(Error::Unsupported_Option);
    }
    if dct.precision != 8 && !(dct.precision == 12 && profile != JPEG_Profile::Baseline) {
        return Err(Error::Invalid_Image_Depth);
    }
    match validate_extra_segments(save_options.extra_segments) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut i = 0usize;
    while i < dct.component_count as usize {
        let src = &dct.components[i];
        if src.h < 1 || src.h > dct.hmax || src.v < 1 || src.v > dct.vmax {
            return Err(Error::Invalid_Input_Image);
        }
        if src.stride <= 0
            || src.rows <= 0
            || src.blocks_w <= 0
            || src.blocks_h <= 0
            || src.blocks_w > src.stride
            || src.blocks_h > src.rows
        {
            return Err(Error::Invalid_Input_Image);
        }
        if (src.stride as i64) * (src.rows as i64) * COEFFICIENT_COUNT as i64
            > src.coefficients.len() as i64
        {
            return Err(Error::Invalid_Input_Image);
        }
        let mut qi = 0usize;
        while qi < COEFFICIENT_COUNT {
            let q = src.quant[qi];
            if q == 0 {
                return Err(Error::Invalid_Input_Image);
            }
            if profile == JPEG_Profile::Baseline && q > 255 {
                return Err(Error::Unsupported_Option);
            }
            qi += 1;
        }
        i += 1;
    }
    let mut e = Encoder::default();
    e.precision = dct.precision;
    e.progressive = profile == JPEG_Profile::Progressive;
    e.arithmetic = save_options.entropy_coding == JPEG_Entropy_Coding::Arithmetic;
    e.store = true;
    e.color_space = dct.color_space;
    e.width = dct.width;
    e.height = dct.height;
    e.component_count = dct.component_count;
    e.hmax = dct.hmax;
    e.vmax = dct.vmax;
    e.mcux = dct.mcux;
    e.mcuy = dct.mcuy;
    e.restart_rows = save_options.restart_interval_rows as i32;
    e.table_count = 0;
    let mut ci = 0usize;
    while ci < dct.component_count as usize {
        let src = &dct.components[ci];
        let mut table_index: i32 = -1;
        let mut t = 0usize;
        while t < e.table_count as usize {
            if e.quant[t] == src.quant {
                table_index = t as i32;
                break;
            }
            t += 1;
        }
        if table_index < 0 {
            table_index = e.table_count;
            e.quant[table_index as usize] = src.quant;
            e.table_count += 1;
        }
        {
            let dst = &mut e.components[ci];
            dst.id = src.id;
            dst.h = src.h;
            dst.v = src.v;
            dst.quant_table = table_index;
            dst.table = if table_index == 0 { 0 } else { 1 };
            dst.blocks_w = src.blocks_w;
            dst.blocks_h = src.blocks_h;
            dst.stride = src.stride;
            dst.rows = src.rows;
        }
        let total = (src.stride * src.rows * COEFFICIENT_COUNT as i32) as usize;
        let mut zigzag_coefficients = vec![0i16; total];
        let blocks = (src.stride * src.rows) as usize;
        let mut b = 0usize;
        while b < blocks {
            let src_off = b * COEFFICIENT_COUNT;
            let dst_off = b * COEFFICIENT_COUNT;
            let mut k = 0usize;
            while k < COEFFICIENT_COUNT {
                zigzag_coefficients[dst_off + k] = src.coefficients[src_off + zigzag[k] as usize];
                k += 1;
            }
            b += 1;
        }
        e.components[ci].coefficients = zigzag_coefficients;
        ci += 1;
    }
    e.output.clear();
    e.pos = 0;
    save_marker(&mut e, JPEG_Marker::SOI);
    save_metadata(&mut e);
    match save_extra_segments(&mut e, save_options.extra_segments) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    save_quantization_tables(&mut e);
    save_frame(&mut e, profile);
    save_write_stored_scans(&mut e);
    match save_finish(&mut e) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    *output = e.output;
    return Ok(());
}

/// Encodes an image as JPEG and writes it to a file.
pub fn save_to_file(
    output_path: &str,
    img: Option<&Image>,
    options: Options,
    quality: i32,
    subsampling: JPEG_Subsampling,
    profile: JPEG_Profile,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    let mut out = Vec::new();
    match save_to_buffer(
        &mut out,
        img,
        options,
        quality,
        subsampling,
        profile,
        save_options,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match std::fs::write(output_path, &out) {
        Ok(()) => return Ok(()),
        Err(_) => return Err(Error::Unable_To_Write_File),
    }
}

///
pub enum Save_Input<'a> {
    /// Output works on a byte vector.
    Buffer(&'a mut Vec<u8>),
    /// Output writes to a file path.
    File(&'a str),
}

/// Saves an image to a byte vector or file.
pub fn save(
    output: Save_Input<'_>,
    img: Option<&Image>,
    options: Options,
    quality: i32,
    subsampling: JPEG_Subsampling,
    profile: JPEG_Profile,
    save_options: Save_Options<'_>,
) -> Result<(), Error> {
    match output {
        Save_Input::Buffer(buf) => {
            return save_to_buffer(
                buf,
                img,
                options,
                quality,
                subsampling,
                profile,
                save_options,
            )
        }
        Save_Input::File(path) => {
            return save_to_file(
                path,
                img,
                options,
                quality,
                subsampling,
                profile,
                save_options,
            )
        }
    }
}

fn validate_extra_segments(segments: &[JPEG_Segment]) -> Result<(), Error> {
    let mut i = 0usize;
    while i < segments.len() {
        let marker = segments[i].marker;
        let is_app = marker.value() >= JPEG_Marker::APP0.value()
            && marker.value() <= JPEG_Marker::APP15.value();
        if !is_app && marker != JPEG_Marker::COM {
            return Err(Error::Unsupported_Option);
        }
        if segments[i].payload.len() > SEGMENT_MAX_SIZE {
            return Err(Error::Invalid_Input_Image);
        }
        i += 1;
    }
    return Ok(());
}

fn save_ensure(e: &mut Encoder, _n: usize) -> bool {
    if e.output.len() < e.pos {
        e.output.resize(e.pos, 0);
    }
    return true;
}

fn save_write(e: &mut Encoder, data: &[u8]) {
    if !save_ensure(e, data.len()) {
        return;
    }
    e.output.truncate(e.pos);
    e.output.extend_from_slice(data);
    e.pos += data.len();
    return;
}

fn save_marker(e: &mut Encoder, marker: JPEG_Marker) {
    save_write(e, &[0xFF, marker.value()]);
    return;
}

fn save_u16(e: &mut Encoder, value: i32) {
    save_write(e, &[((value >> 8) & 0xFF) as u8, (value & 0xFF) as u8]);
    return;
}

fn save_extra_segments(e: &mut Encoder, segments: &[JPEG_Segment]) -> Result<(), Error> {
    let mut i = 0usize;
    while i < segments.len() {
        save_marker(e, segments[i].marker);
        save_u16(e, 2 + segments[i].payload.len() as i32);
        save_write(e, &segments[i].payload);
        i += 1;
    }
    return Ok(());
}

fn save_finish(e: &mut Encoder) -> Result<(), Error> {
    save_marker(e, JPEG_Marker::EOI);
    if e.failed {
        e.output.clear();
        return Err(Error::Unable_To_Allocate_Or_Resize);
    }
    if e.output.len() > e.pos {
        e.output.truncate(e.pos);
    }
    return Ok(());
}

fn save_metadata(e: &mut Encoder) {
    if e.color_space == JPEG_Color_Space::Gray || e.color_space == JPEG_Color_Space::YCbCr {
        save_marker(e, JPEG_Marker::APP0);
        save_u16(e, 16);
        save_write(e, &[b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0]);
    }
    if e.color_space == JPEG_Color_Space::RGB
        || e.color_space == JPEG_Color_Space::CMYK
        || e.color_space == JPEG_Color_Space::YCCK
    {
        save_marker(e, JPEG_Marker::APP14);
        save_u16(e, 14);
        let transform: u8 = if e.color_space == JPEG_Color_Space::YCCK {
            2
        } else {
            0
        };
        save_write(
            e,
            &[b'A', b'd', b'o', b'b', b'e', 0, 100, 0, 0, 0, 0, transform],
        );
    }
    return;
}

fn save_setup_components(e: &mut Encoder, img: &Image, subsampling: JPEG_Subsampling) {
    e.hmax = 1;
    e.vmax = 1;
    if e.color_space == JPEG_Color_Space::Gray {
        e.component_count = 1;
    } else if e.color_space == JPEG_Color_Space::Gray_Alpha {
        e.component_count = 2;
    } else if e.color_space == JPEG_Color_Space::YCbCr || e.color_space == JPEG_Color_Space::RGB {
        e.component_count = 3;
    } else {
        e.component_count = 4;
    }
    if e.color_space == JPEG_Color_Space::YCbCr || e.color_space == JPEG_Color_Space::YCCK {
        if subsampling == JPEG_Subsampling::S444 {
            e.hmax = 1;
            e.vmax = 1;
        } else if subsampling == JPEG_Subsampling::S422 {
            e.hmax = 2;
            e.vmax = 1;
        } else {
            e.hmax = 2;
            e.vmax = 2;
        }
    }
    e.mcux = (img.width + 8 * e.hmax - 1) / (8 * e.hmax);
    e.mcuy = (img.height + 8 * e.vmax - 1) / (8 * e.vmax);
    e.table_count = 1;
    let rgb_ids = *b"RGB";
    let mut i = 0usize;
    while i < e.component_count as usize {
        let chroma = (e.color_space == JPEG_Color_Space::YCbCr
            || e.color_space == JPEG_Color_Space::YCCK)
            && (i == 1 || i == 2);
        let id: u8;
        if e.color_space == JPEG_Color_Space::RGB {
            id = rgb_ids[i];
        } else {
            id = (i + 1) as u8;
        }
        let h = if chroma { 1 } else { e.hmax };
        let v = if chroma { 1 } else { e.vmax };
        let quant_table = if chroma { 1 } else { 0 };
        let width = (img.width * h + e.hmax - 1) / e.hmax;
        let height = (img.height * v + e.vmax - 1) / e.vmax;
        let blocks_w = (width + BLOCK_SIZE as i32 - 1) / BLOCK_SIZE as i32;
        let blocks_h = (height + BLOCK_SIZE as i32 - 1) / BLOCK_SIZE as i32;
        let stride = e.mcux * h;
        let rows = e.mcuy * v;
        let c = &mut e.components[i];
        c.id = id;
        c.h = h;
        c.v = v;
        c.quant_table = quant_table;
        c.table = quant_table;
        c.blocks_w = blocks_w;
        c.blocks_h = blocks_h;
        c.stride = stride;
        c.rows = rows;
        if chroma {
            e.table_count = 2;
        }
        i += 1;
    }
    if e.lossless {
        e.mcux = img.width;
        e.mcuy = img.height;
        let mut k = 0usize;
        while k < e.component_count as usize {
            let c = &mut e.components[k];
            c.table = k as i32;
            c.blocks_w = img.width;
            c.blocks_h = img.height;
            k += 1;
        }
    }
    return;
}

fn save_setup_quantization(e: &mut Encoder, quality: i32) {
    let mut aan = [0.0f64; BLOCK_SIZE];
    let mut k = 0usize;
    while k < BLOCK_SIZE {
        aan[k] = if k == 0 {
            1.0
        } else {
            std::f64::consts::SQRT_2 * (k as f64 * std::f64::consts::PI / 16.0).cos()
        };
        k += 1;
    }
    let scale = if quality < 50 {
        5000 / quality
    } else {
        200 - 2 * quality
    };
    let largest = if e.precision == 8 { 255 } else { 32767 };
    k = 0;
    while k < COEFFICIENT_COUNT {
        let q0 = ((QUANT_LUMA[k] as i32 * scale + 50) / 100)
            .min(largest)
            .max(1);
        let q1 = ((QUANT_CHROMA[k] as i32 * scale + 50) / 100)
            .min(largest)
            .max(1);
        e.quant[0][k] = q0 as u16;
        e.quant[1][k] = q1 as u16;
        let factor = aan[k / BLOCK_SIZE] * aan[k % BLOCK_SIZE] * 8.0;
        e.divisors[0][k] = (1.0 / (e.quant[0][k] as f64 * factor)) as f32;
        e.divisors[1][k] = (1.0 / (e.quant[1][k] as f64 * factor)) as f32;
        k += 1;
    }
    return;
}

fn save_scan_script(e: &Encoder, scans: &mut [Scan; SAVE_MAX_SCANS]) -> usize {
    let all = Scan {
        count: e.component_count,
        components: [0, 1, 2, 3],
        ss: 0,
        se: 0,
        ah: 0,
        al: 0,
    };
    let mut n = 0usize;
    scans[n] = all;
    scans[n].al = 1;
    n += 1;
    add_each_scan(e, scans, &mut n, 0, 1, 5, 0, 2);
    add_each_scan(e, scans, &mut n, 1, 1, 63, 0, 1);
    add_each_scan(e, scans, &mut n, 0, 6, 63, 0, 2);
    add_each_scan(e, scans, &mut n, 0, 1, 63, 2, 1);
    scans[n] = all;
    scans[n].ah = 1;
    n += 1;
    add_each_scan(e, scans, &mut n, 1, 1, 63, 1, 0);
    add_each_scan(e, scans, &mut n, 0, 1, 63, 1, 0);
    return n;
}

fn add_each_scan(
    e: &Encoder,
    scans: &mut [Scan; SAVE_MAX_SCANS],
    n: &mut usize,
    table: i32,
    ss: i32,
    se: i32,
    ah: i32,
    al: i32,
) {
    let mut i = 0usize;
    while i < e.component_count as usize {
        if e.components[i].table != table {
            i += 1;
            continue;
        }
        scans[*n] = Scan {
            count: 1,
            components: [i as i32, 0, 0, 0],
            ss,
            se,
            ah,
            al,
        };
        *n += 1;
        i += 1;
    }
    return;
}

fn save_restart_interval(e: &mut Encoder, scan: Scan) {
    let mut interval: i32 = 0;
    if e.restart_rows > 0 {
        let mut per_row = e.mcux;
        if scan.count == 1 {
            let c = &e.components[scan.components[0] as usize];
            per_row = c.v * c.blocks_w;
        }
        interval = e.restart_rows * per_row;
        if interval > 65535 && per_row > 0 {
            interval = 65535 / per_row * per_row;
        }
    }
    if interval != e.restart {
        e.restart = interval;
        save_marker(e, JPEG_Marker::DRI);
        save_u16(e, 4);
        save_u16(e, interval);
    }
    return;
}

fn save_write_stored_scans(e: &mut Encoder) {
    if e.failed {
        return;
    }
    if e.progressive {
        let mut scans = [Scan::default(); SAVE_MAX_SCANS];
        let scan_count = save_scan_script(e, &mut scans);
        let mut i = 0usize;
        while i < scan_count {
            let scan = scans[i];
            save_restart_interval(e, scan);
            if !e.arithmetic && !(scan.ss == 0 && scan.ah > 0) {
                save_optimal_tables(e, scan);
            }
            save_scan_header(e, scan);
            save_scan(e, scan, false);
            i += 1;
        }
    } else {
        let full_scan = Scan {
            count: e.component_count,
            components: [0, 1, 2, 3],
            ss: 0,
            se: COEFFICIENT_COUNT as i32 - 1,
            ah: 0,
            al: 0,
        };
        save_restart_interval(e, full_scan);
        if !e.arithmetic {
            save_optimal_tables(e, full_scan);
        }
        save_scan_header(e, full_scan);
        save_scan(e, full_scan, false);
    }
    return;
}

fn save_transform(e: &mut Encoder, img: &Image) {
    let strip_w = e.mcux * BLOCK_SIZE as i32 * e.hmax;
    let strip_h = BLOCK_SIZE as i32 * e.vmax;
    let plane_size = (strip_w * strip_h) as usize;
    e.strip = vec![0.0f32; plane_size * e.component_count as usize];
    if e.store {
        let mut i = 0usize;
        while i < e.component_count as usize {
            let c = &mut e.components[i];
            let len = (c.stride * c.rows) as usize * COEFFICIENT_COUNT;
            c.coefficients = vec![0i16; len];
            i += 1;
        }
    }
    save_transform_blocks(e, img);
    return;
}

fn save_sample_raw(img: &Image, sample_index: usize, precision12: bool) -> f32 {
    if precision12 {
        let v = image::read_u16_sample(&img.pixels, sample_index);
        return (v >> 4) as f32;
    }
    return img.pixels[sample_index] as f32;
}

fn save_convert_rows(e: &Encoder, img: &Image, y: usize) -> Vec<Vec<f32>> {
    let width = img.width as usize;
    let channels = img.channels as usize;
    let precision12 = e.precision == 12;
    let center = if precision12 { 2048.0f32 } else { 128.0f32 };
    let count = e.component_count as usize;
    let mut rows = Vec::with_capacity(count);
    let mut i = 0usize;
    while i < count {
        rows.push(vec![0.0f32; width]);
        i += 1;
    }
    let row_base = y * width * channels;
    let mut x = 0usize;
    while x < width {
        let p = row_base + x * channels;
        if e.color_space == JPEG_Color_Space::Gray || e.color_space == JPEG_Color_Space::Gray_Alpha
        {
            if channels <= 2 {
                rows[0][x] = save_sample_raw(img, p, precision12) - center;
            } else {
                let r = save_sample_raw(img, p, precision12);
                let g = save_sample_raw(img, p + 1, precision12);
                let b = save_sample_raw(img, p + 2, precision12);
                rows[0][x] = 0.299 * r + 0.587 * g + 0.114 * b - center;
            }
            if e.color_space == JPEG_Color_Space::Gray_Alpha {
                if channels == 2 {
                    rows[1][x] = save_sample_raw(img, p + 1, precision12) - center;
                } else {
                    rows[1][x] = save_sample_raw(img, p + 3, precision12) - center;
                }
            }
        } else if e.color_space == JPEG_Color_Space::YCbCr {
            let r = save_sample_raw(img, p, precision12);
            let g = save_sample_raw(img, p + 1, precision12);
            let b = save_sample_raw(img, p + 2, precision12);
            rows[0][x] = 0.299 * r + 0.587 * g + 0.114 * b - center;
            rows[1][x] = -0.168736 * r - 0.331264 * g + 0.5 * b;
            rows[2][x] = 0.5 * r - 0.418688 * g - 0.081312 * b;
        } else if e.color_space == JPEG_Color_Space::RGB {
            rows[0][x] = save_sample_raw(img, p, precision12) - center;
            rows[1][x] = save_sample_raw(img, p + 1, precision12) - center;
            rows[2][x] = save_sample_raw(img, p + 2, precision12) - center;
        } else if e.color_space == JPEG_Color_Space::CMYK {
            rows[0][x] = save_sample_raw(img, p, precision12) - center;
            rows[1][x] = save_sample_raw(img, p + 1, precision12) - center;
            rows[2][x] = save_sample_raw(img, p + 2, precision12) - center;
            rows[3][x] = save_sample_raw(img, p + 3, precision12) - center;
        } else if e.color_space == JPEG_Color_Space::YCCK {
            let r = save_sample_raw(img, p, precision12);
            let g = save_sample_raw(img, p + 1, precision12);
            let b = save_sample_raw(img, p + 2, precision12);
            rows[0][x] = -(0.299 * r + 0.587 * g + 0.114 * b - center) - 1.0;
            rows[1][x] = -(-0.168736 * r - 0.331264 * g + 0.5 * b);
            rows[2][x] = -(0.5 * r - 0.418688 * g - 0.081312 * b);
            rows[3][x] = save_sample_raw(img, p + 3, precision12) - center;
        }
        x += 1;
    }
    return rows;
}

fn save_convert_strip(e: &mut Encoder, img: &Image, y0: i32, strip_w: usize, strip_h: usize) {
    let width = img.width as usize;
    let height = img.height as usize;
    let plane_size = strip_w * strip_h;
    let count = e.component_count as usize;
    let mut py = 0usize;
    while py < strip_h {
        let mut sy = y0 as usize + py;
        if sy >= height {
            sy = height - 1;
        }
        let rows = save_convert_rows(e, img, sy);
        let mut i = 0usize;
        while i < count {
            let base = i * plane_size + py * strip_w;
            let mut x = 0usize;
            while x < width {
                e.strip[base + x] = rows[i][x];
                x += 1;
            }
            let edge = if width > 0 { rows[i][width - 1] } else { 0.0 };
            while x < strip_w {
                e.strip[base + x] = edge;
                x += 1;
            }
            i += 1;
        }
        py += 1;
    }
    let mut i = 0usize;
    while i < count {
        let c_h = e.components[i].h;
        let c_v = e.components[i].v;
        if c_h < e.hmax || c_v < e.vmax {
            let start = i * plane_size;
            save_downsample(
                &mut e.strip[start..start + plane_size],
                strip_w,
                strip_h,
                (e.hmax / c_h) as usize,
                (e.vmax / c_v) as usize,
            );
        }
        i += 1;
    }
    return;
}

fn save_downsample(plane: &mut [f32], width: usize, height: usize, h: usize, v: usize) {
    let out_w = width / h;
    let out_h = height / v;
    let scale = 1.0f32 / (h * v) as f32;
    let mut y = 0usize;
    while y < out_h {
        let mut x = 0usize;
        while x < out_w {
            let mut sum = 0.0f32;
            let mut dy = 0usize;
            while dy < v {
                let row_base = (y * v + dy) * width + x * h;
                let mut dx = 0usize;
                while dx < h {
                    sum += plane[row_base + dx];
                    dx += 1;
                }
                dy += 1;
            }
            plane[y * out_w + x] = sum * scale;
            x += 1;
        }
        y += 1;
    }
    return;
}

fn fdct_8_scalar(p: &mut [f32], base: usize, s: usize) {
    let t0 = p[base] + p[base + 7 * s];
    let t7 = p[base] - p[base + 7 * s];
    let t1 = p[base + s] + p[base + 6 * s];
    let t6 = p[base + s] - p[base + 6 * s];
    let t2 = p[base + 2 * s] + p[base + 5 * s];
    let t5 = p[base + 2 * s] - p[base + 5 * s];
    let t3 = p[base + 3 * s] + p[base + 4 * s];
    let t4 = p[base + 3 * s] - p[base + 4 * s];
    let t10 = t0 + t3;
    let t13 = t0 - t3;
    let t11 = t1 + t2;
    let t12 = t1 - t2;
    p[base] = t10 + t11;
    p[base + 4 * s] = t10 - t11;
    let z1 = (t12 + t13) * 0.707_106_77;
    p[base + 2 * s] = t13 + z1;
    p[base + 6 * s] = t13 - z1;
    let t10b = t4 + t5;
    let t11b = t5 + t6;
    let t12b = t6 + t7;
    let z5 = (t10b - t12b) * 0.382_683_43;
    let z2 = 0.541_196_1 * t10b + z5;
    let z4 = 1.306_563 * t12b + z5;
    let z3 = t11b * 0.707_106_77;
    let z11 = t7 + z3;
    let z13 = t7 - z3;
    p[base + 5 * s] = z13 + z2;
    p[base + 3 * s] = z13 - z2;
    p[base + s] = z11 + z4;
    p[base + 7 * s] = z11 - z4;
    return;
}

fn save_fdct_quantize_scalar(
    src: &[f32],
    src_offset: usize,
    stride: usize,
    block: &mut [i16; COEFFICIENT_COUNT],
    divisors: &[f32; COEFFICIENT_COUNT],
    limit: i32,
) {
    let mut t = [0.0f32; COEFFICIENT_COUNT];
    let mut y = 0usize;
    while y < BLOCK_SIZE {
        let mut x = 0usize;
        while x < BLOCK_SIZE {
            t[y * BLOCK_SIZE + x] = src[src_offset + y * stride + x];
            x += 1;
        }
        fdct_8_scalar(&mut t, y * BLOCK_SIZE, 1);
        y += 1;
    }
    let mut x = 0usize;
    while x < BLOCK_SIZE {
        fdct_8_scalar(&mut t, x, BLOCK_SIZE);
        x += 1;
    }
    let mut k = 0usize;
    while k < COEFFICIENT_COUNT {
        let n = zigzag[k] as usize;
        let q = t[n] * divisors[n];
        let r = if q >= 0.0 {
            (q + 0.5) as i32
        } else {
            -((0.5 - q) as i32)
        };
        block[k] = crate::jpeg_read::clamp_i32(r, -limit, limit) as i16;
        k += 1;
    }
    return;
}

fn save_transform_blocks(e: &mut Encoder, img: &Image) {
    let strip_w = (e.mcux * BLOCK_SIZE as i32 * e.hmax) as usize;
    let strip_h = (BLOCK_SIZE as i32 * e.vmax) as usize;
    let plane_size = strip_w * strip_h;
    let limit: i32 = if e.precision == 8 { 1023 } else { 16383 };
    let mut restart_left = e.restart;
    let mut restart_index = 0i32;
    let count = e.component_count as usize;
    let mut my = 0i32;
    while my < e.mcuy {
        save_convert_strip(e, img, my * strip_h as i32, strip_w, strip_h);
        let mut mx = 0i32;
        while mx < e.mcux {
            if !e.store && e.restart > 0 {
                if restart_left == 0 {
                    save_restart(e, restart_index, false);
                    restart_index += 1;
                    restart_left = e.restart;
                }
                restart_left -= 1;
            }
            let mut i = 0usize;
            while i < count {
                let c_h = e.components[i].h;
                let c_v = e.components[i].v;
                let c_stride = e.components[i].stride;
                let quant_table = e.components[i].quant_table;
                let stride = strip_w * c_h as usize / e.hmax as usize;
                let divisors = e.divisors[quant_table as usize];
                let mut v = 0i32;
                while v < c_v {
                    let mut h = 0i32;
                    while h < c_h {
                        let bx = mx * c_h + h;
                        let by = my * c_v + v;
                        let mut block = [0i16; COEFFICIENT_COUNT];
                        let plane_off = i * plane_size
                            + v as usize * BLOCK_SIZE * stride
                            + bx as usize * BLOCK_SIZE;
                        save_fdct_quantize_scalar(
                            &e.strip, plane_off, stride, &mut block, &divisors, limit,
                        );
                        if e.store {
                            let coeff_off = ((by * c_stride + bx) as usize) * COEFFICIENT_COUNT;
                            let mut k = 0usize;
                            while k < COEFFICIENT_COUNT {
                                e.components[i].coefficients[coeff_off + k] = block[k];
                                k += 1;
                            }
                        } else {
                            encode_block_baseline(e, i, &block);
                        }
                        h += 1;
                    }
                    v += 1;
                }
                i += 1;
            }
            mx += 1;
        }
        my += 1;
    }
    return;
}

fn save_emit_word(e: &mut Encoder, w: u32) {
    let bytes = [
        ((w >> 24) & 0xFF) as u8,
        ((w >> 16) & 0xFF) as u8,
        ((w >> 8) & 0xFF) as u8,
        (w & 0xFF) as u8,
    ];
    let mut i = 0usize;
    while i < 4 {
        let b = bytes[i];
        e.output.push(b);
        if b == 0xFF {
            e.output.push(0);
        }
        i += 1;
    }
    e.pos = e.output.len();
    return;
}

fn put_bits(e: &mut Encoder, value: u32, size: u32) {
    if size == 0 {
        return;
    }
    e.bits = (e.bits << (size & 63)) | (value as u64);
    e.count += size;
    if e.count >= 32 {
        e.count -= 32;
        let w = (e.bits >> (e.count & 63)) as u32;
        save_emit_word(e, w);
    }
    return;
}

fn put_value(e: &mut Encoder, value: u32, size: u32, gather: bool) {
    if gather {
        return;
    }
    let mask: u32 = if size >= 32 {
        0xFFFF_FFFF
    } else {
        (1u32 << size) - 1
    };
    put_bits(e, value & mask, size);
    return;
}

fn save_flush_bits(e: &mut Encoder) {
    if e.count % 8 != 0 {
        let pad = 8 - e.count % 8;
        e.bits = (e.bits << pad) | ((1u64 << pad) - 1);
        e.count += pad;
    }
    while e.count >= 8 {
        e.count -= 8;
        let b = (e.bits >> e.count) as u8;
        e.output.push(b);
        if b == 0xFF {
            e.output.push(0);
        }
    }
    e.bits = 0;
    e.count = 0;
    e.pos = e.output.len();
    return;
}

fn emit_symbol(e: &mut Encoder, class: usize, index: usize, symbol: usize, gather: bool) {
    if gather {
        e.frequencies[class][index][symbol] += 1;
        return;
    }
    let code = e.codes[class][index].code[symbol];
    let size = e.codes[class][index].size[symbol];
    put_bits(e, code as u32, size as u32);
    return;
}

fn bit_length(v: u32) -> u32 {
    return 32 - v.leading_zeros();
}

fn magnitude_masks(block: &[i16; COEFFICIENT_COUNT], ss: i32, se: i32, al: u32) -> (u64, u64) {
    let mut nonzero: u64 = 0;
    let mut newly: u64 = 0;
    if ss <= se {
        let mut k = ss;
        while k <= se {
            let m = ((block[k as usize] as i32).abs() >> al) as u64;
            if m != 0 {
                nonzero |= 1u64 << (k as u64);
            }
            if m == 1 {
                newly |= 1u64 << (k as u64);
            }
            k += 1;
        }
        let window = ((1u64 << ((se - ss + 1) as u32)) - 1) << (ss as u32);
        nonzero &= window;
        newly &= window;
    }
    return (nonzero, newly);
}

fn nonzero_mask_enc(block: &[i16; COEFFICIENT_COUNT]) -> u64 {
    let mut mask: u64 = 0;
    let mut k = 1usize;
    while k < COEFFICIENT_COUNT {
        if block[k] != 0 {
            mask |= 1u64 << k;
        }
        k += 1;
    }
    return mask;
}

fn save_quantization_tables(e: &mut Encoder) {
    let tables = e.table_count;
    let mut wide = [false; MAX_COMPONENTS];
    let mut length: i32 = 2;
    let mut t = 0usize;
    while t < tables as usize {
        let mut q = 0usize;
        while q < COEFFICIENT_COUNT {
            if e.quant[t][q] > 255 {
                wide[t] = true;
            }
            q += 1;
        }
        length += 1 + COEFFICIENT_COUNT as i32 * (if wide[t] { 2 } else { 1 });
        t += 1;
    }
    save_marker(e, JPEG_Marker::DQT);
    save_u16(e, length);
    t = 0;
    while t < tables as usize {
        let pq: u8 = if wide[t] { 1 } else { 0 };
        save_write(e, &[(pq << 4) | t as u8]);
        let mut k = 0usize;
        while k < COEFFICIENT_COUNT {
            let value = e.quant[t][zigzag[k] as usize];
            if wide[t] {
                save_u16(e, value as i32);
            } else {
                save_write(e, &[value as u8]);
            }
            k += 1;
        }
        t += 1;
    }
    return;
}

fn save_frame(e: &mut Encoder, profile: JPEG_Profile) {
    let marker: JPEG_Marker;
    if profile == JPEG_Profile::Extended {
        marker = if e.arithmetic {
            JPEG_Marker::SOF9
        } else {
            JPEG_Marker::SOF1
        };
    } else if profile == JPEG_Profile::Progressive {
        marker = if e.arithmetic {
            JPEG_Marker::SOF10
        } else {
            JPEG_Marker::SOF2
        };
    } else if profile == JPEG_Profile::Lossless {
        marker = if e.arithmetic {
            JPEG_Marker::SOF11
        } else {
            JPEG_Marker::SOF3
        };
    } else {
        marker = JPEG_Marker::SOF0;
    }
    save_marker(e, marker);
    save_u16(e, 8 + 3 * e.component_count);
    save_write(e, &[e.precision as u8]);
    save_u16(e, e.height);
    save_u16(e, e.width);
    save_write(e, &[e.component_count as u8]);
    let mut i = 0usize;
    while i < e.component_count as usize {
        let c = &e.components[i];
        let sampling = ((c.h << 4) | c.v) as u8;
        let q = if e.lossless { 0u8 } else { c.quant_table as u8 };
        save_write(e, &[c.id, sampling, q]);
        i += 1;
    }
    return;
}

fn save_scan_header(e: &mut Encoder, scan: Scan) {
    save_marker(e, JPEG_Marker::SOS);
    save_u16(e, 6 + 2 * scan.count);
    save_write(e, &[scan.count as u8]);
    let mut i = 0usize;
    while i < scan.count as usize {
        let c = &e.components[scan.components[i] as usize];
        save_write(e, &[c.id, ((c.table << 4) | c.table) as u8]);
        i += 1;
    }
    save_write(
        e,
        &[
            scan.ss as u8,
            scan.se as u8,
            ((scan.ah << 4) | scan.al) as u8,
        ],
    );
    return;
}

fn save_spec_from_table(bits: [u8; 16], values: &[u8]) -> Huffman_Spec {
    let mut spec = Huffman_Spec::default();
    spec.bits = bits;
    let mut i = 0usize;
    let limit = if values.len() > 256 {
        256
    } else {
        values.len()
    };
    while i < limit {
        spec.values[i] = values[i];
        i += 1;
    }
    spec.count = values.len() as i32;
    return spec;
}

fn save_build_codes(spec: &Huffman_Spec, codes: &mut Huffman_Code) {
    *codes = Huffman_Code::default();
    let mut code: u32 = 0;
    let mut k = 0usize;
    let mut length = 1usize;
    while length <= 16 {
        let count = spec.bits[length - 1];
        let mut n = 0usize;
        while n < count as usize {
            if k < 256 {
                let symbol = spec.values[k] as usize;
                codes.code[symbol] = code as u16;
                codes.size[symbol] = length as u8;
            }
            code += 1;
            k += 1;
            n += 1;
        }
        code <<= 1;
        length += 1;
    }
    return;
}

fn save_huffman_tables(
    e: &mut Encoder,
    classes: &[i32],
    indices: &[i32],
    specs: &mut [Huffman_Spec],
) {
    let mut length: i32 = 2;
    let mut i = 0usize;
    while i < specs.len() {
        length += 1 + 16 + specs[i].count;
        i += 1;
    }
    save_marker(e, JPEG_Marker::DHT);
    save_u16(e, length);
    i = 0;
    while i < specs.len() {
        let class = classes[i] as usize;
        let index = indices[i] as usize;
        let count = specs[i].count as usize;
        save_write(e, &[((classes[i] << 4) | indices[i]) as u8]);
        save_write(e, &specs[i].bits);
        save_write(e, &specs[i].values[..count]);
        let mut codes = Huffman_Code::default();
        save_build_codes(&specs[i], &mut codes);
        e.codes[class][index] = codes;
        i += 1;
    }
    return;
}

fn save_standard_tables(e: &mut Encoder) {
    let classes = [0i32, 1, 0, 1];
    let indices = [0i32, 0, 1, 1];
    let mut specs = [
        save_spec_from_table(DC_LUMA_BITS, &DC_VALUES),
        save_spec_from_table(AC_LUMA_BITS, &AC_LUMA_VALUES),
        save_spec_from_table(DC_CHROMA_BITS, &DC_VALUES),
        save_spec_from_table(AC_CHROMA_BITS, &AC_CHROMA_VALUES),
    ];
    let n = (2 * e.table_count) as usize;
    save_huffman_tables(e, &classes[..n], &indices[..n], &mut specs[..n]);
    return;
}

fn save_optimal_spec(frequencies: &[u32; 257]) -> Huffman_Spec {
    let mut spec = Huffman_Spec::default();
    let mut frequency = [0i64; 257];
    let mut others = [-1i32; 257];
    let mut size = [0i32; 257];
    let mut i = 0usize;
    while i < 256 {
        frequency[i] = frequencies[i] as i64;
        others[i] = -1;
        i += 1;
    }
    frequency[256] = 1;
    others[256] = -1;
    let mut used = false;
    i = 0;
    while i < 256 {
        if frequency[i] > 0 {
            used = true;
        }
        i += 1;
    }
    if !used {
        frequency[0] = 1;
    }
    loop {
        let mut v1: i32 = -1;
        let mut vi = 0usize;
        while vi <= 256 {
            if frequency[vi] > 0 && (v1 < 0 || frequency[vi] <= frequency[v1 as usize]) {
                v1 = vi as i32;
            }
            vi += 1;
        }
        let mut v2: i32 = -1;
        vi = 0;
        while vi <= 256 {
            if vi as i32 != v1
                && frequency[vi] > 0
                && (v2 < 0 || frequency[vi] <= frequency[v2 as usize])
            {
                v2 = vi as i32;
            }
            vi += 1;
        }
        if v2 < 0 {
            break;
        }
        frequency[v1 as usize] += frequency[v2 as usize];
        frequency[v2 as usize] = 0;
        size[v1 as usize] += 1;
        while others[v1 as usize] >= 0 {
            v1 = others[v1 as usize];
            size[v1 as usize] += 1;
        }
        others[v1 as usize] = v2;
        size[v2 as usize] += 1;
        while others[v2 as usize] >= 0 {
            v2 = others[v2 as usize];
            size[v2 as usize] += 1;
        }
    }
    let mut bits = [0i32; 258];
    let mut si = 0usize;
    while si < 257 {
        let s = size[si];
        if s > 0 {
            bits[s as usize] += 1;
        }
        si += 1;
    }
    let mut i2 = 257i32;
    while i2 > 16 {
        while bits[i2 as usize] > 0 {
            let mut j = i2 - 2;
            while bits[j as usize] == 0 {
                j -= 1;
            }
            bits[i2 as usize] -= 2;
            bits[(i2 - 1) as usize] += 1;
            bits[(j + 1) as usize] += 2;
            bits[j as usize] -= 1;
        }
        i2 -= 1;
    }
    let mut longest = 16usize;
    while bits[longest] == 0 {
        longest -= 1;
    }
    bits[longest] -= 1;
    let mut length = 1usize;
    while length <= 16 {
        spec.bits[length - 1] = bits[length] as u8;
        length += 1;
    }
    let mut len = 1i32;
    while len <= 257 {
        let mut symbol = 0usize;
        while symbol < 256 {
            if size[symbol] == len {
                spec.values[spec.count as usize] = symbol as u8;
                spec.count += 1;
            }
            symbol += 1;
        }
        len += 1;
    }
    return spec;
}

fn save_optimal_tables(e: &mut Encoder, scan: Scan) {
    e.frequencies = [[[0u32; 257]; MAX_COMPONENTS]; 2];
    save_scan(e, scan, true);
    let mut classes = [0i32; 4];
    let mut indices = [0i32; 4];
    let mut specs = [Huffman_Spec::default(); 4];
    let mut n = 0usize;
    let mut class = 0usize;
    while class < 2 {
        if e.progressive && class == 0 && scan.ss > 0 {
            class += 1;
            continue;
        }
        if e.progressive && class == 1 && scan.ss == 0 {
            class += 1;
            continue;
        }
        let mut index = 0usize;
        while index < 2 {
            let mut referenced = false;
            let mut i = 0usize;
            while i < scan.count as usize {
                if e.components[scan.components[i] as usize].table == index as i32 {
                    referenced = true;
                }
                i += 1;
            }
            if referenced {
                classes[n] = class as i32;
                indices[n] = index as i32;
                specs[n] = save_optimal_spec(&e.frequencies[class][index]);
                n += 1;
            }
            index += 1;
        }
        class += 1;
    }
    save_huffman_tables(e, &classes[..n], &indices[..n], &mut specs[..n]);
    return;
}

fn encode_block_baseline(e: &mut Encoder, ci: usize, block: &[i16; COEFFICIENT_COUNT]) {
    let table = e.components[ci].table as usize;
    let dc = e.codes[0][table];
    let ac = e.codes[1][table];
    let value = block[0] as i32;
    let diff = value - e.components[ci].dc_pred;
    e.components[ci].dc_pred = value;
    let size = bit_length(diff.unsigned_abs());
    let v_bits = (if diff >= 0 { diff } else { diff - 1 }) as u32 & ((1u32 << size) - 1);
    let dc_code = dc.code[size as usize] as u32;
    put_bits(
        e,
        (dc_code << size) | v_bits,
        dc.size[size as usize] as u32 + size,
    );
    let mut mask = nonzero_mask_enc(block);
    let mut last = 0i32;
    while mask != 0 {
        let k = mask.trailing_zeros() as i32;
        mask &= mask - 1;
        let mut run = k - last - 1;
        last = k;
        while run > 15 {
            let c = ac.code[0xF0] as u32;
            let s = ac.size[0xF0] as u32;
            put_bits(e, c, s);
            run -= 16;
        }
        let v = block[k as usize] as i32;
        let size = bit_length(v.unsigned_abs());
        let v_bits = (if v >= 0 { v } else { v - 1 }) as u32 & ((1u32 << size) - 1);
        let symbol = ((run << 4) | size as i32) as usize;
        let c = ac.code[symbol] as u32;
        let s = ac.size[symbol] as u32;
        put_bits(e, (c << size) | v_bits, s + size);
    }
    if last < COEFFICIENT_COUNT as i32 - 1 {
        let c = ac.code[0x00] as u32;
        let s = ac.size[0x00] as u32;
        put_bits(e, c, s);
    }
    return;
}

fn gather_block_baseline(e: &mut Encoder, ci: usize, block: &[i16; COEFFICIENT_COUNT]) {
    let table = e.components[ci].table as usize;
    let value = block[0] as i32;
    let diff = value - e.components[ci].dc_pred;
    e.components[ci].dc_pred = value;
    let size = bit_length(diff.unsigned_abs()) as usize;
    e.frequencies[0][table][size] += 1;
    let mut mask = nonzero_mask_enc(block);
    let mut last = 0i32;
    while mask != 0 {
        let k = mask.trailing_zeros() as i32;
        mask &= mask - 1;
        let mut run = k - last - 1;
        last = k;
        while run > 15 {
            e.frequencies[1][table][0xF0] += 1;
            run -= 16;
        }
        let s = bit_length((block[k as usize] as i32).unsigned_abs()) as usize;
        let symbol = ((run << 4) | s as i32) as usize;
        e.frequencies[1][table][symbol] += 1;
    }
    if last < COEFFICIENT_COUNT as i32 - 1 {
        e.frequencies[1][table][0x00] += 1;
    }
    return;
}

fn encode_dc(e: &mut Encoder, ci: usize, value: i32, gather: bool) {
    let table = e.components[ci].table as usize;
    let diff = value - e.components[ci].dc_pred;
    e.components[ci].dc_pred = value;
    let size = bit_length(diff.unsigned_abs());
    emit_symbol(e, 0, table, size as usize, gather);
    put_value(
        e,
        (if diff >= 0 { diff } else { diff - 1 }) as u32,
        size,
        gather,
    );
    return;
}

fn emit_eobrun(e: &mut Encoder, gather: bool) {
    if e.eobrun == 0 {
        return;
    }
    let size = bit_length(e.eobrun as u32) - 1;
    let table = e.ac_table as usize;
    emit_symbol(e, 1, table, (size << 4) as usize, gather);
    put_value(e, e.eobrun as u32, size, gather);
    e.eobrun = 0;
    if !gather {
        let mut i = 0usize;
        while i < e.corrections.len() {
            put_bits(e, e.corrections[i] as u32, 1);
            i += 1;
        }
        e.corrections.clear();
    }
    return;
}

fn encode_ac_first(
    e: &mut Encoder,
    ci: usize,
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
    gather: bool,
) {
    let masks = magnitude_masks(block, ss, se, al);
    let mut nonzero = masks.0;
    let table = e.components[ci].table as usize;
    let mut last = ss - 1;
    while nonzero != 0 {
        let k = nonzero.trailing_zeros() as i32;
        nonzero &= nonzero - 1;
        let mut run = k - last - 1;
        last = k;
        emit_eobrun(e, gather);
        while run > 15 {
            emit_symbol(e, 1, table, 0xF0, gather);
            run -= 16;
        }
        let v = block[k as usize] as i32;
        let m = v.abs() >> al;
        let size = bit_length(m as u32);
        emit_symbol(e, 1, table, ((run << 4) | size as i32) as usize, gather);
        let bits_val = if v >= 0 { m as u32 } else { (!m) as u32 };
        put_value(e, bits_val, size, gather);
    }
    if last < se {
        e.eobrun += 1;
        if e.eobrun == EOBRUN_MAX {
            emit_eobrun(e, gather);
        }
    }
    return;
}

fn encode_ac_refine(
    e: &mut Encoder,
    ci: usize,
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
    gather: bool,
) {
    let masks = magnitude_masks(block, ss, se, al);
    let nonzero = masks.0;
    let newly = masks.1;
    let mut nz = nonzero;
    let eob = if newly != 0 {
        63 - newly.leading_zeros() as i32
    } else {
        0
    };
    let table = e.components[ci].table as usize;
    let mut pending = [0u8; COEFFICIENT_COUNT];
    let mut pending_count = 0usize;
    let mut run = 0i32;
    let mut prev = ss - 1;
    while nz != 0 {
        let k = nz.trailing_zeros() as i32;
        nz &= nz - 1;
        run += k - prev - 1;
        prev = k;
        while run > 15 && k <= eob {
            emit_eobrun(e, gather);
            emit_symbol(e, 1, table, 0xF0, gather);
            run -= 16;
            if !gather {
                let mut pi = 0usize;
                while pi < pending_count {
                    put_bits(e, pending[pi] as u32, 1);
                    pi += 1;
                }
            }
            pending_count = 0;
        }
        if newly & (1u64 << (k as u32)) == 0 {
            pending[pending_count] = (((block[k as usize] as i32).abs() >> al) & 1) as u8;
            pending_count += 1;
            continue;
        }
        emit_eobrun(e, gather);
        emit_symbol(e, 1, table, ((run << 4) | 1) as usize, gather);
        if !gather {
            put_bits(e, if block[k as usize] > 0 { 1 } else { 0 }, 1);
            let mut pi = 0usize;
            while pi < pending_count {
                put_bits(e, pending[pi] as u32, 1);
                pi += 1;
            }
        }
        pending_count = 0;
        run = 0;
    }
    run += se - prev;
    if run > 0 || pending_count > 0 {
        e.eobrun += 1;
        if !gather {
            let mut pi = 0usize;
            while pi < pending_count {
                e.corrections.push(pending[pi]);
                pi += 1;
            }
        }
        if e.eobrun == EOBRUN_MAX {
            emit_eobrun(e, gather);
        }
    }
    return;
}

fn encode_block(
    e: &mut Encoder,
    scan: Scan,
    ci: usize,
    block: &[i16; COEFFICIENT_COUNT],
    gather: bool,
) {
    if !gather && e.arithmetic {
        save_arith_block(e, scan, ci, block);
        return;
    }
    if !e.progressive {
        if gather {
            gather_block_baseline(e, ci, block);
        } else {
            encode_block_baseline(e, ci, block);
        }
        return;
    }
    let al = scan.al as u32;
    if scan.ss == 0 {
        if scan.ah == 0 {
            encode_dc(e, ci, (block[0] as i32) >> al, gather);
        } else {
            put_value(e, (((block[0] as i32) >> al) & 1) as u32, 1, gather);
        }
        return;
    }
    if scan.ah == 0 {
        encode_ac_first(e, ci, block, scan.ss, scan.se, al, gather);
    } else {
        encode_ac_refine(e, ci, block, scan.ss, scan.se, al, gather);
    }
    return;
}

fn save_scan_block(e: &mut Encoder, scan: Scan, ci: usize, bx: i32, by: i32, gather: bool) -> bool {
    if e.failed {
        return false;
    }
    let stride = e.components[ci].stride;
    let off = ((by * stride + bx) as usize) * COEFFICIENT_COUNT;
    let mut block = [0i16; COEFFICIENT_COUNT];
    let mut k = 0usize;
    while k < COEFFICIENT_COUNT {
        block[k] = e.components[ci].coefficients[off + k];
        k += 1;
    }
    encode_block(e, scan, ci, &block, gather);
    return true;
}

fn save_scan_unit(e: &mut Encoder, left: &mut i32, index: &mut i32, gather: bool) {
    if e.restart == 0 {
        return;
    }
    if *left == 0 {
        save_restart(e, *index, gather);
        *index += 1;
        *left = e.restart;
    }
    *left -= 1;
    return;
}

fn save_scan(e: &mut Encoder, scan: Scan, gather: bool) {
    e.bits = 0;
    e.count = 0;
    e.eobrun = 0;
    e.corrections.clear();
    let mut i = 0usize;
    while i < e.component_count as usize {
        e.components[i].dc_pred = 0;
        i += 1;
    }
    if e.arithmetic {
        save_arith_reset(e);
    }
    let mut restart_left = e.restart;
    let mut restart_index = 0i32;
    if scan.count == 1 {
        let ci = scan.components[0] as usize;
        e.ac_table = e.components[ci].table;
        let blocks_h = e.components[ci].blocks_h;
        let blocks_w = e.components[ci].blocks_w;
        let mut by = 0i32;
        while by < blocks_h {
            let mut bx = 0i32;
            while bx < blocks_w {
                save_scan_unit(e, &mut restart_left, &mut restart_index, gather);
                if !save_scan_block(e, scan, ci, bx, by, gather) {
                    return;
                }
                bx += 1;
            }
            by += 1;
        }
    } else {
        let mcuy = e.mcuy;
        let mcux = e.mcux;
        let mut my = 0i32;
        while my < mcuy {
            let mut mx = 0i32;
            while mx < mcux {
                save_scan_unit(e, &mut restart_left, &mut restart_index, gather);
                let mut si = 0usize;
                while si < scan.count as usize {
                    let ci = scan.components[si] as usize;
                    let c_h = e.components[ci].h;
                    let c_v = e.components[ci].v;
                    let mut v = 0i32;
                    while v < c_v {
                        let mut h = 0i32;
                        while h < c_h {
                            if !save_scan_block(e, scan, ci, mx * c_h + h, my * c_v + v, gather) {
                                return;
                            }
                            h += 1;
                        }
                        v += 1;
                    }
                    si += 1;
                }
                mx += 1;
            }
            my += 1;
        }
    }
    if e.progressive && scan.ss > 0 {
        emit_eobrun(e, gather);
    }
    if !gather {
        if e.arithmetic {
            save_arith_flush(e);
        } else {
            save_flush_bits(e);
        }
    }
    return;
}

fn save_restart(e: &mut Encoder, index: i32, gather: bool) {
    if e.arithmetic {
        if !gather {
            save_arith_restart(e, index);
        }
        let mut i = 0usize;
        while i < e.component_count as usize {
            e.components[i].dc_pred = 0;
            i += 1;
        }
        return;
    }
    if e.progressive {
        emit_eobrun(e, gather);
    }
    if !gather {
        save_flush_bits(e);
        save_marker(
            e,
            JPEG_Marker(JPEG_Marker::RST0.value().wrapping_add((index & 7) as u8)),
        );
    }
    let mut i = 0usize;
    while i < e.component_count as usize {
        e.components[i].dc_pred = 0;
        i += 1;
    }
    return;
}

fn save_lossless(e: &mut Encoder, img: &Image, predictor: JPEG_Lossless_Predictor) {
    let mut buffer = vec![0u16; 2 * e.component_count as usize * e.width as usize];
    let full_scan = Scan {
        count: e.component_count,
        components: [0, 1, 2, 3],
        ss: 0,
        se: 0,
        ah: 0,
        al: 0,
    };
    save_restart_interval(e, full_scan);
    let n = e.component_count as usize;
    let mut selected = predictor.value() as i32 + 1;
    let mut hist = [[[0u32; 17]; MAX_COMPONENTS]; 7];
    if predictor == JPEG_Lossless_Predictor::Best {
        save_lossless_gather(e, img, &mut buffer, 1, 7, &mut hist);
        let mut best_bits = u64::MAX;
        let mut p = 1i32;
        while p <= 7 {
            let mut bits: u64 = 0;
            let mut i = 0usize;
            while i < n {
                let mut frequencies = [0u32; 257];
                let mut s = 0usize;
                while s < 17 {
                    frequencies[s] = hist[(p - 1) as usize][i][s];
                    s += 1;
                }
                let spec = save_optimal_spec(&frequencies);
                let mut codes = Huffman_Code::default();
                save_build_codes(&spec, &mut codes);
                let mut s2 = 0usize;
                while s2 < 16 {
                    bits += frequencies[s2] as u64 * (codes.size[s2] as u64 + s2 as u64);
                    s2 += 1;
                }
                bits += frequencies[16] as u64 * codes.size[16] as u64;
                i += 1;
            }
            if bits < best_bits {
                best_bits = bits;
                selected = p;
            }
            p += 1;
        }
    } else if !e.arithmetic {
        save_lossless_gather(e, img, &mut buffer, selected, selected, &mut hist);
    }
    if !e.arithmetic {
        let classes = [0i32; MAX_COMPONENTS];
        let mut indices = [0i32; MAX_COMPONENTS];
        let mut specs = [Huffman_Spec::default(); MAX_COMPONENTS];
        let mut i = 0usize;
        while i < n {
            let mut frequencies = [0u32; 257];
            let mut s = 0usize;
            while s < 17 {
                frequencies[s] = hist[(selected - 1) as usize][i][s];
                s += 1;
            }
            indices[i] = i as i32;
            specs[i] = save_optimal_spec(&frequencies);
            i += 1;
        }
        save_huffman_tables(e, &classes[..n], &indices[..n], &mut specs[..n]);
    }
    save_marker(e, JPEG_Marker::SOS);
    save_u16(e, 6 + 2 * n as i32);
    save_write(e, &[n as u8]);
    let mut i = 0usize;
    while i < n {
        let c = &e.components[i];
        save_write(e, &[c.id, ((c.table << 4) & 0xFF) as u8]);
        i += 1;
    }
    save_write(e, &[selected as u8, 0, 0]);
    if e.arithmetic {
        save_lossless_scan_arith(e, img, &mut buffer, selected);
        return;
    }
    save_lossless_scan(e, img, &mut buffer, selected);
    save_flush_bits(e);
    return;
}

fn save_lossless_load_row(e: &Encoder, img: &Image, buffer: &mut [u16], y: usize) {
    let width = e.width as usize;
    let count = e.component_count as usize;
    let channels = img.channels as usize;
    let mut i = 0usize;
    while i < count {
        let row_base = (((y & 1) * count) + i) * width;
        let start = y * width * channels + i;
        let mut x = 0usize;
        while x < width {
            if e.precision == 8 {
                buffer[row_base + x] = img.pixels[start + x * channels] as u16;
            } else {
                buffer[row_base + x] = image::read_u16_sample(&img.pixels, start + x * channels);
            }
            x += 1;
        }
        i += 1;
    }
    return;
}

fn save_lossless_differences(
    row: &[u16],
    above: &[u16],
    diff: &mut [u16],
    reset: bool,
    predictor: i32,
    initial: u16,
) {
    let width = row.len();
    if width == 0 {
        return;
    }
    if reset {
        diff[0] = row[0].wrapping_sub(initial);
        let mut x = 1usize;
        while x < width {
            diff[x] = row[x].wrapping_sub(row[x - 1]);
            x += 1;
        }
        return;
    }
    diff[0] = row[0].wrapping_sub(above[0]);
    let mut x = 1usize;
    while x < width {
        let pred: u16;
        if predictor == 1 {
            pred = row[x - 1];
        } else if predictor == 2 {
            pred = above[x];
        } else if predictor == 3 {
            pred = above[x - 1];
        } else if predictor == 4 {
            pred = (row[x - 1] as i32 + above[x] as i32 - above[x - 1] as i32) as u16;
        } else if predictor == 5 {
            pred = (row[x - 1] as i32 + ((above[x] as i32 - above[x - 1] as i32) >> 1)) as u16;
        } else if predictor == 6 {
            pred = (above[x] as i32 + ((row[x - 1] as i32 - above[x - 1] as i32) >> 1)) as u16;
        } else {
            pred = ((row[x - 1] as u32 + above[x] as u32) >> 1) as u16;
        }
        diff[x] = row[x].wrapping_sub(pred);
        x += 1;
    }
    return;
}

fn save_lossless_histogram(diffs: &[u16], counts: &mut [u32; 17]) {
    let mut i = 0usize;
    while i < diffs.len() {
        let v = diffs[i] as i16 as i32;
        let size = bit_length(v.unsigned_abs()) as usize;
        if size <= 16 {
            counts[size] += 1;
        }
        i += 1;
    }
    return;
}

fn save_lossless_gather(
    e: &mut Encoder,
    img: &Image,
    buffer: &mut [u16],
    first: i32,
    last: i32,
    hist: &mut [[[u32; 17]; MAX_COMPONENTS]; 7],
) {
    let width = e.width as usize;
    let count = e.component_count as usize;
    let interval_rows = if width > 0 { e.restart / e.width } else { 0 };
    let initial = (1u16) << (e.precision - 1) as u32;
    let mut diffs = vec![0u16; width];
    let mut y = 0usize;
    while y < e.height as usize {
        let reset = y == 0 || (interval_rows > 0 && (y as i32) % interval_rows == 0);
        save_lossless_load_row(e, img, buffer, y);
        let mut i = 0usize;
        while i < count {
            let row_base = (((y & 1) * count) + i) * width;
            let above_base = (((1 - (y & 1)) * count) + i) * width;
            let row = buffer[row_base..row_base + width].to_vec();
            let above = buffer[above_base..above_base + width].to_vec();
            if reset {
                save_lossless_differences(&row, &above, &mut diffs, true, first, initial);
                let mut counts = [0u32; 17];
                save_lossless_histogram(&diffs, &mut counts);
                let mut p = first;
                while p <= last {
                    let mut s = 0usize;
                    while s < 17 {
                        hist[(p - 1) as usize][i][s] += counts[s];
                        s += 1;
                    }
                    p += 1;
                }
                i += 1;
                continue;
            }
            let mut p = first;
            while p <= last {
                save_lossless_differences(&row, &above, &mut diffs, false, p, initial);
                save_lossless_histogram(&diffs, &mut hist[(p - 1) as usize][i]);
                p += 1;
            }
            i += 1;
        }
        y += 1;
    }
    return;
}

fn save_lossless_row(
    e: &Encoder,
    img: &Image,
    buffer: &mut [u16],
    diffs: &mut [u16],
    y: usize,
    predictor: i32,
    reset: bool,
) {
    let width = e.width as usize;
    let count = e.component_count as usize;
    let initial = (1u16) << (e.precision - 1) as u32;
    save_lossless_load_row(e, img, buffer, y);
    let mut i = 0usize;
    while i < count {
        let row_base = (((y & 1) * count) + i) * width;
        let above_base = (((1 - (y & 1)) * count) + i) * width;
        let row = buffer[row_base..row_base + width].to_vec();
        let above = buffer[above_base..above_base + width].to_vec();
        let off = i * width;
        save_lossless_differences(
            &row,
            &above,
            &mut diffs[off..off + width],
            reset,
            predictor,
            initial,
        );
        i += 1;
    }
    return;
}

fn save_lossless_scan(e: &mut Encoder, img: &Image, buffer: &mut [u16], predictor: i32) {
    let width = e.width as usize;
    let count = e.component_count as usize;
    let interval_rows = if width > 0 { e.restart / e.width } else { 0 };
    let mut restart_index = 0i32;
    let mut diffs = vec![0u16; count * width];
    let mut y = 0usize;
    while y < e.height as usize {
        let mut reset = y == 0;
        if interval_rows > 0 && y > 0 && (y as i32) % interval_rows == 0 {
            reset = true;
            save_flush_bits(e);
            save_marker(
                e,
                JPEG_Marker(
                    JPEG_Marker::RST0
                        .value()
                        .wrapping_add((restart_index & 7) as u8),
                ),
            );
            restart_index += 1;
        }
        save_lossless_row(e, img, buffer, &mut diffs, y, predictor, reset);
        let mut x = 0usize;
        while x < width {
            let mut i = 0usize;
            while i < count {
                let codes = e.codes[0][i];
                let value = diffs[i * width + x] as i16 as i32;
                let size = bit_length(value.unsigned_abs()) as usize;
                let code = codes.code[size] as u32;
                let csize = codes.size[size] as u32;
                if size < 16 {
                    let v =
                        (if value >= 0 { value } else { value - 1 }) as u32 & ((1u32 << size) - 1);
                    put_bits(e, (code << size) | v, csize + size as u32);
                } else {
                    put_bits(e, code, csize);
                }
                i += 1;
            }
            x += 1;
        }
        y += 1;
    }
    return;
}

#[derive(Clone, Copy, Debug, Default)]
struct Save_Arith {
    c: u32,
    a: u32,
    ct: u32,
}

fn save_arith_reset(e: &mut Encoder) {
    e.dc_stats = [[0u8; ARITH_DC_BINS]; MAX_COMPONENTS];
    e.ac_stats = [[0u8; ARITH_AC_BINS]; MAX_COMPONENTS];
    let mut i = 0usize;
    while i < e.component_count as usize {
        e.components[i].dc_context = 0;
        i += 1;
    }
    e.arith_a = 0x10000;
    e.arith_c = 0;
    e.arith_ct = 11;
    e.arith_start = e.pos;
    return;
}

fn save_arith_restart(e: &mut Encoder, index: i32) {
    save_arith_flush(e);
    save_marker(
        e,
        JPEG_Marker(JPEG_Marker::RST0.value().wrapping_add((index & 7) as u8)),
    );
    save_arith_reset(e);
    return;
}

fn save_arith_byte_out(e: &mut Encoder, t: u32) {
    if t > 0xFF {
        let mut i = e.pos as isize - 1;
        while i >= e.arith_start as isize && e.output[i as usize] == 0xFF {
            e.output[i as usize] = 0;
            i -= 1;
        }
        if i >= e.arith_start as isize {
            e.output[i as usize] = e.output[i as usize].wrapping_add(1);
        }
    }
    if e.output.len() < e.pos {
        e.output.resize(e.pos, 0);
    }
    e.output.truncate(e.pos);
    e.output.push((t & 0xFF) as u8);
    e.pos += 1;
    return;
}

fn save_arith_encode(e: &mut Encoder, ar: &mut Save_Arith, st: &mut u8, bit: i32) {
    let s = *st;
    let entry = ARITH_STATES[s as usize];
    let mut a = ar.a - entry.qe;
    if bit == (s >> 7) as i32 {
        if a >= 0x8000 {
            ar.a = a;
            return;
        }
        if a < entry.qe {
            ar.c = ar.c.wrapping_add(a);
            a = entry.qe;
        }
        *st = entry.mps;
    } else {
        if a >= entry.qe {
            ar.c = ar.c.wrapping_add(a);
            a = entry.qe;
        }
        *st = entry.lps;
    }
    let mut shift = a.leading_zeros() - 16;
    ar.a = a << shift;
    while shift >= ar.ct {
        shift -= ar.ct;
        ar.c <<= ar.ct;
        save_arith_byte_out(e, ar.c >> 19);
        ar.c &= 0x7FFFF;
        ar.ct = 8;
    }
    ar.c <<= shift;
    ar.ct -= shift;
    return;
}

fn save_arith_encode_fixed(e: &mut Encoder, ar: &mut Save_Arith, bit: i32) {
    let mut st = 0u8;
    save_arith_encode(e, ar, &mut st, bit);
    return;
}

fn save_arith_flush(e: &mut Encoder) {
    let mut t = (e.arith_c.wrapping_add(e.arith_a).wrapping_sub(1)) & 0xFFFF0000;
    if t < e.arith_c {
        t = t.wrapping_add(0x8000);
    }
    e.arith_c = t.wrapping_shl(e.arith_ct);
    save_arith_byte_out(e, e.arith_c >> 19);
    e.arith_c = (e.arith_c & 0x7FFFF).wrapping_shl(8);
    save_arith_byte_out(e, e.arith_c >> 19);
    e.arith_c &= 0x7FFFF;
    if e.failed {
        return;
    }
    while e.pos > e.arith_start && e.output.len() >= e.pos && e.output[e.pos - 1] == 0 {
        e.pos -= 1;
        e.output.truncate(e.pos);
    }
    let mut stuffed = 0usize;
    let mut i = e.arith_start;
    while i < e.pos {
        if e.output[i] == 0xFF {
            stuffed += 1;
        }
        i += 1;
    }
    if stuffed == 0 {
        return;
    }
    let old_len = e.pos;
    e.output.resize(old_len + stuffed, 0);
    let mut dst = old_len + stuffed - 1;
    let mut src = old_len as isize - 1;
    while src >= e.arith_start as isize && dst > src as usize {
        if e.output[src as usize] == 0xFF {
            e.output[dst] = 0;
            dst -= 1;
        }
        e.output[dst] = e.output[src as usize];
        if dst == 0 {
            break;
        }
        dst -= 1;
        src -= 1;
    }
    e.pos = old_len + stuffed;
    return;
}

fn save_arith_category(v: i32) -> i32 {
    let m = v.abs();
    if m == 0 {
        return 0;
    }
    return (if m <= 2 { 1 } else { 3 }) + (if v < 0 { 1 } else { 0 });
}

fn save_arith_magnitude(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    stats: &mut [u8],
    x2: usize,
    sz: i32,
) {
    let mut m: i32 = 2;
    let mut st = x2;
    while sz >= 2 * m {
        save_arith_encode(e, ar, &mut stats[st], 1);
        m <<= 1;
        st += 1;
    }
    save_arith_encode(e, ar, &mut stats[st], 0);
    let mut s = stats[st + 14];
    let mut bit = m >> 1;
    while bit != 0 {
        let bit_val = if sz & bit != 0 { 1 } else { 0 };
        save_arith_encode(e, ar, &mut s, bit_val);
        bit >>= 1;
    }
    stats[st + 14] = s;
    return;
}

fn save_arith_difference(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    stats: &mut [u8],
    s0: usize,
    x1: usize,
    v: i32,
) {
    if v == 0 {
        save_arith_encode(e, ar, &mut stats[s0], 0);
        return;
    }
    save_arith_encode(e, ar, &mut stats[s0], 1);
    let sign = if v < 0 { 1 } else { 0 };
    save_arith_encode(e, ar, &mut stats[s0 + 1], sign);
    let sz = v.abs() - 1;
    save_arith_encode(
        e,
        ar,
        &mut stats[s0 + 2 + sign as usize],
        if sz != 0 { 1 } else { 0 },
    );
    if sz == 0 {
        return;
    }
    save_arith_encode(e, ar, &mut stats[x1], if sz != 1 { 1 } else { 0 });
    if sz > 1 {
        save_arith_magnitude(e, ar, stats, x1 + 1, sz);
    }
    return;
}

fn save_arith_dc(e: &mut Encoder, ar: &mut Save_Arith, ci: usize, value: i32) {
    let table = e.components[ci].table as usize;
    let diff = value - e.components[ci].dc_pred;
    e.components[ci].dc_pred = value;
    let mut stats = e.dc_stats[table];
    let context = e.components[ci].dc_context as usize;
    save_arith_difference(e, ar, &mut stats, context, 20, diff);
    e.dc_stats[table] = stats;
    e.components[ci].dc_context = 4 * save_arith_category(diff);
    return;
}

fn save_arith_ac_first_inner(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    stats: &mut [u8],
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
) {
    let masks = magnitude_masks(block, ss, se, al);
    let nonzero = masks.0;
    let last = if nonzero != 0 {
        63 - nonzero.leading_zeros() as i32
    } else {
        ss - 1
    };
    let mut k = ss;
    while k <= se {
        let mut st = (3 * (k - 1)) as usize;
        if k > last {
            save_arith_encode(e, ar, &mut stats[st], 1);
            break;
        }
        save_arith_encode(e, ar, &mut stats[st], 0);
        while nonzero & (1u64 << (k as u32)) == 0 {
            save_arith_encode(e, ar, &mut stats[st + 1], 0);
            k += 1;
            st += 3;
        }
        save_arith_encode(e, ar, &mut stats[st + 1], 1);
        let v = block[k as usize] as i32;
        save_arith_encode_fixed(e, ar, if v < 0 { 1 } else { 0 });
        let sz = (v.abs() >> al) - 1;
        save_arith_encode(e, ar, &mut stats[st + 2], if sz != 0 { 1 } else { 0 });
        if sz != 0 {
            save_arith_encode(e, ar, &mut stats[st + 2], if sz != 1 { 1 } else { 0 });
            if sz > 1 {
                save_arith_magnitude(
                    e,
                    ar,
                    stats,
                    if k <= SAVE_ARITH_KX as i32 { 189 } else { 217 },
                    sz,
                );
            }
        }
        k += 1;
    }
    return;
}

fn save_arith_ac_first(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    ci: usize,
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
) {
    let table = e.components[ci].table as usize;
    let mut stats = e.ac_stats[table];
    save_arith_ac_first_inner(e, ar, &mut stats, block, ss, se, al);
    e.ac_stats[table] = stats;
    return;
}

fn save_arith_ac_refine_inner(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    stats: &mut [u8],
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
) {
    let masks = magnitude_masks(block, ss, se, al);
    let nonzero = masks.0;
    let newly = masks.1;
    let previous = nonzero & !newly;
    let eob = if previous != 0 {
        64 - previous.leading_zeros() as i32
    } else {
        ss
    };
    let last = if nonzero != 0 {
        63 - nonzero.leading_zeros() as i32
    } else {
        ss - 1
    };
    let mut k = ss;
    while k <= se {
        let mut st = (3 * (k - 1)) as usize;
        if k >= eob {
            if k > last {
                save_arith_encode(e, ar, &mut stats[st], 1);
                break;
            }
            save_arith_encode(e, ar, &mut stats[st], 0);
        }
        loop {
            let bit = 1u64 << (k as u32);
            if previous & bit != 0 {
                save_arith_encode(
                    e,
                    ar,
                    &mut stats[st + 2],
                    ((block[k as usize] as i32).abs() >> al) & 1,
                );
                break;
            }
            if nonzero & bit != 0 {
                save_arith_encode(e, ar, &mut stats[st + 1], 1);
                save_arith_encode_fixed(e, ar, if block[k as usize] < 0 { 1 } else { 0 });
                break;
            }
            save_arith_encode(e, ar, &mut stats[st + 1], 0);
            k += 1;
            st += 3;
        }
        k += 1;
    }
    return;
}

fn save_arith_ac_refine(
    e: &mut Encoder,
    ar: &mut Save_Arith,
    ci: usize,
    block: &[i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    al: u32,
) {
    let table = e.components[ci].table as usize;
    let mut stats = e.ac_stats[table];
    save_arith_ac_refine_inner(e, ar, &mut stats, block, ss, se, al);
    e.ac_stats[table] = stats;
    return;
}

fn save_arith_block(e: &mut Encoder, scan: Scan, ci: usize, block: &[i16; COEFFICIENT_COUNT]) {
    let mut ar = Save_Arith {
        c: e.arith_c,
        a: e.arith_a,
        ct: e.arith_ct,
    };
    if !e.progressive {
        save_arith_dc(e, &mut ar, ci, block[0] as i32);
        save_arith_ac_first(e, &mut ar, ci, block, 1, COEFFICIENT_COUNT as i32 - 1, 0);
    } else {
        let al = scan.al as u32;
        if scan.ss == 0 {
            if scan.ah == 0 {
                save_arith_dc(e, &mut ar, ci, (block[0] as i32) >> al);
            } else {
                save_arith_encode_fixed(e, &mut ar, ((block[0] as i32) >> al) & 1);
            }
        } else if scan.ah == 0 {
            save_arith_ac_first(e, &mut ar, ci, block, scan.ss, scan.se, al);
        } else {
            save_arith_ac_refine(e, &mut ar, ci, block, scan.ss, scan.se, al);
        }
    }
    e.arith_c = ar.c;
    e.arith_a = ar.a;
    e.arith_ct = ar.ct;
    return;
}

fn save_lossless_scan_arith(e: &mut Encoder, img: &Image, buffer: &mut [u16], predictor: i32) {
    let width = e.width as usize;
    let count = e.component_count as usize;
    let interval_rows = if width > 0 { e.restart / e.width } else { 0 };
    let mut restart_index = 0i32;
    let mut diffs = vec![0u16; count * width];
    let mut categories = vec![0u8; 2 * count * width];
    save_arith_reset(e);
    let mut ar = Save_Arith {
        c: e.arith_c,
        a: e.arith_a,
        ct: e.arith_ct,
    };
    let mut dc_stats = e.dc_stats;
    let mut y = 0usize;
    while y < e.height as usize {
        let mut reset = y == 0;
        if interval_rows > 0 && y > 0 && (y as i32) % interval_rows == 0 {
            reset = true;
            e.arith_c = ar.c;
            e.arith_a = ar.a;
            e.arith_ct = ar.ct;
            save_arith_restart(e, restart_index);
            ar.c = e.arith_c;
            ar.a = e.arith_a;
            ar.ct = e.arith_ct;
            dc_stats = e.dc_stats;
            restart_index += 1;
        }
        save_lossless_row(e, img, buffer, &mut diffs, y, predictor, reset);
        let mut lefts = [0i32; MAX_COMPONENTS];
        let mut x = 0usize;
        while x < width {
            let mut i = 0usize;
            while i < count {
                let cur_off = (((y & 1) * count + i) * width) + x;
                let above_off = (((1 - (y & 1)) * count + i) * width) + x;
                let up = if reset {
                    0i32
                } else {
                    categories[above_off] as i32
                };
                let value = diffs[i * width + x] as i16 as i32;
                let table = i;
                let s0 = (20 * lefts[i] + 4 * up) as usize;
                let x1 = if up <= 2 { 100 } else { 129 };
                let stats_copy = dc_stats[table];
                let mut stats = stats_copy;
                save_arith_difference(e, &mut ar, &mut stats, s0, x1, value);
                dc_stats[table] = stats;
                lefts[i] = save_arith_category(value);
                categories[cur_off] = lefts[i] as u8;
                i += 1;
            }
            x += 1;
        }
        y += 1;
    }
    e.arith_c = ar.c;
    e.arith_a = ar.a;
    e.arith_ct = ar.ct;
    e.dc_stats = dc_stats;
    save_arith_flush(e);
    return;
}
