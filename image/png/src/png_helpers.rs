//! Chunk decoders, builders and colour-space resolution helpers.
//! Allocator arguments are gone: returned metadata owns its strings and vectors.

use std::string::String;
use std::vec::Vec;

use crate::common::{Deflate_Level, Strategy};
use crate::compress;
use crate::image::{self, Chunk, Exif, Exif_Byte_Order, PNG_Chunk_Type};
use crate::png_common::*;

/// A UTC timestamp represented as nanoseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Nanoseconds since 1970-01-01T00:00:00Z.
    pub _nsec: i64,
}

fn is_leap_year(year: i32) -> bool {
    return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
}

fn days_in_month(year: i32, month: i32) -> i32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => return 31,
        4 | 6 | 9 | 11 => return 30,
        2 => {
            if is_leap_year(year) {
                return 29;
            }
            return 28;
        }
        _ => return 0,
    }
}

fn days_from_civil(year: i32, month: i32, day: i32) -> i64 {
    let y: i64 = if month <= 2 {
        (year as i64) - 1
    } else {
        year as i64
    };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m: i64 = month as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + (day as i64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

fn civil_from_days(days: i64, year: &mut i32, month: &mut i32, day: &mut i32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    *year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    *month = m as i32;
    *day = d as i32;
    return;
}

/// Converts UTC calendar fields into a `Time`, rejecting invalid dates or values outside the nanosecond range.
pub fn datetime_to_time(
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: i32,
) -> Option<Time> {
    if month < 1 || month > 12 {
        return None;
    }
    if day < 1 || day > days_in_month(year, month) {
        return None;
    }
    if hour < 0 || hour > 23 || minute < 0 || minute > 59 || second < 0 || second > 60 {
        return None;
    }
    let seconds_in: i64 = hour as i64 * 3600 + minute as i64 * 60 + second as i64;
    let secs = days_from_civil(year, month, day) * 86400 + seconds_in;
    let nsec128: i128 = (secs as i128) * 1_000_000_000i128;
    if nsec128 < i64::MIN as i128 || nsec128 > i64::MAX as i128 {
        return None;
    }
    return Some(Time {
        _nsec: nsec128 as i64,
    });
}

/// Splits a `Time` into UTC calendar fields.
pub fn time_to_datetime(value: Time) -> (i32, i32, i32, i32, i32, i32) {
    let total_secs = value._nsec.div_euclid(1_000_000_000);
    let nanos = value._nsec.rem_euclid(1_000_000_000);
    let days = total_secs.div_euclid(86400);
    let sod = total_secs.rem_euclid(86400);
    let mut year = 0i32;
    let mut month = 0i32;
    let mut day = 0i32;
    civil_from_days(days, &mut year, &mut month, &mut day);
    let hour = (sod / 3600) as i32;
    let minute = ((sod % 3600) / 60) as i32;
    let second = (sod % 60) as i32;
    let _ = nanos;
    return (year, month, day, hour, minute, second);
}

/// Decodes a `gAMA` chunk to a floating-point gamma value.
pub fn gamma(c: &Chunk) -> Option<f32> {
    if c.header.r#type != PNG_Chunk_Type::gAMA || !is_valid_chunk_data(c) {
        return None;
    }
    let gama = gama_from_bytes(&c.data);
    return Some((gama.gamma_100k as f32) / 100_000.0_f32);
}

/// Decodes a `pHYs` chunk to pixels-per-unit dimensions.
pub fn phys(c: &Chunk) -> Option<pHYs> {
    if c.header.r#type != PNG_Chunk_Type::pHYs || !is_valid_chunk_data(c) {
        return None;
    }
    return Some(phys_from_bytes(&c.data));
}

/// Converts a `pHYs` chunk's pixels-per-metre values into horizontal and vertical DPI.
pub fn phys_to_dpi(p: pHYs) -> (f32, f32) {
    return (
        (p.ppu_x as f32) / INCHES_PER_METER,
        (p.ppu_y as f32) / INCHES_PER_METER,
    );
}

/// Decodes a `tIME` chunk to raw UTC calendar fields.
pub fn time(c: &Chunk) -> Option<tIME> {
    if c.header.r#type != PNG_Chunk_Type::tIME || !is_valid_chunk_data(c) {
        return None;
    }
    return Some(time_from_bytes(&c.data));
}

/// Decodes a `tIME` chunk to a `Time` in UTC; leap second 60 becomes 59.
pub fn core_time(c: &Chunk) -> Option<Time> {
    let tm = match time(c) {
        Some(v) => v,
        None => return None,
    };
    let second = if tm.second > 59 { 59 } else { tm.second };
    return datetime_to_time(
        tm.year as i32,
        tm.month as i32,
        tm.day as i32,
        tm.hour as i32,
        tm.minute as i32,
        second as i32,
    );
}

