//! Calendrical conversions using a proleptic Gregorian calendar.
//! The formulas come from Edward M.

/// Type representing a monotonic day number corresponding to a date.
/// Ordinal 1 is midnight Monday, January 1, 1 A.D. (Gregorian). Every other ordinal counts days forwards, starting from that date.
pub type Ordinal = i64;

/// Minimum valid value for a date.
/// The value is chosen such that a `date -> ordinal -> date` conversion is always safe.
pub const MIN_DATE: Date = Date {
    year: -25_252_734_927_766_552,
    month: 1,
    day: 1,
};

/// Maximum valid value for a date.
/// The value is chosen such that a `date -> ordinal -> date` conversion is always safe.
pub const MAX_DATE: Date = Date {
    year: 25_252_734_927_766_552,
    month: 12,
    day: 31,
};

/// Minimum value for an ordinal.
pub const MIN_ORD: Ordinal = -9_223_372_036_854_775_234;

/// Maximum value for an ordinal.
pub const MAX_ORD: Ordinal = 9_223_372_036_854_774_869;

/// Possible errors returned by datetime functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// The year is outside the valid date range.
    Invalid_Year,
    /// The month is outside 1..=12.
    Invalid_Month,
    /// The day is outside the valid range for the month.
    Invalid_Day,
    /// The hour is outside 0..=23.
    Invalid_Hour,
    /// The minute is outside 0..=59.
    Invalid_Minute,
    /// The second is outside 0..=59.
    Invalid_Second,
    /// The nanosecond value is outside the accepted range.
    Invalid_Nano,
    /// The ordinal is outside `MIN_ORD..=MAX_ORD`.
    Invalid_Ordinal,
    /// A normalized delta's day count is out of range.
    Invalid_Delta,
}

/// A type representing a date.
/// The minimum and maximum values for a year can be found in [`MIN_DATE`] and [`MAX_DATE`]. The `month` field ranges from 1 to 12, and `day` ranges from 1 to however many days there are in the specified month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Date {
    /// Proleptic Gregorian year.
    pub year: i64,
    /// Month number, 1..=12.
    pub month: i8,
    /// Day of the month, 1..=31.
    pub day: i8,
}

/// A type representing a time within a single day with nanosecond precision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    /// Hour of the day, 0..=23.
    pub hour: i8,
    /// Minute of the hour, 0..=59.
    pub minute: i8,
    /// Second of the minute, 0..=59.
    pub second: i8,
    /// Nanosecond within the second.
    pub nano: i32,
}

/// A single timezone transition record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TZ_Record {
    /// Transition time in Unix seconds.
    pub time: i64,
    /// UTC offset in seconds east of UTC after the transition.
    pub utc_offset: i64,
    /// Timezone abbreviation, e.g. `"PST"`.
    pub shortname: String,
    /// Whether daylight saving time is in effect.
    pub dst: bool,
}

/// The kind of day specification in a POSIX TZ rule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TZ_Date_Kind {
    /// `Jn`: a day of the year, ignoring February 29.
    #[default]
    No_Leap,
    /// `n`: a zero-based day of the year, counting February 29.
    Leap,
    /// `Mm.w.d`: month, week and weekday.
    Month_Week_Day,
}

/// A POSIX TZ transition-date specification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TZ_Transition_Date {
    /// Which of the three date forms this rule uses.
    pub r#type: TZ_Date_Kind,
    /// Month number for `Mm.w.d`, 1..=12.
    pub month: u8,
    /// Week number for `Mm.w.d`, 1..=5.
    pub week: u8,
    /// Day of month (`Jn`), zero-based day (`n`) or weekday (`Mm.w.d`).
    pub day: u16,
    /// Transition time in seconds from local midnight.
    pub time: i64,
}

/// A POSIX TZ rule, optionally describing daylight saving time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TZ_RRule {
    /// Whether daylight saving time is used.
    pub has_dst: bool,
    /// Standard-time abbreviation.
    pub std_name: String,
    /// Standard-time UTC offset in seconds east of UTC.
    pub std_offset: i64,
    /// Standard-time transition date.
    pub std_date: TZ_Transition_Date,
    /// Daylight-saving abbreviation.
    pub dst_name: String,
    /// Daylight-saving UTC offset in seconds east of UTC.
    pub dst_offset: i64,
    /// Daylight-saving transition date.
    pub dst_date: TZ_Transition_Date,
}

