//! Parsing ISO 8601 date/time strings into a `core:time.Time`.
//! The accepted form is roughly `YYYY-MM-DD[Tt ]HH:mm:ss[.nnnnnnnnn][Zz][+-]HH:mm`. Only four-digit years are accepted and leap seconds are smeared into `23:59:59`.

use crate::datetime;
use crate::time;

struct Iso_Parse {
    res: datetime::DateTime,
    utc_offset: i64,
    consumed: usize,
    is_leap: bool,
    ok: bool,
}

fn iso_parse_failure() -> Iso_Parse {
    return Iso_Parse {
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

fn iso8601_parse_internal(iso_datetime: &str) -> Iso_Parse {
    // A compliant date is at minimum 20 characters long.
    if iso_datetime.len() < 20 {
        return iso_parse_failure();
    }

    // Scan and eat YYYY-MM-DD[Tt ], then HH:MM:SS.
    let year_res = scan_digits(iso_datetime, 0, b"-", 4);
    if !year_res.1 {
        return iso_parse_failure();
    }
    let year = year_res.0;
    let month_res = scan_digits(iso_datetime, 5, b"-", 2);
    if !month_res.1 {
        return iso_parse_failure();
    }
    let month = month_res.0;
    let day_res = scan_digits(iso_datetime, 8, b"Tt ", 2);
    if !day_res.1 {
        return iso_parse_failure();
    }
    let day = day_res.0;
    let hour_res = scan_digits(iso_datetime, 11, b":", 2);
    if !hour_res.1 {
        return iso_parse_failure();
    }
    let hour = hour_res.0;
    let minute_res = scan_digits(iso_datetime, 14, b":", 2);
    if !minute_res.1 {
        return iso_parse_failure();
    }
    let minute = minute_res.0;
    let second_res = scan_digits(iso_datetime, 17, b"", 2);
    if !second_res.1 {
        return iso_parse_failure();
    }
    let mut second = second_res.0;
    let mut nanos: i64 = 0;
    let mut count: usize = 19;
    let bytes = iso_datetime.as_bytes();

    // Scan fractional seconds.
    if bytes[count] == b'.' {
        count += 1;
        let mut multiplier: i64 = 100_000_000;
        while count < bytes.len() {
            let digit = bytes[count];
            if multiplier >= 1 && digit.is_ascii_digit() {
                nanos += (digit - b'0') as i64 * multiplier;
                multiplier /= 10;
                count += 1;
            } else {
                break;
            }
        }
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
        Err(_) => return iso_parse_failure(),
    };

    let mut utc_offset: i64 = 0;
    if count >= bytes.len() {
        return Iso_Parse {
            res,
            utc_offset,
            consumed: count,
            is_leap,
            ok: true,
        };
    }

    // Scan UTC offset.
    let marker = bytes[count];
    if marker == b'Z' || marker == b'z' {
        utc_offset = 0;
        count += 1;
    } else if marker == b'+' || marker == b'-' {
        if bytes.len() - count < 6 {
            return iso_parse_failure();
        }
        let offset_hour_res = scan_digits(iso_datetime, count + 1, b":", 2);
        if !offset_hour_res.1 {
            return iso_parse_failure();
        }
        let offset_minute_res = scan_digits(iso_datetime, count + 4, b"", 2);
        if !offset_minute_res.1 {
            return iso_parse_failure();
        }
        utc_offset = 60 * offset_hour_res.0 + offset_minute_res.0;
        if marker == b'-' {
            utc_offset = -utc_offset;
        }
        count += 6;
    }

    return Iso_Parse {
        res,
        utc_offset,
        consumed: count,
        is_leap,
        ok: true,
    };
}

/// Parse an ISO 8601 string into a datetime, UTC offset and leap flag.
/// Returns `(DateTime::default(), 0, false, 0)` when parsing fails.
pub fn iso8601_to_components(iso_datetime: &str) -> (datetime::DateTime, i64, bool, usize) {
    let parsed = iso8601_parse_internal(iso_datetime);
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

/// Parse an ISO 8601 string into a time and a UTC offset in minutes.
/// If `is_leap` is provided, it receives whether the moment was a leap second.
pub fn iso8601_to_time_and_offset(
    iso_datetime: &str,
    is_leap: Option<&mut bool>,
) -> (time::Time, i64, usize) {
    let parsed = iso8601_to_components(iso_datetime);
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

/// Parse an ISO 8601 string into a time with UTC offset applied.
/// If `is_leap` is provided, it receives whether the moment was a leap second.
pub fn iso8601_to_time_utc(iso_datetime: &str, is_leap: Option<&mut bool>) -> (time::Time, usize) {
    let parsed = iso8601_to_time_and_offset(iso_datetime, is_leap);
    let mut res = parsed.0;
    let offset = parsed.1;
    let consumed = parsed.2;
    res._nsec += (-offset) * time::Minute;
    return (res, consumed);
}