/// Decodes a `tEXt`, `zTXt`, or `iTXt` chunk into a `Text` struct.
pub fn text(c: &Chunk) -> Option<Text> {
    if c.data.len() != c.header.length as usize || !is_valid_chunk_data(c) {
        return None;
    }
    let chunk_type = c.header.r#type;
    if chunk_type == PNG_Chunk_Type::tEXt {
        let mut fields = split_all(&c.data, 0);
        if fields.len() != 2 {
            return None;
        }
        let second = fields.pop();
        let first = fields.pop();
        let kw_bytes = match first {
            Some(v) => v,
            None => return None,
        };
        let text_bytes = match second {
            Some(v) => v,
            None => return None,
        };
        let keyword = match std::str::from_utf8(kw_bytes) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        let value = match std::str::from_utf8(text_bytes) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        return Some(Text {
            keyword,
            keyword_localized: String::new(),
            language: String::new(),
            text: value,
        });
    }
    if chunk_type == PNG_Chunk_Type::zTXt {
        let fields = split_n(&c.data, 0, 3);
        if fields.len() != 3 || fields[1].len() != 0 {
            return None;
        }
        let buf = match inflate_chunk_payload(fields[2]) {
            Ok(v) => v,
            Err(_) => return None,
        };
        let keyword = match std::str::from_utf8(fields[0]) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        let value = match std::str::from_utf8(&buf) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        return Some(Text {
            keyword,
            keyword_localized: String::new(),
            language: String::new(),
            text: value,
        });
    }
    if chunk_type == PNG_Chunk_Type::iTXt {
        let split = match split_keyword(&c.data) {
            Some(v) => v,
            None => return None,
        };
        let keyword = split.0;
        let full_rest = split.1;
        if full_rest.len() < 2 {
            return None;
        }
        let compression_flag = full_rest[0];
        let rest = &full_rest[2..];
        let null = match index_byte(rest, 0) {
            Some(v) => v,
            None => return None,
        };
        let language = match std::str::from_utf8(&rest[..null]) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        let rest_after_lang = &rest[null + 1..];
        let null2 = match index_byte(rest_after_lang, 0) {
            Some(v) => v,
            None => return None,
        };
        let keyword_localized = match std::str::from_utf8(&rest_after_lang[..null2]) {
            Ok(v) => v.to_string(),
            Err(_) => return None,
        };
        let value_bytes = &rest_after_lang[null2 + 1..];
        let value: String;
        if compression_flag == 0 {
            value = match std::str::from_utf8(value_bytes) {
                Ok(v) => v.to_string(),
                Err(_) => return None,
            };
        } else {
            let buf = match inflate_chunk_payload(value_bytes) {
                Ok(v) => v,
                Err(_) => return None,
            };
            value = match std::str::from_utf8(&buf) {
                Ok(v) => v.to_string(),
                Err(_) => return None,
            };
        }
        return Some(Text {
            keyword,
            keyword_localized,
            language,
            text: value,
        });
    }
    return None;
}