/// A loaded timezone region: historical records plus a future POSIX rule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TZ_Region {
    /// Region name, e.g. `"America/Vancouver"`.
    pub name: String,
    /// Sorted transition records from the TZif data block.
    pub records: Vec<TZ_Record>,
    /// Shortnames for each local time type in the TZif block.
    pub shortnames: Vec<String>,
    /// POSIX rule used after the last explicit transition.
    pub rrule: TZ_RRule,
}

/// A type representing a datetime.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DateTime {
    /// Calendar year.
    pub year: i64,
    /// Calendar month, 1..=12.
    pub month: i8,
    /// Day of the month.
    pub day: i8,
    /// Hour of the day.
    pub hour: i8,
    /// Minute of the hour.
    pub minute: i8,
    /// Second of the minute.
    pub second: i8,
    /// Nanosecond within the second.
    pub nano: i32,
    /// Optional timezone region attached to this value.
    pub tz: Option<TZ_Region>,
}

/// A type representing a difference between two instances of datetime.
/// All fields are `i64` because a delta can also add a number of seconds or nanos to a moment; those are normalized into their respective ranges by [`normalize_delta`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    /// Whole days.
    pub days: i64,
    /// Whole seconds within the day.
    pub seconds: i64,
    /// Nanoseconds within the second.
    pub nanos: i64,
}

/// Type representing one of the months.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i8)]
pub enum Month {
    /// January (1).
    January = 1,
    /// February (2).
    February,
    /// March (3).
    March,
    /// April (4).
    April,
    /// May (5).
    May,
    /// June (6).
    June,
    /// July (7).
    July,
    /// August (8).
    August,
    /// September (9).
    September,
    /// October (10).
    October,
    /// November (11).
    November,
    /// December (12).
    December,
}

/// Type representing one of the weekdays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i8)]
pub enum Weekday {
    /// Sunday (0).
    Sunday = 0,
    /// Monday (1).
    Monday,
    /// Tuesday (2).
    Tuesday,
    /// Wednesday (3).
    Wednesday,
    /// Thursday (4).
    Thursday,
    /// Friday (5).
    Friday,
    /// Saturday (6).
    Saturday,
}

