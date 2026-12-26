//! JPEG decoding: stream parsing, entropy decoders, IDCT, upsampling and output.
//! SIMD paths are replaced by equivalent scalar loops; allocators and borrowed contexts are replaced by owned vectors and a byte cursor.

use std::string::String;
use std::vec::Vec;

use crate::compress;
use crate::image::{
    self, Exif, Exif_Byte_Order, Image, JPEG_Color_Space, JPEG_Info, JPEG_Marker, Options,
    Which_File_Type,
};
use crate::jpeg_common::*;

/// Decodes a JPEG image from an in-memory byte slice.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let mut ctx = compress::init_context_from_slice(data);
    let result = load_from_context(&mut ctx, options);
    compress::destroy_context(&mut ctx);
    return result;
}

/// Decodes a JPEG image from a file path.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(v) => v,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

///
pub enum Load_Input<'a> {
    /// Complete JPEG bytes.
    Bytes(&'a [u8]),
    /// Path to a JPEG file.
    File(&'a str),
    /// A compression context positioned at the start of the JPEG stream.
    Context(&'a mut compress::Context),
}

/// Loads a JPEG image from bytes, a file, or a context.
pub fn load(input: Load_Input<'_>, options: Options) -> Result<Image, Error> {
    match input {
        Load_Input::Bytes(data) => return load_from_bytes(data, options),
        Load_Input::File(path) => return load_from_file(path, options),
        Load_Input::Context(ctx) => return load_from_context(ctx, options),
    }
}

/// Decodes a JPEG image from a compression context.
/// The context's seekability is retained for DNL handling.
pub fn load_from_context(ctx: &mut compress::Context, options: Options) -> Result<Image, Error> {
    let normalized = match image::normalize_options(options) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let is_memory = compress::is_memory_context(ctx);
    let mut seekable = is_memory;
    if !is_memory {
        match ctx.input.as_mut() {
            Some(stream) => {
                let modes = stream.query();
                seekable = modes.contains(compress::Stream_Mode::Seek);
            }
            None => seekable = false,
        }
    }
    let remaining = compress::read_remaining(ctx);
    if remaining.1 != compress::IoError::None {
        return Err(map_io_error(remaining.1));
    }
    let mut d = Decoder::default();
    d.data = remaining.0;
    d.pos = 0;
    d.seekable = seekable;
    d.is_memory = is_memory;
    d.arith_u = [1u8; 4];
    d.arith_kx = [5u8; 4];
    return load_from_decoder(&mut d, normalized);
}

/// Loads DCT coefficients from an in-memory byte slice.
pub fn load_coefficients_from_bytes(data: &[u8]) -> Result<DCT_Image, Error> {
    let mut ctx = compress::init_context_from_slice(data);
    let result = load_coefficients_from_context(&mut ctx);
    compress::destroy_context(&mut ctx);
    return result;
}

/// Loads DCT coefficients from a compression context.
pub fn load_coefficients_from_context(ctx: &mut compress::Context) -> Result<DCT_Image, Error> {
    let is_memory = compress::is_memory_context(ctx);
    let mut seekable = is_memory;
    if !is_memory {
        match ctx.input.as_mut() {
            Some(stream) => {
                let modes = stream.query();
                seekable = modes.contains(compress::Stream_Mode::Seek);
            }
            None => seekable = false,
        }
    }
    let remaining = compress::read_remaining(ctx);
    if remaining.1 != compress::IoError::None {
        return Err(map_io_error(remaining.1));
    }
    let mut d = Decoder::default();
    d.data = remaining.0;
    d.pos = 0;
    d.seekable = seekable;
    d.is_memory = is_memory;
    d.arith_u = [1u8; 4];
    d.arith_kx = [5u8; 4];
    d.keep_coefficients = true;
    let mut dct = DCT_Image::default();
    let mut img = Image::default();
    let decode_result = decode_stream(&mut d, &mut img, Options::NONE, Some(&mut dct.segments));
    let (frame_seen, _) = match decode_result {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if d.scans == 0 || !frame_seen {
        return Err(Error::Missing_Image_Data);
    }
    dct.width = img.width;
    dct.height = img.height;
    dct.precision = d.precision;
    dct.color_space = color_space(&d);
    dct.component_count = d.component_count;
    dct.hmax = d.hmax;
    dct.vmax = d.vmax;
    dct.mcux = d.mcux;
    dct.mcuy = d.mcuy;
    let mut i = 0usize;
    while i < d.component_count as usize {
        dct.components[i] = DCT_Component {
            id: d.components[i].id,
            h: d.components[i].h,
            v: d.components[i].v,
            quant_index: d.components[i].quant_index,
            blocks_w: d.components[i].blocks_w,
            blocks_h: d.components[i].blocks_h,
            stride: d.components[i].stride,
            rows: d.components[i].rows,
            coefficients: std::mem::take(&mut d.components[i].coefficients),
            quant: d.components[i].quant,
        };
        i += 1;
    }
    return Ok(dct);
}

/// Destroys decoded coefficients; ownership makes this a no-op.
pub fn destroy_coefficients(dct: &mut DCT_Image) {
    let empty = DCT_Image::default();
    *dct = empty;
    return;
}

/// Destroys a JPEG image; ownership makes this a no-op.
pub fn destroy(img: Option<Image>) {
    drop(img);
    return;
}

/// Destroys a JPEG image; ownership makes this a no-op.
pub fn destroy_image(img: Image) {
    drop(img);
    return;
}

fn load_from_decoder(d: &mut Decoder, options: Options) -> Result<Image, Error> {
    let mut img = Image::default();
    img.which = Which_File_Type::JPEG;
    let (frame_seen, early_done) = match decode_stream(d, &mut img, options, None) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if early_done {
        return Ok(img);
    }
    if d.scans == 0 {
        if frame_seen && options.contains(Options::do_not_decompress_image) {
            return Ok(img);
        }
        return Err(Error::Missing_Image_Data);
    }
    if d.hierarchical {
        match finish_frame(d) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        match finish_hierarchy(d, &mut img) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    match set_color_space(d, &mut img, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match produce_image(d, &mut img, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(img);
}

fn set_color_space(d: &Decoder, img: &mut Image, options: Options) -> Result<(), Error> {
    let space = color_space(d);
    if options.contains(Options::return_header)
        || options.contains(Options::return_metadata)
        || space == JPEG_Color_Space::CMYK
        || space == JPEG_Color_Space::YCCK
    {
        let info = get_info(img);
        info.color_space = space;
    }
    return Ok(());
}

fn get_info(img: &mut Image) -> &mut JPEG_Info {
    if img.metadata.is_none() {
        img.metadata = Some(JPEG_Info::default());
    }
    match img.metadata.as_mut() {
        Some(v) => return v,
        None => panic!("metadata was just created"),
    }
}

fn read_byte(d: &mut Decoder) -> Result<u8, Error> {
    if d.pos >= d.data.len() {
        return Err(Error::Unexpected_EOF);
    }
    let b = d.data[d.pos];
    d.pos += 1;
    return Ok(b);
}

fn read_slice_bytes(d: &mut Decoder, len: usize) -> Result<Vec<u8>, Error> {
    if d.pos + len > d.data.len() {
        return Err(Error::Unexpected_EOF);
    }
    let out = d.data[d.pos..d.pos + len].to_vec();
    d.pos += len;
    return Ok(out);
}

fn read_u16be_data(d: &mut Decoder) -> Result<u16, Error> {
    let hi = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let lo = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return Ok(((hi as u16) << 8) | (lo as u16));
}

fn skip_bytes(d: &mut Decoder, len: usize) -> Result<(), Error> {
    if d.pos + len > d.data.len() {
        return Err(Error::Unexpected_EOF);
    }
    d.pos += len;
    return Ok(());
}

fn read_length(d: &mut Decoder) -> Result<usize, Error> {
    let raw = match read_u16be_data(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if raw < 2 {
        return Err(Error::Corrupt);
    }
    return Ok(raw as usize - 2);
}

fn read_segment(d: &mut Decoder) -> Result<Vec<u8>, Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return read_slice_bytes(d, length);
}

fn skip_segment(d: &mut Decoder) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return skip_bytes(d, length);
}

fn bytes_to_string(data: &[u8]) -> String {
    match std::str::from_utf8(data) {
        Ok(v) => return v.to_string(),
        Err(_) => {
            let mut out = String::with_capacity(data.len());
            let mut i = 0usize;
            while i < data.len() {
                out.push(data[i] as char);
                i += 1;
            }
            return out;
        }
    }
}

fn decode_stream(
    d: &mut Decoder,
    img: &mut Image,
    options: Options,
    mut segments: Option<&mut Vec<Segment>>,
) -> Result<(bool, bool), Error> {
    let first = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let soi = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if first != 0xFF || soi != JPEG_Marker::SOI.value() {
        return Err(Error::Invalid_Signature);
    }
    let mut frame_seen = false;
    loop {
        let b = match read_byte(d) {
            Ok(v) => v,
            Err(err) => {
                if d.scans > 0 {
                    break;
                }
                return Err(err);
            }
        };
        if b != 0xFF {
            continue;
        }
        let mut marker_byte: u8 = 0xFF;
        while marker_byte == 0xFF {
            marker_byte = match read_byte(d) {
                Ok(v) => v,
                Err(err) => {
                    if d.scans > 0 {
                        return Ok((frame_seen, false));
                    }
                    return Err(err);
                }
            };
        }
        let marker = JPEG_Marker(marker_byte);
        if marker_byte == 0x00 {
            continue;
        } else if marker == JPEG_Marker::SOI {
            return Err(Error::Duplicate_SOI_Marker);
        } else if marker == JPEG_Marker::EOI {
            break;
        } else if (marker_byte >= JPEG_Marker::RST0.value()
            && marker_byte <= JPEG_Marker::RST7.value())
            || marker == JPEG_Marker::TEM
        {
            continue;
        } else if (marker_byte >= JPEG_Marker::APP0.value()
            && marker_byte <= JPEG_Marker::APP15.value())
            || marker == JPEG_Marker::COM
        {
            if let Some(list) = segments.as_deref_mut() {
                let segment = match read_segment(d) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                if marker == JPEG_Marker::APP0 {
                    match parse_app0(d, img, &segment, Options::NONE) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else if marker == JPEG_Marker::APP14 {
                    parse_app14(d, &segment);
                }
                list.push(Segment {
                    marker,
                    payload: segment,
                });
                continue;
            }
            if marker == JPEG_Marker::APP0 {
                let segment = match read_segment(d) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                match parse_app0(d, img, &segment, options) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            } else if marker == JPEG_Marker::APP1 {
                if !options.contains(Options::return_metadata) {
                    match skip_segment(d) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    continue;
                }
                let segment = match read_segment(d) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                match parse_app1(img, &segment) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            } else if marker == JPEG_Marker::APP14 {
                let segment = match read_segment(d) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                parse_app14(d, &segment);
            } else if marker == JPEG_Marker::COM {
                if !options.contains(Options::return_metadata) {
                    match skip_segment(d) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    continue;
                }
                let segment = match read_segment(d) {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let info = get_info(img);
                info.comments.push(bytes_to_string(&segment));
            } else {
                match skip_segment(d) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
        } else if marker == JPEG_Marker::DQT {
            match parse_quantization(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if marker == JPEG_Marker::DHT {
            match parse_huffman(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if marker == JPEG_Marker::DAC {
            match parse_arithmetic_conditioning(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if marker == JPEG_Marker::DRI {
            let length = match read_length(d) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if length < 2 {
                return Err(Error::Corrupt);
            }
            let interval = match read_u16be_data(d) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            d.restart_interval = interval as i32;
            match skip_bytes(d, length - 2) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if is_sof_marker(marker) {
            if d.keep_coefficients {
                if frame_seen {
                    return Err(Error::Unsupported_Frame_Type);
                }
                if !(marker == JPEG_Marker::SOF0
                    || marker == JPEG_Marker::SOF1
                    || marker == JPEG_Marker::SOF2
                    || marker == JPEG_Marker::SOF9
                    || marker == JPEG_Marker::SOF10)
                {
                    return Err(Error::Unsupported_Frame_Type);
                }
                match parse_frame(d, img, marker, Options::NONE) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                frame_seen = true;
                continue;
            }
            if frame_seen && !d.hierarchical {
                return Err(Error::Multiple_SOS_Markers);
            }
            match finish_frame(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            match parse_frame(d, img, marker, options) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            match set_color_space(d, img, options) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            frame_seen = true;
            if options.contains(Options::do_not_decompress_image) {
                if d.hierarchical {
                    img.width = d.final_width;
                    img.height = d.final_height;
                    img.channels = d.reference_count;
                }
                if !options.contains(Options::return_metadata) {
                    return Ok((frame_seen, true));
                }
            }
        } else if marker == JPEG_Marker::DHP {
            if d.keep_coefficients {
                return Err(Error::Unsupported_Frame_Type);
            }
            if frame_seen || d.hierarchical {
                return Err(Error::Corrupt);
            }
            match parse_hierarchy(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if marker == JPEG_Marker::EXP {
            if d.keep_coefficients {
                return Err(Error::Unsupported_Frame_Type);
            }
            if !d.hierarchical {
                return Err(Error::Corrupt);
            }
            match parse_expand(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else if marker == JPEG_Marker::SOS {
            if !frame_seen {
                return Err(Error::Encountered_SOS_Before_SOF);
            }
            if options.contains(Options::do_not_decompress_image) {
                match set_color_space(d, img, options) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                return Ok((frame_seen, true));
            }
            match parse_scan(d, img) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else {
            match skip_segment(d) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok((frame_seen, false));
}

fn is_sof_marker(marker: JPEG_Marker) -> bool {
    let v = marker.value();
    return (v >= JPEG_Marker::SOF0.value() && v <= JPEG_Marker::SOF3.value())
        || (v >= JPEG_Marker::SOF5.value() && v <= JPEG_Marker::SOF7.value())
        || (v >= JPEG_Marker::SOF9.value() && v <= JPEG_Marker::SOF11.value())
        || (v >= JPEG_Marker::SOF13.value() && v <= JPEG_Marker::SOF15.value());
}

fn read_u16be(b: &[u8]) -> u16 {
    return ((b[0] as u16) << 8) | (b[1] as u16);
}

fn parse_app0(
    d: &mut Decoder,
    img: &mut Image,
    segment: &[u8],
    options: Options,
) -> Result<(), Error> {
    if segment.len() < 5 || segment[4] != 0 {
        return Ok(());
    }
    let ident = &segment[..4];
    if ident == image::JFIF_MAGIC {
        d.jfif = true;
        if !options.contains(Options::return_metadata) || segment.len() < 14 {
            return Ok(());
        }
        let x_thumbnail = segment[12] as i32;
        let y_thumbnail = segment[13] as i32;
        let pixels = x_thumbnail * y_thumbnail;
        let rest = &segment[14..];
        let mut app0 = image::JFIF_APP0::default();
        app0.version = read_u16be(&segment[5..]);
        app0.units = image::JFIF_Unit(segment[7]);
        app0.x_density = read_u16be(&segment[8..]);
        app0.y_density = read_u16be(&segment[10..]);
        app0.x_thumbnail = x_thumbnail as u8;
        app0.y_thumbnail = y_thumbnail as u8;
        if pixels > 0 {
            if rest.len() >= (pixels * 3) as usize {
                app0.thumbnail = rest[..(pixels * 3) as usize].to_vec();
            } else if rest.len() >= pixels as usize {
                app0.thumbnail = rest[..pixels as usize].to_vec();
                app0.greyscale_thumbnail = true;
            }
        }
        let info = get_info(img);
        info.jfif_app0 = Some(app0);
    } else if ident == image::JFXX_MAGIC {
        if !options.contains(Options::return_metadata) || segment.len() < 6 {
            return Ok(());
        }
        let mut app0 = image::JFXX_APP0::default();
        app0.extension_code = image::JFXX_Extension_Code(segment[5]);
        if app0.extension_code == image::JFXX_Extension_Code::Thumbnail_JPEG {
            app0.thumbnail = segment[6..].to_vec();
        } else if app0.extension_code == image::JFXX_Extension_Code::Thumbnail_3_Byte_RGB {
            if segment.len() < 8 {
                return Ok(());
            }
            app0.x_thumbnail = segment[6];
            app0.y_thumbnail = segment[7];
            let size = app0.x_thumbnail as usize * app0.y_thumbnail as usize * 3;
            if segment.len() - 8 < size {
                return Ok(());
            }
            app0.thumbnail = segment[8..8 + size].to_vec();
        } else {
            return Ok(());
        }
        let info = get_info(img);
        info.jfxx_app0 = Some(app0);
    }
    return Ok(());
}

fn parse_app1(img: &mut Image, segment: &[u8]) -> Result<(), Error> {
    if segment.len() < 6 || segment[4] != 0 || segment[..4] != image::EXIF_MAGIC {
        return Ok(());
    }
    let info = get_info(img);
    let data = &segment[6..];
    let mut exif = Exif::default();
    if data.len() >= 4 && data[0] == b'M' && data[1] == b'M' {
        if data[2] != 0 || data[3] != 42 {
            return Ok(());
        }
        exif.byte_order = Exif_Byte_Order::big_endian;
    } else if data.len() >= 4 && data[0] == b'I' && data[1] == b'I' {
        if data[2] != 42 || data[3] != 0 {
            return Ok(());
        }
        exif.byte_order = Exif_Byte_Order::little_endian;
    } else {
        return Ok(());
    }
    exif.data = data.to_vec();
    info.exif.push(exif);
    return Ok(());
}

fn parse_app14(d: &mut Decoder, segment: &[u8]) {
    if segment.len() >= 12 && &segment[..5] == b"Adobe" {
        d.adobe = true;
        d.adobe_transform = segment[11];
    }
    return;
}

fn setup_geometry(d: &mut Decoder, img: &mut Image, height: i32) -> Result<(), Error> {
    let width = img.width;
    if width < 0 || height < 0 || (width as i64) * (height as i64) > image::MAX_DIMENSIONS as i64 {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    let unit = if d.lossless { 1 } else { BLOCK_SIZE as i32 };
    d.mcux = (width + unit * d.hmax - 1) / (unit * d.hmax);
    d.mcuy = (height + unit * d.vmax - 1) / (unit * d.vmax);
    let mut i = 0usize;
    while i < d.component_count as usize {
        let c = &mut d.components[i];
        c.width = (width * c.h + d.hmax - 1) / d.hmax;
        c.height = (height * c.v + d.vmax - 1) / d.vmax;
        c.stride = d.mcux * c.h;
        c.rows = d.mcuy * c.v;
        if d.lossless {
            c.blocks_w = c.width;
            c.blocks_h = c.height;
            c.plane_stride = c.stride;
        } else {
            c.blocks_w = (c.width + 7) / 8;
            c.blocks_h = (c.height + 7) / 8;
            c.plane_stride = c.blocks_w * BLOCK_SIZE as i32;
        }
        i += 1;
    }
    img.height = height;
    return Ok(());
}

fn parse_frame(
    d: &mut Decoder,
    img: &mut Image,
    marker: JPEG_Marker,
    options: Options,
) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let precision = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let height = match read_u16be_data(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let width = match read_u16be_data(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let components = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    if (options.contains(Options::return_header) || options.contains(Options::return_metadata))
        && (!d.hierarchical || d.scans == 0)
    {
        let info = get_info(img);
        info.frame_type = marker;
    }
    if marker == JPEG_Marker::SOF5
        || marker == JPEG_Marker::SOF6
        || marker == JPEG_Marker::SOF7
        || marker == JPEG_Marker::SOF13
        || marker == JPEG_Marker::SOF14
        || marker == JPEG_Marker::SOF15
    {
        if !d.hierarchical {
            return Err(Error::Unsupported_Frame_Type);
        }
        if d.scans == 0 {
            return Err(Error::Corrupt);
        }
    }
    let differential = (marker.value() >= JPEG_Marker::SOF5.value()
        && marker.value() <= JPEG_Marker::SOF7.value())
        || marker.value() >= JPEG_Marker::SOF13.value();
    let lossless = marker == JPEG_Marker::SOF3
        || marker == JPEG_Marker::SOF7
        || marker == JPEG_Marker::SOF11
        || marker == JPEG_Marker::SOF15;
    if lossless {
        if precision < 2 || precision > 16 {
            return Err(Error::Invalid_Frame_Bit_Depth_Combo);
        }
    } else if marker == JPEG_Marker::SOF0 {
        if precision != 8 {
            return Err(Error::Invalid_Frame_Bit_Depth_Combo);
        }
    } else if precision != 8 && precision != 12 {
        return Err(Error::Invalid_Frame_Bit_Depth_Combo);
    }
    if width == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    if components < 1 || components > MAX_COMPONENTS as i32 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if length < 6 + 3 * (components as usize) {
        return Err(Error::Corrupt);
    }
    if d.hierarchical {
        if precision != d.precision {
            return Err(Error::Invalid_Frame_Bit_Depth_Combo);
        }
        if width > d.final_width || (d.final_height > 0 && height > d.final_height) {
            return Err(Error::Invalid_Image_Dimensions);
        }
        if differential {
            if d.hier_lossless && !lossless {
                return Err(Error::Corrupt);
            }
        } else {
            if d.scans > 0 && d.hier_lossless != lossless {
                return Err(Error::Corrupt);
            }
            d.hier_lossless = lossless;
            if d.expand_h || d.expand_v {
                return Err(Error::Corrupt);
            }
        }
    }
    d.hmax = 1;
    d.vmax = 1;
    let mut i = 0usize;
    while i < components as usize {
        let id = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let sampling = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let quant_index = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        {
            let c = &mut d.components[i];
            c.id = id;
            c.h = (sampling >> 4) as i32;
            c.v = (sampling & 15) as i32;
            c.quant_index = quant_index;
            if c.h < 1 || c.h > 4 || c.v < 1 || c.v > 4 {
                return Err(Error::Invalid_Sampling_Factor);
            }
            if c.quant_index > 3 {
                return Err(Error::Invalid_Quantization_Table_Index);
            }
        }
        let mut j = 0usize;
        while j < i {
            if d.components[j].id == id {
                return Err(Error::Invalid_Component);
            }
            j += 1;
        }
        if d.hierarchical {
            let r_index = match find_reference(d, id) {
                Some(v) => v,
                None => return Err(Error::Invalid_Component),
            };
            let r = &mut d.references[r_index];
            let plane_present = !r.plane.is_empty();
            if r.closed || (differential && !plane_present) || (!differential && plane_present) {
                return Err(Error::Invalid_Component);
            }
            r.closed = differential && lossless && !d.hier_lossless;
        }
        if d.components[i].h > d.hmax {
            d.hmax = d.components[i].h;
        }
        if d.components[i].v > d.vmax {
            d.vmax = d.components[i].v;
        }
        i += 1;
    }
    match skip_bytes(d, length - 6 - 3 * components as usize) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    d.component_count = components;
    d.progressive = marker == JPEG_Marker::SOF2
        || marker == JPEG_Marker::SOF6
        || marker == JPEG_Marker::SOF10
        || marker == JPEG_Marker::SOF14;
    d.lossless = lossless;
    d.arithmetic = marker.value() >= JPEG_Marker::SOF9.value();
    d.differential = differential;
    d.precision = precision;
    d.wide = lossless || precision != 8 || d.hierarchical;
    d.dc_limit = if precision == 8 && !differential {
        11
    } else {
        15
    };
    d.frame_open = true;
    img.width = width;
    img.height = 0;
    img.depth = if precision <= 8 { 8 } else { 16 };
    img.channels = components;
    if differential {
        d.frame_expand_h = d.expand_h;
        d.frame_expand_v = d.expand_v;
        d.expand_h = false;
        d.expand_v = false;
    }
    if height == 0 {
        d.height_from_dnl = true;
        return Ok(());
    }
    return setup_geometry(d, img, height);
}

fn find_reference(d: &Decoder, id: u8) -> Option<usize> {
    let mut i = 0usize;
    while i < d.reference_count as usize {
        if d.references[i].id == id {
            return Some(i);
        }
        i += 1;
    }
    return None;
}

fn parse_hierarchy(d: &mut Decoder) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let precision = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let height = match read_u16be_data(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let width = match read_u16be_data(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let components = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    if precision < 2 || precision > 16 {
        return Err(Error::Invalid_Frame_Bit_Depth_Combo);
    }
    if width == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    let h_for_size = if height > 1 { height } else { 1 };
    if (width as i64) * (h_for_size as i64) > image::MAX_DIMENSIONS as i64 {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    if components < 1 || components > MAX_COMPONENTS as i32 {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if length < 6 + 3 * components as usize {
        return Err(Error::Corrupt);
    }
    d.final_hmax = 1;
    d.final_vmax = 1;
    let mut i = 0usize;
    while i < components as usize {
        let id = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let sampling = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        match read_byte(d) {
            Ok(_) => {}
            Err(err) => return Err(err),
        }
        {
            let r = &mut d.references[i];
            r.id = id;
            r.h = (sampling >> 4) as i32;
            r.v = (sampling & 15) as i32;
            if r.h < 1 || r.h > 4 || r.v < 1 || r.v > 4 {
                return Err(Error::Invalid_Sampling_Factor);
            }
        }
        let mut j = 0usize;
        while j < i {
            if d.references[j].id == id {
                return Err(Error::Invalid_Component);
            }
            j += 1;
        }
        if d.references[i].h > d.final_hmax {
            d.final_hmax = d.references[i].h;
        }
        if d.references[i].v > d.final_vmax {
            d.final_vmax = d.references[i].v;
        }
        i += 1;
    }
    match skip_bytes(d, length - 6 - 3 * components as usize) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    d.hierarchical = true;
    d.precision = precision;
    d.final_width = width;
    d.final_height = height;
    d.reference_count = components;
    return Ok(());
}

fn parse_expand(d: &mut Decoder) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if length < 1 {
        return Err(Error::Corrupt);
    }
    let e = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if e & 0xEE != 0 {
        return Err(Error::Corrupt);
    }
    d.expand_h = e >> 4 != 0;
    d.expand_v = e & 1 != 0;
    return skip_bytes(d, length - 1);
}

fn parse_arithmetic_conditioning(d: &mut Decoder) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if length % 2 != 0 {
        return Err(Error::Corrupt);
    }
    let mut i = 0usize;
    while i < length / 2 {
        let tb = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let cs = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let class = tb >> 4;
        let table = tb & 15;
        if class > 1 || table > 3 {
            return Err(Error::Corrupt);
        }
        if class == 0 {
            let l = cs & 15;
            let u = cs >> 4;
            if l > u {
                return Err(Error::Corrupt);
            }
            d.arith_l[table as usize] = l;
            d.arith_u[table as usize] = u;
        } else {
            if cs < 1 || cs > 63 {
                return Err(Error::Corrupt);
            }
            d.arith_kx[table as usize] = cs;
        }
        i += 1;
    }
    return Ok(());
}

fn scan_for_dnl(data: &[u8], state: &mut usize, nl: &mut [u8; 4]) -> Result<bool, Error> {
    let mut bi = 0usize;
    while bi < data.len() {
        let b = data[bi];
        if *state == 0 {
            if b == 0xFF {
                *state = 1;
            }
        } else if *state == 1 {
            if b == 0xFF {
            } else if b == 0x00
                || (b >= JPEG_Marker::RST0.value() && b <= JPEG_Marker::RST7.value())
            {
                *state = 0;
            } else if b == JPEG_Marker::DNL.value() {
                *state = 2;
            } else {
                return Err(Error::Missing_DNL_Marker);
            }
        } else {
            nl[*state - 2] = b;
            *state += 1;
            if *state == 6 {
                return Ok(true);
            }
        }
        bi += 1;
    }
    return Ok(false);
}

fn find_dnl_height(d: &mut Decoder) -> Result<i32, Error> {
    if !d.is_memory && !d.seekable {
        return Err(Error::DNL_Requires_Seekable_Stream);
    }
    let mut state = 0usize;
    let mut nl = [0u8; 4];
    let tail = d.data[d.pos..].to_vec();
    let done = match scan_for_dnl(&tail, &mut state, &mut nl) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if !done {
        return Err(Error::Missing_DNL_Marker);
    }
    let marker_len = ((nl[0] as u16) << 8) | (nl[1] as u16);
    if marker_len != 4 {
        return Err(Error::Corrupt);
    }
    let height = ((nl[2] as u16) << 8) | (nl[3] as u16);
    if height == 0 {
        return Err(Error::Invalid_Image_Dimensions);
    }
    return Ok(height as i32);
}

fn parse_scan(d: &mut Decoder, img: &mut Image) -> Result<(), Error> {
    let length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let count = match read_byte(d) {
        Ok(v) => v as usize,
        Err(err) => return Err(err),
    };
    if count < 1 || count > d.component_count as usize {
        return Err(Error::Invalid_Number_Of_Channels);
    }
    if length < 4 + 2 * count {
        return Err(Error::Corrupt);
    }
    let mut scan_indices = [0usize; MAX_COMPONENTS];
    let mut i = 0usize;
    while i < count {
        let id = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let tables = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let mut found = false;
        let mut ci = 0usize;
        while ci < d.component_count as usize {
            if d.components[ci].id == id {
                scan_indices[i] = ci;
                found = true;
            }
            ci += 1;
        }
        if !found {
            return Err(Error::Invalid_Component);
        }
        let mut j = 0usize;
        while j < i {
            if scan_indices[j] == scan_indices[i] {
                return Err(Error::Invalid_Component);
            }
            j += 1;
        }
        let dc_table = tables >> 4;
        let ac_table = tables & 15;
        if dc_table > 3 || ac_table > 3 {
            return Err(Error::Invalid_Huffman_Table_Index);
        }
        d.components[scan_indices[i]].dc_table = dc_table;
        d.components[scan_indices[i]].ac_table = ac_table;
        i += 1;
    }
    let mut ss = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let mut se = match read_byte(d) {
        Ok(v) => v as i32,
        Err(err) => return Err(err),
    };
    let a = match read_byte(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let mut ah = (a >> 4) as i32;
    let mut al = (a & 15) as i32;
    match skip_bytes(d, length - 4 - 2 * count) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if d.lossless {
        let lowest = if d.differential { 0 } else { 1 };
        let highest = if d.differential { 0 } else { 7 };
        if ss < lowest || ss > highest || se != 0 || ah != 0 || al >= d.precision {
            return Err(Error::Invalid_Scan_Parameters);
        }
    } else if d.progressive {
        if ss == 0 && se != 0 {
            return Err(Error::Invalid_Scan_Parameters);
        }
        if ss > 0 && (count != 1 || se < ss || se > 63) {
            return Err(Error::Invalid_Scan_Parameters);
        }
        if ah > 13 || al > 13 {
            return Err(Error::Invalid_Scan_Parameters);
        }
    } else {
        ss = 0;
        se = 63;
        ah = 0;
        al = 0;
    }
    if count > 1 {
        let mut blocks = 0i32;
        let mut k = 0usize;
        while k < count {
            let c = &d.components[scan_indices[k]];
            blocks += c.h * c.v;
            k += 1;
        }
        if blocks > 10 {
            return Err(Error::Invalid_Scan_Parameters);
        }
    }
    if d.height_from_dnl && img.height == 0 {
        let height = match find_dnl_height(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        match setup_geometry(d, img, height) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    if d.lossless && d.restart_interval > 0 {
        let per_row = if count > 1 {
            d.mcux
        } else {
            d.components[scan_indices[0]].width
        };
        if per_row == 0 || d.restart_interval % per_row != 0 {
            return Err(Error::Invalid_Scan_Parameters);
        }
    }
    let needs_dc = !d.arithmetic && (!d.progressive || (ss == 0 && ah == 0));
    let needs_ac = !d.arithmetic && !d.lossless && (!d.progressive || ss > 0);
    let mut k = 0usize;
    while k < count {
        let c = &mut d.components[scan_indices[k]];
        if needs_dc && !d.huffman[0][c.dc_table as usize].defined {
            return Err(Error::Missing_Huffman_Table);
        }
        if needs_ac && !d.huffman[1][c.ac_table as usize].defined {
            return Err(Error::Missing_Huffman_Table);
        }
        if !d.lossless && !c.quant_latched {
            let qi = c.quant_index as usize;
            if !d.quant_defined[qi] {
                return Err(Error::Missing_Quantization_Table);
            }
            c.quant = d.quant[qi];
            c.quant_latched = true;
        }
        k += 1;
    }
    if d.lossless && !d.arithmetic && d.components[0].plane16.is_empty() {
        let mut samples: i64 = 0;
        let mut ci = 0usize;
        while ci < d.component_count as usize {
            samples += d.components[ci].width as i64 * d.components[ci].height as i64;
            ci += 1;
        }
        let remaining = (d.data.len() - d.pos) as i64;
        if remaining < (samples + 7) / 8 {
            return Err(Error::Missing_Image_Data);
        }
    }
    let mut ci = 0usize;
    while ci < d.component_count as usize {
        let c = &mut d.components[ci];
        if d.lossless {
            if c.plane16.is_empty() {
                let len = (c.stride * c.rows) as usize;
                c.plane16 = vec![0u16; len];
            }
        } else if d.progressive || d.keep_coefficients {
            if c.coefficients.is_empty() {
                let len = (c.stride * c.rows) as usize * COEFFICIENT_COUNT;
                c.coefficients = vec![0i16; len];
            }
        } else if d.wide {
            if c.plane16.is_empty() {
                let len = (c.plane_stride * c.blocks_h * BLOCK_SIZE as i32) as usize;
                c.plane16 = vec![0u16; len];
            }
        } else if c.plane.is_empty() {
            let len = (c.plane_stride * c.blocks_h * BLOCK_SIZE as i32) as usize;
            c.plane = vec![0u8; len];
        }
        ci += 1;
    }
    if d.lossless {
        match decode_scan_lossless(d, &scan_indices[..count], ss, al) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    } else {
        match decode_scan(d, &scan_indices[..count], ss, se, ah, al) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    d.scans += 1;
    return Ok(());
}

fn parse_quantization(d: &mut Decoder) -> Result<(), Error> {
    let mut length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    while length > 0 {
        let pq_tq = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let precision = (pq_tq >> 4) as i32;
        let index = pq_tq & 15;
        if precision > 1 {
            return Err(Error::Invalid_Quantization_Table_Precision);
        }
        if index > 3 {
            return Err(Error::Invalid_Quantization_Table_Index);
        }
        let size = 1 + COEFFICIENT_COUNT * (precision as usize + 1);
        if length < size {
            return Err(Error::Corrupt);
        }
        if precision == 1 {
            let bytes = match read_slice_bytes(d, COEFFICIENT_COUNT * 2) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let mut k = 0usize;
            while k < COEFFICIENT_COUNT {
                let value = ((bytes[k * 2] as u16) << 8) | (bytes[k * 2 + 1] as u16);
                d.quant[index as usize][zigzag[k] as usize] = value;
                k += 1;
            }
        } else {
            let bytes = match read_slice_bytes(d, COEFFICIENT_COUNT) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let mut k = 0usize;
            while k < COEFFICIENT_COUNT {
                d.quant[index as usize][zigzag[k] as usize] = bytes[k] as u16;
                k += 1;
            }
        }
        d.quant_defined[index as usize] = true;
        length -= size;
    }
    return Ok(());
}

fn parse_huffman(d: &mut Decoder) -> Result<(), Error> {
    let mut length = match read_length(d) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    while length > 0 {
        if length < 17 {
            return Err(Error::Corrupt);
        }
        let tc_th = match read_byte(d) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let class = tc_th >> 4;
        let index = tc_th & 15;
        if class > 1 {
            return Err(Error::Invalid_Huffman_Coefficient_Type);
        }
        if index > 3 {
            return Err(Error::Invalid_Huffman_Table_Index);
        }
        let lengths = match read_slice_bytes(d, 16) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let mut counts = [0i32; 17];
        let mut total = 0usize;
        let mut i = 0usize;
        while i < 16 {
            counts[i + 1] = lengths[i] as i32;
            total += lengths[i] as usize;
            i += 1;
        }
        if total > 256 {
            return Err(Error::Huffman_Symbols_Exceeds_Max);
        }
        if length < 17 + total {
            return Err(Error::Corrupt);
        }
        let symbols = match read_slice_bytes(d, total) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let table = &mut d.huffman[class as usize][index as usize];
        if !build_huffman(table, counts, &symbols) {
            return Err(Error::Invalid_Huffman_Table);
        }
        length -= 17 + total;
    }
    return Ok(());
}

fn build_huffman(t: &mut Huffman_Table, counts: [i32; 17], symbols: &[u8]) -> bool {
    *t = Huffman_Table::default();
    let mut si = 0usize;
    while si < symbols.len() && si < 256 {
        t.symbols[si] = symbols[si];
        si += 1;
    }
    let mut code: i32 = 0;
    let mut index: i32 = 0;
    let mut length = 1usize;
    while length <= 16 {
        let n = counts[length];
        t.max_code[length] = -1;
        if code + n > (1i32 << (length as u32)) {
            return false;
        }
        if n > 0 {
            t.value_offset[length] = index - code;
            if (length as u32) <= HUFFMAN_LOOKAHEAD {
                let shift = HUFFMAN_LOOKAHEAD - length as u32;
                let mut ii = 0i32;
                while ii < n {
                    let first = (code + ii) << shift;
                    let mut j: i32 = 0;
                    while j < (1i32 << shift) {
                        let sym_index = (index + ii) as usize;
                        let sym = if sym_index < symbols.len() {
                            symbols[sym_index]
                        } else {
                            0
                        };
                        t.lookup[(first + j) as usize] = ((length as u16) << 8) | (sym as u16);
                        j += 1;
                    }
                    ii += 1;
                }
            }
            code += n;
            index += n;
            t.max_code[length] = code - 1;
        }
        code <<= 1;
        length += 1;
    }
    t.defined = true;
    return true;
}

const NATURAL_TO_ZIGZAG: [u8; COEFFICIENT_COUNT] = [
    0, 1, 5, 6, 14, 15, 27, 28, 2, 4, 7, 13, 16, 26, 29, 42, 3, 8, 12, 17, 25, 30, 41, 43, 9, 11,
    18, 24, 31, 40, 44, 53, 10, 19, 23, 32, 39, 45, 52, 54, 20, 22, 33, 38, 46, 51, 55, 60, 21, 34,
    37, 47, 50, 56, 59, 61, 35, 36, 48, 49, 57, 58, 62, 63,
];

fn next_byte(d: &mut Decoder) -> u64 {
    while !d.stopped {
        if d.pos >= d.data.len() {
            d.stopped = true;
            break;
        }
        let b = d.data[d.pos];
        if b != 0xFF {
            d.pos += 1;
            return b as u64;
        }
        if d.pos + 1 >= d.data.len() {
            d.pos += 1;
            d.stopped = true;
            break;
        }
        let b2 = d.data[d.pos + 1];
        if b2 == 0x00 {
            d.pos += 2;
            return 0xFF;
        } else if b2 == 0xFF {
            d.pos += 1;
        } else {
            d.stopped = true;
        }
    }
    return 0;
}

fn fill_bits(d: &mut Decoder) {
    while d.count <= 56 {
        let b = next_byte(d);
        d.bits |= b << (56 - d.count);
        d.count += 8;
    }
    return;
}

fn get_bits(d: &mut Decoder, n: u32) -> i32 {
    if n == 0 {
        return 0;
    }
    if d.count < n {
        fill_bits(d);
    }
    let v = (d.bits >> (64 - n)) as i32;
    d.bits <<= n;
    d.count -= n;
    return v;
}

fn get_bit(d: &mut Decoder) -> u64 {
    if d.count == 0 {
        fill_bits(d);
    }
    let v = d.bits >> 63;
    d.bits <<= 1;
    d.count -= 1;
    return v;
}

fn receive_extend(d: &mut Decoder, s: u32) -> i32 {
    if s == 0 {
        return 0;
    }
    let v = get_bits(d, s);
    if v < (1i32 << (s - 1)) {
        return v - (1i32 << s) + 1;
    }
    return v;
}

fn decode_huffman(d: &mut Decoder, t: &Huffman_Table) -> i32 {
    if d.count < 16 {
        fill_bits(d);
    }
    let entry = t.lookup[(d.bits >> (64 - HUFFMAN_LOOKAHEAD)) as usize];
    if entry != 0 {
        let length = (entry >> 8) as u32;
        d.bits <<= length;
        d.count -= length;
        return (entry & 0xFF) as i32;
    }
    let mut length = HUFFMAN_LOOKAHEAD + 1;
    while length <= 16 {
        let code = (d.bits >> (64 - length)) as i32;
        if code <= t.max_code[length as usize] {
            d.bits <<= length;
            d.count -= length;
            let idx = ((code + t.value_offset[length as usize]) & 0xFF) as usize;
            return t.symbols[idx] as i32;
        }
        length += 1;
    }
    d.bits <<= 16;
    d.count -= 16;
    return -1;
}

fn arith_fill(d: &mut Decoder) {
    while d.arith_ct <= 24 {
        let b: u64;
        if !d.stopped && d.pos < d.data.len() && d.data[d.pos] != 0xFF {
            b = d.data[d.pos] as u64;
            d.pos += 1;
        } else {
            b = next_byte(d);
        }
        d.arith_c |= b << (24 - d.arith_ct);
        d.arith_ct += 8;
    }
    return;
}

fn arith_reset(d: &mut Decoder, scan: &[usize]) {
    let mut i = 0usize;
    while i < scan.len() {
        let ci = scan[i];
        let dc_table = d.components[ci].dc_table as usize;
        let ac_table = d.components[ci].ac_table as usize;
        d.dc_stats[dc_table] = [0u8; ARITH_DC_BINS];
        d.ac_stats[ac_table] = [0u8; ARITH_AC_BINS];
        d.components[ci].dc_context = 0;
        i += 1;
    }
    d.arith_c = 0;
    d.arith_ct = 0;
    arith_fill(d);
    d.arith_c <<= 16;
    d.arith_ct -= 16;
    d.arith_a = 0x10000;
    return;
}

fn arith_decode(d: &mut Decoder, st: &mut u8) -> i32 {
    let s = *st;
    let e = ARITH_STATES[s as usize];
    let mut a = d.arith_a - e.qe;
    let mut bit = (s >> 7) as i32;
    if ((d.arith_c >> 32) as u32) < a {
        if a >= 0x8000 {
            d.arith_a = a;
            return bit;
        }
        if a < e.qe {
            bit ^= 1;
            *st = e.lps;
        } else {
            *st = e.mps;
        }
    } else {
        d.arith_c -= (a as u64) << 32;
        if a < e.qe {
            *st = e.mps;
        } else {
            bit ^= 1;
            *st = e.lps;
        }
        a = e.qe;
    }
    let shift = a.leading_zeros() - 16;
    if d.arith_ct < shift {
        arith_fill(d);
    }
    d.arith_c <<= shift;
    d.arith_ct -= shift;
    d.arith_a = a << shift;
    return bit;
}

fn arith_decode_fixed(d: &mut Decoder) -> i32 {
    let mut st = 0u8;
    return arith_decode(d, &mut st);
}

fn arith_bounds(d: &Decoder, table: u8) -> (i32, i32) {
    let l = d.arith_l[table as usize];
    let mut lower = 0i32;
    if l > 0 {
        lower = 1i32 << (l - 1);
    }
    let upper = 1i32 << d.arith_u[table as usize];
    return (lower, upper);
}

fn arith_category(v: i32, lower: i32, upper: i32) -> i32 {
    let m = v.abs();
    if m <= lower {
        return 0;
    }
    return (if m <= upper { 1 } else { 3 }) + (if v < 0 { 1 } else { 0 });
}

fn arith_magnitude(d: &mut Decoder, stats: &mut [u8], x2: usize) -> (i32, bool) {
    let mut m: i32 = 2;
    let mut st = x2;
    while arith_decode(d, &mut stats[st]) != 0 {
        m <<= 1;
        st += 1;
        if st == x2 + 14 {
            return (0, false);
        }
    }
    st += 14;
    let mut sz = m;
    let mut bit = m >> 1;
    while bit != 0 {
        if arith_decode(d, &mut stats[st]) != 0 {
            sz |= bit;
        }
        bit >>= 1;
    }
    return (sz, true);
}

fn arith_decode_difference(d: &mut Decoder, stats: &mut [u8], s0: usize, x1: usize) -> (i32, bool) {
    if arith_decode(d, &mut stats[s0]) == 0 {
        return (0, true);
    }
    let sign = arith_decode(d, &mut stats[s0 + 1]);
    let mut sz: i32 = 0;
    if arith_decode(d, &mut stats[s0 + 2 + sign as usize]) != 0 {
        sz = 1;
        if arith_decode(d, &mut stats[x1]) != 0 {
            let mag = arith_magnitude(d, stats, x1 + 1);
            if !mag.1 {
                return (0, false);
            }
            sz = mag.0;
        }
    }
    let v = sz + 1;
    if sign != 0 {
        return (-v, true);
    }
    return (v, true);
}

fn arith_decode_dc(d: &mut Decoder, ci: usize) -> (i32, bool) {
    let table = d.components[ci].dc_table as usize;
    let context = d.components[ci].dc_context as usize;
    let mut stats = d.dc_stats[table];
    let result = arith_decode_difference(d, &mut stats, context, 20);
    d.dc_stats[table] = stats;
    if !result.1 {
        return (0, false);
    }
    let diff = result.0;
    let (lower, upper) = arith_bounds(d, table as u8);
    d.components[ci].dc_context = 4 * arith_category(diff, lower, upper);
    return (diff, true);
}

fn arith_first_inner(
    d: &mut Decoder,
    stats: &mut [u8],
    kx: i32,
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    let mut k = ss;
    while k <= se {
        let mut st = (3 * (k - 1)) as usize;
        if arith_decode(d, &mut stats[st]) != 0 {
            break;
        }
        while arith_decode(d, &mut stats[st + 1]) == 0 {
            k += 1;
            st += 3;
            if k > se {
                return false;
            }
        }
        let sign = arith_decode_fixed(d);
        let mut sz: i32 = 0;
        if arith_decode(d, &mut stats[st + 2]) != 0 {
            sz = 1;
            if arith_decode(d, &mut stats[st + 2]) != 0 {
                let mag = arith_magnitude(d, stats, if k <= kx { 189 } else { 217 });
                if !mag.1 {
                    return false;
                }
                sz = mag.0;
            }
        }
        let mut v = sz + 1;
        if sign != 0 {
            v = -v;
        }
        block[zigzag[k as usize] as usize] = (v * (1i32 << al)) as i16;
        k += 1;
    }
    return true;
}

fn arith_decode_ac_first(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    let table = d.components[ci].ac_table as usize;
    let kx = d.arith_kx[table] as i32;
    let mut stats = d.ac_stats[table];
    let ok = arith_first_inner(d, &mut stats, kx, block, ss, se, al);
    d.ac_stats[table] = stats;
    return ok;
}

fn span(lo: i32, hi: i32) -> u64 {
    if lo > hi || lo >= 64 {
        return 0;
    }
    let mut high = hi;
    if high > 63 {
        high = 63;
    }
    return (!0u64 << (lo as u32)) & (!0u64 >> ((63 - high) as u32));
}

fn nonzero_mask(block: &[i16]) -> u64 {
    let mut mask: u64 = 0;
    let mut k = 0usize;
    while k < COEFFICIENT_COUNT {
        if block[k] != 0 {
            mask |= 1u64 << NATURAL_TO_ZIGZAG[k];
        }
        k += 1;
    }
    return mask;
}

fn refine_bits(d: &mut Decoder, block: &mut [i16], mask: u64, p1: i16) {
    let mut m = mask;
    while m != 0 {
        let k = m.trailing_zeros() as usize;
        m &= m - 1;
        let index = zigzag[k] as usize;
        let v = block[index];
        let bit = get_bit(d) as i16;
        let add = bit & (if v & p1 == 0 { 1 } else { 0 });
        let sign = if v < 0 { -1i16 } else { 1i16 };
        block[index] = v + add * sign * p1;
    }
    return;
}

fn arith_refine_inner(
    d: &mut Decoder,
    stats: &mut [u8],
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    let p1 = (1i16) << al;
    let m1 = -p1;
    let mut eob = ss;
    let nz = nonzero_mask(block) & span(ss, se);
    if nz != 0 {
        eob = 64 - (nz.leading_zeros() as i32);
    }
    let mut k = ss;
    while k <= se {
        let mut st = (3 * (k - 1)) as usize;
        if k >= eob && arith_decode(d, &mut stats[st]) != 0 {
            break;
        }
        loop {
            let index = zigzag[k as usize] as usize;
            if block[index] != 0 {
                if arith_decode(d, &mut stats[st + 2]) != 0 {
                    if block[index] < 0 {
                        block[index] += m1;
                    } else {
                        block[index] += p1;
                    }
                }
                break;
            }
            if arith_decode(d, &mut stats[st + 1]) != 0 {
                if arith_decode_fixed(d) != 0 {
                    block[index] = m1;
                } else {
                    block[index] = p1;
                }
                break;
            }
            k += 1;
            st += 3;
            if k > se {
                return false;
            }
        }
        k += 1;
    }
    return true;
}

fn arith_decode_ac_refine(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    let table = d.components[ci].ac_table as usize;
    let mut stats = d.ac_stats[table];
    let ok = arith_refine_inner(d, &mut stats, block, ss, se, al);
    d.ac_stats[table] = stats;
    return ok;
}

fn decode_block_arith(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    ah: i32,
    al: i32,
) -> bool {
    if ss == 0 {
        if ah == 0 {
            let dc = arith_decode_dc(d, ci);
            if !dc.1 {
                return false;
            }
            let pred = d.components[ci].dc_pred + dc.0;
            d.components[ci].dc_pred = pred;
            block[0] = (pred * (1i32 << al)) as i16;
        } else if arith_decode_fixed(d) != 0 {
            block[0] |= (1i16) << (al as u32);
        }
        if d.progressive {
            return true;
        }
        return arith_decode_ac_first(d, ci, block, 1, 63, 0);
    }
    if ah == 0 {
        return arith_decode_ac_first(d, ci, block, ss, se, al as u32);
    }
    return arith_decode_ac_refine(d, ci, block, ss, se, al as u32);
}

fn decode_block_sequential(d: &mut Decoder, ci: usize, block: &mut [i16]) -> bool {
    let dc_table_index = d.components[ci].dc_table as usize;
    let dc_table = d.huffman[0][dc_table_index];
    let t = decode_huffman(d, &dc_table);
    if t < 0 || t > d.dc_limit {
        return false;
    }
    d.components[ci].dc_pred += receive_extend(d, t as u32);
    block[0] = d.components[ci].dc_pred as i16;
    let ac_table_index = d.components[ci].ac_table as usize;
    let ac = d.huffman[1][ac_table_index];
    let mut k = 1i32;
    while k < COEFFICIENT_COUNT as i32 {
        let rs = decode_huffman(d, &ac);
        if rs < 0 {
            return false;
        }
        let r = rs >> 4;
        let s = (rs & 15) as u32;
        if s == 0 {
            if r != 15 {
                break;
            }
            k += 16;
            continue;
        }
        k += r;
        if k >= COEFFICIENT_COUNT as i32 {
            return false;
        }
        block[zigzag[k as usize] as usize] = receive_extend(d, s) as i16;
        k += 1;
    }
    return true;
}

fn decode_block_dc_first(d: &mut Decoder, ci: usize, block: &mut [i16], al: u32) -> bool {
    let table_index = d.components[ci].dc_table as usize;
    let table = d.huffman[0][table_index];
    let t = decode_huffman(d, &table);
    if t < 0 || t > d.dc_limit {
        return false;
    }
    d.components[ci].dc_pred += receive_extend(d, t as u32);
    block[0] = (d.components[ci].dc_pred * (1i32 << al)) as i16;
    return true;
}

fn decode_block_dc_refine(d: &mut Decoder, block: &mut [i16], al: u32) -> bool {
    if get_bits(d, 1) != 0 {
        block[0] |= (1i16) << al;
    }
    return true;
}

fn decode_block_ac_first(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    if d.eobrun > 0 {
        d.eobrun -= 1;
        return true;
    }
    let table_index = d.components[ci].ac_table as usize;
    let ac = d.huffman[1][table_index];
    let mut k = ss;
    while k <= se {
        let rs = decode_huffman(d, &ac);
        if rs < 0 {
            return false;
        }
        let r = rs >> 4;
        let s = (rs & 15) as u32;
        if s == 0 {
            if r < 15 {
                d.eobrun = (1i32 << (r as u32)) - 1;
                if r > 0 {
                    d.eobrun += get_bits(d, r as u32);
                }
                break;
            }
            k += 16;
            continue;
        }
        k += r;
        if k > se {
            return false;
        }
        block[zigzag[k as usize] as usize] = (receive_extend(d, s) * (1i32 << al)) as i16;
        k += 1;
    }
    return true;
}

fn decode_block_ac_refine(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    al: u32,
) -> bool {
    let p1 = (1i16) << al;
    let m1 = -p1;
    let nonzero = nonzero_mask(block);
    let mut k = ss;
    if d.eobrun == 0 {
        let table_index = d.components[ci].ac_table as usize;
        let ac = d.huffman[1][table_index];
        while k <= se {
            let rs = decode_huffman(d, &ac);
            if rs < 0 {
                return false;
            }
            let r = rs >> 4;
            let s = rs & 15;
            let mut value: i16 = 0;
            if s != 0 {
                if s != 1 {
                    return false;
                }
                value = if get_bit(d) != 0 { p1 } else { m1 };
            } else if r != 15 {
                d.eobrun = 1i32 << (r as u32);
                if r > 0 {
                    d.eobrun += get_bits(d, r as u32);
                }
                break;
            }
            let mut zeros = !nonzero & span(k, se);
            let mut zr = 0i32;
            while zr < r {
                zeros &= zeros - 1;
                zr += 1;
            }
            let mut target = se + 1;
            if zeros != 0 {
                target = zeros.trailing_zeros() as i32;
            }
            refine_bits(d, block, nonzero & span(k, target - 1), p1);
            k = target;
            if value != 0 && k <= se {
                block[zigzag[k as usize] as usize] = value;
            }
            k += 1;
        }
    }
    if d.eobrun > 0 {
        refine_bits(d, block, nonzero & span(k, se), p1);
        d.eobrun -= 1;
    }
    return true;
}

fn decode_block(
    d: &mut Decoder,
    ci: usize,
    block: &mut [i16],
    ss: i32,
    se: i32,
    ah: i32,
    al: i32,
) -> bool {
    if !d.progressive {
        return decode_block_sequential(d, ci, block);
    }
    if ss == 0 {
        if ah == 0 {
            return decode_block_dc_first(d, ci, block, al as u32);
        }
        return decode_block_dc_refine(d, block, al as u32);
    }
    if ah == 0 {
        return decode_block_ac_first(d, ci, block, ss, se, al as u32);
    }
    return decode_block_ac_refine(d, ci, block, ss, se, al as u32);
}

fn handle_restart(d: &mut Decoder, scan: &[usize]) {
    d.bits = 0;
    d.count = 0;
    if !d.stopped {
        loop {
            if d.pos + 1 >= d.data.len() {
                break;
            }
            if d.data[d.pos] == 0xFF && d.data[d.pos + 1] != 0x00 && d.data[d.pos + 1] != 0xFF {
                break;
            }
            d.pos += 1;
        }
    }
    if d.pos + 1 < d.data.len()
        && d.data[d.pos] == 0xFF
        && d.data[d.pos + 1] >= JPEG_Marker::RST0.value()
        && d.data[d.pos + 1] <= JPEG_Marker::RST7.value()
    {
        d.pos += 2;
        d.stopped = false;
    } else {
        d.stopped = true;
    }
    let mut i = 0usize;
    while i < scan.len() {
        d.components[scan[i]].dc_pred = 0;
        i += 1;
    }
    d.eobrun = 0;
    if d.arithmetic {
        arith_reset(d, scan);
    }
    return;
}

fn decode_block_at(
    d: &mut Decoder,
    ci: usize,
    bx: i32,
    by: i32,
    local: &mut [i16; COEFFICIENT_COUNT],
    ss: i32,
    se: i32,
    ah: i32,
    al: i32,
) -> Result<(), Error> {
    if d.differential {
        d.components[ci].dc_pred = 0;
    }
    if d.progressive {
        let stride = d.components[ci].stride as usize;
        let off = (by as usize * stride + bx as usize) * COEFFICIENT_COUNT;
        {
            let coeffs = &d.components[ci].coefficients;
            if off + COEFFICIENT_COUNT <= coeffs.len() {
                let mut k = 0usize;
                while k < COEFFICIENT_COUNT {
                    local[k] = coeffs[off + k];
                    k += 1;
                }
            } else {
                *local = [0i16; COEFFICIENT_COUNT];
            }
        }
        let ok = if d.arithmetic {
            decode_block_arith(d, ci, local, ss, se, ah, al)
        } else {
            decode_block(d, ci, local, ss, se, ah, al)
        };
        if !ok {
            return Err(Error::Corrupt);
        }
        let c = &mut d.components[ci];
        if off + COEFFICIENT_COUNT <= c.coefficients.len() {
            let mut k = 0usize;
            while k < COEFFICIENT_COUNT {
                c.coefficients[off + k] = local[k];
                k += 1;
            }
        }
        return Ok(());
    }
    if d.keep_coefficients {
        *local = [0i16; COEFFICIENT_COUNT];
        let ok = if d.arithmetic {
            decode_block_arith(d, ci, local, 0, 63, 0, 0)
        } else {
            decode_block_sequential(d, ci, local)
        };
        if !ok {
            return Err(Error::Corrupt);
        }
        let stride = d.components[ci].stride as usize;
        let off = (by as usize * stride + bx as usize) * COEFFICIENT_COUNT;
        let c = &mut d.components[ci];
        if off + COEFFICIENT_COUNT <= c.coefficients.len() {
            let mut k = 0usize;
            while k < COEFFICIENT_COUNT {
                c.coefficients[off + k] = local[k];
                k += 1;
            }
        }
        return Ok(());
    }
    *local = [0i16; COEFFICIENT_COUNT];
    let ok = if d.arithmetic {
        decode_block_arith(d, ci, local, 0, 63, 0, 0)
    } else {
        decode_block_sequential(d, ci, local)
    };
    if !ok {
        return Err(Error::Corrupt);
    }
    let blocks_w = d.components[ci].blocks_w;
    let blocks_h = d.components[ci].blocks_h;
    if bx < blocks_w && by < blocks_h {
        if d.wide {
            let (center, maxval, flip) = idct_wide_parameters(d);
            let stride = d.components[ci].plane_stride as usize;
            let off = by as usize * BLOCK_SIZE * stride + bx as usize * BLOCK_SIZE;
            let quant = d.components[ci].quant;
            let c = &mut d.components[ci];
            idct_block_wide(
                local,
                &quant,
                &mut c.plane16[off..],
                stride,
                center,
                maxval,
                flip,
            );
        } else {
            let stride = d.components[ci].plane_stride as usize;
            let off = by as usize * BLOCK_SIZE * stride + bx as usize * BLOCK_SIZE;
            let quant = d.components[ci].quant;
            let c = &mut d.components[ci];
            idct_block(local, &quant, &mut c.plane[off..], stride);
        }
    }
    return Ok(());
}

fn decode_scan(
    d: &mut Decoder,
    scan: &[usize],
    ss: i32,
    se: i32,
    ah: i32,
    al: i32,
) -> Result<(), Error> {
    d.bits = 0;
    d.count = 0;
    d.stopped = false;
    d.eobrun = 0;
    let mut i = 0usize;
    while i < scan.len() {
        d.components[scan[i]].dc_pred = 0;
        i += 1;
    }
    if d.arithmetic {
        arith_reset(d, scan);
    }
    let mut local = [0i16; COEFFICIENT_COUNT];
    let mut mcu = 0i32;
    if scan.len() == 1 {
        let ci = scan[0];
        let blocks_h = d.components[ci].blocks_h;
        let blocks_w = d.components[ci].blocks_w;
        let mut by = 0i32;
        while by < blocks_h {
            let mut bx = 0i32;
            while bx < blocks_w {
                if d.restart_interval > 0 && mcu > 0 && mcu % d.restart_interval == 0 {
                    handle_restart(d, scan);
                }
                match decode_block_at(d, ci, bx, by, &mut local, ss, se, ah, al) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                mcu += 1;
                bx += 1;
            }
            by += 1;
        }
        return Ok(());
    }
    let mcuy = d.mcuy;
    let mcux = d.mcux;
    let mut my = 0i32;
    while my < mcuy {
        let mut mx = 0i32;
        while mx < mcux {
            if d.restart_interval > 0 && mcu > 0 && mcu % d.restart_interval == 0 {
                handle_restart(d, scan);
            }
            let mut si = 0usize;
            while si < scan.len() {
                let ci = scan[si];
                let c_h = d.components[ci].h;
                let c_v = d.components[ci].v;
                let mut v = 0i32;
                while v < c_v {
                    let mut h = 0i32;
                    while h < c_h {
                        let bx = mx * c_h + h;
                        let by = my * c_v + v;
                        match decode_block_at(d, ci, bx, by, &mut local, ss, se, ah, al) {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                        h += 1;
                    }
                    v += 1;
                }
                si += 1;
            }
            mcu += 1;
            mx += 1;
        }
        my += 1;
    }
    return Ok(());
}

fn decode_difference(d: &mut Decoder, t: &Huffman_Table) -> (u16, bool) {
    if d.count < 32 {
        fill_bits(d);
    }
    let entry = t.lookup[(d.bits >> (64 - HUFFMAN_LOOKAHEAD)) as usize];
    let s: u32;
    if entry != 0 {
        let length = (entry >> 8) as u32;
        d.bits <<= length;
        d.count -= length;
        s = (entry & 0xFF) as u32;
    } else {
        let symbol = decode_huffman(d, t);
        if symbol < 0 {
            return (0, false);
        }
        s = symbol as u32;
    }
    if s == 0 {
        return (0, true);
    }
    if s >= LOSSLESS_DIFFERENCE_32768 {
        return (32768, s == LOSSLESS_DIFFERENCE_32768);
    }
    let mut v = (d.bits >> (64 - s)) as i32;
    d.bits <<= s;
    d.count -= s;
    if v < (1i32 << (s - 1)) {
        v += 1 - (1i32 << s);
    }
    return (v as u16, true);
}

fn undifference_row(
    c: &mut Component,
    y: i32,
    width: i32,
    reset: bool,
    predictor: i32,
    initial: u16,
) {
    let stride = c.plane_stride as usize;
    let w = width as usize;
    let row_base = y as usize * stride;
    if w == 0 {
        return;
    }
    if reset {
        c.plane16[row_base] = c.plane16[row_base].wrapping_add(initial);
        let mut x = 1usize;
        while x < w {
            let prev = c.plane16[row_base + x - 1];
            c.plane16[row_base + x] = c.plane16[row_base + x].wrapping_add(prev);
            x += 1;
        }
        return;
    }
    let above_base = (y as usize - 1) * stride;
    c.plane16[row_base] = c.plane16[row_base].wrapping_add(c.plane16[above_base]);
    let mut x = 1usize;
    while x < w {
        let left = c.plane16[row_base + x - 1];
        let up = c.plane16[above_base + x];
        let up_left = c.plane16[above_base + x - 1];
        let add: u16;
        if predictor == 1 {
            add = left;
        } else if predictor == 2 {
            add = up;
        } else if predictor == 3 {
            add = up_left;
        } else if predictor == 4 {
            add = (left as i32 + up as i32 - up_left as i32) as u16;
        } else if predictor == 5 {
            add = (left as i32 + ((up as i32 - up_left as i32) >> 1)) as u16;
        } else if predictor == 6 {
            add = (up as i32 + ((left as i32 - up_left as i32) >> 1)) as u16;
        } else {
            add = ((left as u32 + up as u32) >> 1) as u16;
        }
        c.plane16[row_base + x] = c.plane16[row_base + x].wrapping_add(add);
        x += 1;
    }
    return;
}

fn scale_lossless_row(c: &mut Component, y: i32, width: i32, pt: i32, maxval: u16) {
    let stride = c.plane_stride as usize;
    let w = width as usize;
    let base = y as usize * stride;
    let mut x = 0usize;
    while x < w {
        let v = ((c.plane16[base + x] as u32) << (pt as u32)).min(maxval as u32);
        c.plane16[base + x] = v as u16;
        x += 1;
    }
    return;
}

fn finish_lossless_row(c: &mut Component, y: i32, interval_rows: i32, l: Lossless_Rows) {
    if y >= c.height {
        return;
    }
    if l.differential {
        if l.pt > 0 {
            let stride = c.plane_stride as usize;
            let base = y as usize * stride;
            let mut x = 0usize;
            while x < c.width as usize {
                c.plane16[base + x] <<= l.pt as u32;
                x += 1;
            }
        }
        return;
    }
    let reset = y == 0 || (interval_rows > 0 && y % interval_rows == 0);
    undifference_row(c, y, c.width, reset, l.predictor, l.initial);
    if l.needs_scale && y > 0 {
        scale_lossless_row(c, y - 1, c.width, l.pt, l.maxval);
    }
    if l.needs_scale && y == c.height - 1 {
        scale_lossless_row(c, y, c.width, l.pt, l.maxval);
    }
    return;
}

fn decode_scan_lossless(
    d: &mut Decoder,
    scan: &[usize],
    predictor: i32,
    pt: i32,
) -> Result<(), Error> {
    d.bits = 0;
    d.count = 0;
    d.stopped = false;
    let l = Lossless_Rows {
        predictor,
        pt,
        initial: (1u16) << (d.precision - pt - 1) as u32,
        maxval: ((1u32 << (d.precision as u32)) - 1) as u16,
        needs_scale: pt > 0 || d.precision < 16,
        differential: d.differential,
    };
    let ri = d.restart_interval;
    if d.arithmetic {
        return decode_scan_lossless_arith(d, scan, l);
    }
    if scan.len() == 1 {
        let ci = scan[0];
        let table_index = d.components[ci].dc_table as usize;
        let t = d.huffman[0][table_index];
        let width = d.components[ci].width;
        let height = d.components[ci].height;
        let stride = d.components[ci].plane_stride as usize;
        let interval_rows = if width > 0 { ri / width } else { 0 };
        let mut y = 0i32;
        while y < height {
            if ri > 0 && y > 0 && interval_rows > 0 && y % interval_rows == 0 {
                handle_restart(d, scan);
            }
            let base = y as usize * stride;
            let mut x = 0i32;
            while x < width {
                let res = decode_difference(d, &t);
                if !res.1 {
                    return Err(Error::Corrupt);
                }
                d.components[ci].plane16[base + x as usize] = res.0;
                x += 1;
            }
            let c = &mut d.components[ci];
            finish_lossless_row(c, y, interval_rows, l);
            y += 1;
        }
        return Ok(());
    }
    let mut tables = [Huffman_Table::default(); MAX_COMPONENTS];
    let mut unit = true;
    let mut i = 0usize;
    while i < scan.len() {
        let ci = scan[i];
        let table_index = d.components[ci].dc_table as usize;
        tables[i] = d.huffman[0][table_index];
        if d.components[ci].h != 1 || d.components[ci].v != 1 {
            unit = false;
        }
        i += 1;
    }
    let mcu_rows = if d.mcux > 0 { ri / d.mcux } else { 0 };
    let mcuy = d.mcuy;
    let mcux = d.mcux;
    let mut my = 0i32;
    while my < mcuy {
        if ri > 0 && my > 0 && mcu_rows > 0 && my % mcu_rows == 0 {
            handle_restart(d, scan);
        }
        if unit {
            let mut row_bases = [0usize; MAX_COMPONENTS];
            let mut i2 = 0usize;
            while i2 < scan.len() {
                let ci = scan[i2];
                row_bases[i2] = my as usize * d.components[ci].plane_stride as usize;
                i2 += 1;
            }
            let mut mx = 0i32;
            while mx < mcux {
                let mut k = 0usize;
                while k < scan.len() {
                    let ci = scan[k];
                    let res = decode_difference(d, &tables[k]);
                    if !res.1 {
                        return Err(Error::Corrupt);
                    }
                    d.components[ci].plane16[row_bases[k] + mx as usize] = res.0;
                    k += 1;
                }
                mx += 1;
            }
        } else {
            let mut mx = 0i32;
            while mx < mcux {
                let mut si = 0usize;
                while si < scan.len() {
                    let ci = scan[si];
                    let c_v = d.components[ci].v;
                    let c_h = d.components[ci].h;
                    let stride = d.components[ci].plane_stride as usize;
                    let mut v = 0i32;
                    while v < c_v {
                        let row_base = (my * c_v + v) as usize * stride + (mx * c_h) as usize;
                        let mut h = 0i32;
                        while h < c_h {
                            let res = decode_difference(d, &tables[si]);
                            if !res.1 {
                                return Err(Error::Corrupt);
                            }
                            d.components[ci].plane16[row_base + h as usize] = res.0;
                            h += 1;
                        }
                        v += 1;
                    }
                    si += 1;
                }
                mx += 1;
            }
        }
        let mut si = 0usize;
        while si < scan.len() {
            let ci = scan[si];
            let c_v = d.components[ci].v;
            let mut v = 0i32;
            while v < c_v {
                let c = &mut d.components[ci];
                finish_lossless_row(c, my * c_v + v, mcu_rows * c_v, l);
                v += 1;
            }
            si += 1;
        }
        my += 1;
    }
    return Ok(());
}

fn decode_scan_lossless_arith(
    d: &mut Decoder,
    scan: &[usize],
    l: Lossless_Rows,
) -> Result<(), Error> {
    let ri = d.restart_interval;
    let mut widths = [0i32; MAX_COMPONENTS];
    let mut lines = [0i32; MAX_COMPONENTS];
    let mut total = 0usize;
    let mut i = 0usize;
    while i < scan.len() {
        let ci = scan[i];
        widths[i] = if scan.len() == 1 {
            d.components[ci].width
        } else {
            d.mcux * d.components[ci].h
        };
        lines[i] = if scan.len() == 1 {
            2
        } else {
            d.components[ci].v + 1
        };
        total += widths[i] as usize * lines[i] as usize;
        i += 1;
    }
    let mut buffer = vec![0u8; total];
    let mut offsets = [0usize; MAX_COMPONENTS];
    let mut offset = 0usize;
    i = 0;
    while i < scan.len() {
        offsets[i] = offset;
        offset += widths[i] as usize * lines[i] as usize;
        i += 1;
    }
    arith_reset(d, scan);
    let mut dc_stats = d.dc_stats;
    if scan.len() == 1 {
        let ci = scan[0];
        let table = d.components[ci].dc_table as usize;
        let (lower, upper) = arith_bounds(d, table as u8);
        let width = d.components[ci].width;
        let height = d.components[ci].height;
        let stride = d.components[ci].plane_stride as usize;
        let interval_rows = if width > 0 { ri / width } else { 0 };
        let mut first = 0i32;
        let mut y = 0i32;
        while y < height {
            if ri > 0 && y > 0 && interval_rows > 0 && y % interval_rows == 0 {
                handle_restart(d, scan);
                dc_stats = d.dc_stats;
                first = y;
            }
            let row_base = y as usize * stride;
            let cur_base = offsets[0] + ((y & 1) as usize) * width as usize;
            let above_base = offsets[0] + (((y + 1) & 1) as usize) * width as usize;
            let mut left: i32 = 0;
            let mut x = 0i32;
            while x < width {
                let up = if y == first {
                    0i32
                } else {
                    buffer[above_base + x as usize] as i32
                };
                let s0 = (20 * left + 4 * up) as usize;
                let x1 = if up <= 2 { 100 } else { 129 };
                let res = arith_decode_difference(d, &mut dc_stats[table], s0, x1);
                if !res.1 {
                    return Err(Error::Corrupt);
                }
                d.components[ci].plane16[row_base + x as usize] = res.0 as u16;
                left = arith_category(res.0, lower, upper);
                buffer[cur_base + x as usize] = left as u8;
                x += 1;
            }
            let c = &mut d.components[ci];
            finish_lossless_row(c, y, interval_rows, l);
            y += 1;
        }
        d.dc_stats = dc_stats;
        return Ok(());
    }
    let mcu_rows = if d.mcux > 0 { ri / d.mcux } else { 0 };
    let mut first_row = 0i32;
    let mcuy = d.mcuy;
    let mcux = d.mcux;
    let mut my = 0i32;
    while my < mcuy {
        if ri > 0 && my > 0 && mcu_rows > 0 && my % mcu_rows == 0 {
            handle_restart(d, scan);
            dc_stats = d.dc_stats;
            first_row = my;
        }
        let mut lefts = [[0i32; 4]; MAX_COMPONENTS];
        let mut mx = 0i32;
        while mx < mcux {
            let mut si = 0usize;
            while si < scan.len() {
                let ci = scan[si];
                let table = d.components[ci].dc_table as usize;
                let (lower, upper) = arith_bounds(d, table as u8);
                let width = widths[si] as usize;
                let line_count = lines[si] as usize;
                let c_v = d.components[ci].v;
                let c_h = d.components[ci].h;
                let stride = d.components[ci].plane_stride as usize;
                let mut v = 0i32;
                while v < c_v {
                    let y = my * c_v + v;
                    let row_base = y as usize * stride + (mx * c_h) as usize;
                    let cur_base =
                        offsets[si] + (y as usize % line_count) * width + (mx * c_h) as usize;
                    let above_base = offsets[si]
                        + (((y + lines[si] - 1) % lines[si]) as usize) * width
                        + (mx * c_h) as usize;
                    let top = my == first_row && v == 0;
                    let mut h = 0i32;
                    while h < c_h {
                        let up = if top {
                            0i32
                        } else {
                            buffer[above_base + h as usize] as i32
                        };
                        let left = lefts[si][v as usize];
                        let s0 = (20 * left + 4 * up) as usize;
                        let x1 = if up <= 2 { 100 } else { 129 };
                        let res = arith_decode_difference(d, &mut dc_stats[table], s0, x1);
                        if !res.1 {
                            return Err(Error::Corrupt);
                        }
                        d.components[ci].plane16[row_base + h as usize] = res.0 as u16;
                        let category = arith_category(res.0, lower, upper);
                        lefts[si][v as usize] = category;
                        buffer[cur_base + h as usize] = category as u8;
                        h += 1;
                    }
                    v += 1;
                }
                si += 1;
            }
            mx += 1;
        }
        let mut si = 0usize;
        while si < scan.len() {
            let ci = scan[si];
            let c_v = d.components[ci].v;
            let mut v = 0i32;
            while v < c_v {
                let c = &mut d.components[ci];
                finish_lossless_row(c, my * c_v + v, mcu_rows * c_v, l);
                v += 1;
            }
            si += 1;
        }
        my += 1;
    }
    d.dc_stats = dc_stats;
    return Ok(());
}

fn idct_1d(x: [[i32; 8]; 8], shift: u32, bias: i32) -> [[i32; 8]; 8] {
    const C1: i32 = 8035;
    const C2: i32 = 7568;
    const C3: i32 = 6811;
    const C4: i32 = 5793;
    const C5: i32 = 4551;
    const C6: i32 = 3135;
    const C7: i32 = 1598;
    let mut y = [[0i32; 8]; 8];
    let mut col = 0usize;
    while col < 8 {
        let e0 = (x[0][col] + x[4][col]) * C4;
        let e1 = (x[0][col] - x[4][col]) * C4;
        let e2 = x[2][col] * C6 - x[6][col] * C2;
        let e3 = x[2][col] * C2 + x[6][col] * C6;
        let a0 = e0 + e3 + bias;
        let a3 = e0 - e3 + bias;
        let a1 = e1 + e2 + bias;
        let a2 = e1 - e2 + bias;
        let b0 = x[1][col] * C1 + x[3][col] * C3 + x[5][col] * C5 + x[7][col] * C7;
        let b1 = x[1][col] * C3 - x[3][col] * C7 - x[5][col] * C1 - x[7][col] * C5;
        let b2 = x[1][col] * C5 - x[3][col] * C1 + x[5][col] * C7 + x[7][col] * C3;
        let b3 = x[1][col] * C7 - x[3][col] * C5 + x[5][col] * C3 - x[7][col] * C1;
        y[0][col] = (a0 + b0) >> shift;
        y[7][col] = (a0 - b0) >> shift;
        y[1][col] = (a1 + b1) >> shift;
        y[6][col] = (a1 - b1) >> shift;
        y[2][col] = (a2 + b2) >> shift;
        y[5][col] = (a2 - b2) >> shift;
        y[3][col] = (a3 + b3) >> shift;
        y[4][col] = (a3 - b3) >> shift;
        col += 1;
    }
    return y;
}

fn transpose_i32(r: [[i32; 8]; 8]) -> [[i32; 8]; 8] {
    let mut c = [[0i32; 8]; 8];
    let mut i = 0usize;
    while i < 8 {
        let mut j = 0usize;
        while j < 8 {
            c[i][j] = r[j][i];
            j += 1;
        }
        i += 1;
    }
    return c;
}

fn transpose_f32(r: [[f32; 8]; 8]) -> [[f32; 8]; 8] {
    let mut c = [[0.0f32; 8]; 8];
    let mut i = 0usize;
    while i < 8 {
        let mut j = 0usize;
        while j < 8 {
            c[i][j] = r[j][i];
            j += 1;
        }
        i += 1;
    }
    return c;
}

fn idct_pass_wide(x: [[f32; 8]; 8]) -> [[f32; 8]; 8] {
    const A: f32 = 0.353_553_38;
    const C1: f32 = 0.490_392_63;
    const C2: f32 = 0.461_939_75;
    const C3: f32 = 0.415_734_8;
    const C5: f32 = 0.277_785_12;
    const C6: f32 = 0.191_341_71;
    const C7: f32 = 0.097_545_16;
    let mut y = [[0.0f32; 8]; 8];
    let mut col = 0usize;
    while col < 8 {
        let t0 = (x[0][col] + x[4][col]) * A;
        let t1 = (x[0][col] - x[4][col]) * A;
        let t2 = x[2][col] * C2 + x[6][col] * C6;
        let t3 = x[2][col] * C6 - x[6][col] * C2;
        let e0 = t0 + t2;
        let e1 = t1 + t3;
        let e2 = t1 - t3;
        let e3 = t0 - t2;
        let o0 = x[1][col] * C1 + x[3][col] * C3 + x[5][col] * C5 + x[7][col] * C7;
        let o1 = x[1][col] * C3 - x[3][col] * C7 - x[5][col] * C1 - x[7][col] * C5;
        let o2 = x[1][col] * C5 - x[3][col] * C1 + x[5][col] * C7 + x[7][col] * C3;
        let o3 = x[1][col] * C7 - x[3][col] * C5 + x[5][col] * C3 - x[7][col] * C1;
        y[0][col] = e0 + o0;
        y[7][col] = e0 - o0;
        y[1][col] = e1 + o1;
        y[6][col] = e1 - o1;
        y[2][col] = e2 + o2;
        y[5][col] = e2 - o2;
        y[3][col] = e3 + o3;
        y[4][col] = e3 - o3;
        col += 1;
    }
    return y;
}

fn idct_wide_parameters(d: &Decoder) -> (f32, f32, u16) {
    if d.differential {
        return (32768.5, 65535.0, 0x8000);
    }
    return (
        ((1i32 << (d.precision - 1) as u32) as f32) + 0.5,
        ((1i32 << (d.precision as u32)) - 1) as f32,
        0,
    );
}

pub(crate) fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        return lo;
    }
    if v > hi {
        return hi;
    }
    return v;
}

fn clamp_f32(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        return lo;
    }
    if v > hi {
        return hi;
    }
    return v;
}

fn clamp_i64(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo {
        return lo;
    }
    if v > hi {
        return hi;
    }
    return v;
}

fn idct_block_wide(
    coefficients: &[i16],
    quant: &[u16; COEFFICIENT_COUNT],
    output: &mut [u16],
    stride: usize,
    center_value: f32,
    maxval_value: f32,
    flip_value: u16,
) {
    let mut x = [[0.0f32; 8]; 8];
    let mut ac = false;
    let mut i = 0usize;
    while i < 8 {
        let mut j = 0usize;
        while j < 8 {
            let idx = i * 8 + j;
            let c = coefficients[idx] as i32;
            let q = quant[idx] as i32;
            if idx > 0 && c != 0 {
                ac = true;
            }
            x[i][j] = c as f32 * q as f32;
            j += 1;
        }
        i += 1;
    }
    if !ac {
        let dc = coefficients[0] as f32 * quant[0] as f32 * 0.125 + center_value;
        let clamped = clamp_f32(dc, 0.0, maxval_value);
        let v = (clamped as i32 as u16) ^ flip_value;
        let mut row = 0usize;
        while row < 8 {
            let mut col = 0usize;
            while col < 8 {
                if row * stride + col < output.len() {
                    output[row * stride + col] = v;
                }
                col += 1;
            }
            row += 1;
        }
        return;
    }
    let mut y = idct_pass_wide(x);
    y = transpose_f32(y);
    y = idct_pass_wide(y);
    y = transpose_f32(y);
    let mut row = 0usize;
    while row < 8 {
        let mut col = 0usize;
        while col < 8 {
            let v = clamp_f32(y[row][col] + center_value, 0.0, maxval_value);
            if row * stride + col < output.len() {
                output[row * stride + col] = (v as i32 as u16) ^ flip_value;
            }
            col += 1;
        }
        row += 1;
    }
    return;
}

fn idct_block(
    coefficients: &[i16],
    quant: &[u16; COEFFICIENT_COUNT],
    output: &mut [u8],
    stride: usize,
) {
    const C4: i32 = 5793;
    const BIAS: i32 = (128 << 16) + (1 << 15);
    let mut x = [[0i32; 8]; 8];
    let mut ac = false;
    let mut i = 0usize;
    while i < 8 {
        let mut j = 0usize;
        while j < 8 {
            let idx = i * 8 + j;
            let c = coefficients[idx] as i32;
            let q = quant[idx] as i32;
            if idx > 0 && c != 0 {
                ac = true;
            }
            x[i][j] = c * q;
            j += 1;
        }
        i += 1;
    }
    if !ac {
        let dc = (coefficients[0] as i32 * quant[0] as i32 * C4 + (1 << 11)) >> 12;
        let v = clamp_i32((dc * C4 + BIAS) >> 16, 0, 255) as u8;
        let mut row = 0usize;
        while row < 8 {
            let mut col = 0usize;
            while col < 8 {
                if row * stride + col < output.len() {
                    output[row * stride + col] = v;
                }
                col += 1;
            }
            row += 1;
        }
        return;
    }
    let mut y = idct_1d(x, 12, 1 << 11);
    y = transpose_i32(y);
    y = idct_1d(y, 16, BIAS);
    y = transpose_i32(y);
    let mut row = 0usize;
    while row < 8 {
        let mut col = 0usize;
        while col < 8 {
            let v = clamp_i32(y[row][col], 0, 255) as u8;
            if row * stride + col < output.len() {
                output[row * stride + col] = v;
            }
            col += 1;
        }
        row += 1;
    }
    return;
}

fn upsample_row(
    d: &Decoder,
    ci: usize,
    y: i32,
    output: &mut [u8],
    colsum: &mut [i16],
    width: usize,
) {
    let plane = &d.components[ci].plane;
    let ps = d.components[ci].plane_stride as usize;
    let c_h = d.components[ci].h;
    let c_v = d.components[ci].v;
    let cw = d.components[ci].width as usize;
    let ch = d.components[ci].height as usize;
    if d.hmax % c_h != 0 || d.vmax % c_v != 0 {
        let mut sy = (y * c_v / d.vmax) as usize;
        if sy >= ch {
            sy = ch - 1;
        }
        let row_base = sy * ps;
        let mut x = 0usize;
        while x < width {
            let mut sx = (x as i32 * c_h / d.hmax) as usize;
            if sx >= cw {
                sx = cw - 1;
            }
            output[x] = plane[row_base + sx];
            x += 1;
        }
        return;
    }
    let hr = d.hmax / c_h;
    let vr = d.vmax / c_v;
    if hr == 1 && vr == 1 {
        let row_base = y as usize * ps;
        let mut x = 0usize;
        while x < width {
            output[x] = plane[row_base + x];
            x += 1;
        }
        return;
    }
    if hr == 2 && vr == 1 {
        let row_base = y as usize * ps;
        let n = cw;
        if n == 1 {
            output[0] = plane[row_base];
            output[1] = plane[row_base];
            return;
        }
        output[0] = plane[row_base];
        output[1] = ((3 * plane[row_base] as i32 + plane[row_base + 1] as i32 + 2) >> 2) as u8;
        let mut i = 1usize;
        while i + 1 < n {
            let s = 3u16 * plane[row_base + i] as u16;
            output[2 * i] = ((s + plane[row_base + i - 1] as u16 + 1) >> 2) as u8;
            output[2 * i + 1] = ((s + plane[row_base + i + 1] as u16 + 2) >> 2) as u8;
            i += 1;
        }
        output[2 * n - 2] =
            ((3 * plane[row_base + n - 1] as i32 + plane[row_base + n - 2] as i32 + 1) >> 2) as u8;
        output[2 * n - 1] = plane[row_base + n - 1];
        return;
    }
    if hr == 1 && vr == 2 {
        let j = (y >> 1) as usize;
        let mut far = if y & 1 == 0 {
            j as i32 - 1
        } else {
            j as i32 + 1
        };
        if far < 0 {
            far = 0;
        }
        if far >= ch as i32 {
            far = ch as i32 - 1;
        }
        let bias = if y & 1 == 0 { 1u16 } else { 2u16 };
        let near_base = j * ps;
        let far_base = far as usize * ps;
        let mut x = 0usize;
        while x < width {
            output[x] =
                ((3 * plane[near_base + x] as u16 + plane[far_base + x] as u16 + bias) >> 2) as u8;
            x += 1;
        }
        return;
    }
    if hr == 2 && vr == 2 {
        let j = (y >> 1) as usize;
        let mut far = if y & 1 == 0 {
            j as i32 - 1
        } else {
            j as i32 + 1
        };
        if far < 0 {
            far = 0;
        }
        if far >= ch as i32 {
            far = ch as i32 - 1;
        }
        let n = cw;
        let near_base = j * ps;
        let far_base = far as usize * ps;
        let mut i = 0usize;
        while i < n {
            colsum[i + 1] = 3 * plane[near_base + i] as i16 + plane[far_base + i] as i16;
            i += 1;
        }
        colsum[0] = colsum[1];
        colsum[n + 1] = colsum[n];
        i = 0;
        while i < n {
            let current = 3 * colsum[i + 1] as i32;
            output[2 * i] = ((current + colsum[i] as i32 + 8) >> 4) as u8;
            output[2 * i + 1] = ((current + colsum[i + 2] as i32 + 7) >> 4) as u8;
            i += 1;
        }
        return;
    }
    let row_base = (y / vr) as usize * ps;
    let mut x = 0usize;
    while x < width {
        output[x] = plane[row_base + x / hr as usize];
        x += 1;
    }
    return;
}

fn upsample_row16(
    d: &Decoder,
    ci: usize,
    y: i32,
    output: &mut [u16],
    colsum: &mut [u32],
    width: usize,
) {
    let plane = &d.components[ci].plane16;
    let ps = d.components[ci].plane_stride as usize;
    let c_h = d.components[ci].h;
    let c_v = d.components[ci].v;
    let cw = d.components[ci].width as usize;
    let ch = d.components[ci].height as usize;
    if d.hmax % c_h != 0 || d.vmax % c_v != 0 {
        let mut sy = (y * c_v / d.vmax) as usize;
        if sy >= ch {
            sy = ch - 1;
        }
        let row_base = sy * ps;
        let mut x = 0usize;
        while x < width {
            let mut sx = (x as i32 * c_h / d.hmax) as usize;
            if sx >= cw {
                sx = cw - 1;
            }
            output[x] = plane[row_base + sx];
            x += 1;
        }
        return;
    }
    let hr = d.hmax / c_h;
    let vr = d.vmax / c_v;
    if hr == 1 && vr == 1 {
        let row_base = y as usize * ps;
        let mut x = 0usize;
        while x < width {
            output[x] = plane[row_base + x];
            x += 1;
        }
        return;
    }
    if d.lossless {
        let row_base = (y / vr) as usize * ps;
        let mut x = 0usize;
        while x < width {
            output[x] = plane[row_base + x / hr as usize];
            x += 1;
        }
        return;
    }
    if hr == 2 && vr == 1 {
        let row_base = y as usize * ps;
        let n = cw;
        if n == 1 {
            output[0] = plane[row_base];
            output[1] = plane[row_base];
            return;
        }
        output[0] = plane[row_base];
        output[1] = ((3 * plane[row_base] as u32 + plane[row_base + 1] as u32 + 2) >> 2) as u16;
        let mut i = 1usize;
        while i + 1 < n {
            let s = 3 * plane[row_base + i] as u32;
            output[2 * i] = ((s + plane[row_base + i - 1] as u32 + 1) >> 2) as u16;
            output[2 * i + 1] = ((s + plane[row_base + i + 1] as u32 + 2) >> 2) as u16;
            i += 1;
        }
        output[2 * n - 2] =
            ((3 * plane[row_base + n - 1] as u32 + plane[row_base + n - 2] as u32 + 1) >> 2) as u16;
        output[2 * n - 1] = plane[row_base + n - 1];
        return;
    }
    if hr == 1 && vr == 2 {
        let j = (y >> 1) as usize;
        let mut far = if y & 1 == 0 {
            j as i32 - 1
        } else {
            j as i32 + 1
        };
        if far < 0 {
            far = 0;
        }
        if far >= ch as i32 {
            far = ch as i32 - 1;
        }
        let bias = if y & 1 == 0 { 1u32 } else { 2u32 };
        let near_base = j * ps;
        let far_base = far as usize * ps;
        let mut x = 0usize;
        while x < width {
            output[x] =
                ((3 * plane[near_base + x] as u32 + plane[far_base + x] as u32 + bias) >> 2) as u16;
            x += 1;
        }
        return;
    }
    if hr == 2 && vr == 2 {
        let j = (y >> 1) as usize;
        let mut far = if y & 1 == 0 {
            j as i32 - 1
        } else {
            j as i32 + 1
        };
        if far < 0 {
            far = 0;
        }
        if far >= ch as i32 {
            far = ch as i32 - 1;
        }
        let n = cw;
        let near_base = j * ps;
        let far_base = far as usize * ps;
        let mut i = 0usize;
        while i < n {
            colsum[i + 1] = 3 * plane[near_base + i] as u32 + plane[far_base + i] as u32;
            i += 1;
        }
        colsum[0] = colsum[1];
        colsum[n + 1] = colsum[n];
        i = 0;
        while i < n {
            let current = 3 * colsum[i + 1];
            output[2 * i] = ((current + colsum[i] + 8) >> 4) as u16;
            output[2 * i + 1] = ((current + colsum[i + 2] + 7) >> 4) as u16;
            i += 1;
        }
        return;
    }
    let row_base = (y / vr) as usize * ps;
    let mut x = 0usize;
    while x < width {
        output[x] = plane[row_base + x / hr as usize];
        x += 1;
    }
    return;
}

fn ycc_row(luma: &[u8], cb: &[u8], cr: &[u8], out: &mut [u8], width: usize, channels: usize) {
    let mut x = 0usize;
    while x < width {
        let yv = luma[x] as i32;
        let bv = cb[x] as i32 - 128;
        let rv = cr[x] as i32 - 128;
        out[x * channels] = clamp_i32(yv + ((91881 * rv + 32768) >> 16), 0, 255) as u8;
        out[x * channels + 1] =
            clamp_i32(yv + ((-22554 * bv - 46802 * rv + 32768) >> 16), 0, 255) as u8;
        out[x * channels + 2] = clamp_i32(yv + ((116130 * bv + 32768) >> 16), 0, 255) as u8;
        if channels == 4 {
            out[x * channels + 3] = 255;
        }
        x += 1;
    }
    return;
}

fn color_space(d: &Decoder) -> JPEG_Color_Space {
    let mut count = d.component_count;
    let mut ids = [0u8; 3];
    if d.component_count >= 3 {
        ids = [d.components[0].id, d.components[1].id, d.components[2].id];
    }
    if d.hierarchical {
        count = d.reference_count;
        if d.reference_count >= 3 {
            ids = [d.references[0].id, d.references[1].id, d.references[2].id];
        }
    }
    if count == 1 {
        return JPEG_Color_Space::Gray;
    }
    if count == 2 {
        return JPEG_Color_Space::Gray_Alpha;
    }
    if count == 3 {
        if d.adobe {
            if d.adobe_transform == 0 {
                return JPEG_Color_Space::RGB;
            }
            return JPEG_Color_Space::YCbCr;
        }
        if d.jfif {
            return JPEG_Color_Space::YCbCr;
        }
        if ids == *b"RGB" {
            return JPEG_Color_Space::RGB;
        }
        if d.lossless {
            return JPEG_Color_Space::RGB;
        }
        return JPEG_Color_Space::YCbCr;
    }
    if count == 4 {
        if d.adobe && d.adobe_transform == 2 {
            return JPEG_Color_Space::YCCK;
        }
        return JPEG_Color_Space::CMYK;
    }
    return JPEG_Color_Space::Gray;
}

fn output_layout(d: &Decoder, options: Options) -> (JPEG_Color_Space, bool, bool, bool, i32) {
    let space = color_space(d);
    if space == JPEG_Color_Space::CMYK || space == JPEG_Color_Space::YCCK {
        return (space, false, false, false, 4);
    }
    let gray = space == JPEG_Color_Space::Gray || space == JPEG_Color_Space::Gray_Alpha;
    let gray_out = gray
        && (options.contains(Options::do_not_expand_grayscale)
            || options.contains(Options::do_not_expand_channels));
    let mut has_alpha = options.contains(Options::alpha_add_if_missing);
    let mut premultiply = false;
    if space == JPEG_Color_Space::Gray_Alpha {
        has_alpha = !options.contains(Options::alpha_drop_if_present);
        premultiply = options.contains(Options::alpha_premultiply);
    }
    let mut channels = if gray_out { 1 } else { 3 };
    if has_alpha {
        channels += 1;
    }
    return (space, gray_out, has_alpha, premultiply, channels);
}

fn produce_image(d: &mut Decoder, img: &mut Image, options: Options) -> Result<(), Error> {
    if d.wide {
        return produce_image_wide(d, img, options);
    }
    let mut ci = 0usize;
    while ci < d.component_count as usize {
        if d.components[ci].coefficients.is_empty() {
            if d.components[ci].plane.is_empty() {
                return Err(Error::Missing_Image_Data);
            }
            ci += 1;
            continue;
        }
        let len = (d.components[ci].plane_stride * d.components[ci].blocks_h * 8) as usize;
        d.components[ci].plane = vec![0u8; len];
        let blocks_w = d.components[ci].blocks_w;
        let blocks_h = d.components[ci].blocks_h;
        let stride_blocks = d.components[ci].stride as usize;
        let plane_stride = d.components[ci].plane_stride as usize;
        let mut by = 0i32;
        while by < blocks_h {
            let mut bx = 0i32;
            while bx < blocks_w {
                let off = (by as usize * stride_blocks + bx as usize) * COEFFICIENT_COUNT;
                let mut block = [0i16; COEFFICIENT_COUNT];
                let coeffs = &d.components[ci].coefficients;
                let mut k = 0usize;
                while k < COEFFICIENT_COUNT {
                    block[k] = coeffs[off + k];
                    k += 1;
                }
                let quant = d.components[ci].quant;
                let out_off = by as usize * 8 * plane_stride + bx as usize * 8;
                let c = &mut d.components[ci];
                idct_block(&block, &quant, &mut c.plane[out_off..], plane_stride);
                bx += 1;
            }
            by += 1;
        }
        d.components[ci].coefficients.clear();
        ci += 1;
    }
    let (space, gray_out, has_alpha, premultiply, channels) = output_layout(d, options);
    let width = img.width as usize;
    let height = img.height as usize;
    let ch = channels as usize;
    img.pixels = vec![0u8; width * height * ch];
    img.channels = channels;
    img.depth = 8;
    let count = d.component_count as usize;
    let mut buffers = Vec::with_capacity(count);
    let mut ii = 0usize;
    while ii < count {
        buffers.push(vec![0u8; width + 8]);
        ii += 1;
    }
    let mut rows = Vec::with_capacity(count);
    ii = 0;
    while ii < count {
        rows.push(vec![0u8; width]);
        ii += 1;
    }
    let mut colsum = vec![0i16; width + 16];
    let mut y = 0usize;
    while y < height {
        ii = 0;
        while ii < count {
            upsample_row(d, ii, y as i32, &mut buffers[ii], &mut colsum, width);
            rows[ii].copy_from_slice(&buffers[ii][..width]);
            ii += 1;
        }
        let out_base = y * width * ch;
        if space == JPEG_Color_Space::Gray {
            let mut x = 0usize;
            while x < width {
                let g = rows[0][x];
                if gray_out {
                    img.pixels[out_base + x * ch] = g;
                } else {
                    img.pixels[out_base + x * ch] = g;
                    img.pixels[out_base + x * ch + 1] = g;
                    img.pixels[out_base + x * ch + 2] = g;
                }
                x += 1;
            }
        } else if space == JPEG_Color_Space::Gray_Alpha {
            let mut x = 0usize;
            while x < width {
                let mut g = rows[0][x];
                let a = rows[1][x];
                if premultiply {
                    g = image::blend_single_u8(g, a, 0);
                }
                if gray_out {
                    img.pixels[out_base + x * ch] = g;
                    if has_alpha {
                        img.pixels[out_base + x * ch + 1] = a;
                    }
                    x += 1;
                    continue;
                }
                img.pixels[out_base + x * ch] = g;
                img.pixels[out_base + x * ch + 1] = g;
                img.pixels[out_base + x * ch + 2] = g;
                if has_alpha {
                    img.pixels[out_base + x * ch + 3] = a;
                }
                x += 1;
            }
            y += 1;
            continue;
        } else if space == JPEG_Color_Space::YCbCr {
            if channels == 4 {
                ycc_row(
                    &rows[0],
                    &rows[1],
                    &rows[2],
                    &mut img.pixels[out_base..],
                    width,
                    4,
                );
                y += 1;
                continue;
            }
            ycc_row(
                &rows[0],
                &rows[1],
                &rows[2],
                &mut img.pixels[out_base..],
                width,
                3,
            );
        } else if space == JPEG_Color_Space::RGB {
            let mut x = 0usize;
            while x < width {
                img.pixels[out_base + x * ch] = rows[0][x];
                img.pixels[out_base + x * ch + 1] = rows[1][x];
                img.pixels[out_base + x * ch + 2] = rows[2][x];
                x += 1;
            }
        } else if space == JPEG_Color_Space::CMYK {
            let mut x = 0usize;
            while x < width {
                img.pixels[out_base + x * 4] = rows[0][x];
                img.pixels[out_base + x * 4 + 1] = rows[1][x];
                img.pixels[out_base + x * 4 + 2] = rows[2][x];
                img.pixels[out_base + x * 4 + 3] = rows[3][x];
                x += 1;
            }
        } else if space == JPEG_Color_Space::YCCK {
            let mut x = 0usize;
            while x < width {
                let luma = rows[0][x] as i32;
                let cb = rows[1][x] as i32 - 128;
                let cr = rows[2][x] as i32 - 128;
                img.pixels[out_base + x * 4] =
                    (255 - clamp_i32(luma + ((91881 * cr + 32768) >> 16), 0, 255)) as u8;
                img.pixels[out_base + x * 4 + 1] = (255
                    - clamp_i32(luma + ((-22554 * cb - 46802 * cr + 32768) >> 16), 0, 255))
                    as u8;
                img.pixels[out_base + x * 4 + 2] =
                    (255 - clamp_i32(luma + ((116130 * cb + 32768) >> 16), 0, 255)) as u8;
                img.pixels[out_base + x * 4 + 3] = rows[3][x];
                x += 1;
            }
        }
        if has_alpha {
            let mut x = 0usize;
            while x < width {
                img.pixels[out_base + x * ch + ch - 1] = 255;
                x += 1;
            }
        }
        y += 1;
    }
    return Ok(());
}

fn replicate_bits(v: u32, from: i32, to: i32) -> u32 {
    let mut out: u32 = 0;
    let mut bits = to;
    while bits > 0 {
        if bits >= from {
            out |= v << ((bits - from) as u32);
            bits -= from;
        } else {
            out |= v >> ((from - bits) as u32);
            bits = 0;
        }
    }
    return out;
}

fn ycc_to_rgb_wide(
    luma: &[u16],
    cb: &[u16],
    cr: &[u16],
    rgb0: &mut [u16],
    rgb1: &mut [u16],
    rgb2: &mut [u16],
    center: i32,
    maxval: i32,
) {
    let width = luma.len();
    let mut x = 0usize;
    while x < width {
        let l = luma[x] as i32;
        let vb = cb[x] as i32 - center;
        let vr = cr[x] as i32 - center;
        rgb0[x] = clamp_i32(l + ((91881 * vr + 32768) >> 16), 0, maxval) as u16;
        rgb1[x] = clamp_i32(l + ((-22554 * vb - 46802 * vr + 32768) >> 16), 0, maxval) as u16;
        rgb2[x] = clamp_i32(l + ((116130 * vb + 32768) >> 16), 0, maxval) as u16;
        x += 1;
    }
    return;
}

fn store_rgb_wide(
    img: &mut Image,
    y: usize,
    channels: usize,
    rgb0: &[u16],
    rgb1: &[u16],
    rgb2: &[u16],
    scale: Option<&Vec<u16>>,
    alpha: u16,
) {
    let width = img.width as usize;
    let out_base = y * width * channels;
    if img.depth == 16 {
        let mut x = 0usize;
        while x < width {
            let r = if scale.is_some() {
                match scale {
                    Some(s) => s[rgb0[x] as usize],
                    None => rgb0[x],
                }
            } else {
                rgb0[x]
            };
            let g = if scale.is_some() {
                match scale {
                    Some(s) => s[rgb1[x] as usize],
                    None => rgb1[x],
                }
            } else {
                rgb1[x]
            };
            let b = if scale.is_some() {
                match scale {
                    Some(s) => s[rgb2[x] as usize],
                    None => rgb2[x],
                }
            } else {
                rgb2[x]
            };
            image::write_u16_sample(&mut img.pixels, out_base + x * channels, r);
            image::write_u16_sample(&mut img.pixels, out_base + x * channels + 1, g);
            image::write_u16_sample(&mut img.pixels, out_base + x * channels + 2, b);
            if channels == 4 {
                let a = if scale.is_some() {
                    match scale {
                        Some(s) => s[alpha as usize],
                        None => alpha,
                    }
                } else {
                    alpha
                };
                image::write_u16_sample(&mut img.pixels, out_base + x * channels + 3, a);
            }
            x += 1;
        }
        return;
    }
    let mut x = 0usize;
    while x < width {
        let r = if scale.is_some() {
            match scale {
                Some(s) => s[rgb0[x] as usize] as u8,
                None => rgb0[x] as u8,
            }
        } else {
            rgb0[x] as u8
        };
        let g = if scale.is_some() {
            match scale {
                Some(s) => s[rgb1[x] as usize] as u8,
                None => rgb1[x] as u8,
            }
        } else {
            rgb1[x] as u8
        };
        let b = if scale.is_some() {
            match scale {
                Some(s) => s[rgb2[x] as usize] as u8,
                None => rgb2[x] as u8,
            }
        } else {
            rgb2[x] as u8
        };
        img.pixels[out_base + x * channels] = r;
        img.pixels[out_base + x * channels + 1] = g;
        img.pixels[out_base + x * channels + 2] = b;
        if channels == 4 {
            let a = if scale.is_some() {
                match scale {
                    Some(s) => s[alpha as usize] as u8,
                    None => alpha as u8,
                }
            } else {
                alpha as u8
            };
            img.pixels[out_base + x * channels + 3] = a;
        }
        x += 1;
    }
    return;
}

fn store_gray_wide(img: &mut Image, y: usize, gray: &[u16], scale: Option<&Vec<u16>>) {
    let width = img.width as usize;
    if img.depth == 16 {
        let mut x = 0usize;
        while x < width {
            let v = if scale.is_some() {
                match scale {
                    Some(s) => s[gray[x] as usize],
                    None => gray[x],
                }
            } else {
                gray[x]
            };
            image::write_u16_sample(&mut img.pixels, y * width + x, v);
            x += 1;
        }
        return;
    }
    let out_base = y * width;
    let mut x = 0usize;
    while x < width {
        let v = if scale.is_some() {
            match scale {
                Some(s) => s[gray[x] as usize] as u8,
                None => gray[x] as u8,
            }
        } else {
            gray[x] as u8
        };
        img.pixels[out_base + x] = v;
        x += 1;
    }
    return;
}

fn idct_coefficients_wide(d: &mut Decoder) -> Result<(), Error> {
    let (center, maxval, flip) = idct_wide_parameters(d);
    let mut ci = 0usize;
    while ci < d.component_count as usize {
        if d.components[ci].coefficients.is_empty() {
            if d.components[ci].plane16.is_empty() {
                return Err(Error::Missing_Image_Data);
            }
            ci += 1;
            continue;
        }
        let len = (d.components[ci].plane_stride * d.components[ci].blocks_h * 8) as usize;
        d.components[ci].plane16 = vec![0u16; len];
        let blocks_w = d.components[ci].blocks_w;
        let blocks_h = d.components[ci].blocks_h;
        let stride_blocks = d.components[ci].stride as usize;
        let plane_stride = d.components[ci].plane_stride as usize;
        let mut by = 0i32;
        while by < blocks_h {
            let mut bx = 0i32;
            while bx < blocks_w {
                let off = (by as usize * stride_blocks + bx as usize) * COEFFICIENT_COUNT;
                let mut block = [0i16; COEFFICIENT_COUNT];
                let coeffs = &d.components[ci].coefficients;
                let mut k = 0usize;
                while k < COEFFICIENT_COUNT {
                    block[k] = coeffs[off + k];
                    k += 1;
                }
                let quant = d.components[ci].quant;
                let out_off = by as usize * 8 * plane_stride + bx as usize * 8;
                let c = &mut d.components[ci];
                idct_block_wide(
                    &block,
                    &quant,
                    &mut c.plane16[out_off..],
                    plane_stride,
                    center,
                    maxval,
                    flip,
                );
                bx += 1;
            }
            by += 1;
        }
        d.components[ci].coefficients.clear();
        ci += 1;
    }
    return Ok(());
}

fn produce_image_wide(d: &mut Decoder, img: &mut Image, options: Options) -> Result<(), Error> {
    match idct_coefficients_wide(d) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let (space, gray_out, has_alpha, premultiply, channels) = output_layout(d, options);
    let precision = d.precision;
    let depth = if precision <= 8 { 8 } else { 16 };
    let maxval = (1u32 << (precision as u32)) - 1;
    let center = 1i64 << (precision - 1) as u32;
    let mut scale: Option<Vec<u16>> = None;
    if precision != depth && !options.contains(Options::do_not_expand_channels) {
        let mut s = vec![0u16; maxval as usize + 1];
        let mut i = 0usize;
        while i < s.len() {
            s[i] = replicate_bits(i as u32, precision, depth) as u16;
            i += 1;
        }
        scale = Some(s);
    }
    let width = img.width as usize;
    let height = img.height as usize;
    let ch = channels as usize;
    img.pixels = vec![0u8; width * height * ch * (depth as usize) / 8];
    img.channels = channels;
    img.depth = depth;
    let count = d.component_count as usize;
    let mut buffers = Vec::with_capacity(count);
    let mut ii = 0usize;
    while ii < count {
        buffers.push(vec![0u16; width + 8]);
        ii += 1;
    }
    let mut rows = Vec::with_capacity(count);
    ii = 0;
    while ii < count {
        rows.push(vec![0u16; width]);
        ii += 1;
    }
    let mut colsum = vec![0u32; width + 16];
    let mut line = vec![0u16; width * ch];
    let mut rgb0 = vec![0u16; width];
    let mut rgb1 = vec![0u16; width];
    let mut rgb2 = vec![0u16; width];
    let alpha = maxval as u16;
    let mut y = 0usize;
    while y < height {
        ii = 0;
        while ii < count {
            upsample_row16(d, ii, y as i32, &mut buffers[ii], &mut colsum, width);
            rows[ii].copy_from_slice(&buffers[ii][..width]);
            ii += 1;
        }
        if space == JPEG_Color_Space::YCbCr && precision <= 12 {
            ycc_to_rgb_wide(
                &rows[0],
                &rows[1],
                &rows[2],
                &mut rgb0,
                &mut rgb1,
                &mut rgb2,
                center as i32,
                maxval as i32,
            );
            store_rgb_wide(img, y, ch, &rgb0, &rgb1, &rgb2, scale.as_ref(), alpha);
            y += 1;
            continue;
        }
        if space == JPEG_Color_Space::RGB {
            store_rgb_wide(
                img,
                y,
                ch,
                &rows[0],
                &rows[1],
                &rows[2],
                scale.as_ref(),
                alpha,
            );
            y += 1;
            continue;
        }
        if space == JPEG_Color_Space::Gray && gray_out && !has_alpha {
            store_gray_wide(img, y, &rows[0], scale.as_ref());
            y += 1;
            continue;
        }
        if space == JPEG_Color_Space::Gray {
            let mut x = 0usize;
            while x < width {
                let g = rows[0][x];
                if gray_out {
                    line[x * ch] = g;
                } else {
                    line[x * ch] = g;
                    line[x * ch + 1] = g;
                    line[x * ch + 2] = g;
                }
                if has_alpha {
                    line[x * ch + ch - 1] = alpha;
                }
                x += 1;
            }
        } else if space == JPEG_Color_Space::Gray_Alpha {
            let mut x = 0usize;
            while x < width {
                let mut g = rows[0][x];
                let a = rows[1][x];
                if premultiply {
                    g = ((g as u32 * a as u32 + maxval / 2) / maxval) as u16;
                }
                if gray_out {
                    line[x * ch] = g;
                    if has_alpha {
                        line[x * ch + 1] = a;
                    }
                    x += 1;
                    continue;
                }
                line[x * ch] = g;
                line[x * ch + 1] = g;
                line[x * ch + 2] = g;
                if has_alpha {
                    line[x * ch + 3] = a;
                }
                x += 1;
            }
        } else if space == JPEG_Color_Space::YCbCr {
            let top = maxval as i64;
            let mut x = 0usize;
            while x < width {
                let luma = rows[0][x] as i64;
                let cb = rows[1][x] as i64 - center;
                let cr = rows[2][x] as i64 - center;
                line[x * ch] = clamp_i64(luma + ((91881 * cr + 32768) >> 16), 0, top) as u16;
                line[x * ch + 1] =
                    clamp_i64(luma + ((-22554 * cb - 46802 * cr + 32768) >> 16), 0, top) as u16;
                line[x * ch + 2] = clamp_i64(luma + ((116130 * cb + 32768) >> 16), 0, top) as u16;
                if has_alpha {
                    line[x * ch + 3] = alpha;
                }
                x += 1;
            }
        } else if space == JPEG_Color_Space::RGB {
            let mut x = 0usize;
            while x < width {
                line[x * ch] = rows[0][x];
                line[x * ch + 1] = rows[1][x];
                line[x * ch + 2] = rows[2][x];
                if has_alpha {
                    line[x * ch + 3] = alpha;
                }
                x += 1;
            }
        } else if space == JPEG_Color_Space::CMYK {
            let mut x = 0usize;
            while x < width {
                line[x * 4] = rows[0][x];
                line[x * 4 + 1] = rows[1][x];
                line[x * 4 + 2] = rows[2][x];
                line[x * 4 + 3] = rows[3][x];
                x += 1;
            }
        } else if space == JPEG_Color_Space::YCCK {
            let top = maxval as i64;
            let mut x = 0usize;
            while x < width {
                let luma = rows[0][x] as i64;
                let cb = rows[1][x] as i64 - center;
                let cr = rows[2][x] as i64 - center;
                line[x * 4] = (top - clamp_i64(luma + ((91881 * cr + 32768) >> 16), 0, top)) as u16;
                line[x * 4 + 1] = (top
                    - clamp_i64(luma + ((-22554 * cb - 46802 * cr + 32768) >> 16), 0, top))
                    as u16;
                line[x * 4 + 2] =
                    (top - clamp_i64(luma + ((116130 * cb + 32768) >> 16), 0, top)) as u16;
                line[x * 4 + 3] = rows[3][x];
                x += 1;
            }
        }
        if depth == 16 {
            let mut k = 0usize;
            while k < line.len() {
                let v = if scale.is_some() {
                    match &scale {
                        Some(s) => s[line[k] as usize],
                        None => line[k],
                    }
                } else {
                    line[k]
                };
                image::write_u16_sample(&mut img.pixels, y * width * ch + k, v);
                k += 1;
            }
        } else {
            let out_base = y * width * ch;
            let mut k = 0usize;
            while k < line.len() {
                let v = if scale.is_some() {
                    match &scale {
                        Some(s) => s[line[k] as usize] as u8,
                        None => line[k] as u8,
                    }
                } else {
                    line[k] as u8
                };
                img.pixels[out_base + k] = v;
                k += 1;
            }
        }
        y += 1;
    }
    return Ok(());
}

fn add_reference_row(dst: &mut [u16], a: &[u16], b: &[u16], w: usize, expand_h: bool, blend: bool) {
    let n = dst.len();
    if !expand_h {
        if blend {
            let mut x = 0usize;
            while x < n {
                let add = ((a[x] as u32 + b[x] as u32) >> 1) as u16;
                dst[x] = dst[x].wrapping_add(add);
                x += 1;
            }
        } else {
            let mut x = 0usize;
            while x < n {
                dst[x] = dst[x].wrapping_add(a[x]);
                x += 1;
            }
        }
        return;
    }
    let mut half = n / 2;
    if half > w - 1 {
        half = w - 1;
    }
    if blend {
        let mut sx = 0usize;
        while sx < half {
            let a0 = a[sx] as u32;
            let a1 = a[sx + 1] as u32;
            let b0 = b[sx] as u32;
            let b1 = b[sx + 1] as u32;
            dst[2 * sx] = dst[2 * sx].wrapping_add(((a0 + b0) >> 1) as u16);
            dst[2 * sx + 1] =
                dst[2 * sx + 1].wrapping_add(((((a0 + a1) >> 1) + ((b0 + b1) >> 1)) >> 1) as u16);
            sx += 1;
        }
    } else {
        let mut sx = 0usize;
        while sx < half {
            let a0 = a[sx] as u32;
            let a1 = a[sx + 1] as u32;
            dst[2 * sx] = dst[2 * sx].wrapping_add(a0 as u16);
            dst[2 * sx + 1] = dst[2 * sx + 1].wrapping_add(((a0 + a1) >> 1) as u16);
            sx += 1;
        }
    }
    let mut x = 2 * half;
    while x < n {
        let sx = x >> 1;
        let mut s1 = sx + 1;
        if s1 > w - 1 {
            s1 = w - 1;
        }
        let mut va = a[sx] as u32;
        let mut vb = b[sx] as u32;
        if x & 1 != 0 {
            va = (va + a[s1] as u32) >> 1;
            vb = (vb + b[s1] as u32) >> 1;
        }
        let add = if blend {
            ((va + vb) >> 1) as u16
        } else {
            va as u16
        };
        dst[x] = dst[x].wrapping_add(add);
        x += 1;
    }
    return;
}

fn finish_frame(d: &mut Decoder) -> Result<(), Error> {
    if !d.frame_open {
        return Ok(());
    }
    d.frame_open = false;
    match idct_coefficients_wide(d) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut i = 0usize;
    while i < d.component_count as usize {
        let id = d.components[i].id;
        let ri = match find_reference(d, id) {
            Some(v) => v,
            None => {
                i += 1;
                continue;
            }
        };
        if d.differential {
            let expand_h = d.frame_expand_h;
            let expand_v = d.frame_expand_v;
            let r_width = d.references[ri].width;
            let r_height = d.references[ri].height;
            let width = if expand_h { 2 * r_width } else { r_width };
            let height = if expand_v { 2 * r_height } else { r_height };
            if width < d.components[i].width || height < d.components[i].height {
                return Err(Error::Corrupt);
            }
            let c_width = d.components[i].width;
            let c_height = d.components[i].height;
            let c_stride = d.components[i].plane_stride as usize;
            let r_stride = d.references[ri].stride as usize;
            let mut y = 0i32;
            while y < c_height {
                let sy = if expand_v { y >> 1 } else { y };
                let blend = expand_v && y & 1 != 0;
                let sy1 = if blend {
                    let mut v = sy + 1;
                    if v > r_height - 1 {
                        v = r_height - 1;
                    }
                    v
                } else {
                    sy
                };
                let a_off = sy as usize * r_stride;
                let b_off = sy1 as usize * r_stride;
                let w = r_width as usize;
                let a = &d.references[ri].plane[a_off..a_off + w];
                let b_off_data = &d.references[ri].plane[b_off..b_off + w];
                let dst_off = y as usize * c_stride;
                let dst = &mut d.components[i].plane16[dst_off..dst_off + c_width as usize];
                add_reference_row(dst, a, b_off_data, w, expand_h, blend);
                y += 1;
            }
        }
        let plane = std::mem::take(&mut d.components[i].plane16);
        let stride = d.components[i].plane_stride;
        let cw = d.components[i].width;
        let ch = d.components[i].height;
        let r = &mut d.references[ri];
        r.plane = plane;
        r.stride = stride;
        r.width = cw;
        r.height = ch;
        d.components[i] = Component::default();
        i += 1;
    }
    d.component_count = 0;
    return Ok(());
}

fn finish_hierarchy(d: &mut Decoder, img: &mut Image) -> Result<(), Error> {
    let mut height = d.final_height;
    if height == 0 {
        height = img.height;
    }
    let width = d.final_width;
    if width < 0 || height < 0 || (width as i64) * (height as i64) > image::MAX_DIMENSIONS as i64 {
        return Err(Error::Image_Dimensions_Too_Large);
    }
    img.width = width;
    img.height = height;
    img.channels = d.reference_count;
    img.depth = if d.precision <= 8 { 8 } else { 16 };
    d.component_count = d.reference_count;
    d.hmax = d.final_hmax;
    d.vmax = d.final_vmax;
    d.lossless = d.hier_lossless;
    d.differential = false;
    d.progressive = false;
    d.wide = true;
    let maxval = (1i32 << (d.precision as u32)) - 1;
    let mut i = 0usize;
    while i < d.reference_count as usize {
        let id = d.references[i].id;
        let h = d.references[i].h;
        let v = d.references[i].v;
        let r_stride = d.references[i].stride as usize;
        let r_width = d.references[i].width;
        let r_height = d.references[i].height;
        let c_width = (width * h + d.hmax - 1) / d.hmax;
        let c_height = (height * v + d.vmax - 1) / d.vmax;
        if d.references[i].plane.is_empty() || r_width < c_width || r_height < c_height {
            return Err(Error::Missing_Image_Data);
        }
        if d.precision < 16 {
            let mut y = 0usize;
            while y < c_height as usize {
                let base = y * r_stride;
                let mut x = 0usize;
                while x < c_width as usize {
                    let value =
                        clamp_i32(d.references[i].plane[base + x] as i16 as i32, 0, maxval) as u16;
                    d.references[i].plane[base + x] = value;
                    x += 1;
                }
                y += 1;
            }
        }
        let plane = std::mem::take(&mut d.references[i].plane);
        let stride = d.references[i].stride;
        let mut c = Component::default();
        c.id = id;
        c.h = h;
        c.v = v;
        c.width = c_width;
        c.height = c_height;
        c.plane16 = plane;
        c.plane_stride = stride;
        d.components[i] = c;
        i += 1;
    }
    return Ok(());
}