fn split_all(data: &[u8], separator: u8) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < data.len() {
        if data[i] == separator {
            out.push(&data[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    out.push(&data[start..]);
    return out;
}

fn split_n(data: &[u8], separator: u8, n: usize) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < data.len() && out.len() + 1 < n {
        if data[i] == separator {
            out.push(&data[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    out.push(&data[start..]);
    return out;
}

/// Frees a `Text`; a no-op because strings are owned.
pub fn text_destroy(_text: Text) {
    return;
}

/// Decodes an `iCCP` chunk, inflating its zlib-compressed ICC profile.
pub fn iccp(c: &Chunk) -> Option<iCCP> {
    if c.header.r#type != PNG_Chunk_Type::iCCP || !is_valid_chunk_data(c) {
        return None;
    }
    let split = match split_keyword(&c.data) {
        Some(v) => v,
        None => return None,
    };
    if split.1.len() < 2 {
        return None;
    }
    let buf = match inflate_chunk_payload(&split.1[1..]) {
        Ok(v) => v,
        Err(_) => return None,
    };
    if !is_valid_icc_profile(&buf) {
        return None;
    }
    return Some(iCCP {
        name: split.0,
        profile: buf,
    });
}

/// Frees an `iCCP`; a no-op because data is owned.
pub fn iccp_destroy(_i: iCCP) {
    return;
}

/// Decodes an `sRGB` chunk to its rendering intent.
pub fn srgb(c: &Chunk) -> Option<sRGB> {
    if c.header.r#type != PNG_Chunk_Type::sRGB || !is_valid_chunk_data(c) {
        return None;
    }
    if c.data[0] > 3 {
        return None;
    }
    return Some(sRGB {
        intent: sRGB_Rendering_Intent(c.data[0]),
    });
}

/// Decodes a `PLTE` chunk into a fixed-capacity `PLTE` table.
pub fn plte(c: &Chunk) -> Option<PLTE> {
    if c.header.r#type != PNG_Chunk_Type::PLTE || !is_valid_chunk_data(c) {
        return None;
    }
    let count = c.data.len() / 3;
    let mut res = PLTE::default();
    let mut i = 0usize;
    while i < count {
        res.entries[i] = [c.data[i * 3], c.data[i * 3 + 1], c.data[i * 3 + 2]];
        i += 1;
    }
    res.used = count as u16;
    return Some(res);
}

/// Decodes an `sPLT` suggested-palette chunk.
pub fn splt(c: &Chunk) -> Option<sPLT> {
    if c.header.r#type != PNG_Chunk_Type::sPLT || !is_valid_chunk_data(c) {
        return None;
    }
    let split = match split_keyword(&c.data) {
        Some(v) => v,
        None => return None,
    };
    if split.1.len() < 1 {
        return None;
    }
    let depth = split.1[0];
    let data = &split.1[1..];
    if depth == 8 {
        let count = data.len() / 6;
        let mut entries = Vec::with_capacity(count);
        let mut i = 0usize;
        while i < count {
            let off = i * 6;
            entries.push(sPLT_Entry_8 {
                color: [data[off], data[off + 1], data[off + 2], data[off + 3]],
                frequency: read_u16be(data, off + 4),
            });
            i += 1;
        }
        return Some(sPLT {
            name: split.0,
            depth,
            entries: sPLT_Entries::list_8(entries),
            used: count as u16,
        });
    }
    if depth == 16 {
        let count = data.len() / 10;
        let mut entries = Vec::with_capacity(count);
        let mut i = 0usize;
        while i < count {
            let off = i * 10;
            entries.push(sPLT_Entry_16 {
                color: [
                    read_u16be(data, off),
                    read_u16be(data, off + 2),
                    read_u16be(data, off + 4),
                    read_u16be(data, off + 6),
                ],
                frequency: read_u16be(data, off + 8),
            });
            i += 1;
        }
        return Some(sPLT {
            name: split.0,
            depth,
            entries: sPLT_Entries::list_16(entries),
            used: count as u16,
        });
    }
    return None;
}

/// Frees an `sPLT`; a no-op because data is owned.
pub fn splt_destroy(_s: sPLT) {
    return;
}

/// Decodes an `sBIT` chunk to per-channel significant bit counts.
pub fn sbit(c: &Chunk) -> Option<[u8; 4]> {
    if c.header.r#type != PNG_Chunk_Type::sBIT || !is_valid_chunk_data(c) {
        return None;
    }
    let mut res = [0u8; 4];
    let mut i = 0usize;
    while i < c.data.len() {
        res[i] = c.data[i];
        i += 1;
    }
    return Some(res);
}

/// Decodes an `hIST` chunk into native `u16` frequencies.
pub fn hist(c: &Chunk) -> Option<hIST> {
    if c.header.r#type != PNG_Chunk_Type::hIST || !is_valid_chunk_data(c) {
        return None;
    }
    let count = c.data.len() / 2;
    let mut res = hIST::default();
    let mut i = 0usize;
    while i < count {
        res.entries[i] = read_u16be(&c.data, i * 2);
        i += 1;
    }
    res.used = count as u16;
    return Some(res);
}

/// Decodes a `cHRM` chunk to CIE 1931 chromaticity coordinates.
pub fn chrm(c: &Chunk) -> Option<cHRM> {
    if c.header.r#type != PNG_Chunk_Type::cHRM || !is_valid_chunk_data(c) {
        return None;
    }
    let raw = chrm_raw_from_bytes(&c.data);
    return Some(cHRM {
        w: CIE_1931 {
            x: raw.w.x as f32 / 100_000.0,
            y: raw.w.y as f32 / 100_000.0,
        },
        r: CIE_1931 {
            x: raw.r.x as f32 / 100_000.0,
            y: raw.r.y as f32 / 100_000.0,
        },
        g: CIE_1931 {
            x: raw.g.x as f32 / 100_000.0,
            y: raw.g.y as f32 / 100_000.0,
        },
        b: CIE_1931 {
            x: raw.b.x as f32 / 100_000.0,
            y: raw.b.y as f32 / 100_000.0,
        },
    });
}

/// Validates an `eXIf` chunk's byte-order header and returns its payload.
pub fn exif(c: &Chunk) -> Option<Exif> {
    if c.header.r#type != PNG_Chunk_Type::eXIf || !is_valid_chunk_data(c) {
        return None;
    }
    let byte_order = if c.data[0] == b'M' {
        Exif_Byte_Order::big_endian
    } else {
        Exif_Byte_Order::little_endian
    };
    return Some(Exif {
        byte_order,
        data: c.data.clone(),
    });
}

/// Decodes a PNG Third Edition `cICP` chunk.
pub fn cicp(c: &Chunk) -> Option<cICP> {
    if c.header.r#type != PNG_Chunk_Type::cICP || !is_valid_chunk_data(c) {
        return None;
    }
    return Some(cICP {
        color_primaries: c.data[0],
        transfer_characteristics: c.data[1],
        matrix_coefficients: c.data[2],
        video_full_range_flag: c.data[3],
    });
}

