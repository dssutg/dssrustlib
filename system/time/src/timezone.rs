//! Timezone support: TZif v2/v3 parsing (RFC 8536), POSIX TZ rule parsing, loading regions from the system zoneinfo database or a byte buffer, and UTC/local conversions plus shortname/DST lookups.

use std::fs;
use std::path::Path;
use std::str;

use crate::datetime;
use crate::time;

const TZIF_MAGIC: u32 = 0x545A_6966; // 'TZif'
const VERSION_V1: u8 = 0;
const VERSION_V2: u8 = b'2';
const VERSION_V3: u8 = b'3';
const VERSION_V4: u8 = b'4';
const BIG_BANG_ISH: i64 = -0x0800_0000_0000_0000;
const TWO_AM: i64 = 2 * 60 * 60;
const TZIF_HEADER_SIZE: usize = 44;
const LOCAL_TIME_TYPE_SIZE: usize = 6;

#[derive(Clone, Copy, Default)]
struct TZif_Header {
    magic: u32,
    version: u8,
    isutcnt: u32,
    isstdcnt: u32,
    leapcnt: u32,
    timecnt: u32,
    typecnt: u32,
    charcnt: u32,
}

#[derive(Clone, Copy, Default)]
struct Local_Time_Type {
    utoff: i32,
    dst: u8,
    idx: u8,
}

fn read_u32_be(buffer: &[u8], offset: usize) -> (u32, bool) {
    if buffer.len() < offset + 4 {
        return (0, false);
    }
    let value = ((buffer[offset] as u32) << 24)
        | ((buffer[offset + 1] as u32) << 16)
        | ((buffer[offset + 2] as u32) << 8)
        | (buffer[offset + 3] as u32);
    return (value, true);
}

fn read_i32_be(buffer: &[u8], offset: usize) -> (i32, bool) {
    let result = read_u32_be(buffer, offset);
    if !result.1 {
        return (0, false);
    }
    return (result.0 as i32, true);
}

fn read_i64_be(buffer: &[u8], offset: usize) -> (i64, bool) {
    if buffer.len() < offset + 8 {
        return (0, false);
    }
    let mut value: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        value = (value << 8) | buffer[offset + i] as u64;
        i += 1;
    }
    return (value as i64, true);
}

fn parse_tzif_header(buffer: &[u8]) -> (TZif_Header, bool) {
    if buffer.len() < TZIF_HEADER_SIZE {
        return (TZif_Header::default(), false);
    }
    let magic_res = read_u32_be(buffer, 0);
    if !magic_res.1 {
        return (TZif_Header::default(), false);
    }
    let isut_res = read_u32_be(buffer, 20);
    if !isut_res.1 {
        return (TZif_Header::default(), false);
    }
    let isstd_res = read_u32_be(buffer, 24);
    if !isstd_res.1 {
        return (TZif_Header::default(), false);
    }
    let leap_res = read_u32_be(buffer, 28);
    if !leap_res.1 {
        return (TZif_Header::default(), false);
    }
    let timecnt_res = read_u32_be(buffer, 32);
    if !timecnt_res.1 {
        return (TZif_Header::default(), false);
    }
    let typecnt_res = read_u32_be(buffer, 36);
    if !typecnt_res.1 {
        return (TZif_Header::default(), false);
    }
    let charcnt_res = read_u32_be(buffer, 40);
    if !charcnt_res.1 {
        return (TZif_Header::default(), false);
    }
    let header = TZif_Header {
        magic: magic_res.0,
        version: buffer[4],
        isutcnt: isut_res.0,
        isstdcnt: isstd_res.0,
        leapcnt: leap_res.0,
        timecnt: timecnt_res.0,
        typecnt: typecnt_res.0,
        charcnt: charcnt_res.0,
    };
    return (header, true);
}

fn version_is_supported(version: u8) -> bool {
    return version == VERSION_V2 || version == VERSION_V3;
}

fn tzif_data_block_size(header: &TZif_Header, version: u8) -> (i64, bool) {
    let time_size: i64 = if version == VERSION_V1 {
        4
    } else if version == VERSION_V2 || version == VERSION_V3 || version == VERSION_V4 {
        8
    } else {
        return (0, false);
    };

    let size = header.timecnt as i64 * time_size
        + header.timecnt as i64
        + header.typecnt as i64 * LOCAL_TIME_TYPE_SIZE as i64
        + header.charcnt as i64
        + header.leapcnt as i64 * (time_size + 4)
        + header.isstdcnt as i64
        + header.isutcnt as i64;
    return (size, true);
}

fn is_alphabetic(ch: u8) -> bool {
    return (ch > 0x40 && ch < 0x5B) || (ch > 0x60 && ch < 0x7B);
}

fn is_numeric(ch: u8) -> bool {
    return ch > 0x2F && ch < 0x3A;
}

fn is_valid_quoted_char(ch: u8) -> bool {
    return is_alphabetic(ch) || is_numeric(ch) || ch == b'+' || ch == b'-';
}

fn parse_posix_tz_shortname(str_buffer: &[u8]) -> (&[u8], usize, bool) {
    let mut was_quoted = false;
    let mut quoted = false;
    let mut i: usize = 0;

    while i < str_buffer.len() {
        let ch = str_buffer[i];

        if !quoted && ch == b'<' {
            quoted = true;
            was_quoted = true;
            i += 1;
            continue;
        }

        if quoted && ch == b'>' {
            quoted = false;
            break;
        }

        if !is_valid_quoted_char(ch) && ch != b',' {
            return (&str_buffer[..0], 0, false);
        }

        if !quoted && !is_alphabetic(ch) {
            break;
        }
        i += 1;
    }

    // If we didn't see the trailing quote.
    if was_quoted && quoted {
        return (&str_buffer[..0], 0, false);
    }

    let end_idx: usize;
    let out_slice: &[u8];
    if was_quoted {
        end_idx = i + 1;
        if i > 1 {
            out_slice = &str_buffer[1..i];
        } else {
            out_slice = &str_buffer[0..0];
        }
    } else {
        end_idx = i;
        out_slice = &str_buffer[..i];
    }
    return (out_slice, end_idx, true);
}

