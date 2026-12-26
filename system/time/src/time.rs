//! Core `core:time` extras: duration conversions, stopwatch, clock helpers and non-allocating moment/duration string formatters.
//! The epoch/time conversion helpers needed by the calendar, ISO 8601, RFC 3339 and timezone code are included.

use std::str;
use std::time::Instant;

use crate::datetime;

/// `Duration` is a distinct `i64` measuring nanoseconds.
pub type Duration = i64;

/// The duration equal to one nanosecond (1e-9 seconds).
pub const Nanosecond: Duration = 1;

/// The duration equal to one microsecond (1e-6 seconds).
pub const Microsecond: Duration = 1000 * Nanosecond;

/// The duration equal to one millisecond (1e-3 seconds).
pub const Millisecond: Duration = 1000 * Microsecond;

/// The duration equal to one second.
pub const Second: Duration = 1000 * Millisecond;

/// The duration equal to one minute (60 seconds).
pub const Minute: Duration = 60 * Second;

/// The duration equal to one hour (3600 seconds).
pub const Hour: Duration = 60 * Minute;

/// Minimum representable duration.
pub const MIN_DURATION: Duration = i64::MIN;

/// Maximum representable duration.
pub const MAX_DURATION: Duration = i64::MAX;

/// Specifies time since the UNIX epoch, with nanosecond precision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Measured in UNIX nanoseconds.
    pub _nsec: i64,
}

/// Number of seconds in a minute (without leap seconds).
pub const SECONDS_PER_MINUTE: i64 = 60;

/// Number of seconds in an hour (without leap seconds).
pub const SECONDS_PER_HOUR: i64 = 60 * SECONDS_PER_MINUTE;

/// Number of seconds in a day (without leap seconds).
pub const SECONDS_PER_DAY: i64 = 24 * SECONDS_PER_HOUR;

/// Number of seconds in a week (without leap seconds).
pub const SECONDS_PER_WEEK: i64 = 7 * SECONDS_PER_DAY;

/// Minimum length of an `hh:mm:ss` result.
pub const MIN_HMS_LEN: usize = 8;

/// Minimum length of an `hh:mm:ss am/pm` result.
pub const MIN_HMS_12_LEN: usize = 11;

/// Minimum length of a `yyyy-mm-dd` result.
pub const MIN_YYYY_DATE_LEN: usize = 10;

/// Minimum length of a `yy-mm-dd` result.
pub const MIN_YY_DATE_LEN: usize = 8;

const INTERNAL_TO_ABSOLUTE: i64 = 9_223_371_966_579_724_800;

/// Default AM/PM strings used by [`to_string_hms_12`].
pub const DEFAULT_AMPM: [&str; 2] = [" am", " pm"];

/// Type representing a stopwatch.
/// The stopwatch measures the total time across multiple runs. Starting it begins counting; stopping adds the elapsed time since the last start to the total; resetting clears the total.
#[derive(Clone, Debug, Default)]
pub struct Stopwatch {
    /// Whether the stopwatch is currently running.
    pub running: bool,
    /// Total time accumulated by completed runs.
    pub _accumulation: Duration,
    _started_at: Option<Instant>,
}

/// Obtain time from Unix seconds and nanoseconds.
pub fn unix(sec: i64, nsec: i64) -> Time {
    let mut sec_value = sec;
    let mut nsec_value = nsec;
    if !(0..1_000_000_000).contains(&nsec_value) {
        let n = nsec_value / 1_000_000_000;
        sec_value += n;
        nsec_value -= n * 1_000_000_000;
        if nsec_value < 0 {
            nsec_value += 1_000_000_000;
            sec_value -= 1;
        }
    }
    return Time {
        _nsec: sec_value * 1_000_000_000 + nsec_value,
    };
}

/// Obtain time from Unix nanoseconds.
pub fn from_nanoseconds(nsec: i64) -> Time {
    return Time { _nsec: nsec };
}

/// Obtain the Unix timestamp in seconds from a [`Time`].
pub fn to_unix_seconds(t: Time) -> i64 {
    return t._nsec / 1_000_000_000;
}

/// Add a duration to a time.
pub fn time_add(t: Time, d: Duration) -> Time {
    return Time { _nsec: t._nsec + d };
}