/// Decodes a PNG Third Edition `mDCV` chunk.
pub fn mdcv(c: &Chunk) -> Option<mDCV> {
    if c.header.r#type != PNG_Chunk_Type::mDCV || !is_valid_chunk_data(c) {
        return None;
    }
    let raw = mdcv_raw_from_bytes(&c.data);
    return Some(mDCV {
        r: CIE_1931 {
            x: raw.r.x as f32 / 50_000.0,
            y: raw.r.y as f32 / 50_000.0,
        },
        g: CIE_1931 {
            x: raw.g.x as f32 / 50_000.0,
            y: raw.g.y as f32 / 50_000.0,
        },
        b: CIE_1931 {
            x: raw.b.x as f32 / 50_000.0,
            y: raw.b.y as f32 / 50_000.0,
        },
        w: CIE_1931 {
            x: raw.w.x as f32 / 50_000.0,
            y: raw.w.y as f32 / 50_000.0,
        },
        max_luminance: raw.max_luminance as f32 / 10_000.0,
        min_luminance: raw.min_luminance as f32 / 10_000.0,
    });
}

/// Decodes a PNG Third Edition `cLLI` chunk.
pub fn clli(c: &Chunk) -> Option<cLLI> {
    if c.header.r#type != PNG_Chunk_Type::cLLI || !is_valid_chunk_data(c) {
        return None;
    }
    let raw = clli_raw_from_bytes(&c.data);
    return Some(cLLI {
        max_content_light_level: raw.max_content_light_level as f32 / 10_000.0,
        max_frame_average_light_level: raw.max_frame_average_light_level as f32 / 10_000.0,
    });
}

/// Resolves the effective colour space and HDR metadata from `info.chunks`.
pub fn color_info(info: Option<&crate::PNG_Info>) -> Option<Color_Info> {
    let parsed_info = match info {
        Some(v) => v,
        None => return None,
    };
    let mut cicp_chunk: Option<&Chunk> = None;
    let mut iccp_chunk: Option<&Chunk> = None;
    let mut srgb_chunk: Option<&Chunk> = None;
    let mut chrm_chunk: Option<&Chunk> = None;
    let mut gama_chunk: Option<&Chunk> = None;
    let mut res = Color_Info::default();
    let mut i = 0usize;
    while i < parsed_info.chunks.len() {
        let chunk = &parsed_info.chunks[i];
        let t = chunk.header.r#type;
        if t == PNG_Chunk_Type::cICP {
            if cicp_chunk.is_none() {
                cicp_chunk = Some(chunk);
            }
        } else if t == PNG_Chunk_Type::iCCP {
            if iccp_chunk.is_none() {
                iccp_chunk = Some(chunk);
            }
        } else if t == PNG_Chunk_Type::sRGB {
            if srgb_chunk.is_none() {
                srgb_chunk = Some(chunk);
            }
        } else if t == PNG_Chunk_Type::cHRM {
            if chrm_chunk.is_none() {
                chrm_chunk = Some(chunk);
            }
        } else if t == PNG_Chunk_Type::gAMA {
            if gama_chunk.is_none() {
                gama_chunk = Some(chunk);
            }
        } else if t == PNG_Chunk_Type::mDCV {
            if res.mdcv.is_none() {
                if let Some(parsed) = mdcv(chunk) {
                    res.mdcv = Some(parsed);
                }
            }
        } else if t == PNG_Chunk_Type::cLLI {
            if res.clli.is_none() {
                if let Some(parsed) = clli(chunk) {
                    res.clli = Some(parsed);
                }
            }
        }
        i += 1;
    }
    if let Some(chunk) = cicp_chunk {
        if let Some(parsed) = cicp(chunk) {
            res.space = Some(Color_Space::CICP(parsed));
        }
    }
    if res.space.is_none() {
        if let Some(chunk) = iccp_chunk {
            if let Some(parsed) = iccp(chunk) {
                res.space = Some(Color_Space::ICCP(parsed));
            }
        }
    }
    if res.space.is_none() {
        if let Some(chunk) = srgb_chunk {
            if let Some(parsed) = srgb(chunk) {
                res.space = Some(Color_Space::SRGB(parsed));
            }
        }
    }
    if res.space.is_none() {
        let mut cg = Color_Chromaticity_Gamma::default();
        if let Some(chunk) = chrm_chunk {
            if let Some(parsed) = chrm(chunk) {
                cg.chrm = Some(parsed);
            }
        }
        if let Some(chunk) = gama_chunk {
            if let Some(parsed) = gamma(chunk) {
                cg.gamma = Some(parsed);
            }
        }
        if cg.chrm.is_some() || cg.gamma.is_some() {
            res.space = Some(Color_Space::Color_Chromaticity_Gamma(cg));
        }
    }
    if res.space.is_none() && res.mdcv.is_none() && res.clli.is_none() {
        return None;
    }
    return Some(res);
}