fn parse_decimal_int(digits: &[u8]) -> (i64, bool) {
    if digits.is_empty() {
        return (0, false);
    }
    let mut value: i64 = 0;
    let mut i: usize = 0;
    while i < digits.len() {
        let ch = digits[i];
        if !is_numeric(ch) {
            return (0, false);
        }
        let digit = (ch - b'0') as i64;
        let multiplied = match value.checked_mul(10) {
            Some(v) => v,
            None => return (0, false),
        };
        let added = match multiplied.checked_add(digit) {
            Some(v) => v,
            None => return (0, false),
        };
        value = added;
        i += 1;
    }
    return (value, true);
}

fn parse_posix_tz_offset(str_buffer: &[u8]) -> (i64, usize, bool) {
    if str_buffer.is_empty() {
        return (0, 0, false);
    }

    let mut sign: i64 = 1;
    let mut start_idx: usize = 0;
    let mut i: usize = 0;
    if str_buffer[i] == b'+' {
        i += 1;
        sign = 1;
        start_idx = 1;
    } else if str_buffer[i] == b'-' {
        i += 1;
        sign = -1;
        start_idx = 1;
    }

    let mut got_more_time = false;
    while i < str_buffer.len() {
        if is_numeric(str_buffer[i]) {
            i += 1;
            continue;
        }
        if str_buffer[i] == b':' {
            got_more_time = true;
            break;
        }
        break;
    }

    let mut ret_sec: i64 = 0;
    let hours_res = parse_decimal_int(&str_buffer[start_idx..i]);
    if !hours_res.1 {
        return (0, 0, false);
    }
    let hours = hours_res.0;
    if !(-167..=167).contains(&hours) {
        return (0, 0, false);
    }
    ret_sec += hours * (60 * 60);
    if !got_more_time {
        return (ret_sec * sign, i, true);
    }

    i += 1;
    start_idx = i;

    got_more_time = false;
    while i < str_buffer.len() {
        if is_numeric(str_buffer[i]) {
            i += 1;
            continue;
        }
        if str_buffer[i] == b':' {
            got_more_time = true;
            break;
        }
        break;
    }

    let mins_slice = &str_buffer[start_idx..i];
    if mins_slice.len() != 2 {
        return (0, 0, false);
    }
    let mins_res = parse_decimal_int(mins_slice);
    if !mins_res.1 {
        return (0, 0, false);
    }
    let mins = mins_res.0;
    if !(0..=59).contains(&mins) {
        return (0, 0, false);
    }
    ret_sec += mins * 60;
    if !got_more_time {
        return (ret_sec * sign, i, true);
    }

    i += 1;
    start_idx = i;

    while i < str_buffer.len() {
        if !is_numeric(str_buffer[i]) {
            break;
        }
        i += 1;
    }
    let secs_slice = &str_buffer[start_idx..i];
    if secs_slice.len() != 2 {
        return (0, 0, false);
    }
    let secs_res = parse_decimal_int(secs_slice);
    if !secs_res.1 {
        return (0, 0, false);
    }
    let secs = secs_res.0;
    if !(0..=59).contains(&secs) {
        return (0, 0, false);
    }
    ret_sec += secs;
    return (ret_sec * sign, i, true);
}

fn skim_digits(str_buffer: &[u8]) -> (&[u8], usize, bool) {
    let mut i: usize = 0;
    while i < str_buffer.len() {
        let ch = str_buffer[i];
        if ch == b'.' || ch == b'/' || ch == b',' {
            break;
        }
        if !is_numeric(ch) {
            return (&str_buffer[..0], 0, false);
        }
        i += 1;
    }
    return (&str_buffer[..i], i, true);
}

