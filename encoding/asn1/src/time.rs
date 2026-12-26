//! `Time` is `i64` nanoseconds since the Unix epoch, so it represents instants from 1677-09-21 to 2262-04-11.

use crate::Time;

/// A broken-down UTC calendar instant.
pub(crate) struct Datetime {
    pub(crate) year: i64,
    pub(crate) month: i64,
    pub(crate) day: i64,
    pub(crate) hour: i64,
    pub(crate) minute: i64,
    pub(crate) second: i64,
    pub(crate) nano: i64,
}

const NS_PER_SEC: i64 = 1_000_000_000;

///
pub(crate) fn unix(sec: i64, nsec_in: i64) -> Time {
    let mut secs = sec;
    let mut nsec = nsec_in;
    if nsec < 0 || nsec >= NS_PER_SEC {
        let n = nsec / NS_PER_SEC;
        secs += n;
        nsec -= n * NS_PER_SEC;
        if nsec < 0 {
            nsec += NS_PER_SEC;
            secs -= 1;
        }
    }
    return Time {
        nsec: secs.wrapping_mul(NS_PER_SEC).wrapping_add(nsec),
    };
}

///
pub(crate) fn to_unix_seconds(t: Time) -> i64 {
    return t.nsec / NS_PER_SEC;
}

/// Returns days since 1970-01-01 for a proleptic-Gregorian date.
pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

/// Returns `(year, month, day)` for days since 1970-01-01.
pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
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

/// Decomposes a [Time] into UTC calendar fields.
pub(crate) fn time_to_datetime(t: Time) -> Datetime {
    let secs = t.nsec.div_euclid(NS_PER_SEC);
    let nano = t.nsec.rem_euclid(NS_PER_SEC);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let ymd = civil_from_days(days);
    return Datetime {
        year: ymd.0,
        month: ymd.1,
        day: ymd.2,
        hour: sod / 3600,
        minute: (sod % 3600) / 60,
        second: sod % 60,
        nano,
    };
}

/// Returns `(year, month, day)` for `t` in UTC.
pub(crate) fn date(t: Time) -> (i64, i64, i64) {
    let dt = time_to_datetime(t);
    return (dt.year, dt.month, dt.day);
}

/// Reports whether `year` is a Gregorian leap year.
pub(crate) fn is_leap_year(year: i64) -> bool {
    return year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
}

/// Returns the number of days in `month` of `year`.
pub(crate) fn days_in_month(year: i64, month: i64) -> i64 {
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

/// Validates year/month/day.
pub(crate) fn validate_date(year: i64, month: i64, day: i64) -> bool {
    if month < 1 || month > 12 {
        return false;
    }
    if day < 1 || day > days_in_month(year, month) {
        return false;
    }
    return true;
}

/// Validates hour/minute/second.
pub(crate) fn validate_time(hour: i64, minute: i64, second: i64) -> bool {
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

/// Validates nanoseconds within a second.
pub(crate) fn validate_nano(nano: i64) -> bool {
    if nano < 0 || nano > 999_999_999 {
        return false;
    }
    return true;
}

/// Builds a [Time] from UTC calendar fields, reporting `false` when the fields are invalid or outside the representable `i64`-nanosecond range.
pub(crate) fn components_to_time(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nano: i64,
) -> (Time, bool) {
    if !validate_date(year, month, day)
        || !validate_time(hour, minute, second)
        || !validate_nano(nano)
    {
        return (Time { nsec: 0 }, false);
    }
    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second;
    // Can this moment be represented in i64 worth of nanoseconds?
    if seconds < -9_223_372_036 || (seconds == -9_223_372_036 && nano < -854_775_808) {
        return (Time { nsec: 0 }, false);
    }
    if seconds > 9_223_372_036 || (seconds == 9_223_372_036 && nano > 854_775_807) {
        return (Time { nsec: 0 }, false);
    }
    return (
        Time {
            nsec: seconds * NS_PER_SEC + nano,
        },
        true,
    );
}