/// Frees resources in a `Color_Info`; a no-op because data is owned.
pub fn color_info_destroy(_ci: Color_Info) {
    return;
}

/// Frees a chunk; a no-op because its payload is owned.
pub fn chunk_destroy(_chunk: Chunk) {
    return;
}

/// Frees all chunks in a slice by replacing them with empty chunks.
pub fn chunks_destroy(chunks: &mut [Chunk]) {
    let empty = Chunk::default();
    let mut i = 0usize;
    while i < chunks.len() {
        chunks[i] = empty.clone();
        i += 1;
    }
    return;
}

/// Builds a `Chunk` with a copied payload and computed CRC-32.
pub fn make_chunk(chunk_type: PNG_Chunk_Type, data: &[u8]) -> Result<Chunk, Error> {
    if !is_writable_chunk_type(chunk_type) {
        return Err(Error::Incompatible_Options);
    }
    if data.len() as u64 > max_chunk_payload(chunk_type) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let candidate = Chunk {
        header: crate::image::PNG_Chunk_Header {
            length: data.len() as u32,
            r#type: chunk_type,
        },
        data: data.to_vec(),
        crc: 0,
    };
    if !is_valid_chunk_data(&candidate) {
        return Err(Error::Incompatible_Options);
    }
    return Ok(finish_built_chunk(chunk_type, candidate.data));
}

/// Builds a `PLTE` palette chunk from 1..=256 RGB entries.
pub fn make_plte(entries: &[PLTE_Entry]) -> Result<Chunk, Error> {
    if entries.is_empty() || entries.len() > 256 {
        return Err(Error::Incompatible_Options);
    }
    let mut bytes = Vec::with_capacity(entries.len() * 3);
    let mut i = 0usize;
    while i < entries.len() {
        bytes.push(entries[i][0]);
        bytes.push(entries[i][1]);
        bytes.push(entries[i][2]);
        i += 1;
    }
    return make_chunk(PNG_Chunk_Type::PLTE, &bytes);
}

/// Builds a `tRNS` chunk of per-entry alpha values for a paletted image.
pub fn make_trns_palette(alphas: &[u8]) -> Result<Chunk, Error> {
    return make_chunk(PNG_Chunk_Type::tRNS, alphas);
}

/// Builds a `tRNS` chunk holding a single transparent grayscale sample key.
pub fn make_trns_gray(gray: u16) -> Result<Chunk, Error> {
    let mut out = Vec::with_capacity(2);
    write_u16be(&mut out, gray);
    return make_chunk(PNG_Chunk_Type::tRNS, &out);
}

/// Builds a `tRNS` chunk holding a single transparent RGB sample key.
pub fn make_trns_rgb(rgb: [u16; 3]) -> Result<Chunk, Error> {
    let mut out = Vec::with_capacity(6);
    write_u16be(&mut out, rgb[0]);
    write_u16be(&mut out, rgb[1]);
    write_u16be(&mut out, rgb[2]);
    return make_chunk(PNG_Chunk_Type::tRNS, &out);
}

/// Builds a `bKGD` chunk referencing a palette index.
pub fn make_bkgd_palette(index: u8) -> Result<Chunk, Error> {
    return make_chunk(PNG_Chunk_Type::bKGD, &[index]);
}

/// Builds a `bKGD` chunk holding a grayscale background sample.
pub fn make_bkgd_gray(gray: u16) -> Result<Chunk, Error> {
    let mut out = Vec::with_capacity(2);
    write_u16be(&mut out, gray);
    return make_chunk(PNG_Chunk_Type::bKGD, &out);
}

/// Builds a `bKGD` chunk holding an RGB background sample.
pub fn make_bkgd_rgb(rgb: [u16; 3]) -> Result<Chunk, Error> {
    let mut out = Vec::with_capacity(6);
    write_u16be(&mut out, rgb[0]);
    write_u16be(&mut out, rgb[1]);
    write_u16be(&mut out, rgb[2]);
    return make_chunk(PNG_Chunk_Type::bKGD, &out);
}

/// Builds an `sBIT` significant-bits chunk.
pub fn make_sbit(bits: &[u8]) -> Result<Chunk, Error> {
    if bits.is_empty() || bits.len() > 4 {
        return Err(Error::Incompatible_Options);
    }
    let mut i = 0usize;
    while i < bits.len() {
        if bits[i] < 1 || bits[i] > 16 {
            return Err(Error::Incompatible_Options);
        }
        i += 1;
    }
    return make_chunk(PNG_Chunk_Type::sBIT, bits);
}

/// Builds a `gAMA` chunk from a floating-point gamma value.
pub fn make_gamma(value: f32) -> Result<Chunk, Error> {
    let scaled = match scale_f32_to_u32(value, 100_000.0, false) {
        Some(v) => v,
        None => return Err(Error::Incompatible_Options),
    };
    let data = gama_to_bytes(gAMA { gamma_100k: scaled });
    return make_chunk(PNG_Chunk_Type::gAMA, &data);
}

