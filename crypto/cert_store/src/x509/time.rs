//! Minimal UTC time representation used by the X.509 and ASN.1 code.
//! This module keeps the same representation and the date helpers the ASN.1 reader/writer needs.

use std::time::{SystemTime, UNIX_EPOCH};

/// Time is an instant in UTC, represented as nanoseconds since the Unix epoch.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Time {
    /// nsec is nanoseconds since the Unix epoch.
    pub nsec: i64,
}

/// Datetime is a broken-down UTC calendar instant.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Datetime {
    /// year is the proleptic Gregorian year.
    pub year: i64,
    /// month is 1..=12.
    pub month: u8,
    /// day is 1..=31.
    pub day: u8,
    /// hour is 0..=23.
    pub hour: i64,
    /// minute is 0..=59.
    pub minute: i64,
    /// second is 0..=59.
    pub second: i64,
    /// nano is 0..=999_999_999.
    pub nano: i64,
}

/// unix builds a [Time] from whole seconds and a nanosecond offset.
pub fn unix(sec: i64, nsec: i64) -> Time {
    let total = sec.wrapping_mul(1_000_000_000).wrapping_add(nsec);
    return Time { nsec: total };
}

/// to_unix_seconds returns the whole seconds component of `t`.
pub fn to_unix_seconds(t: Time) -> i64 {
    return t.nsec.div_euclid(1_000_000_000);
}

///
pub fn diff(a: Time, b: Time) -> i64 {
    return b.nsec.wrapping_sub(a.nsec);
}

/// now returns the current wall-clock time.
pub fn now() -> Time {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => {
            let secs = d.as_secs() as i64;
            let nanos = d.subsec_nanos() as i64;
            return Time {
                nsec: secs.wrapping_mul(1_000_000_000).wrapping_add(nanos),
            };
        }
        Err(e) => {
            let d = e.duration();
            let secs = d.as_secs() as i64;
            let nanos = d.subsec_nanos() as i64;
            return Time {
                nsec: 0i64
                    .wrapping_sub(secs.wrapping_mul(1_000_000_000))
                    .wrapping_sub(nanos),
            };
        }
    }
}

/// days_from_civil returns days since 1970-01-01 for a proleptic-Gregorian date (Howard Hinnant's algorithm).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let zz = z + 719468;
    let era = if zz >= 0 { zz } else { zz - 146096 } / 146097;
    let doe = zz - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    return (year, m, d);
}

/// time_to_datetime decomposes a [Time] into UTC calendar fields.
pub fn time_to_datetime(t: Time) -> Option<Datetime> {
    let secs = t.nsec.div_euclid(1_000_000_000);
    let nano = t.nsec.rem_euclid(1_000_000_000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    return Some(Datetime {
        year,
        month: month as u8,
        day: day as u8,
        hour: sod / 3600,
        minute: (sod % 3600) / 60,
        second: sod % 60,
        nano,
    });
}

/// is_leap_year reports whether `year` is a Gregorian leap year.
pub fn is_leap_year(year: i64) -> bool {
    return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
}

/// days_in_month returns the number of days in `month` of `year`.
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 => return 31,
        2 => {
            if is_leap_year(year) {
                return 29;
            }
            return 28;
        }
        3 => return 31,
        4 => return 30,
        5 => return 31,
        6 => return 30,
        7 => return 31,
        8 => return 31,
        9 => return 30,
        10 => return 31,
        11 => return 30,
        12 => return 31,
        _ => return 0,
    }
}

/// validate_date reports whether year/month/day is a real Gregorian date.
pub fn validate_date(year: i64, month: i64, day: i64) -> bool {
    if month < 1 || month > 12 {
        return false;
    }
    if day < 1 || day > days_in_month(year, month) {
        return false;
    }
    return true;
}

/// validate_time reports whether hour/minute/second form a valid clock time.
pub fn validate_time(hour: i64, minute: i64, second: i64) -> bool {
    if hour < 0 || hour > 23 {
        return false;
    }
    if minute < 0 || minute > 59 {
        return false;
    }
    if second < 0 || second > 59 {
        return false;
    }
    return true;
}

/// components_to_time builds a [Time] from UTC calendar components, reporting false if the components do not name a real instant.
pub fn components_to_time(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nanosecond: i64,
) -> (Time, bool) {
    if !validate_date(year, month, day) || !validate_time(hour, minute, second) {
        return (Time { nsec: 0 }, false);
    }
    if nanosecond < 0 || nanosecond >= 1_000_000_000 {
        return (Time { nsec: 0 }, false);
    }
    let days = days_from_civil(year, month, day);
    let nsec = days
        .wrapping_mul(86_400)
        .wrapping_add(hour * 3600 + minute * 60 + second)
        .wrapping_mul(1_000_000_000)
        .wrapping_add(nanosecond);
    return (Time { nsec }, true);
}
