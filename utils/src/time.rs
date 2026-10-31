// Day/time helpers.
//
// Small local stand-ins are provided for the time and datetime pieces the
// original functions touch (`Time` is the same epoch-based, zone-agnostic
// UNIX-nanoseconds representation; `Month`/`Weekday`, the ordinal
// conversions, and the time<->components conversions are local mirrors).
// Sleeping maps onto `std::thread::sleep`, used only where the original
// sleeps (`sleep_until_hms`).

use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::math::{abs_to_uint64, digit_count_uint64};
use crate::strftime::Month_Names;

// Duration :: distinct i64 — nanosecond precision.
pub type Duration = i64;

// Nanosecond is the duration equal to one nanosecond (1e-9 seconds).
pub const Nanosecond: Duration = 1;

// Microsecond is the duration equal to one microsecond (1e-6 seconds).
pub const Microsecond: Duration = 1000 * Nanosecond;

// Millisecond is the duration equal to one millisecond (1e-3 seconds).
pub const Millisecond: Duration = 1000 * Microsecond;

// Second is the duration equal to one second.
pub const Second: Duration = 1000 * Millisecond;

// Minute is the duration equal to one minute.
pub const Minute: Duration = 60 * Second;

// Hour is the duration equal to one hour.
pub const Hour: Duration = 60 * Minute;

// Time is the local stand-in for the original time type: time since the UNIX
// epoch, with nanosecond precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    pub _nsec: i64, // Measured in UNIX nanoseconds
}

// now obtains the current time.
pub fn now() -> Time {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => Time {
            _nsec: d.as_nanos().min(i64::MAX as u128) as i64,
        },
        Err(e) => {
            // Pre-epoch system clock; mirror the negative timestamps.
            let d = e.duration();
            Time {
                _nsec: -(d.as_nanos().min(i64::MAX as u128) as i64),
            }
        }
    }
}

// sleep sleeps for the specified duration.
pub fn sleep(d: Duration) {
    thread::sleep(std::time::Duration::from_nanos(d.max(0) as u64));
}

// diff calculates the duration elapsed between two times.
pub fn diff(start: Time, end: Time) -> Duration {
    end._nsec - start._nsec
}

// time_to_unix obtains the Unix timestamp in seconds from a Time.
pub fn time_to_unix(t: Time) -> i64 {
    t._nsec / 1_000_000_000
}

// time_to_unix_nano obtains the Unix timestamp in nanoseconds from a Time.
pub fn time_to_unix_nano(t: Time) -> i64 {
    t._nsec
}

// is_leap_year checks if a year is a leap year.
pub fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

//Days before each month in a year, not counting the leap day on february 29th.
pub const DAYS_BEFORE: [i64; 13] = [
    0,
    31,
    31 + 28,
    31 + 28 + 31,
    31 + 28 + 31 + 30,
    31 + 28 + 31 + 30 + 31,
    31 + 28 + 31 + 30 + 31 + 30,
    31 + 28 + 31 + 30 + 31 + 30 + 31,
    31 + 28 + 31 + 30 + 31 + 30 + 31 + 31,
    31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30,
    31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31,
    31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30,
    31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30 + 31,
];

// Datetime stand-ins, local mirrors of the original's datetime helpers.
//
// Ordinal 1 = Midnight Monday, January 1, 1 A.D. (Gregorian); every other
// ordinal counts days forwards, starting from the above date.
pub type Ordinal = i64;

const MIN_DATE_YEAR: i64 = -25_252_734_927_766_552;
const MAX_DATE_YEAR: i64 = 25_252_734_927_766_552;
const MIN_ORD: Ordinal = -9_223_372_036_854_775_234;
const MAX_ORD: Ordinal = 9_223_372_036_854_774_869;