fn parse_posix_rrule_bytes(str_buffer: &[u8]) -> (datetime::TZ_Transition_Date, usize, bool) {
    if str_buffer.len() < 2 {
        return (datetime::TZ_Transition_Date::default(), 0, false);
    }

    let mut i: usize = 0;
    if str_buffer[i] == b'J' {
        i += 1;
        let day_res = skim_digits(&str_buffer[i..]);
        if !day_res.2 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += day_res.1;
        let day_parse = parse_decimal_int(day_res.0);
        if !day_parse.1 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        let day = day_parse.0;
        if !(1..=365).contains(&day) {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }

        let mut offset: i64 = TWO_AM;
        if str_buffer.len() != i && str_buffer[i] == b'/' {
            i += 1;
            let offset_res = parse_posix_tz_offset(&str_buffer[i..]);
            if !offset_res.2 {
                return (datetime::TZ_Transition_Date::default(), 0, false);
            }
            offset = offset_res.0;
            i += offset_res.1;
        }
        if str_buffer.len() != i && str_buffer[i] == b',' {
            i += 1;
        }
        return (
            datetime::TZ_Transition_Date {
                r#type: datetime::TZ_Date_Kind::No_Leap,
                month: 0,
                week: 0,
                day: day as u16,
                time: offset,
            },
            i,
            true,
        );
    } else if is_numeric(str_buffer[i]) {
        let day_res = skim_digits(&str_buffer[i..]);
        if !day_res.2 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += day_res.1;
        let day_parse = parse_decimal_int(day_res.0);
        if !day_parse.1 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        let day = day_parse.0;
        if !(0..=365).contains(&day) {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }

        let mut offset: i64 = TWO_AM;
        if str_buffer.len() != i && str_buffer[i] == b'/' {
            i += 1;
            let offset_res = parse_posix_tz_offset(&str_buffer[i..]);
            if !offset_res.2 {
                return (datetime::TZ_Transition_Date::default(), 0, false);
            }
            offset = offset_res.0;
            i += offset_res.1;
        }
        if str_buffer.len() != i && str_buffer[i] == b',' {
            i += 1;
        }
        return (
            datetime::TZ_Transition_Date {
                r#type: datetime::TZ_Date_Kind::Leap,
                month: 0,
                week: 0,
                day: day as u16,
                time: offset,
            },
            i,
            true,
        );
    } else if str_buffer[i] == b'M' {
        i += 1;

        let month_res = skim_digits(&str_buffer[i..]);
        if !month_res.2 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += month_res.1;
        if i >= str_buffer.len() || str_buffer[i] != b'.' {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += 1;

        let week_res = skim_digits(&str_buffer[i..]);
        if !week_res.2 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += week_res.1;
        if i >= str_buffer.len() || str_buffer[i] != b'.' {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += 1;

        let day_res = skim_digits(&str_buffer[i..]);
        if !day_res.2 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        i += day_res.1;

        let month_parse = parse_decimal_int(month_res.0);
        if !month_parse.1 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        let month = month_parse.0;
        if !(1..=12).contains(&month) {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }

        let week_parse = parse_decimal_int(week_res.0);
        if !week_parse.1 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        let week = week_parse.0;
        if !(1..=5).contains(&week) {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }

        let day_parse = parse_decimal_int(day_res.0);
        if !day_parse.1 {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }
        let day = day_parse.0;
        if !(0..=6).contains(&day) {
            return (datetime::TZ_Transition_Date::default(), 0, false);
        }

        let mut offset: i64 = TWO_AM;
        if str_buffer.len() != i && str_buffer[i] == b'/' {
            i += 1;
            let offset_res = parse_posix_tz_offset(&str_buffer[i..]);
            if !offset_res.2 {
                return (datetime::TZ_Transition_Date::default(), 0, false);
            }
            offset = offset_res.0;
            i += offset_res.1;
        }
        if str_buffer.len() != i && str_buffer[i] == b',' {
            i += 1;
        }
        return (
            datetime::TZ_Transition_Date {
                r#type: datetime::TZ_Date_Kind::Month_Week_Day,
                month: month as u8,
                week: week as u8,
                day: day as u16,
                time: offset,
            },
            i,
            true,
        );
    }

    return (datetime::TZ_Transition_Date::default(), 0, false);
}

/// Parse a POSIX TZ transition rule (`Jn`, `n` or `Mm.w.d[/offset]`).
/// Returns `(rule, bytes_consumed, ok)`.
pub fn parse_posix_rrule(posix_tz: &str) -> (datetime::TZ_Transition_Date, usize, bool) {
    return parse_posix_rrule_bytes(posix_tz.as_bytes());
}

/// Parse a POSIX TZ string into a timezone RRULE.
/// Returns a zero-valued rule and `false` when the string is malformed.
pub fn parse_posix_tz(posix_tz: &str) -> (datetime::TZ_RRule, bool) {
    let bytes = posix_tz.as_bytes();
    // A TZ string contains at least a 3-character STD name and an offset.
    if bytes.len() < 4 {
        return (datetime::TZ_RRule::default(), false);
    }

    let std_short = parse_posix_tz_shortname(bytes);
    if !std_short.2 {
        return (datetime::TZ_RRule::default(), false);
    }
    let std_name = String::from_utf8_lossy(std_short.0).to_string();
    let mut rest = &bytes[std_short.1..];

    let std_offset_res = parse_posix_tz_offset(rest);
    if !std_offset_res.2 {
        return (datetime::TZ_RRule::default(), false);
    }
    let std_offset = -std_offset_res.0;
    rest = &rest[std_offset_res.1..];

    if rest.is_empty() {
        return (
            datetime::TZ_RRule {
                has_dst: false,
                std_name,
                std_offset,
                std_date: datetime::TZ_Transition_Date {
                    r#type: datetime::TZ_Date_Kind::Leap,
                    month: 0,
                    week: 0,
                    day: 0,
                    time: TWO_AM,
                },
                dst_name: String::new(),
                dst_offset: 0,
                dst_date: datetime::TZ_Transition_Date::default(),
            },
            true,
        );
    }

    let mut dst_name = String::new();
    let mut dst_offset = std_offset + 60 * 60;
    if rest[0] != b',' {
        let dst_short = parse_posix_tz_shortname(rest);
        if !dst_short.2 {
            return (datetime::TZ_RRule::default(), false);
        }
        dst_name = String::from_utf8_lossy(dst_short.0).to_string();
        rest = &rest[dst_short.1..];

        if rest.is_empty() {
            return (datetime::TZ_RRule::default(), false);
        }
        if rest[0] != b',' {
            let dst_offset_res = parse_posix_tz_offset(rest);
            if !dst_offset_res.2 {
                return (datetime::TZ_RRule::default(), false);
            }
            dst_offset = -dst_offset_res.0;
            rest = &rest[dst_offset_res.1..];
        }
    }
    if rest.is_empty() || rest[0] != b',' {
        return (datetime::TZ_RRule::default(), false);
    }
    rest = &rest[1..];

    let std_rule_res = parse_posix_rrule_bytes(rest);
    if !std_rule_res.2 {
        return (datetime::TZ_RRule::default(), false);
    }
    rest = &rest[std_rule_res.1..];

    let dst_rule_res = parse_posix_rrule_bytes(rest);
    if !dst_rule_res.2 {
        return (datetime::TZ_RRule::default(), false);
    }

    return (
        datetime::TZ_RRule {
            has_dst: true,
            std_name,
            std_offset,
            std_date: std_rule_res.0,
            dst_name,
            dst_offset,
            dst_date: dst_rule_res.0,
        },
        true,
    );
}

fn slice_utf8_or_fail(bytes: &[u8]) -> (String, bool) {
    match str::from_utf8(bytes) {
        Ok(value) => return (value.to_string(), true),
        Err(_) => return (String::new(), false),
    }
}

/// Parse a TZif v2/v3 buffer into a timezone region.
/// Returns `(None, true)` when the buffer describes UTC (a single zero-offset local time type), and `(None, false)` on malformed input.
pub fn parse_tzif(buffer: &[u8], region_name: &str) -> (Option<datetime::TZ_Region>, bool) {
    // TZif is crufty: skip the initial v1 header and block first.
    let v1_header_res = parse_tzif_header(buffer);
    if !v1_header_res.1 {
        return (None, false);
    }
    let v1_header = v1_header_res.0;
    if v1_header.magic != TZIF_MAGIC {
        return (None, false);
    }
    if v1_header.typecnt == 0 || v1_header.charcnt == 0 {
        return (None, false);
    }
    if v1_header.isutcnt != 0 && v1_header.isutcnt != v1_header.typecnt {
        return (None, false);
    }
    if v1_header.isstdcnt != 0 && v1_header.isstdcnt != v1_header.typecnt {
        return (None, false);
    }

    // We don't bother supporting v1, which uses 32-bit timestamps.
    if v1_header.version == VERSION_V1 {
        return (None, false);
    }
    // We only support v2 and v3.
    if !version_is_supported(v1_header.version) {
        return (None, false);
    }

    let first_block_size_res = tzif_data_block_size(&v1_header, VERSION_V1);
    if !first_block_size_res.1 {
        return (None, false);
    }
    let first_block_size = first_block_size_res.0;
    let after_first_i64 = TZIF_HEADER_SIZE as i64 + first_block_size;
    if after_first_i64 < 0 {
        return (None, false);
    }
    let after_first = after_first_i64 as usize;
    if buffer.len() <= after_first {
        return (None, false);
    }
    let real_buffer = &buffer[after_first..];

    let real_header_res = parse_tzif_header(real_buffer);
    if !real_header_res.1 {
        return (None, false);
    }
    let real_header = real_header_res.0;
    if real_header.magic != TZIF_MAGIC {
        return (None, false);
    }
    if real_header.typecnt == 0 || real_header.charcnt == 0 {
        return (None, false);
    }
    if real_header.isutcnt != 0 && real_header.isutcnt != real_header.typecnt {
        return (None, false);
    }
    if real_header.isstdcnt != 0 && real_header.isstdcnt != real_header.typecnt {
        return (None, false);
    }

    let real_block_size_res = tzif_data_block_size(&real_header, v1_header.version);
    if !real_block_size_res.1 {
        return (None, false);
    }
    let real_block_size = real_block_size_res.0;
    let after_real_i64 = TZIF_HEADER_SIZE as i64 + real_block_size;
    if after_real_i64 < 0 {
        return (None, false);
    }
    if real_buffer.len() <= after_real_i64 as usize {
        return (None, false);
    }

    let timecnt = real_header.timecnt as usize;
    let typecnt = real_header.typecnt as usize;
    let charcnt = real_header.charcnt as usize;
    let leapcnt = real_header.leapcnt as usize;
    let isstdcnt = real_header.isstdcnt as usize;
    let isutcnt = real_header.isutcnt as usize;

    let mut cursor: usize = TZIF_HEADER_SIZE;

    let mut transition_times: Vec<i64> = Vec::with_capacity(timecnt);
    let mut i: usize = 0;
    while i < timecnt {
        let time_res = read_i64_be(real_buffer, cursor + i * 8);
        if !time_res.1 {
            return (None, false);
        }
        if time_res.0 < BIG_BANG_ISH {
            return (None, false);
        }
        transition_times.push(time_res.0);
        i += 1;
    }
    cursor += timecnt * 8;

    let mut transition_types: Vec<u8> = Vec::with_capacity(timecnt);
    i = 0;
    while i < timecnt {
        if cursor + i >= real_buffer.len() {
            return (None, false);
        }
        let type_value = real_buffer[cursor + i];
        if type_value as usize > typecnt - 1 {
            return (None, false);
        }
        transition_types.push(type_value);
        i += 1;
    }
    cursor += timecnt;

    let mut local_time_types: Vec<Local_Time_Type> = Vec::with_capacity(typecnt);
    i = 0;
    while i < typecnt {
        let entry_offset = cursor + i * LOCAL_TIME_TYPE_SIZE;
        let utoff_res = read_i32_be(real_buffer, entry_offset);
        if !utoff_res.1 {
            return (None, false);
        }
        if entry_offset + LOCAL_TIME_TYPE_SIZE > real_buffer.len() {
            return (None, false);
        }
        let offset_value = utoff_res.0;
        // UTC offset should be > -25 hours and < 26 hours.
        if !(-89_999..=93_599).contains(&offset_value) {
            return (None, false);
        }
        let dst_value = real_buffer[entry_offset + 4];
        if dst_value != 0 && dst_value != 1 {
            return (None, false);
        }
        let idx_value = real_buffer[entry_offset + 5];
        if idx_value as usize > charcnt - 1 {
            return (None, false);
        }
        local_time_types.push(Local_Time_Type {
            utoff: offset_value,
            dst: dst_value,
            idx: idx_value,
        });
        i += 1;
    }
    cursor += typecnt * LOCAL_TIME_TYPE_SIZE;

    if cursor + charcnt > real_buffer.len() {
        return (None, false);
    }
    let timezone_string_table = &real_buffer[cursor..cursor + charcnt];
    cursor += charcnt;

    if leapcnt > 0 {
        let leap_res = read_i64_be(real_buffer, cursor);
        if !leap_res.1 {
            return (None, false);
        }
        if leap_res.0 < 0 {
            return (None, false);
        }
    }
    cursor += leapcnt * 8;

    if cursor + isstdcnt > real_buffer.len() {
        return (None, false);
    }
    i = 0;
    while i < isstdcnt {
        let tag = real_buffer[cursor + i];
        if tag != 0 && tag != 1 {
            return (None, false);
        }
        i += 1;
    }
    cursor += isstdcnt;

    if cursor + isutcnt > real_buffer.len() {
        return (None, false);
    }
    i = 0;
    while i < isutcnt {
        let tag = real_buffer[cursor + i];
        if tag != 0 && tag != 1 {
            return (None, false);
        }
        i += 1;
    }
    cursor += isutcnt;

    // Start of footer.
    if cursor >= real_buffer.len() {
        return (None, false);
    }
    if real_buffer[cursor] != b'\n' {
        return (None, false);
    }
    cursor += 1;
    if cursor >= real_buffer.len() {
        return (None, false);
    }
    if real_buffer[cursor] == b':' {
        return (None, false);
    }
    let footer_start = cursor;
    let mut end_idx = cursor;
    while end_idx < real_buffer.len() {
        let ch = real_buffer[end_idx];
        if ch == b'\n' {
            break;
        }
        if ch == 0 {
            return (None, false);
        }
        end_idx += 1;
    }
    let footer_string_res = slice_utf8_or_fail(&real_buffer[footer_start..end_idx]);
    if !footer_string_res.1 {
        return (None, false);
    }
    let footer_string = footer_string_res.0;

    // UTC is a special case; no region needs to be allocated.
    if local_time_types.len() == 1 && local_time_types[0].utoff == 0 {
        return (None, true);
    }

    let mut ltt_names: Vec<String> = Vec::with_capacity(local_time_types.len());
    i = 0;
    while i < local_time_types.len() {
        let ltt = local_time_types[i];
        let start = ltt.idx as usize;
        if start >= timezone_string_table.len() {
            return (None, false);
        }
        let mut end = start;
        while end < timezone_string_table.len() && timezone_string_table[end] != 0 {
            end += 1;
        }
        let name_res = slice_utf8_or_fail(&timezone_string_table[start..end]);
        if !name_res.1 {
            return (None, false);
        }
        ltt_names.push(name_res.0);
        i += 1;
    }

    let mut records: Vec<datetime::TZ_Record> = Vec::with_capacity(transition_times.len());
    i = 0;
    while i < transition_times.len() {
        let trans_idx = transition_types[i] as usize;
        let ltt = local_time_types[trans_idx];
        records.push(datetime::TZ_Record {
            time: transition_times[i],
            utc_offset: ltt.utoff as i64,
            shortname: ltt_names[trans_idx].clone(),
            dst: ltt.dst == 1,
        });
        i += 1;
    }

    let rrule_res = parse_posix_tz(&footer_string);
    if !rrule_res.1 {
        return (None, false);
    }

    let region = datetime::TZ_Region {
        name: region_name.to_string(),
        records,
        shortnames: ltt_names,
        rrule: rrule_res.0,
    };
    return (Some(region), true);
}

fn load_tzif_file_internal(
    filename: &str,
    region_name: &str,
) -> (Option<datetime::TZ_Region>, bool) {
    let data = match fs::read(filename) {
        Ok(value) => value,
        Err(_) => return (None, false),
    };
    return parse_tzif(&data, region_name);
}

/// Load a TZif file and parse it into a timezone region.
pub fn load_tzif_file(filename: &str, region_name: &str) -> (Option<datetime::TZ_Region>, bool) {
    return load_tzif_file_internal(filename, region_name);
}

/// Load a TZif file path as a named region.
pub fn region_load_from_file(file_path: &str, reg: &str) -> (Option<datetime::TZ_Region>, bool) {
    return load_tzif_file_internal(file_path, reg);
}

/// Parse a TZif buffer as a named region.
pub fn region_load_from_buffer(buffer: &[u8], reg: &str) -> (Option<datetime::TZ_Region>, bool) {
    return parse_tzif(buffer, reg);
}

#[cfg(not(windows))]
fn local_tz_from_localtime() -> (String, bool) {
    let orig_localtime_path = "/etc/localtime";
    let path_result = fs::canonicalize(orig_localtime_path);
    let path = match path_result {
        Ok(value) => value,
        Err(err) => {
            if err.kind() == std::io::ErrorKind::NotFound {
                return ("UTC".to_string(), true);
            }
            return (String::new(), false);
        }
    };
    let path_string = match path.to_str() {
        Some(value) => value.to_string(),
        None => return (String::new(), false),
    };

    if path_string == orig_localtime_path {
        let data = match fs::read_to_string("/var/db/zoneinfo") {
            Ok(value) => value,
            Err(_) => return (String::new(), false),
        };
        return (data.trim_end().to_string(), true);
    }

    let marker = "zoneinfo/";
    match path_string.find(marker) {
        Some(index) => {
            let region = &path_string[index + marker.len()..];
            if region.is_empty() {
                return (String::new(), false);
            }
            return (region.to_string(), true);
        }
        None => {
            let file_name = match path.file_name() {
                Some(value) => value,
                None => return (String::new(), false),
            };
            let file_string = match file_name.to_str() {
                Some(value) => value.to_string(),
                None => return (String::new(), false),
            };
            return (file_string, true);
        }
    }
}

#[cfg(not(windows))]
fn local_tz_name() -> (String, bool) {
    match std::env::var("TZ") {
        Ok(local_string) => {
            if local_string.is_empty() {
                return ("UTC".to_string(), true);
            }
            return (local_string, true);
        }
        Err(_) => return local_tz_from_localtime(),
    }
}

fn load_from_tzdir(reg_string: &str) -> (Option<datetime::TZ_Region>, bool) {
    match std::env::var("TZDIR") {
        Ok(tzdir) => {
            let path = Path::new(&tzdir).join(reg_string);
            let file_path = match path.to_str() {
                Some(value) => value,
                None => return (None, false),
            };
            return load_tzif_file_internal(file_path, reg_string);
        }
        Err(_) => return (None, false),
    }
}

/// Load a timezone region by name from the system zoneinfo database.
/// The special name `"UTC"` returns `(None, true)`. The special name `"local"` consults `TZ` and `/etc/localtime` on Unix, and the Windows local timezone API on Windows. `TZDIR` is checked before the standard zoneinfo directories.
pub fn region_load(reg: &str) -> (Option<datetime::TZ_Region>, bool) {
    if reg == "UTC" {
        return (None, true);
    }

    let mut reg_string = reg.to_string();
    if reg == "local" {
        #[cfg(windows)]
        {
            match std::env::var("TZ") {
                Ok(local_string) => {
                    if local_string.is_empty() || local_string == "UTC" {
                        return (None, true);
                    }
                    reg_string = local_string;
                }
                Err(_) => return windows_local_region(),
            }
        }
        #[cfg(not(windows))]
        {
            let local_res = local_tz_name();
            if !local_res.1 {
                return (None, false);
            }
            if local_res.0 == "UTC" {
                return (None, true);
            }
            reg_string = local_res.0;
        }
    }

    let tzdir_loaded = load_from_tzdir(&reg_string);
    if tzdir_loaded.1 {
        return tzdir_loaded;
    }

    #[cfg(windows)]
    {
        let win_loaded = load_from_windows_zoneinfo(&reg_string);
        if win_loaded.1 {
            return win_loaded;
        }
    }

    let db_paths = ["/usr/share/zoneinfo", "/share/zoneinfo", "/etc/zoneinfo"];
    let mut i: usize = 0;
    while i < db_paths.len() {
        let path = Path::new(db_paths[i]).join(&reg_string);
        let file_path = match path.to_str() {
            Some(value) => value,
            None => return (None, false),
        };
        let loaded = load_tzif_file_internal(file_path, &reg_string);
        if loaded.1 {
            return loaded;
        }
        i += 1;
    }

    return (None, false);
}

#[cfg(windows)]
fn load_from_windows_zoneinfo(reg_string: &str) -> (Option<datetime::TZ_Region>, bool) {
    let root = match std::env::var("SystemRoot") {
        Ok(value) => value,
        Err(_) => "C:\\Windows".to_string(),
    };
    let dirs = [
        "System32\\zoneinfo",
        "System32\\tzdata\\zoneinfo",
        "System32\\drivers\\etc\\zoneinfo",
    ];
    let mut i: usize = 0;
    while i < dirs.len() {
        let path = Path::new(&root).join(dirs[i]).join(reg_string);
        let file_path = match path.to_str() {
            Some(value) => value,
            None => return (None, false),
        };
        let loaded = load_tzif_file_internal(file_path, reg_string);
        if loaded.1 {
            return loaded;
        }
        i += 1;
    }
    return (None, false);
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Win_System_Time {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy)]
struct Win_Time_Zone_Information {
    bias: i32,
    standard_name: [u16; 32],
    standard_date: Win_System_Time,
    standard_bias: i32,
    daylight_name: [u16; 32],
    daylight_date: Win_System_Time,
    daylight_bias: i32,
}

#[cfg(windows)]
impl Default for Win_Time_Zone_Information {
    fn default() -> Win_Time_Zone_Information {
        return Win_Time_Zone_Information {
            bias: 0,
            standard_name: [0u16; 32],
            standard_date: Win_System_Time::default(),
            standard_bias: 0,
            daylight_name: [0u16; 32],
            daylight_date: Win_System_Time::default(),
            daylight_bias: 0,
        };
    }
}

#[cfg(windows)]
fn windows_wide_to_string(units: &[u16; 32]) -> String {
    let mut len = 0usize;
    while len < units.len() && units[len] != 0 {
        len += 1;
    }
    return String::from_utf16_lossy(&units[..len]);
}

#[cfg(windows)]
fn windows_transition(date: &Win_System_Time) -> datetime::TZ_Transition_Date {
    let mut out = datetime::TZ_Transition_Date::default();
    out.r#type = datetime::TZ_Date_Kind::Month_Week_Day;
    out.month = date.month as u8;
    let week = if date.day == 0 {
        1
    } else if date.day > 5 {
        5
    } else {
        date.day as u8
    };
    out.week = week;
    out.day = date.day_of_week;
    out.time = date.hour as i64 * 3600 + date.minute as i64 * 60 + date.second as i64;
    return out;
}

#[cfg(windows)]
fn windows_local_region() -> (Option<datetime::TZ_Region>, bool) {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTimeZoneInformation(lp_time_zone_information: *mut Win_Time_Zone_Information) -> u32;
    }

    let mut info = Win_Time_Zone_Information::default();
    let tz_id = unsafe { GetTimeZoneInformation(&mut info) };
    if tz_id == 0xFFFF_FFFF {
        return (None, true);
    }
    let std_name = windows_wide_to_string(&info.standard_name);
    let dst_name = windows_wide_to_string(&info.daylight_name);
    let has_dst = (tz_id == 1 || tz_id == 2)
        && info.standard_date.month != 0
        && info.daylight_date.month != 0;
    let std_offset = -((info.bias as i64 + info.standard_bias as i64) * 60);
    let dst_offset = -((info.bias as i64 + info.daylight_bias as i64) * 60);
    let std_rrule_name = if std_name.is_empty() {
        "STD".to_string()
    } else {
        std_name.clone()
    };
    let dst_rrule_name = if dst_name.is_empty() {
        "DST".to_string()
    } else {
        dst_name.clone()
    };
    let mut region = datetime::TZ_Region::default();
    region.name = if std_name.is_empty() {
        "local".to_string()
    } else {
        std_name.clone()
    };
    region.shortnames.push(std_rrule_name.clone());
    if has_dst {
        region.shortnames.push(dst_rrule_name.clone());
    }
    region.rrule = datetime::TZ_RRule {
        has_dst,
        std_name: std_rrule_name,
        std_offset,
        std_date: windows_transition(&info.standard_date),
        dst_name: dst_rrule_name,
        dst_offset,
        dst_date: windows_transition(&info.daylight_date),
    };
    return (Some(region), true);
}

fn region_get_nearest(region: &datetime::TZ_Region, tm: time::Time) -> (datetime::TZ_Record, bool) {
    if region.records.is_empty() {
        return process_rrule(&region.rrule, tm);
    }

    let n = region.records.len();
    let mut left: usize = 0;
    let mut right: usize = n;

    let tm_sec = time::to_unix_seconds(tm);
    let last_time = region.records[n - 1].time;
    if tm_sec > last_time {
        return process_rrule(&region.rrule, tm);
    }

    while left < right {
        let mid = (left + right) / 2;
        if region.records[mid].time < tm_sec {
            left = mid + 1;
        } else {
            right = mid;
        }
    }

    let idx = if left == 0 { 0 } else { left - 1 };
    return (region.records[idx].clone(), true);
}

const MONTH_SECONDS: [i64; 12] = [
    0,
    31 * 86_400,
    59 * 86_400,
    90 * 86_400,
    120 * 86_400,
    151 * 86_400,
    181 * 86_400,
    212 * 86_400,
    243 * 86_400,
    273 * 86_400,
    304 * 86_400,
    334 * 86_400,
];

fn month_to_seconds(month: usize, is_leap: bool) -> i64 {
    let mut t = MONTH_SECONDS[month];
    if is_leap && month >= 2 {
        t += 86_400;
    }
    return t;
}

fn trans_date_to_seconds(year: i64, td: &datetime::TZ_Transition_Date) -> (i64, bool) {
    let is_leap = datetime::is_leap_year(year);
    let day_sec: i64 = 86_400;

    let year_start = datetime::DateTime {
        year,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        nano: 0,
        tz: None,
    };
    let year_start_time_res = time::compound_to_time(&year_start);
    if !year_start_time_res.1 {
        return (0, false);
    }
    let year_start_time = year_start_time_res.0;
    let mut t = time::to_unix_seconds(year_start_time);

    match td.r#type {
        datetime::TZ_Date_Kind::Month_Week_Day => {
            if !(1..=12).contains(&td.month) {
                return (0, false);
            }
            t += month_to_seconds(td.month as usize - 1, is_leap);

            let weekday = (t + 4 * day_sec).rem_euclid(7 * day_sec) / day_sec;
            let mut days = td.day as i64 - weekday;
            if days < 0 {
                days += 7;
            }

            let last_day_res = datetime::last_day_of_month(year, td.month as i8);
            let last_day = match last_day_res {
                Ok(value) => value,
                Err(_) => return (0, false),
            };
            let month_daycount = last_day as i64;

            let mut week = td.week as i64;
            if week == 5 && days + 28 >= month_daycount {
                week = 4;
            }

            t += day_sec * (days + 7 * (week - 1));
            t += td.time;
            return (t, true);
        }
        datetime::TZ_Date_Kind::No_Leap => {
            let mut day = td.day as i64;
            // Before Feb 29th, or in a non-leap year, skip the leap day.
            if day < 60 || !is_leap {
                day -= 1;
            }
            t += day_sec * day;
            return (t, true);
        }
        datetime::TZ_Date_Kind::Leap => {
            t += day_sec * td.day as i64;
            return (t, true);
        }
    }
}