/// Obtain the number of nanoseconds in a duration.
pub fn duration_nanoseconds(d: Duration) -> i64 {
    return d;
}

/// Obtain the number of seconds in a duration as a float.
pub fn duration_seconds(d: Duration) -> f64 {
    let sec = d / Second;
    let nsec = d % Second;
    return sec as f64 + nsec as f64 / 1e9;
}

/// Obtain the number of microseconds in a duration as a float.
pub fn duration_microseconds(d: Duration) -> f64 {
    return duration_seconds(d) * 1e6;
}

/// Obtain the number of milliseconds in a duration as a float.
pub fn duration_milliseconds(d: Duration) -> f64 {
    return duration_seconds(d) * 1e3;
}

/// Obtain the number of minutes in a duration as a float.
pub fn duration_minutes(d: Duration) -> f64 {
    let min = d / Minute;
    let nsec = d % Minute;
    return min as f64 + nsec as f64 / (60.0 * 1e9);
}

/// Obtain the number of hours in a duration as a float.
pub fn duration_hours(d: Duration) -> f64 {
    let hour = d / Hour;
    let nsec = d % Hour;
    return hour as f64 + nsec as f64 / (60.0 * 60.0 * 1e9);
}

// Compares half of x against y using unsigned modulo arithmetic.
fn less_than_half(x: Duration, y: Duration) -> bool {
    return (x as u64).wrapping_add(x as u64) < y as u64;
}

/// Round a duration to a specific unit.
/// Any duration can be supplied as a unit; non-positive units return `d` unchanged.
pub fn duration_round(d: Duration, m: Duration) -> Duration {
    if m <= 0 {
        return d;
    }

    let r = d % m;
    if d < 0 {
        let positive_r = -r;
        if less_than_half(positive_r, m) {
            return d + positive_r;
        }
        let d1 = d.wrapping_sub(m).wrapping_add(positive_r);
        if d1 < d {
            return d1;
        }
        return MIN_DURATION;
    }
    if less_than_half(r, m) {
        return d - r;
    }
    let d1 = d.wrapping_add(m).wrapping_sub(r);
    if d1 > d {
        return d1;
    }
    return MAX_DURATION;
}

/// Truncate the duration to the specified unit.
/// Any duration can be supplied as a unit; non-positive units return `d` unchanged.
pub fn duration_truncate(d: Duration, m: Duration) -> Duration {
    if m <= 0 {
        return d;
    }
    return d - d % m;
}

/// Start the stopwatch.
pub fn stopwatch_start(stopwatch: &mut Stopwatch) {
    if !stopwatch.running {
        stopwatch._started_at = Some(Instant::now());
        stopwatch.running = true;
    }
}

/// Stop the stopwatch.
pub fn stopwatch_stop(stopwatch: &mut Stopwatch) {
    if stopwatch.running {
        let elapsed = match stopwatch._started_at {
            Some(start) => start.elapsed().as_nanos() as i64,
            None => 0,
        };
        stopwatch._accumulation += elapsed;
        stopwatch.running = false;
    }
}

/// Reset the stopwatch.
pub fn stopwatch_reset(stopwatch: &mut Stopwatch) {
    stopwatch._accumulation = 0;
    stopwatch.running = false;
    stopwatch._started_at = None;
}

/// Obtain the total time counted by the stopwatch.
/// If the stopwatch is still running, the time since its last start is added to the accumulated total.
pub fn stopwatch_duration(stopwatch: &Stopwatch) -> Duration {
    if !stopwatch.running {
        return stopwatch._accumulation;
    }
    match stopwatch._started_at {
        Some(start) => {
            return stopwatch._accumulation + start.elapsed().as_nanos() as i64;
        }
        None => return stopwatch._accumulation,
    }
}

/// Obtain the time components from a [`Time`].
pub fn clock_from_time(t: Time) -> (i64, i64, i64) {
    let precise = precise_clock_from_time(t);
    return (precise.0, precise.1, precise.2);
}