// MONTH_DAYS is the number of days per (1-based) month, not counting the leap
// day on february 29th.
const MONTH_DAYS: [i8; 13] = [-1, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

// Type representing a month.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i64)]
pub enum Month {
    January = 1,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
}

// Type representing a weekday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i64)]
pub enum Weekday {
    Sunday = 0,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

// A type representing a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i64,
    pub month: i8,
    pub day: i8,
}

// A type representing a time within a single day within a nanosecond
// precision (the original's `Time` type renamed to `Clock` to avoid the clash
// with the epoch-based `Time` above).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub hour: i8,
    pub minute: i8,
    pub second: i8,
    pub nano: i32,
}

// A type representing datetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date_Time {
    pub date: Date, // using date: Date
    pub time: Clock, // using time: Time
                    // tz (timezone): timezone data is not needed by the ported functions.
}

// divmod is the truncating division/modulo pair (x/y, x%y).
fn divmod(x: i64, y: i64) -> (i64, i64) {
    (x / y, x % y)
}

// floor_div floors the quotient toward negative infinity.
fn floor_div(x: i64, y: i64) -> i64 {
    let mut a = x / y;
    let r = x % y;
    if (r > 0 && y < 0) || (r < 0 && y > 0) {
        a -= 1;
    }
    a
}

// unsafe_date_to_ordinal converts a date into an ordinal without validation.
fn unsafe_date_to_ordinal(date: &Date) -> Ordinal {
    let year_minus_one = date.year - 1;

    let mut ordinal: i64 = 0;

    // Add non-leap days
    ordinal += 365 * year_minus_one;

    // Add leap days
    ordinal += floor_div(year_minus_one, 4); // Julian-rule leap days
    ordinal -= floor_div(year_minus_one, 100); // Prior century years
    ordinal += floor_div(year_minus_one, 400); // Prior 400-multiple years
    ordinal += floor_div(367 * date.month as i64 - 362, 12); // Prior days this year

    // Apply correction
    if date.month as i64 <= 2 {
        ordinal += 0;
    } else if is_leap_year(date.year) {
        ordinal -= 1;
    } else {
        ordinal -= 2;
    }

    // Add days
    ordinal += date.day as i64;

    ordinal
}

// unsafe_ordinal_to_year obtains a year and a day of the year from an ordinal
// (unspecified result if outside the valid range, as in the original).
fn unsafe_ordinal_to_year(ordinal: Ordinal) -> (i64, i64) {
    // Correct for leap year cycle starting at day 1.
    let d0 = ordinal - 1;

    // Number of 400-year cycles and remainder
    let (n400, d1) = divmod(d0, 365 * 400 + 100 - 3);

    // Number of 100-year cycles and remainder
    let (n100, d2) = divmod(d1, 365 * 100 + 25 - 1);

    // Number of 4-year cycles and remainder
    let (n4, d3) = divmod(d2, 365 * 4 + 1);

    // Number of remaining days
    let (n1, d4) = divmod(d3, 365);

    let mut year = 400 * n400 + 100 * n100 + 4 * n4 + n1;

    let day_ordinal;
    if n1 != 4 && n100 != 4 {
        day_ordinal = d4 + 1;
    } else {
        day_ordinal = 366;
    }

    if n100 == 4 || n1 == 4 {
        return (year, day_ordinal);
    }
    year += 1;
    (year, day_ordinal)
}

// unsafe_ordinal_to_date obtains a date from an ordinal (unspecified result if
// outside the valid range, as in the original).
fn unsafe_ordinal_to_date(ordinal: Ordinal) -> Date {
    let (year, _) = unsafe_ordinal_to_year(ordinal);

    let prior_days = ordinal
        - unsafe_date_to_ordinal(&Date {
            year,
            month: 1,
            day: 1,
        });
    let mut correction: i64 = 2;

    if ordinal
        < unsafe_date_to_ordinal(&Date {
            year,
            month: 3,
            day: 1,
        })
    {
        correction = 0;
    } else if is_leap_year(year) {
        correction = 1;
    }

    let month = floor_div(12 * (prior_days + correction) + 373, 367);
    let day = ordinal
        - unsafe_date_to_ordinal(&Date {
            year,
            month: month as i8,
            day: 1,
        })
        + 1;

    Date {
        year,
        month: month as i8,
        day: day as i8,
    }
}