fn process_rrule(rrule: &datetime::TZ_RRule, tm: time::Time) -> (datetime::TZ_Record, bool) {
    if !rrule.has_dst {
        return (
            datetime::TZ_Record {
                time: time::to_unix_seconds(tm),
                utc_offset: rrule.std_offset,
                shortname: rrule.std_name.clone(),
                dst: false,
            },
            true,
        );
    }

    let dt_res = time::time_to_datetime(tm);
    if !dt_res.1 {
        return (datetime::TZ_Record::default(), false);
    }
    let year = dt_res.0.year;
    let std_secs_res = trans_date_to_seconds(year, &rrule.std_date);
    if !std_secs_res.1 {
        return (datetime::TZ_Record::default(), false);
    }
    let dst_secs_res = trans_date_to_seconds(year, &rrule.dst_date);
    if !dst_secs_res.1 {
        return (datetime::TZ_Record::default(), false);
    }

    let mut records = [
        datetime::TZ_Record {
            time: std_secs_res.0,
            utc_offset: rrule.std_offset,
            shortname: rrule.std_name.clone(),
            dst: false,
        },
        datetime::TZ_Record {
            time: dst_secs_res.0,
            utc_offset: rrule.dst_offset,
            shortname: rrule.dst_name.clone(),
            dst: true,
        },
    ];
    if records[1].time < records[0].time {
        records.swap(0, 1);
    }

    let tm_sec = time::to_unix_seconds(tm);
    let mut i: usize = 0;
    while i < 2 {
        if tm_sec < records[i].time {
            return (records[i].clone(), true);
        }
        i += 1;
    }
    return (records[0].clone(), true);
}