/// Obtain the time components from a [`Time`], including nanoseconds.
pub fn precise_clock_from_time(t: Time) -> (i64, i64, i64, i64) {
    // Time in nanoseconds since 1970-01-01 00:00 UTC.
    let mut sec_value = t._nsec / 1_000_000_000;
    let nanos_raw = t._nsec % 1_000_000_000;
    sec_value += INTERNAL_TO_ABSOLUTE;
    let nanos = nanos_raw;
    let mut sec = sec_value % SECONDS_PER_DAY;
    let hour = sec / SECONDS_PER_HOUR;
    sec -= hour * SECONDS_PER_HOUR;
    let min = sec / SECONDS_PER_MINUTE;
    sec -= min * SECONDS_PER_MINUTE;
    return (hour, min, sec, nanos);
}

/// Obtain the time components from a duration.
pub fn clock_from_duration(d: Duration) -> (i64, i64, i64) {
    let whole_seconds = (d / 1_000_000_000) as u64;
    return clock_from_seconds(whole_seconds);
}

/// Obtain the time components from a duration, including nanoseconds.
pub fn precise_clock_from_duration(d: Duration) -> (i64, i64, i64, i64) {
    return precise_clock_from_time(Time { _nsec: d });
}

/// Obtain the time components from a stopwatch's total.
pub fn clock_from_stopwatch(s: &Stopwatch) -> (i64, i64, i64) {
    return clock_from_duration(stopwatch_duration(s));
}

/// Obtain the time components from a stopwatch's total, including nanoseconds.
pub fn precise_clock_from_stopwatch(s: &Stopwatch) -> (i64, i64, i64, i64) {
    return precise_clock_from_duration(stopwatch_duration(s));
}

/// Obtain the time components from a number of seconds.
pub fn clock_from_seconds(in_sec: u64) -> (i64, i64, i64) {
    let mut sec = (in_sec % SECONDS_PER_DAY as u64) as i64;
    let hour = sec / SECONDS_PER_HOUR;
    sec -= hour * SECONDS_PER_HOUR;
    let min = sec / SECONDS_PER_MINUTE;
    sec -= min * SECONDS_PER_MINUTE;
    return (hour, min, sec);
}

/// Convert datetime components into a [`Time`].
/// Returns `(Time{_nsec: 0}, false)` when the components are invalid or the moment is outside the representable `i64` nanosecond range.
pub fn components_to_time(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nsec: i64,
) -> (Time, bool) {
    let datetime_value =
        match datetime::components_to_datetime(year, month, day, hour, minute, second, nsec) {
            Ok(value) => value,
            Err(_) => return (Time { _nsec: 0 }, false),
        };
    return compound_to_time(&datetime_value);
}

/// Convert a datetime into a [`Time`].
/// Returns `false` when the datetime is invalid or outside the representable range.
pub fn compound_to_time(datetime_value: &datetime::DateTime) -> (Time, bool) {
    let unix_epoch = datetime::DateTime {
        year: 1970,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        nano: 0,
        tz: None,
    };
    let delta = match datetime::subtract_datetimes(datetime_value, &unix_epoch) {
        Ok(value) => value,
        Err(_) => return (Time { _nsec: 0 }, false),
    };

    let seconds = delta.days * SECONDS_PER_DAY + delta.seconds;

    // Can this moment be represented in i64 worth of nanoseconds? min(Time): 1677-09-21 00:12:44.145224192 +0000 UTC max(Time): 2262-04-11 23:47:16.854775807 +0000 UTC
    if seconds < -9_223_372_036 || (seconds == -9_223_372_036 && delta.nanos < -854_775_808) {
        return (Time { _nsec: 0 }, false);
    }
    if seconds > 9_223_372_036 || (seconds == 9_223_372_036 && delta.nanos > 854_775_807) {
        return (Time { _nsec: 0 }, false);
    }
    return (
        Time {
            _nsec: seconds * 1_000_000_000 + delta.nanos,
        },
        true,
    );
}

/// Convert a [`Time`] into a datetime.
pub fn time_to_datetime(t: Time) -> (datetime::DateTime, bool) {
    let unix_epoch = datetime::DateTime {
        year: 1970,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        nano: 0,
        tz: None,
    };
    let value = match datetime::add_delta_to_datetime(
        &unix_epoch,
        datetime::Delta {
            days: 0,
            seconds: 0,
            nanos: t._nsec,
        },
    ) {
        Ok(datetime_value) => datetime_value,
        Err(_) => return (datetime::DateTime::default(), false),
    };
    return (value, true);
}