/// Builds a `cHRM` primary-chromaticities chunk.
pub fn make_chrm(value: cHRM) -> Result<Chunk, Error> {
    let mut raw = cHRM_Raw::default();
    match scale_f32_to_u32(value.w.x, 100_000.0, true) {
        Some(v) => raw.w.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.w.y, 100_000.0, true) {
        Some(v) => raw.w.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.r.x, 100_000.0, true) {
        Some(v) => raw.r.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.r.y, 100_000.0, true) {
        Some(v) => raw.r.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.g.x, 100_000.0, true) {
        Some(v) => raw.g.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.g.y, 100_000.0, true) {
        Some(v) => raw.g.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.b.x, 100_000.0, true) {
        Some(v) => raw.b.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.b.y, 100_000.0, true) {
        Some(v) => raw.b.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    let data = chrm_raw_to_bytes(raw);
    return make_chunk(PNG_Chunk_Type::cHRM, &data);
}

/// Builds an `sRGB` chunk for a rendering intent.
pub fn make_srgb(intent: sRGB_Rendering_Intent) -> Result<Chunk, Error> {
    return make_chunk(PNG_Chunk_Type::sRGB, &[intent.value()]);
}

/// Builds an `iCCP` chunk, zlib-compressing `profile`.
pub fn make_iccp(name: &str, profile: &[u8], level: Deflate_Level) -> Result<Chunk, Error> {
    if !is_valid_png_keyword(name) || !is_valid_icc_profile(profile) {
        return Err(Error::Incompatible_Options);
    }
    if profile.len() as u64 > MAX_CHUNK_SIZE as u64 {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut compressed = Vec::new();
    let options = compress::Options::default();
    let result =
        crate::deflate::compress_zlib(&mut compressed, profile, level, options, Strategy::Default);
    match result {
        Ok(()) => {}
        Err(err) => return Err(map_compress_error(err)),
    }
    let total_len = name.len() + 2 + compressed.len();
    if total_len as u64 > max_chunk_payload(PNG_Chunk_Type::iCCP) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut buf = Vec::with_capacity(total_len);
    buf.extend_from_slice(name.as_bytes());
    buf.push(0);
    buf.push(0);
    buf.extend_from_slice(&compressed);
    if !is_valid_chunk_data(&Chunk {
        header: crate::image::PNG_Chunk_Header {
            length: buf.len() as u32,
            r#type: PNG_Chunk_Type::iCCP,
        },
        data: buf.clone(),
        crc: 0,
    }) {
        return Err(Error::Incompatible_Options);
    }
    return Ok(finish_built_chunk(PNG_Chunk_Type::iCCP, buf));
}

/// Builds a PNG Third Edition `cICP` chunk.
pub fn make_cicp(value: cICP) -> Result<Chunk, Error> {
    return make_chunk(
        PNG_Chunk_Type::cICP,
        &[
            value.color_primaries,
            value.transfer_characteristics,
            value.matrix_coefficients,
            value.video_full_range_flag,
        ],
    );
}

/// Builds a PNG Third Edition `mDCV` chunk.
pub fn make_mdcv(value: mDCV) -> Result<Chunk, Error> {
    let mut raw = mDCV_Raw::default();
    match scale_f32_to_u16(value.r.x, 50_000.0) {
        Some(v) => raw.r.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.r.y, 50_000.0) {
        Some(v) => raw.r.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.g.x, 50_000.0) {
        Some(v) => raw.g.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.g.y, 50_000.0) {
        Some(v) => raw.g.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.b.x, 50_000.0) {
        Some(v) => raw.b.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.b.y, 50_000.0) {
        Some(v) => raw.b.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.w.x, 50_000.0) {
        Some(v) => raw.w.x = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u16(value.w.y, 50_000.0) {
        Some(v) => raw.w.y = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.max_luminance, 10_000.0, true) {
        Some(v) => raw.max_luminance = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.min_luminance, 10_000.0, true) {
        Some(v) => raw.min_luminance = v,
        None => return Err(Error::Incompatible_Options),
    }
    let data = mdcv_raw_to_bytes(raw);
    return make_chunk(PNG_Chunk_Type::mDCV, &data);
}

/// Builds a PNG Third Edition `cLLI` chunk.
pub fn make_clli(value: cLLI) -> Result<Chunk, Error> {
    let mut raw = cLLI_Raw::default();
    match scale_f32_to_u32(value.max_content_light_level, 10_000.0, true) {
        Some(v) => raw.max_content_light_level = v,
        None => return Err(Error::Incompatible_Options),
    }
    match scale_f32_to_u32(value.max_frame_average_light_level, 10_000.0, true) {
        Some(v) => raw.max_frame_average_light_level = v,
        None => return Err(Error::Incompatible_Options),
    }
    let data = clli_raw_to_bytes(raw);
    return make_chunk(PNG_Chunk_Type::cLLI, &data);
}

/// Builds a `pHYs` physical pixel dimensions chunk.
pub fn make_phys(value: pHYs) -> Result<Chunk, Error> {
    let data = phys_to_bytes(value);
    return make_chunk(PNG_Chunk_Type::pHYs, &data);
}

/// Builds a `tIME` chunk from raw UTC calendar fields.
pub fn make_time_raw(value: tIME) -> Result<Chunk, Error> {
    let data = time_to_bytes(value);
    return make_chunk(PNG_Chunk_Type::tIME, &data);
}

/// Builds a `tIME` chunk from a `Time`.
pub fn make_time_core(value: Time) -> Result<Chunk, Error> {
    let fields = time_to_datetime(value);
    let year = fields.0;
    if year < 0 || year > 65535 {
        return Err(Error::Incompatible_Options);
    }
    let raw = tIME {
        year: year as u16,
        month: fields.1 as u8,
        day: fields.2 as u8,
        hour: fields.3 as u8,
        minute: fields.4 as u8,
        second: fields.5 as u8,
    };
    return make_time_raw(raw);
}

/// Builds an `eXIf` chunk from raw Exif bytes.
pub fn make_exif(data: &[u8]) -> Result<Chunk, Error> {
    return make_chunk(PNG_Chunk_Type::eXIf, data);
}

/// Builds an uncompressed Latin-1 `tEXt` chunk.
pub fn make_text(keyword: &str, value: &str) -> Result<Chunk, Error> {
    if !is_valid_png_keyword(keyword) || !is_valid_latin1_text(value.as_bytes()) {
        return Err(Error::Incompatible_Options);
    }
    let total_len = keyword.len() + 1 + value.len();
    if total_len as u64 > max_chunk_payload(PNG_Chunk_Type::tEXt) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut buf = Vec::with_capacity(total_len);
    buf.extend_from_slice(keyword.as_bytes());
    buf.push(0);
    buf.extend_from_slice(value.as_bytes());
    return Ok(finish_built_chunk(PNG_Chunk_Type::tEXt, buf));
}

/// Builds a zlib-compressed Latin-1 `zTXt` chunk.
pub fn make_ztxt(keyword: &str, value: &str, level: Deflate_Level) -> Result<Chunk, Error> {
    if !is_valid_png_keyword(keyword) || !is_valid_latin1_text(value.as_bytes()) {
        return Err(Error::Incompatible_Options);
    }
    if value.len() as u64 > MAX_CHUNK_SIZE as u64 {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut compressed = Vec::new();
    let options = compress::Options::default();
    let result = crate::deflate::compress_zlib(
        &mut compressed,
        value.as_bytes(),
        level,
        options,
        Strategy::Default,
    );
    match result {
        Ok(()) => {}
        Err(err) => return Err(map_compress_error(err)),
    }
    let total_len = keyword.len() + 2 + compressed.len();
    if total_len as u64 > max_chunk_payload(PNG_Chunk_Type::zTXt) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut buf = Vec::with_capacity(total_len);
    buf.extend_from_slice(keyword.as_bytes());
    buf.push(0);
    buf.push(0);
    buf.extend_from_slice(&compressed);
    return Ok(finish_built_chunk(PNG_Chunk_Type::zTXt, buf));
}

/// Builds an international UTF-8 `iTXt` chunk.
pub fn make_itxt(value: Text, compressed: bool, level: Deflate_Level) -> Result<Chunk, Error> {
    if !is_valid_png_keyword(&value.keyword)
        || !is_valid_language_tag(&value.language)
        || !is_valid_utf8_bytes(value.keyword_localized.as_bytes())
        || !is_valid_utf8_bytes(value.text.as_bytes())
    {
        return Err(Error::Incompatible_Options);
    }
    if compressed && value.text.len() as u64 > MAX_CHUNK_SIZE as u64 {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut zbuf = Vec::new();
    let payload: Vec<u8>;
    if compressed {
        let options = compress::Options::default();
        let result = crate::deflate::compress_zlib(
            &mut zbuf,
            value.text.as_bytes(),
            level,
            options,
            Strategy::Default,
        );
        match result {
            Ok(()) => {}
            Err(err) => return Err(map_compress_error(err)),
        }
        payload = zbuf;
    } else {
        payload = value.text.as_bytes().to_vec();
    }
    let total_len = value.keyword.len()
        + 1
        + 2
        + value.language.len()
        + 1
        + value.keyword_localized.len()
        + 1
        + payload.len();
    if total_len as u64 > max_chunk_payload(PNG_Chunk_Type::iTXt) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut buf = Vec::with_capacity(total_len);
    buf.extend_from_slice(value.keyword.as_bytes());
    buf.push(0);
    buf.push(if compressed { 1 } else { 0 });
    buf.push(0);
    buf.extend_from_slice(value.language.as_bytes());
    buf.push(0);
    buf.extend_from_slice(value.keyword_localized.as_bytes());
    buf.push(0);
    buf.extend_from_slice(&payload);
    return Ok(finish_built_chunk(PNG_Chunk_Type::iTXt, buf));
}

/// Builds an `hIST` palette-histogram chunk from 1..=256 frequencies.
pub fn make_hist(entries: &[u16]) -> Result<Chunk, Error> {
    if entries.is_empty() || entries.len() > 256 {
        return Err(Error::Incompatible_Options);
    }
    let mut buf = Vec::with_capacity(entries.len() * 2);
    let mut i = 0usize;
    while i < entries.len() {
        write_u16be(&mut buf, entries[i]);
        i += 1;
    }
    return Ok(finish_built_chunk(PNG_Chunk_Type::hIST, buf));
}

/// Builds an `sPLT` suggested-palette chunk.
pub fn make_splt(value: sPLT) -> Result<Chunk, Error> {
    if !is_valid_png_keyword(&value.name) {
        return Err(Error::Incompatible_Options);
    }
    let mut entry_bytes = Vec::new();
    let count: usize;
    match value.entries {
        sPLT_Entries::List_8(entries) => {
            if value.depth != 8 {
                return Err(Error::Incompatible_Options);
            }
            count = entries.len();
            let mut i = 0usize;
            while i < entries.len() {
                entry_bytes.push(entries[i].color[0]);
                entry_bytes.push(entries[i].color[1]);
                entry_bytes.push(entries[i].color[2]);
                entry_bytes.push(entries[i].color[3]);
                write_u16be(&mut entry_bytes, entries[i].frequency);
                i += 1;
            }
        }
        sPLT_Entries::List_16(entries) => {
            if value.depth != 16 {
                return Err(Error::Incompatible_Options);
            }
            count = entries.len();
            let mut i = 0usize;
            while i < entries.len() {
                write_u16be(&mut entry_bytes, entries[i].color[0]);
                write_u16be(&mut entry_bytes, entries[i].color[1]);
                write_u16be(&mut entry_bytes, entries[i].color[2]);
                write_u16be(&mut entry_bytes, entries[i].color[3]);
                write_u16be(&mut entry_bytes, entries[i].frequency);
                i += 1;
            }
        }
    }
    if count == 0 || count > 65535 || (value.used != 0 && value.used as usize != count) {
        return Err(Error::Incompatible_Options);
    }
    let total_len = value.name.len() + 2 + entry_bytes.len();
    if total_len as u64 > max_chunk_payload(PNG_Chunk_Type::sPLT) {
        return Err(Error::Invalid_Chunk_Length);
    }
    let mut buf = Vec::with_capacity(total_len);
    buf.extend_from_slice(value.name.as_bytes());
    buf.push(0);
    buf.push(value.depth);
    buf.extend_from_slice(&entry_bytes);
    let chunk = finish_built_chunk(PNG_Chunk_Type::sPLT, buf);
    if !is_valid_chunk_data(&chunk) {
        return Err(Error::Incompatible_Options);
    }
    return Ok(chunk);
}

/// Computes the byte size of an image buffer.
pub fn compute_buffer_size(
    width: i32,
    height: i32,
    channels: i32,
    depth: i32,
    extra_row_bytes: i32,
) -> i64 {
    return image::compute_buffer_size(width, height, channels, depth, extra_row_bytes);
}

fn finish_built_chunk(chunk_type: PNG_Chunk_Type, data: Vec<u8>) -> Chunk {
    let type_bytes = chunk_type.bytes();
    let mut crc = crate::checksum::crc32(&type_bytes, 0);
    crc = crate::checksum::crc32(&data, crc);
    return Chunk {
        header: crate::image::PNG_Chunk_Header {
            length: data.len() as u32,
            r#type: chunk_type,
        },
        data,
        crc,
    };
}

fn scale_f32_to_u32(v: f32, scale: f64, allow_zero: bool) -> Option<u32> {
    if v.is_nan() || v.is_infinite() {
        return None;
    }
    if allow_zero {
        if v < 0.0 {
            return None;
        }
    } else if v <= 0.0 {
        return None;
    }
    let scaled = ((v as f64) * scale).round();
    if scaled.is_nan() || scaled.is_infinite() {
        return None;
    }
    if (!allow_zero && scaled < 1.0) || scaled > 2_147_483_647.0 {
        return None;
    }
    return Some(scaled as u32);
}

fn scale_f32_to_u16(v: f32, scale: f64) -> Option<u16> {
    if v.is_nan() || v.is_infinite() || v < 0.0 {
        return None;
    }
    let scaled = ((v as f64) * scale).round();
    if scaled.is_nan() || scaled.is_infinite() || scaled > 65535.0 {
        return None;
    }
    return Some(scaled as u16);
}
