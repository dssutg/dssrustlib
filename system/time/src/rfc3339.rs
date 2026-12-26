//! Parsing and formatting RFC 3339 date/time strings.
//! See <https://www.rfc-editor.org/rfc/rfc3339> for the format.

use std::str;

use crate::datetime;
use crate::time;

struct Rfc_Parse {
    res: datetime::DateTime,
    utc_offset: i64,
    consumed: usize,
    is_leap: bool,
    ok: bool,
}

fn rfc_parse_failure() -> Rfc_Parse {
    return Rfc_Parse {
        res: datetime::DateTime::default(),
        utc_offset: 0,
        consumed: 0,
        is_leap: false,
        ok: false,
    };
}

// Scans `count` digits starting at `start`, then checks that the next byte is one of `sep` (or does not require a separator when `sep` is empty).
fn scan_digits(s: &str, start: usize, sep: &[u8], count: usize) -> (i64, bool) {
    let extra = if sep.is_empty() { 0 } else { 1 };
    let needed = count + extra;
    let bytes = s.as_bytes();
    if bytes.len() < start + needed {
        return (0, false);
    }

    let mut res: i64 = 0;
    let mut i: usize = 0;
    while i < count {
        let v = bytes[start + i];
        if v.is_ascii_digit() {
            res = res * 10 + (v - b'0') as i64;
        } else {
            return (0, false);
        }
        i += 1;
    }

    let mut found_sep = sep.is_empty();
    if !found_sep {
        let candidate = bytes[start + count];
        let mut j: usize = 0;
        while j < sep.len() {
            if candidate == sep[j] {
                found_sep = true;
            }
            j += 1;
        }
    }
    return (res, found_sep);
}

fn rfc3339_parse_internal(rfc_datetime: &str) -> Rfc_Parse {
    // A compliant date is at minimum 20 characters long.
    if rfc_datetime.len() < 20 {
        return rfc_parse_failure();
    }

    // Scan and eat YYYY-MM-DD[Tt ], then HH:MM:SS.
    let year_res = scan_digits(rfc_datetime, 0, b"-", 4);
    if !year_res.1 {
        return rfc_parse_failure();
    }
    let year = year_res.0;
    let month_res = scan_digits(rfc_datetime, 5, b"-", 2);
    if !month_res.1 {
        return rfc_parse_failure();
    }
    let month = month_res.0;
    let day_res = scan_digits(rfc_datetime, 8, b"Tt ", 2);
    if !day_res.1 {
        return rfc_parse_failure();
    }
    let day = day_res.0;
    let hour_res = scan_digits(rfc_datetime, 11, b":", 2);
    if !hour_res.1 {
        return rfc_parse_failure();
    }
    let hour = hour_res.0;
    let minute_res = scan_digits(rfc_datetime, 14, b":", 2);
    if !minute_res.1 {
        return rfc_parse_failure();
    }
    let minute = minute_res.0;
    let second_res = scan_digits(rfc_datetime, 17, b"", 2);
    if !second_res.1 {
        return rfc_parse_failure();
    }
    let mut second = second_res.0;
    let mut nanos: i64 = 0;
    let mut count: usize = 19;
    let bytes = rfc_datetime.as_bytes();

    if bytes[count] == b'.' {
        // Scan hundredths. The remaining string must be at least 4 bytes long (`.hhZ`).
        if bytes.len() - count < 4 {
            return rfc_parse_failure();
        }
        let hundredths_res = scan_digits(rfc_datetime, count + 1, b"", 2);
        if !hundredths_res.1 {
            return rfc_parse_failure();
        }
        let hundredths = hundredths_res.0;
        count += 3;
        nanos = 10_000_000 * hundredths;
    }

    // Leap second handling.
    let mut is_leap = false;
    if minute == 59 && second == 60 {
        second = 59;
        is_leap = true;
    }

    let res = match datetime::components_to_datetime(year, month, day, hour, minute, second, nanos)
    {
        Ok(value) => value,
        Err(_) => return rfc_parse_failure(),
    };

    // Scan UTC offset.
    if count >= bytes.len() {
        return rfc_parse_failure();
    }
    let mut utc_offset: i64 = 0;
    let marker = bytes[count];
    if marker == b'Z' || marker == b'z' {
        utc_offset = 0;
        count += 1;
    } else if marker == b'+' || marker == b'-' {
        if bytes.len() - count < 6 {
            return rfc_parse_failure();
        }
        let offset_hour_res = scan_digits(rfc_datetime, count + 1, b":", 2);
        if !offset_hour_res.1 {
            return rfc_parse_failure();
        }
        let offset_minute_res = scan_digits(rfc_datetime, count + 4, b"", 2);
        if !offset_minute_res.1 {
            return rfc_parse_failure();
        }
        utc_offset = 60 * offset_hour_res.0 + offset_minute_res.0;
        if marker == b'-' {
            utc_offset = -utc_offset;
        }
        count += 6;
    }

    return Rfc_Parse {
        res,
        utc_offset,
        consumed: count,
        is_leap,
        ok: true,
    };
}

/// Parse an RFC 3339 string into a datetime, UTC offset and leap flag.
/// Returns `(DateTime::default(), 0, false, 0)` when parsing fails.
pub fn rfc3339_to_components(rfc_datetime: &str) -> (datetime::DateTime, i64, bool, usize) {
    let parsed = rfc3339_parse_internal(rfc_datetime);
    if !parsed.ok {
        return (datetime::DateTime::default(), 0, false, 0);
    }
    return (
        parsed.res,
        parsed.utc_offset,
        parsed.is_leap,
        parsed.consumed,
    );
}