fn month_from_number(month: i8) -> datetime::Month {
    return match month {
        1 => datetime::Month::January,
        2 => datetime::Month::February,
        3 => datetime::Month::March,
        4 => datetime::Month::April,
        5 => datetime::Month::May,
        6 => datetime::Month::June,
        7 => datetime::Month::July,
        8 => datetime::Month::August,
        9 => datetime::Month::September,
        10 => datetime::Month::October,
        11 => datetime::Month::November,
        12 => datetime::Month::December,
        _ => datetime::Month::January,
    };
}

/// Parse a [`Time`] into date components.
pub fn date(t: Time) -> (i64, datetime::Month, i64) {
    let whole_seconds = t._nsec / 1_000_000_000;
    let converted = time_to_datetime(Time {
        _nsec: whole_seconds * 1_000_000_000,
    });
    if !converted.1 {
        return (0, datetime::Month::January, 0);
    }
    let datetime_value = converted.0;
    return (
        datetime_value.year,
        month_from_number(datetime_value.month),
        datetime_value.day as i64,
    );
}

/// Obtain the year of the date specified by a time.
pub fn year(t: Time) -> i64 {
    let result = date(t);
    return result.0;
}

/// Obtain the month of the date specified by a time.
pub fn month(t: Time) -> datetime::Month {
    let result = date(t);
    return result.1;
}

/// Obtain the day of the date specified by a time.
pub fn day(t: Time) -> i64 {
    let result = date(t);
    return result.2;
}

/// Obtain the weekday of the date specified by a time.
pub fn weekday(t: Time) -> datetime::Weekday {
    let date_value = date(t);
    let ord = match datetime::components_to_ordinal(
        date_value.0,
        date_value.1 as i8 as i64,
        date_value.2,
    ) {
        Ok(value) => value,
        Err(_) => return datetime::Weekday::Sunday,
    };
    return datetime::day_of_week(ord);
}

fn buffer_to_str(buf: &[u8], len: usize) -> &str {
    match str::from_utf8(&buf[..len]) {
        Ok(value) => return value,
        Err(_) => return "",
    }
}

/// Format a [`Time`] as a 24-hour `hh:mm:ss` string in the provided buffer.
pub fn time_to_string_hms(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_HMS_LEN);
    let clock = clock_from_time(t);
    let mut h = clock.0;
    let mut m = clock.1;
    let mut s = clock.2;

    buf[7] = b'0' + (s % 10) as u8;
    s /= 10;
    buf[6] = b'0' + s as u8;
    buf[5] = b':';
    buf[4] = b'0' + (m % 10) as u8;
    m /= 10;
    buf[3] = b'0' + m as u8;
    buf[2] = b':';
    buf[1] = b'0' + (h % 10) as u8;
    h /= 10;
    buf[0] = b'0' + h as u8;

    return buffer_to_str(buf, MIN_HMS_LEN);
}

/// Format a [`Duration`] as a 24-hour `hh:mm:ss` string in the buffer.
pub fn duration_to_string_hms(d: Duration, buf: &mut [u8]) -> &str {
    return time_to_string_hms(Time { _nsec: d }, buf);
}

/// Format a [`Time`] as a 12-hour `hh:mm:ss am/pm` string in the buffer.
pub fn to_string_hms_12<'a>(t: Time, buf: &'a mut [u8], ampm: [&str; 2]) -> &'a str {
    let mut max_ampm_len = ampm[0].len();
    if ampm[1].len() > max_ampm_len {
        max_ampm_len = ampm[1].len();
    }
    assert!(buf.len() >= MIN_HMS_LEN + max_ampm_len);
    let clock = clock_from_time(t);
    let h = clock.0;
    let mut m = clock.1;
    let mut s = clock.2;

    let mut hour_12 = h % 12;
    if hour_12 == 0 {
        hour_12 = 12;
    }
    buf[7] = b'0' + (s % 10) as u8;
    s /= 10;
    buf[6] = b'0' + s as u8;
    buf[5] = b':';
    buf[4] = b'0' + (m % 10) as u8;
    m /= 10;
    buf[3] = b'0' + m as u8;
    buf[2] = b':';
    buf[1] = b'0' + (hour_12 % 10) as u8;
    hour_12 /= 10;
    buf[0] = b'0' + hour_12 as u8;

    let suffix = if h < 12 { ampm[0] } else { ampm[1] };
    let suffix_bytes = suffix.as_bytes();
    let mut index: usize = 0;
    while index < suffix_bytes.len() {
        buf[MIN_HMS_LEN + index] = suffix_bytes[index];
        index += 1;
    }
    return buffer_to_str(buf, MIN_HMS_LEN + suffix_bytes.len());
}