// components_to_ordinal obtains an ordinal from a date, mirroring the
// validation of the original's ordinal conversion.
pub fn components_to_ordinal(year: i64, month: i64, day: i64) -> Option<Ordinal> {
    // validate(year, month, day)
    if year < MIN_DATE_YEAR || year > MAX_DATE_YEAR {
        return None; // Invalid_Year
    }
    if month < 1 || month > 12 {
        return None; // Invalid_Month
    }
    let mut days_this_month = MONTH_DAYS[month as usize] as i64;
    if month == 2 && is_leap_year(year) {
        days_this_month = 29;
    }
    if day < 1 || day > days_this_month {
        return None; // Invalid_Day
    }

    Some(unsafe_date_to_ordinal(&Date {
        year,
        month: month as i8,
        day: day as i8,
    }))
}

// day_of_week calculates the weekday from an ordinal.
pub fn day_of_week(ordinal: Ordinal) -> Weekday {
    // Weekday value = floored remainder: ordinal % 7 (rem_euclid matches a
    // floored remainder for the positive divisor 7).
    match ordinal.rem_euclid(7) {
        0 => Weekday::Sunday,
        1 => Weekday::Monday,
        2 => Weekday::Tuesday,
        3 => Weekday::Wednesday,
        4 => Weekday::Thursday,
        5 => Weekday::Friday,
        _ => Weekday::Saturday,
    }
}

// time_to_datetime converts time into datetime.
pub fn time_to_datetime(t: Time) -> Option<Date_Time> {
    // Start from the 1970-01-01 epoch and add the time's nanoseconds.
    let (mut seconds, nanos) = divmod(t._nsec, 1_000_000_000);

    // Add original seconds to rolled over seconds.
    seconds += 0;

    // Distribute seconds into number of days and remaining seconds.
    let mut days: i64;
    (days, seconds) = divmod(seconds, 24 * 3600);

    // Add original days
    days += components_to_ordinal(1970, 1, 1).unwrap();

    if days <= MIN_ORD || days >= MAX_ORD {
        return None; // .Invalid_Delta
    }

    let date = unsafe_ordinal_to_date(days);

    let (hour, rem) = divmod(seconds, 3600);
    let (minute, second) = divmod(rem, 60);

    if !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
        || !(0..=999_999_999).contains(&nanos)
    {
        return None; // .Invalid_Hour/Minute/Second/Nano
    }

    Some(Date_Time {
        date,
        time: Clock {
            hour: hour as i8,
            minute: minute as i8,
            second: second as i8,
            nano: nanos as i32,
        },
    })
}

// datetime_to_time converts datetime into time.
pub fn datetime_to_time(datetime: Date_Time) -> Option<Time> {
    // Diff against the 1970-01-01 epoch (the original's sub/delta pair):
    // ordinal and time-of-day differences.
    let ord_a = components_to_ordinal(
        datetime.date.year,
        datetime.date.month as i64,
        datetime.date.day as i64,
    )?;
    let ord_b = components_to_ordinal(1970, 1, 1).unwrap();

    // validate(a.time)
    if datetime.time.hour < 0
        || datetime.time.hour > 23
        || datetime.time.minute < 0
        || datetime.time.minute > 59
        || datetime.time.second < 0
        || datetime.time.second > 59
        || datetime.time.nano < 0
        || datetime.time.nano > 999_999_999
    {
        return None;
    }

    let seconds_a = datetime.time.hour as i64 * 3600
        + datetime.time.minute as i64 * 60
        + datetime.time.second as i64;
    let (seconds_b, nanos_b) = (0i64, 0i64);

    let days = ord_a - ord_b;
    let seconds = seconds_a - seconds_b;
    let nanos = datetime.time.nano as i64 - nanos_b;

    let seconds_total = days * 86_400 + seconds;

    // Can this moment be represented in i64 worth of nanoseconds?
    // min(Time): 1677-09-21 00:12:44.145224192 +0000 UTC
    // max(Time): 2262-04-11 23:47:16.854775807 +0000 UTC
    if seconds_total < -9223372036 || (seconds_total == -9223372036 && nanos < -854775808) {
        return None;
    }
    if seconds_total > 9223372036 || (seconds_total == 9223372036 && nanos > 854775807) {
        return None;
    }

    Some(Time {
        _nsec: seconds_total * 1_000_000_000 + nanos,
    })
}