/// Parse an RFC 3339 string into a time and a UTC offset in minutes.
/// If `is_leap` is provided, it receives whether the moment was a leap second.
pub fn rfc3339_to_time_and_offset(
    rfc_datetime: &str,
    is_leap: Option<&mut bool>,
) -> (time::Time, i64, usize) {
    let parsed = rfc3339_to_components(rfc_datetime);
    let moment = parsed.0;
    let offset = parsed.1;
    let leap_second = parsed.2;
    let count = parsed.3;
    if count == 0 {
        return (time::Time { _nsec: 0 }, 0, 0);
    }

    if let Some(flag) = is_leap {
        *flag = leap_second;
    }

    let converted = time::components_to_time(
        moment.year,
        moment.month as i64,
        moment.day as i64,
        moment.hour as i64,
        moment.minute as i64,
        moment.second as i64,
        moment.nano as i64,
    );
    if !converted.1 {
        return (time::Time { _nsec: 0 }, 0, 0);
    }
    return (converted.0, offset, count);
}

/// Parse an RFC 3339 string into a time with UTC offset applied.
/// If `is_leap` is provided, it receives whether the moment was a leap second.
pub fn rfc3339_to_time_utc(rfc_datetime: &str, is_leap: Option<&mut bool>) -> (time::Time, usize) {
    let parsed = rfc3339_to_time_and_offset(rfc_datetime, is_leap);
    let mut res = parsed.0;
    let offset = parsed.1;
    let consumed = parsed.2;
    res._nsec += (-offset) * time::Minute;
    return (res, consumed);
}

// Writes `width` decimal digits of `i` right-aligned into `dst` and advances `offset` past them.
fn print_as_fixed_int(dst: &mut [u8], offset: &mut usize, width: usize, mut i: i64) {
    let mut digit_idx: usize = 0;
    while digit_idx < width {
        let last_digit = i % 10;
        dst[*offset + width - digit_idx - 1] = b'0' + last_digit as u8;
        i /= 10;
        digit_idx += 1;
    }
    *offset += width;
}

// Turns 123_450_000 into 12345 with 5 digits.
fn strip_trailing_zeroes_nanos(n: i64) -> (i64, i8) {
    let mut res = n;
    let mut n_digits: i8 = 9;
    while res % 10 == 0 {
        res /= 10;
        n_digits -= 1;
    }
    return (res, n_digits);
}

/// Serialize a timestamp as an RFC 3339 string.
/// `utc_offset` is in minutes west/east of UTC and `include_nanos` controls whether a fractional-seconds field is emitted when nanos is nonzero.
pub fn time_to_rfc3339(
    time_value: time::Time,
    utc_offset: i64,
    include_nanos: bool,
) -> (String, bool) {
    // Convert to datetime.
    let converted = time::time_to_datetime(time_value);
    if !converted.1 {
        return (String::new(), false);
    }
    let datetime_value = converted.0;

    if datetime_value.year < 0 || datetime_value.year >= 10_000 {
        return (String::new(), false);
    }

    let mut temp_string = [0u8; 36];
    let mut offset: usize = 0;

    print_as_fixed_int(&mut temp_string, &mut offset, 4, datetime_value.year);
    temp_string[offset] = b'-';
    offset += 1;
    print_as_fixed_int(
        &mut temp_string,
        &mut offset,
        2,
        datetime_value.month as i64,
    );
    temp_string[offset] = b'-';
    offset += 1;
    print_as_fixed_int(&mut temp_string, &mut offset, 2, datetime_value.day as i64);
    temp_string[offset] = b'T';
    offset += 1;
    print_as_fixed_int(&mut temp_string, &mut offset, 2, datetime_value.hour as i64);
    temp_string[offset] = b':';
    offset += 1;
    print_as_fixed_int(
        &mut temp_string,
        &mut offset,
        2,
        datetime_value.minute as i64,
    );
    temp_string[offset] = b':';
    offset += 1;
    print_as_fixed_int(
        &mut temp_string,
        &mut offset,
        2,
        datetime_value.second as i64,
    );

    // Pre-epoch times: turn, say, -400ms into +600ms for display.
    let mut nanos = time_value._nsec % 1_000_000_000;
    if nanos < 0 {
        nanos += 1_000_000_000;
    }

    if nanos != 0 && include_nanos {
        temp_string[offset] = b'.';
        offset += 1;

        let stripped = strip_trailing_zeroes_nanos(nanos);
        let mut nanos_nonzero = stripped.0;
        let n_digits = stripped.1;
        assert!(nanos_nonzero != 0);

        // Write digits, right-to-left.
        let mut digit_idx: i8 = n_digits - 1;
        while digit_idx >= 0 {
            let digit = (nanos_nonzero % 10) as u8;
            temp_string[offset + digit_idx as usize] = b'0' + digit;
            nanos_nonzero /= 10;
            digit_idx -= 1;
        }
        offset += n_digits as usize;
    }

    if utc_offset == 0 {
        temp_string[offset] = b'Z';
        offset += 1;
    } else {
        let mut abs_offset = utc_offset;
        if abs_offset > 0 {
            temp_string[offset] = b'+';
        } else {
            temp_string[offset] = b'-';
            abs_offset = -abs_offset;
        }
        offset += 1;
        print_as_fixed_int(&mut temp_string, &mut offset, 2, abs_offset / 60);
        temp_string[offset] = b':';
        offset += 1;
        print_as_fixed_int(&mut temp_string, &mut offset, 2, abs_offset % 60);
    }

    let result = match str::from_utf8(&temp_string[..offset]) {
        Ok(value) => value.to_string(),
        Err(_) => return (String::new(), false),
    };
    return (result, true);
}