fn datetime_has_region(
    datetime_value: &datetime::DateTime,
    tz: Option<&datetime::TZ_Region>,
) -> bool {
    let owned = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return false,
    };
    let target = match tz {
        Some(value) => value,
        None => return false,
    };
    return owned == target;
}

/// Convert a datetime in its attached local timezone to UTC.
pub fn datetime_to_utc(datetime_value: &datetime::DateTime) -> (datetime::DateTime, bool) {
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return (datetime_value.clone(), true),
    };

    let tm_res = time::compound_to_time(datetime_value);
    if !tm_res.1 {
        return (datetime::DateTime::default(), false);
    }
    let record_res = region_get_nearest(tz, tm_res.0);
    if !record_res.1 {
        return (datetime::DateTime::default(), false);
    }

    let adj_time = time::time_add(tm_res.0, -record_res.0.utc_offset * time::Second);
    let adj_dt = time::time_to_datetime(adj_time);
    if !adj_dt.1 {
        return (datetime::DateTime::default(), false);
    }
    return (adj_dt.0, true);
}

/// Convert a datetime to another timezone.
/// Passing `None` converts to UTC. The converted value owns a clone of the target region.
pub fn datetime_to_tz(
    datetime_value: &datetime::DateTime,
    tz: Option<&datetime::TZ_Region>,
) -> (datetime::DateTime, bool) {
    if datetime_value.tz.is_none() && tz.is_none() {
        return (datetime_value.clone(), true);
    }
    if datetime_has_region(datetime_value, tz) {
        return (datetime_value.clone(), true);
    }

    let mut dt = datetime_value.clone();
    if dt.tz.is_some() {
        let utc_res = datetime_to_utc(&dt);
        if !utc_res.1 {
            return (datetime::DateTime::default(), false);
        }
        dt = utc_res.0;
    }
    if tz.is_none() {
        dt.tz = None;
        return (dt, true);
    }

    let tm_res = time::compound_to_time(&dt);
    if !tm_res.1 {
        return (datetime::DateTime::default(), false);
    }
    let target = match tz {
        Some(value) => value,
        None => return (datetime::DateTime::default(), false),
    };
    let record_res = region_get_nearest(target, tm_res.0);
    if !record_res.1 {
        return (datetime::DateTime::default(), false);
    }

    let adj_time = time::time_add(tm_res.0, record_res.0.utc_offset * time::Second);
    let adj_dt_res = time::time_to_datetime(adj_time);
    if !adj_dt_res.1 {
        return (datetime::DateTime::default(), false);
    }
    let mut adj_dt = adj_dt_res.0;
    adj_dt.tz = Some(target.clone());
    return (adj_dt, true);
}