// DayDuration is the duration of one day.
pub const Day_Duration: Duration = 24 * Hour;

// Days_Per_Week is the number of days in a week.
pub const Days_Per_Week: i64 = 7;

// Hour_12 describes 12-hour format.
pub struct Hour_12 {
    pub hour: i64,   // 12-hour format (1..12)
    pub is_pm: bool, // Is this hour PM - true, AM - false
}

// hour12_string returns the string representation of the 12-hour format.
// The returned string is allocated with allocator, so the caller must delete it.
pub fn hour12_string(hour12: Hour_12) -> String {
    let mut sb = String::with_capacity("12 PM".len());
    sb.push_str(&hour12.hour.to_string());
    sb.push_str(if hour12.is_pm { " PM" } else { " AM" });
    sb
}

// hour12_to_24_format returns the 24-hour format of the 12-format time.
// The 12-hour format is assumed to be valid.
pub fn hour12_to_24_format(hour12: Hour_12) -> i64 {
    // Handle special case.
    if hour12.hour == 12 {
        return if hour12.is_pm { 12 } else { 0 };
    }
    // General conversion.
    if hour12.is_pm {
        hour12.hour + 12
    } else {
        hour12.hour
    }
}

// make_hour12_from_24 returns the 12-hour format of the 24-format time.
// If the provided hour is out of range, it is clamped to be within
// 0...23 hours.
pub fn make_hour12_from_24(hour24: i64) -> Hour_12 {
    // Clamp the hour to be valid.
    let h = hour24.clamp(0, 23);

    // General conversion.
    let mut hour12 = Hour_12 {
        is_pm: h / 12 != 0,
        hour: 0,
    };
    let h = h % 12;

    // Handle special case.
    hour12.hour = if h == 0 { 12 } else { h };

    hour12
}

// is_weekend reports whether the provided week day is either Saturday or Sunday.
pub fn is_weekend(weekday: Weekday) -> bool {
    weekday == Weekday::Saturday || weekday == Weekday::Sunday
}

// get_time_midnight returns the same calendar date as the provided
// time but at the midnight time, i.e., the very start of the day
// described by the time point.
pub fn get_time_midnight(t: Time) -> Time {
    let mut dt = time_to_datetime(t).unwrap_or(Date_Time {
        date: Date {
            year: 0,
            month: 0,
            day: 0,
        },
        time: Clock {
            hour: 0,
            minute: 0,
            second: 0,
            nano: 0,
        },
    });
    dt.time.hour = 0;
    dt.time.minute = 0;
    dt.time.second = 0;
    dt.time.nano = 0;
    datetime_to_time(dt).unwrap_or(Time { _nsec: 0 })
}

// get_day_duration returns the duration of the day described by the provided time.
pub fn get_day_duration(t: Time) -> Duration {
    diff(get_time_midnight(t), t)
}

// duration_between_day_times wraps subtraction of two day-based durations and
// returns the positive duration from start to end within a 24-hour day
// (wraps around if negative).
pub fn duration_between_day_times(start: Duration, end: Duration) -> Duration {
    let diff = end - start;
    if diff < 0 {
        diff + Day_Duration
    } else {
        diff
    }
}

// hms_to_duration returns the duration of the provided 24-hour
// format HH:MM:SS time.
pub fn hms_to_duration(hour: i64, minute: i64, second: i64) -> Duration {
    (hour * 60 * 60 + minute * 60 + second) * Second
}

// sleep_until_hms sleeps until the specified day time.
// If the current time is already later the provided one,
// then sleep until the same time on the next day.
pub fn sleep_until_hms(hour: i64, minute: i64, second: i64) {
    let start = get_day_duration(now());
    let end = hms_to_duration(hour, minute, second);
    sleep(duration_between_day_times(start, end));
}