/// Format a [`Time`] as a `yyyy-mm-dd` date string in the buffer.
pub fn to_string_yyyy_mm_dd(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YYYY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;

    buf[9] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[8] = b'0' + (d % 10) as u8;
    buf[7] = b'-';
    buf[6] = b'0' + (m % 10);
    buf[5] = b'0' + (m / 10 % 10);
    buf[4] = b'-';
    buf[3] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[2] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[1] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[0] = b'0' + y as u8;

    return buffer_to_str(buf, MIN_YYYY_DATE_LEN);
}

/// Format a [`Time`] as a `yy-mm-dd` date string in the buffer.
pub fn to_string_yy_mm_dd(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;
    y %= 100;

    buf[7] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[6] = b'0' + (d % 10) as u8;
    buf[5] = b'-';
    buf[4] = b'0' + (m % 10);
    buf[3] = b'0' + (m / 10 % 10);
    buf[2] = b'-';
    buf[1] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[0] = b'0' + (y % 10) as u8;

    return buffer_to_str(buf, MIN_YY_DATE_LEN);
}

/// Format a [`Time`] as a `dd-mm-yyyy` date string in the buffer.
pub fn to_string_dd_mm_yyyy(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YYYY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;

    buf[9] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[8] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[7] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[6] = b'0' + y as u8;
    buf[5] = b'-';
    buf[4] = b'0' + (m % 10);
    buf[3] = b'0' + (m / 10 % 10);
    buf[2] = b'-';
    buf[1] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[0] = b'0' + (d % 10) as u8;

    return buffer_to_str(buf, MIN_YYYY_DATE_LEN);
}

/// Format a [`Time`] as a `dd-mm-yy` date string in the buffer.
pub fn to_string_dd_mm_yy(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;
    y %= 100;

    buf[7] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[6] = b'0' + (y % 10) as u8;
    buf[5] = b'-';
    buf[4] = b'0' + (m % 10);
    buf[3] = b'0' + (m / 10 % 10);
    buf[2] = b'-';
    buf[1] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[0] = b'0' + (d % 10) as u8;

    return buffer_to_str(buf, MIN_YY_DATE_LEN);
}

/// Format a [`Time`] as a `mm-dd-yyyy` date string in the buffer.
pub fn to_string_mm_dd_yyyy(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YYYY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;

    buf[9] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[8] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[7] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[6] = b'0' + y as u8;
    buf[5] = b'-';
    buf[4] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[3] = b'0' + (d % 10) as u8;
    buf[2] = b'-';
    buf[1] = b'0' + (m % 10);
    buf[0] = b'0' + (m / 10 % 10);

    return buffer_to_str(buf, MIN_YYYY_DATE_LEN);
}

/// Format a [`Time`] as a `mm-dd-yy` date string in the buffer.
pub fn to_string_mm_dd_yy(t: Time, buf: &mut [u8]) -> &str {
    assert!(buf.len() >= MIN_YY_DATE_LEN);
    let date_value = date(t);
    let mut y = date_value.0;
    let m = date_value.1 as i8 as u8;
    let mut d = date_value.2;
    y %= 100;

    buf[7] = b'0' + (y % 10) as u8;
    y /= 10;
    buf[6] = b'0' + (y % 10) as u8;
    buf[5] = b'-';
    buf[4] = b'0' + (d % 10) as u8;
    d /= 10;
    buf[3] = b'0' + (d % 10) as u8;
    buf[2] = b'-';
    buf[1] = b'0' + (m % 10);
    buf[0] = b'0' + (m / 10 % 10);

    return buffer_to_str(buf, MIN_YY_DATE_LEN);
}