/// Get the timezone abbreviation/shortname for a datetime.
pub fn shortname(datetime_value: &datetime::DateTime) -> (String, bool) {
    let tm_res = time::compound_to_time(datetime_value);
    if !tm_res.1 {
        return (String::new(), false);
    }
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return ("UTC".to_string(), true),
    };
    let record_res = region_get_nearest(tz, tm_res.0);
    if !record_res.1 {
        return (String::new(), false);
    }
    return (record_res.0.shortname, true);
}

/// Get the timezone abbreviation/shortname without validation.
/// Returns an empty string if the datetime is invalid or no record is found.
pub fn shortname_unsafe(datetime_value: &datetime::DateTime) -> String {
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return "UTC".to_string(),
    };
    let tm_res = time::compound_to_time(datetime_value);
    let tm = if tm_res.1 {
        tm_res.0
    } else {
        time::Time { _nsec: 0 }
    };
    let record_res = region_get_nearest(tz, tm);
    return record_res.0.shortname;
}

/// Check whether daylight saving time is in effect for a datetime.
pub fn dst(datetime_value: &datetime::DateTime) -> (bool, bool) {
    let tm_res = time::compound_to_time(datetime_value);
    if !tm_res.1 {
        return (false, false);
    }
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return (false, true),
    };
    let record_res = region_get_nearest(tz, tm_res.0);
    if !record_res.1 {
        return (false, false);
    }
    return (record_res.0.dst, true);
}