// days_in_month returns the number of days in the provided month.
// Leap years are considered.
pub fn days_in_month(month: Month, year: i64) -> i64 {
    if month == Month::February {
        return if is_leap_year(year) { 29 } else { 28 };
    }

    // With the special case of February eliminated, the pattern is
    //	31 30 31 30 31 30 31 31 30 31 30 31
    // Adding m&1 produces the basic alternation;
    // adding (m>>3)&1 inverts the alternation starting in August.
    //
    // Bitwise breakdown:
    //
    // (m + (m >> 3)) & 1  =>  1 0 1 0 1 0 1 1 0 1 0 1
    // (a + b) & 1 = (a + b) % 2 = a ^ b
    //
    // So, m>>3 = reverse flag
    // When bit3 is one, (a+b)&1 reverses the alternation,
    // otherwise it's straight bit.
    //
    // month   month (binary)      alternation
    //     0   0_00_0              <dont-care>
    //     1   0_00_1 + 0 = 000_1  1
    //     2   0_01_0 + 0 = 001_0  0
    //     3   0_01_1 + 0 = 001_1  1
    //     4   0_10_0 + 0 = 010_0  0
    //     5   0_10_1 + 0 = 010_1  1
    //     6   0_11_0 + 0 = 011_0  0
    //     7   0_11_1 + 0 = 011_1  1
    //      NOTE: Now it's reversed:
    //     8   1_00_0 + 1 = 100_1  1
    //     9   1_00_1 + 1 = 101_0  0
    //    10   1_01_0 + 1 = 101_1  1
    //    11   1_01_1 + 1 = 110_0  0
    //    12   1_10_0 + 1 = 110_1  1
    let m = month as i64;
    30 + ((m + (m >> 3)) & 1)
}

// days_before_month returns the number of days in the provided month.
// Leap years are considered.
pub fn days_before_month(month: Month, year: i64) -> i64 {
    let days = DAYS_BEFORE[month as i64 as usize - 1];
    if is_leap_year(year) && month >= Month::February {
        return days + 1; // add one day to February (28 -> 29)
    }
    days
}

// month_start_weekday returns the weekday (0 is Sunday) of the first day in this month.
// This function along with days_in_month is a must-have to build
// a month calendar.
pub fn month_start_weekday(month: Month, year: i64) -> i64 {
    let ord = components_to_ordinal(year, month as i64, 1).unwrap_or(0);
    day_of_week(ord) as i64
}

// print_standard_month_calendar prints the standard calendar
// starting with Sunday.
pub fn print_standard_month_calendar(month: Month, year: i64) -> String {
    let mut sb = String::with_capacity(256);

    let mut header1_len = Month_Names[month as i64 as usize - 1].len() as i64
        + 1
        + digit_count_uint64(abs_to_uint64(year));
    if year < 0 {
        header1_len += 1; // for minus sign
    }

    let header2 = "Su Mo Tu We Th Fr Sa";

    // Print space to center header 1.
    for _ in 0..(header2.len() as i64 - header1_len) / 2 {
        sb.push(' ');
    }

    // Print header 1.
    sb.push_str(Month_Names[month as i64 as usize - 1]);
    sb.push(' ');
    sb.push_str(&year.to_string());
    sb.push('\n');

    // Print header 2.
    sb.push_str(header2);
    sb.push('\n');

    // Compute calendar properties.
    let start_day = month_start_weekday(month, year);
    let days = days_in_month(month, year);

    // Print space to skip previous month's weekdays.
    for _ in 0..start_day * 3 {
        sb.push(' ');
    }

    // Print the calendar.
    let mut col = start_day;
    for day in 1..=days {
        let day_hi = day / 10 % 10;
        let day_lo = day % 10;
        sb.push(if day_hi == 0 {
            ' '
        } else {
            (day_hi as u8 + b'0') as char
        });
        sb.push((day_lo as u8 + b'0') as char);
        sb.push(' ');
        col += 1;
        if col % 7 == 0 {
            sb.push('\n');
        }
    }
    if col % 7 != 0 {
        sb.push('\n');
    }

    sb
}