// Number of days per 1-based month, with a sentinel at index 0. February has 28 days here; leap years are handled explicitly.
const MONTH_DAYS: [i8; 13] = [-1, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

fn divmod(x: i64, y: i64) -> (i64, i64) {
    let mut a = x / y;
    let mut r = x % y;
    if (r > 0 && y < 0) || (r < 0 && y > 0) {
        a -= 1;
        r += y;
    }
    return (a, r);
}

fn floor_div(x: i64, y: i64) -> i64 {
    let mut res = x / y;
    let r = x % y;
    if (r > 0 && y < 0) || (r < 0 && y > 0) {
        res -= 1;
    }
    return res;
}

/// Check if a year is a leap year.
pub fn is_leap_year(year: i64) -> bool {
    return year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
}

/// Check for errors in date formation.
pub fn validate_date(date: Date) -> Error {
    return validate_year_month_day(date.year, date.month as i64, date.day as i64);
}

/// Check for errors in date formation given date components.
pub fn validate_year_month_day(year: i64, month: i64, day: i64) -> Error {
    if !(MIN_DATE.year..=MAX_DATE.year).contains(&year) {
        return Error::Invalid_Year;
    }
    if !(1..=12).contains(&month) {
        return Error::Invalid_Month;
    }

    let mut days_this_month = MONTH_DAYS[month as usize] as i64;
    if month == 2 && is_leap_year(year) {
        days_this_month = 29;
    }

    if day < 1 || day > days_this_month {
        return Error::Invalid_Day;
    }
    return Error::None;
}

/// Check for errors in an ordinal.
pub fn validate_ordinal(ordinal: Ordinal) -> Error {
    if !(MIN_ORD..=MAX_ORD).contains(&ordinal) {
        return Error::Invalid_Ordinal;
    }
    return Error::None;
}

/// Check for errors in time formation.
pub fn validate_time(time: Clock) -> Error {
    return validate_hour_minute_second(
        time.hour as i64,
        time.minute as i64,
        time.second as i64,
        time.nano as i64,
    );
}

/// Check for errors in a time formed by its components.
/// That behavior is preserved for parity.
pub fn validate_hour_minute_second(hour: i64, minute: i64, second: i64, nano: i64) -> Error {
    if !(0..=23).contains(&hour) {
        return Error::Invalid_Hour;
    }
    if !(0..=59).contains(&minute) {
        return Error::Invalid_Minute;
    }
    if !(0..=59).contains(&second) {
        return Error::Invalid_Second;
    }
    if !(0..=1_000_000_000).contains(&nano) {
        return Error::Invalid_Nano;
    }
    return Error::None;
}

/// Check for errors in datetime formation.
pub fn validate_datetime(datetime: &DateTime) -> Error {
    let err = validate_date(Date {
        year: datetime.year,
        month: datetime.month,
        day: datetime.day,
    });
    if err != Error::None {
        return err;
    }
    let err2 = validate_time(Clock {
        hour: datetime.hour,
        minute: datetime.minute,
        second: datetime.second,
        nano: datetime.nano,
    });
    if err2 != Error::None {
        return err2;
    }
    return Error::None;
}

/// Obtain an ordinal from a date.
pub fn date_to_ordinal(date: Date) -> Result<Ordinal, Error> {
    let err = validate_date(date);
    if err != Error::None {
        return Err(err);
    }
    return Ok(unsafe_date_to_ordinal(date));
}

/// Obtain an ordinal from date components.
pub fn components_to_ordinal(year: i64, month: i64, day: i64) -> Result<Ordinal, Error> {
    let err = validate_year_month_day(year, month, day);
    if err != Error::None {
        return Err(err);
    }
    return Ok(unsafe_date_to_ordinal(Date {
        year,
        month: month as i8,
        day: day as i8,
    }));
}

/// Obtain a date using an ordinal.
pub fn ordinal_to_date(ordinal: Ordinal) -> Result<Date, Error> {
    let err = validate_ordinal(ordinal);
    if err != Error::None {
        return Err(err);
    }
    return Ok(unsafe_ordinal_to_date(ordinal));
}

/// Obtain a date from date components.
pub fn components_to_date(year: i64, month: i64, day: i64) -> Result<Date, Error> {
    let err = validate_year_month_day(year, month, day);
    if err != Error::None {
        return Err(err);
    }
    return Ok(Date {
        year,
        month: month as i8,
        day: day as i8,
    });
}

/// Obtain a time from time components.
pub fn components_to_time(hour: i64, minute: i64, second: i64, nanos: i64) -> Result<Clock, Error> {
    let err = validate_hour_minute_second(hour, minute, second, nanos);
    if err != Error::None {
        return Err(err);
    }
    return Ok(Clock {
        hour: hour as i8,
        minute: minute as i8,
        second: second as i8,
        nano: nanos as i32,
    });
}

/// Obtain a datetime from components.
pub fn components_to_datetime(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nanos: i64,
) -> Result<DateTime, Error> {
    let err = validate_year_month_day(year, month, day);
    if err != Error::None {
        return Err(err);
    }
    let err2 = validate_hour_minute_second(hour, minute, second, nanos);
    if err2 != Error::None {
        return Err(err2);
    }
    return Ok(DateTime {
        year,
        month: month as i8,
        day: day as i8,
        hour: hour as i8,
        minute: minute as i8,
        second: second as i8,
        nano: nanos as i32,
        tz: None,
    });
}

/// Obtain a datetime from an ordinal.
/// The resulting time is always `00:00:00.000`.
pub fn ordinal_to_datetime(ordinal: Ordinal) -> Result<DateTime, Error> {
    let date = match ordinal_to_date(ordinal) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(DateTime {
        year: date.year,
        month: date.month,
        day: date.day,
        hour: 0,
        minute: 0,
        second: 0,
        nano: 0,
        tz: None,
    });
}

/// Calculate the weekday from an ordinal.
pub fn day_of_week(ordinal: Ordinal) -> Weekday {
    return match ordinal.rem_euclid(7) {
        0 => Weekday::Sunday,
        1 => Weekday::Monday,
        2 => Weekday::Tuesday,
        3 => Weekday::Wednesday,
        4 => Weekday::Thursday,
        5 => Weekday::Friday,
        _ => Weekday::Saturday,
    };
}

fn datetime_date(datetime: &DateTime) -> Date {
    return Date {
        year: datetime.year,
        month: datetime.month,
        day: datetime.day,
    };
}

fn datetime_clock(datetime: &DateTime) -> Clock {
    return Clock {
        hour: datetime.hour,
        minute: datetime.minute,
        second: datetime.second,
        nano: datetime.nano,
    };
}

/// Calculate the difference between two dates (`a - b`) in days.
pub fn subtract_dates(a: Date, b: Date) -> Result<Delta, Error> {
    let ord_a = match date_to_ordinal(a) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let ord_b = match date_to_ordinal(b) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(Delta {
        days: ord_a - ord_b,
        seconds: 0,
        nanos: 0,
    });
}

/// Calculate the difference between two datetimes (`a - b`).
pub fn subtract_datetimes(a: &DateTime, b: &DateTime) -> Result<Delta, Error> {
    let ord_a = match date_to_ordinal(datetime_date(a)) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let ord_b = match date_to_ordinal(datetime_date(b)) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    let err_a = validate_time(datetime_clock(a));
    if err_a != Error::None {
        return Err(err_a);
    }
    let err_b = validate_time(datetime_clock(b));
    if err_b != Error::None {
        return Err(err_b);
    }

    let seconds_a = a.hour as i64 * 3600 + a.minute as i64 * 60 + a.second as i64;
    let seconds_b = b.hour as i64 * 3600 + b.minute as i64 * 60 + b.second as i64;

    return Ok(Delta {
        days: ord_a - ord_b,
        seconds: seconds_a - seconds_b,
        nanos: a.nano as i64 - b.nano as i64,
    });
}

/// Calculate a difference between two deltas.
pub fn subtract_deltas(a: Delta, b: Delta) -> Result<Delta, Error> {
    let delta = Delta {
        days: a.days - b.days,
        seconds: a.seconds - b.seconds,
        nanos: a.nanos - b.nanos,
    };
    return normalize_delta(delta);
}

/// Add a certain amount of days to a date.
pub fn add_days_to_date(a: Date, days: i64) -> Result<Date, Error> {
    let ord = match date_to_ordinal(a) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return ordinal_to_date(ord + days);
}

/// Add the days part of a delta to a date.
pub fn add_delta_to_date(a: Date, delta: Delta) -> Result<Date, Error> {
    let ord = match date_to_ordinal(a) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return ordinal_to_date(ord + delta.days);
}

/// Add a delta to a datetime.
pub fn add_delta_to_datetime(a: &DateTime, delta: Delta) -> Result<DateTime, Error> {
    let days = match date_to_ordinal(datetime_date(a)) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    let a_seconds = a.hour as i64 * 3600 + a.minute as i64 * 60 + a.second as i64;
    let a_delta = Delta {
        days,
        seconds: a_seconds,
        nanos: a.nano as i64,
    };

    let sum_delta = Delta {
        days: a_delta.days + delta.days,
        seconds: a_delta.seconds + delta.seconds,
        nanos: a_delta.nanos + delta.nanos,
    };
    let normalized = match normalize_delta(sum_delta) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    let date = match ordinal_to_date(normalized.days) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    let hour_rem = divmod(normalized.seconds, 3600);
    let hour = hour_rem.0;
    let minute_second = divmod(hour_rem.1, 60);
    let minute = minute_second.0;
    let second = minute_second.1;

    let clock = match components_to_time(hour, minute, second, normalized.nanos) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    return Ok(DateTime {
        year: date.year,
        month: date.month,
        day: date.day,
        hour: clock.hour,
        minute: clock.minute,
        second: clock.second,
        nano: clock.nano,
        tz: None,
    });
}

/// Obtain the day number in a year, starting from 1.
pub fn day_number(date: Date) -> Result<i64, Error> {
    let err = validate_date(date);
    if err != Error::None {
        return Err(err);
    }
    let ord = unsafe_date_to_ordinal(date);
    let result = unsafe_ordinal_to_year(ord);
    return Ok(result.1);
}

/// Obtain the number of days between the date and December 31 of the same year.
pub fn days_remaining(date: Date) -> Result<i64, Error> {
    let err = validate_date(date);
    if err != Error::None {
        return Err(err);
    }
    let delta = match subtract_dates(
        date,
        Date {
            year: date.year,
            month: 12,
            day: 31,
        },
    ) {
        Ok(value) => value,
        Err(err2) => return Err(err2),
    };
    return Ok(delta.days);
}

/// Obtain the last day of a given month on a given year.
pub fn last_day_of_month(year: i64, month: i8) -> Result<i8, Error> {
    let err = validate_year_month_day(year, month as i64, 1);
    if err != Error::None {
        return Err(err);
    }
    let mut day = MONTH_DAYS[month as usize];
    if month == 2 && is_leap_year(year) {
        day += 1;
    }
    return Ok(day);
}

/// Obtain the January 1st date of a given year.
pub fn new_year(year: i64) -> Result<Date, Error> {
    let err = validate_year_month_day(year, 1, 1);
    if err != Error::None {
        return Err(err);
    }
    return Ok(Date {
        year,
        month: 1,
        day: 1,
    });
}

/// Obtain the December 31st date of a given year.
pub fn year_end(year: i64) -> Result<Date, Error> {
    let err = validate_year_month_day(year, 12, 31);
    if err != Error::None {
        return Err(err);
    }
    return Ok(Date {
        year,
        month: 12,
        day: 31,
    });
}

/// Obtain every day of a given year as a slice of dates.
pub fn year_range(year: i64) -> Vec<Date> {
    let leap = is_leap_year(year);
    let days = if leap { 366 } else { 365 };
    let mut range = Vec::with_capacity(days);

    let mut month_days = MONTH_DAYS;
    if leap {
        month_days[2] = 29;
    }

    let mut month: usize = 1;
    while month <= 12 {
        let mut day: i8 = 1;
        while day <= month_days[month] {
            match components_to_date(year, month as i64, day as i64) {
                Ok(date) => range.push(date),
                Err(_) => range.push(Date::default()),
            }
            day += 1;
        }
        month += 1;
    }
    return range;
}

/// Normalize a delta so seconds is in `0..86400` and nanos is in `0..1_000_000_000`.
pub fn normalize_delta(delta: Delta) -> Result<Delta, Error> {
    let nanos_secs = divmod(delta.nanos, 1_000_000_000);
    let mut seconds = nanos_secs.0 + delta.seconds;
    let nanos = nanos_secs.1;
    let secs_days = divmod(seconds, 24 * 3600);
    seconds = secs_days.1;
    let days = secs_days.0 + delta.days;

    if days <= MIN_ORD || days >= MAX_ORD {
        return Err(Error::Invalid_Delta);
    }
    return Ok(Delta {
        days,
        seconds,
        nanos,
    });
}

/// Obtain an ordinal from a date without validating the date.
pub fn unsafe_date_to_ordinal(date: Date) -> Ordinal {
    let year_minus_one = date.year - 1;
    let mut ordinal: i64 = 0;

    // Add non-leap days.
    ordinal = ordinal.wrapping_add(365i64.wrapping_mul(year_minus_one));

    // Add leap days.
    ordinal = ordinal.wrapping_add(floor_div(year_minus_one, 4));
    ordinal = ordinal.wrapping_sub(floor_div(year_minus_one, 100));
    ordinal = ordinal.wrapping_add(floor_div(year_minus_one, 400));
    ordinal = ordinal.wrapping_add(floor_div(367 * date.month as i64 - 362, 12));

    // Apply correction.
    if date.month as i64 <= 2 {
        ordinal = ordinal.wrapping_add(0);
    } else if is_leap_year(date.year) {
        ordinal = ordinal.wrapping_sub(1);
    } else {
        ordinal = ordinal.wrapping_sub(2);
    }

    // Add days.
    ordinal = ordinal.wrapping_add(date.day as i64);
    return ordinal;
}

/// Obtain a year and day of the year from an ordinal without validation.
pub fn unsafe_ordinal_to_year(ordinal: Ordinal) -> (i64, i64) {
    // Correct for leap year cycle starting at day 1.
    let d0 = ordinal - 1;

    // Number of 400-year cycles and remainder.
    let r400 = divmod(d0, 365 * 400 + 100 - 3);
    let n400 = r400.0;
    let d1 = r400.1;

    // Number of 100-year cycles and remainder.
    let r100 = divmod(d1, 365 * 100 + 25 - 1);
    let n100 = r100.0;
    let d2 = r100.1;

    // Number of 4-year cycles and remainder.
    let r4 = divmod(d2, 365 * 4 + 1);
    let n4 = r4.0;
    let d3 = r4.1;

    // Number of remaining days.
    let r1 = divmod(d3, 365);
    let n1 = r1.0;
    let d4 = r1.1;

    let year = 400 * n400 + 100 * n100 + 4 * n4 + n1;

    let day_ordinal = if n1 != 4 && n100 != 4 { d4 + 1 } else { 366 };

    if n100 == 4 || n1 == 4 {
        return (year, day_ordinal);
    }
    return (year + 1, day_ordinal);
}

/// Obtain a date from an ordinal without validating the ordinal.
pub fn unsafe_ordinal_to_date(ordinal: Ordinal) -> Date {
    let year_result = unsafe_ordinal_to_year(ordinal);
    let year = year_result.0;

    let prior_days = ordinal
        - unsafe_date_to_ordinal(Date {
            year,
            month: 1,
            day: 1,
        });
    let mut correction: i64 = 2;

    if ordinal
        < unsafe_date_to_ordinal(Date {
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
        - unsafe_date_to_ordinal(Date {
            year,
            month: month as i8,
            day: 1,
        })
        + 1;

    return Date {
        year,
        month: month as i8,
        day: day as i8,
    };
}