/// Check whether daylight saving time is in effect without validation.
pub fn dst_unsafe(datetime_value: &datetime::DateTime) -> bool {
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return false,
    };
    let tm_res = time::compound_to_time(datetime_value);
    let tm = if tm_res.1 {
        tm_res.0
    } else {
        time::Time { _nsec: 0 }
    };
    let record_res = region_get_nearest(tz, tm);
    return record_res.0.dst;
}

/// Format a datetime with its timezone into a human-readable string.
pub fn datetime_to_str(datetime_value: &datetime::DateTime) -> String {
    if datetime_value.tz.is_none() {
        let tm_res = time::compound_to_time(datetime_value);
        if !tm_res.1 {
            return String::new();
        }
        return format!(
            "{:02}-{:02}-{:04} @ {:02}:{:02}:{:02} UTC",
            datetime_value.month,
            datetime_value.day,
            datetime_value.year,
            datetime_value.hour,
            datetime_value.minute,
            datetime_value.second
        );
    }

    let tm_res = time::compound_to_time(datetime_value);
    if !tm_res.1 {
        return String::new();
    }
    let tz = match datetime_value.tz.as_ref() {
        Some(value) => value,
        None => return String::new(),
    };
    let record_res = region_get_nearest(tz, tm_res.0);
    if !record_res.1 {
        return String::new();
    }

    let mut hour = datetime_value.hour;
    let mut am_pm_str = "AM";
    if hour > 12 {
        am_pm_str = "PM";
        hour -= 12;
    }

    return format!(
        "{:02}-{:02}-{:04} @ {:02}:{:02}:{:02} {} {}",
        datetime_value.month,
        datetime_value.day,
        datetime_value.year,
        hour,
        datetime_value.minute,
        datetime_value.second,
        am_pm_str,
        record_res.0.shortname
    );
}
