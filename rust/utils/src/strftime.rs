// strftime()-related routines.
//
// Port of `utils/strftime.odin`. Port adaptations:
// - `time.Time` comes from the local core:time stand-in (`crate::time`), and
//   `Maybe(time.Time)` maps onto `Option<Time>`.
// - The `Buffer` over a nil-able `^[dynamic]byte` becomes a `Buffer` holding
//   `Option<Vec<u8>>`: `None` is the counting-only mode used to measure the
//   formatted size before allocating it.
// - Timezone offsets keep the documented end-of-string handling of the
//   `%z/%:z/%::z/%:::z` conversions exactly (see the `b':'` case).

use crate::time;

// Month_Names are the full names of the months (January, February, ...).
pub const Month_Names: [&str; 13] = [
    "",
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

// Weekday_Names are the full names of the weekdays (Sunday, Monday, ...).
pub const Weekday_Names: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

// Timezone describes a fixed time zone used by strftime.
//
// Odin time points are epoch-based and zone-agnostic, so the zone abbreviation
// and offset have to be supplied explicitly. A zero value denotes UTC.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timezone {
    pub name: String, // alphabetic abbreviation (e.g., "EDT") emitted by %Z
    pub offset: i32,  // offset east of UTC in seconds (e.g., -4 * 60 * 60 for EDT)
}

// strftime returns the formatted date by calling strftime_append.
pub fn strftime(
    format: &str,
    tm: Option<time::Time>,
    tz: Timezone,
    initial_cap: Option<usize>,
) -> String {
    let n = match initial_cap {
        Some(c) => c,
        None => {
            // n = strftime_append(nil, format, tm, tz)
            let mut b = Buffer::new_counting();
            strftime_append(&mut b, format, tm, &tz);
            b.len
        }
    };

    let mut dest = Buffer::with_capacity(n); // make([dynamic]byte, 0, n, allocator)
    strftime_append(&mut dest, format, tm, &tz);
    dest.into_string()
}

// strftime_append appends dest with the formatted date.
// If the date is not specified, now is used instead.
// it returns the number of bytes of the formatted string.
// If dest pointer is nil, it will not be appended and the function
// can be used to get the exact number of bytes to allocate
// before calling it again.
//
// strftime is the famous strftime() function that provides a very
// powerful, concise and intuitive way of formatting dates.
// It appends the formatted date t to the buffer b according to the
// format string.
//
// Most format specifiers of GNU date are implemented. It aims to be greatly
// compatible with the GNU strftime, although not completely and not all
// features are supported, because it's not a one-to-one port.
//
// See https://man7.org/linux/man-pages/man1/date.1.html for more information.
pub fn strftime_append(
    dest: &mut Buffer,
    format: &str,
    tm: Option<time::Time>,
    tz: &Timezone,
) -> usize {
    // NOTE: Our primary goal is to make this function very fast,
    // so we sacrifice readability a lot.

    let t = match tm {
        // Unwrap the provided time or fallback to the current time.
        Some(val) => val,
        None => time::now(),
    };

    // Convert the time to its components once.
    let dt = time::time_to_datetime(t).unwrap_or(Date_Time_Zero);
    let year = dt.date.year as i64;
    let month = dt.date.month as i64;
    let day = dt.date.day as i64;
    let hour = dt.time.hour as i64;
    let minute = dt.time.minute as i64;
    let second = dt.time.second as i64;
    let ord = time::components_to_ordinal(year, month, day).unwrap_or(0);
    let weekday = time::day_of_week(ord) as i64;
    let millisecond = dt.time.nano as i64 / 1000_000;
    let _ = millisecond; // kept for doc-parity with the ported reference implementation
    let yday = year_day_components(year, month, day);

    // f is the remaining format string.
    let mut f: &str = format;
    let dest_buf = dest; // dest_buf := Buffer{buf = dest}

    while !f.is_empty() {
        // Jump to the first possible f specifier
        // ignoring all the rest bytes for analysis,
        // as well as appending them all at once.
        // IndexByte may utilize SIMD instructions
        // so it's more efficient.
        let i = match f.find('%') {
            None => -1i64,
            Some(i) => i as i64,
        };
        if i < 0 || i == f.len() as i64 - 1 {
            // No f specifier found or the percent is at the end of the string.
            // Write the rest of the f string and break.
            buffer_append_string(dest_buf, f);
            break;
        }

        // Write the bytes before the f specifier.
        buffer_append_string(dest_buf, &f[..i as usize]);

        // Skip everything up to percent (inclusive).
        f = &f[i as usize + 1..];

        // Dispatch the padding specifier.
        let read_pad_byte = f.as_bytes()[0];
        let mut pad_byte = read_pad_byte;
        let custom_pad = pad_byte == b'0' || pad_byte == b'-' || pad_byte == b'_';
        if custom_pad {
            if f.len() == 1 {
                // if nothing after padding
                buffer_append_bytes(dest_buf, b"%"); // append as-is
                buffer_append_bytes(dest_buf, &[read_pad_byte]); // append as-is
                break;
            }
            f = &f[1..]; // skip padding character
        } else {
            pad_byte = b'0'; // default padding
        }

        // Dispatch the f specifier.
        match f.as_bytes()[0] {
            b'F' => {
                // full date; like %+4Y-%m-%d
                let m1 = (month / 10) as u8 + b'0';
                let m2 = (month % 10) as u8 + b'0';
                let d1 = (day / 10) as u8 + b'0';
                let d2 = (day % 10) as u8 + b'0';
                strftime_append_pad_int4(dest_buf, year, b'0');
                buffer_append_bytes(dest_buf, &[b'-', m1, m2, b'-', d1, d2]);
            }
            b'D' | b'x' => {
                // date; same as %m/%d/%y
                // %x is locale's date representation (e.g., 12/31/99)
                // but we make it the same as %D.
                let y1 = (year / 10 % 10) as u8 + b'0';
                let y2 = (year % 10) as u8 + b'0';
                let m1 = (month / 10) as u8 + b'0';
                let m2 = (month % 10) as u8 + b'0';
                let d1 = (day / 10) as u8 + b'0';
                let d2 = (day % 10) as u8 + b'0';
                buffer_append_bytes(dest_buf, &[m1, m2, b'/', d1, d2, b'/', y1, y2]);
            }
            b'T' | b'X' => {
                // time; same as %H:%M:%S
                // %X is locale's time representation (e.g., 23:13:48)
                // but we make it the same as %T.
                let h1 = (hour / 10) as u8 + b'0';
                let h2 = (hour % 10) as u8 + b'0';
                let m1 = (minute / 10) as u8 + b'0';
                let m2 = (minute % 10) as u8 + b'0';
                let s1 = (second / 10) as u8 + b'0';
                let s2 = (second % 10) as u8 + b'0';
                buffer_append_bytes(dest_buf, &[h1, h2, b':', m1, m2, b':', s1, s2]);
            }
            b'R' => {
                // 24-hour hour and minute; same as %H:%M
                let h1 = (hour / 10) as u8 + b'0';
                let h2 = (hour % 10) as u8 + b'0';
                let m1 = (minute / 10) as u8 + b'0';
                let m2 = (minute % 10) as u8 + b'0';
                buffer_append_bytes(dest_buf, &[h1, h2, b':', m1, m2]);
            }
            b'r' => {
                // locale's 12-hour clock time (e.g., 11:11:04 PM)
                let mut h = hour;
                let mut p = b'a' as u8;
                if h >= 12 {
                    p = b'p';
                    h -= 12;
                }
                if h == 0 {
                    h = 12;
                }
                let h1 = (h / 10) as u8 + b'0';
                let h2 = (h % 10) as u8 + b'0';
                let m1 = (minute / 10) as u8 + b'0';
                let m2 = (minute % 10) as u8 + b'0';
                let s1 = (second / 10) as u8 + b'0';
                let s2 = (second % 10) as u8 + b'0';
                buffer_append_bytes(
                    dest_buf,
                    &[h1, h2, b':', m1, m2, b':', s1, s2, b' ', p, b'm'],
                );
            }
            b'c' => {
                // locale's date and time (e.g., Thu Mar  3 23:05:25 2005)
                buffer_append_string(dest_buf, &Weekday_Names[weekday as usize][..3]);
                buffer_append_bytes(dest_buf, b" ");
                buffer_append_string(dest_buf, &Month_Names[month as usize][..3]);
                buffer_append_bytes(dest_buf, b" ");
                let d2 = (day % 10) as u8 + b'0';
                if day >= 10 {
                    let d1 = (day / 10) as u8 + b'0';
                    buffer_append_bytes(dest_buf, &[d1, d2, b' ']);
                } else {
                    buffer_append_bytes(dest_buf, &[b' ', d2, b' ']);
                }
                let h1 = (hour / 10) as u8 + b'0';
                let h2 = (hour % 10) as u8 + b'0';
                let m1 = (minute / 10) as u8 + b'0';
                let m2 = (minute % 10) as u8 + b'0';
                let s1 = (second / 10) as u8 + b'0';
                let s2 = (second % 10) as u8 + b'0';
                buffer_append_bytes(dest_buf, &[h1, h2, b':', m1, m2, b':', s1, s2, b' ']);
                strftime_append_pad_int4(dest_buf, year, b'0');
            }
            b'k' => {
                // hour, space padded (0..23); same as %_H
                let h2 = (hour % 10) as u8 + b'0';
                if hour >= 10 {
                    let h1 = (hour / 10) as u8 + b'0';
                    buffer_append_bytes(dest_buf, &[h1, h2]);
                } else {
                    buffer_append_bytes(dest_buf, &[b' ', h2]);
                }
            }
            b'l' => {
                // hour, space padded (1..12); same as %_I
                let mut h = hour;
                if h >= 12 {
                    h -= 12;
                }
                if h == 0 {
                    h = 12;
                }
                let h2 = (h % 10) as u8 + b'0';
                if h >= 10 {
                    let h1 = (h / 10) as u8 + b'0';
                    buffer_append_bytes(dest_buf, &[h1, h2]);
                } else {
                    buffer_append_bytes(dest_buf, &[b' ', h2]);
                }
            }
            b'e' => {
                // day of month, space padded; same as %_d
                let d2 = (day % 10) as u8 + b'0';
                if day >= 10 {
                    let d1 = (day / 10) as u8 + b'0';
                    buffer_append_bytes(dest_buf, &[d1, d2]);
                } else {
                    buffer_append_bytes(dest_buf, &[b' ', d2]);
                }
            }
            b'H' => {
                // hour (00..23)
                strftime_append_pad_int2(dest_buf, hour, pad_byte);
            }
            b'M' => {
                // minute (00..59)
                strftime_append_pad_int2(dest_buf, minute, pad_byte);
            }
            b'S' => {
                // second (00..60)
                strftime_append_pad_int2(dest_buf, second, pad_byte);
            }
            b'Y' => {
                // year
                strftime_append_pad_int4(dest_buf, year, pad_byte);
            }
            b'G' => {
                // year of ISO week number (see %V); normally useful only with %V
                strftime_append_pad_int4(dest_buf, year, pad_byte);
            }
            b'y' => {
                // last two digits of year (00..99)
                strftime_append_pad_int2(dest_buf, year % 100, pad_byte);
            }
            b'g' => {
                // last two digits of year of ISO week number (see %G)
                strftime_append_pad_int2(dest_buf, (year % 100 + 100) % 100, pad_byte);
            }
            b'C' => {
                // century; like %Y, except omit last two digits (e.g., 20)
                strftime_append_pad_int2(dest_buf, year / 100, pad_byte);
            }
            b'q' => {
                // quarter of year (1..4)
                buffer_append_bytes(dest_buf, &[((month - 1) / 3 + 1) as u8 + b'0']);
            }
            b'd' => {
                // day of month (e.g., 01)
                strftime_append_pad_int2(dest_buf, day, pad_byte);
            }
            b'j' => {
                // day of year (001..366)
                strftime_append_pad_int3(dest_buf, yday, pad_byte);
            }
            b'm' => {
                // month (01..12)
                strftime_append_pad_int2(dest_buf, month, pad_byte);
            }
            b'w' => {
                // day of week (0..6); 0 is Sunday
                buffer_append_bytes(dest_buf, &[weekday as u8 + b'0']);
            }
            b'V' => {
                // ISO week number, with Monday as first day of week (01..53)
                let (_, week) = iso_week_components(year, month, day);
                strftime_append_pad_int2(dest_buf, week, pad_byte);
            }
            b'U' => {
                // week number of year, with Sunday as first day of week (00..53)
                let jan1_ord = time::components_to_ordinal(year, 1, 1).unwrap_or(0);
                let jan1 = time::day_of_week(jan1_ord) as i64;
                let first_sun_off = (7 - jan1) % 7;
                let week = (yday - 1 - first_sun_off + 7) / 7;
                strftime_append_pad_int2(dest_buf, week, pad_byte);
            }
            b'W' => {
                // week number of year, with Monday as first day of week (00..53)
                let jan1_ord = time::components_to_ordinal(year, 1, 1).unwrap_or(0);
                let jan1 = time::day_of_week(jan1_ord) as i64;
                let first_mon_off = (7 - ((jan1 + 6) % 7)) % 7;
                let week = (yday - 1 - first_mon_off + 7) / 7;
                strftime_append_pad_int2(dest_buf, week, pad_byte);
            }
            b'I' => {
                // hour (01..12)
                let mut h = hour;
                if h >= 12 {
                    h -= 12;
                }
                if h == 0 {
                    h = 12;
                }
                strftime_append_pad_int2(dest_buf, h, pad_byte);
            }
            b'P' => {
                // like %p, but lower case
                if hour >= 12 {
                    buffer_append_bytes(dest_buf, b"pm");
                } else {
                    buffer_append_bytes(dest_buf, b"am");
                }
            }
            b'p' => {
                // locale's equivalent of either AM or PM; blank if not known
                if hour >= 12 {
                    buffer_append_bytes(dest_buf, b"PM");
                } else {
                    buffer_append_bytes(dest_buf, b"AM");
                }
            }
            b's' => {
                // seconds since the Epoch (1970-01-01 00:00 UTC)
                let s = time::time_to_unix(t).to_string();
                buffer_append_string(dest_buf, &s);
            }
            b'N' => {
                // nanoseconds (000000000..999999999)
                let s = (dt.time.nano as i64).to_string();
                buffer_append_string(dest_buf, &s);
            }
            b'.' => {
                // milliseconds (000..999)
                strftime_append_pad_int3(dest_buf, dt.time.nano as i64 / 1_000_000, pad_byte);
            }
            b'u' => {
                // day of week (1..7); 1 is Monday
                let mut wday = weekday;
                if wday == 0 {
                    wday = 7;
                }
                buffer_append_bytes(dest_buf, &[wday as u8 + b'0']);
            }
            b'A' => {
                // locale's full weekday name (e.g., Sunday)
                buffer_append_string(dest_buf, Weekday_Names[weekday as usize]);
            }
            b'a' => {
                // locale's abbreviated weekday name (e.g., Sun)
                buffer_append_string(dest_buf, &Weekday_Names[weekday as usize][..3]);
            }
            b'B' => {
                // locale's full month name (e.g., January)
                buffer_append_string(dest_buf, Month_Names[month as usize]);
            }
            b'b' | b'h' => {
                // locale's abbreviated month name (e.g., Jan)
                buffer_append_string(dest_buf, &Month_Names[month as usize][..3]);
            }
            b't' => {
                // a tab
                buffer_append_bytes(dest_buf, b"\t");
            }
            b'n' => {
                // a newline
                buffer_append_bytes(dest_buf, b"\n");
            }
            b'Z' => {
                // alphabetic time zone abbreviation (e.g., EDT)
                if tz.name != "" {
                    buffer_append_string(dest_buf, &tz.name);
                } else if tz.offset == 0 {
                    buffer_append_bytes(dest_buf, b"UTC");
                } else {
                    // No abbreviation given, so derive a numeric UTC label (e.g., UTC+03:00).
                    buffer_append_bytes(dest_buf, b"UTC");
                    strftime_append_tz_hm(dest_buf, tz.offset);
                }
            }
            b'z' => {
                // +hhmm numeric time zone (e.g., -0400)
                strftime_append_tz_hhmm(dest_buf, tz.offset);
            }
            b':' => {
                let n = f.len();
                if n >= 4 {
                    if f.as_bytes()[1] == b':' && f.as_bytes()[2] == b':' && f.as_bytes()[3] == b'z'
                    {
                        // %:::z - numeric time zone with : to necessary precision (e.g., -04, +05:30)
                        strftime_append_tz_colonized(dest_buf, tz.offset);
                        f = &f[4..]; // consume :::z
                        continue; // skip consuming any byte because we've already done it
                    }
                } else if n >= 3 {
                    if f.as_bytes()[1] == b':' && f.as_bytes()[2] == b'z' {
                        // %::z - +hh:mm:ss numeric time zone (e.g., -04:00:00)
                        strftime_append_tz_hms(dest_buf, tz.offset);
                        f = &f[3..]; // consume ::z
                        continue; // skip consuming any byte because we've already done it
                    }
                } else if n >= 2 {
                    if f.as_bytes()[1] == b'z' {
                        // %:z - +hh:mm numeric time zone (e.g., -04:00)
                        strftime_append_tz_hm(dest_buf, tz.offset);
                        f = &f[2..]; // consume :z
                        continue; // skip consuming any byte because we've already done it
                    }
                }
                buffer_append_bytes(dest_buf, b"%:");
            }
            b'%' => {
                // a literal %
                buffer_append_bytes(dest_buf, b"%");
            }
            _ => {
                // append as-is any other byte
                if custom_pad {
                    buffer_append_bytes(dest_buf, &[b'%', read_pad_byte, f.as_bytes()[0]]);
                } else {
                    buffer_append_bytes(dest_buf, &[b'%', f.as_bytes()[0]]);
                }
            }
        }

        f = &f[1..]; // skip the f specifier
    }

    dest_buf.len
}

// year_day_components returns the day of the year for the provided date
// (1..366). Leap years are considered.
fn year_day_components(year: i64, month: i64, day: i64) -> i64 {
    time::days_before_month(days_month_from_int(month), year) + day
}

// Month from its 1-based number (0 or any out-of-range value indexes out of
// bounds exactly like the Odin `datetime.Month(month)` conversion + table
// lookup would).
fn days_month_from_int(month: i64) -> time::Month {
    match month {
        1 => time::Month::January,
        2 => time::Month::February,
        3 => time::Month::March,
        4 => time::Month::April,
        5 => time::Month::May,
        6 => time::Month::June,
        7 => time::Month::July,
        8 => time::Month::August,
        9 => time::Month::September,
        10 => time::Month::October,
        11 => time::Month::November,
        _ => {
            let _ = month - 1; // same out-of-bounds abort as the Odin table lookup
            panic!("DateTime.Month: enumeration field value of out of range")
        }
    }
}

// iso_week_components returns the ISO 8601 year and week number (1..53)
// of the provided date.
fn iso_week_components(year: i64, month: i64, day: i64) -> (i64, i64) {
    // According to the rule that the first calendar week of a year is
    // the week that contains the first Thursday of the year.
    // We use January 4 as the reference point: Jan 4 is always in week 1.
    let ord = time::components_to_ordinal(year, month, day).unwrap_or(0);
    let weekday_mon = (time::day_of_week(ord) as i64 + 6) % 7 + 1; // Monday = 1
    let ord2 = year_day_components(year, month, day);

    let week = (ord2 - weekday_mon + 10) / 7;
    if week < 1 {
        return (year - 1, weeks_in_iso_year(year - 1));
    }
    if week > weeks_in_iso_year(year) {
        return (year + 1, 1);
    }
    (year, week)
}

// weeks_in_iso_year returns the number of ISO weeks in the provided year
// (52 or 53). A year has 53 weeks if Jan 1 is a Thursday, or if it is a
// leap year and Jan 1 is a Wednesday.
fn weeks_in_iso_year(year: i64) -> i64 {
    let jan1_ord = time::components_to_ordinal(year, 1, 1).unwrap_or(0);
    let jan1_mon = (time::day_of_week(jan1_ord) as i64 + 6) % 7 + 1; // Monday = 1
    if jan1_mon == 4 || (time::is_leap_year(year) && jan1_mon == 3) {
        return 53;
    }
    52
}

fn strftime_append_pad_int2(b: &mut Buffer, x: i64, pad_byte: u8) {
    let x2 = (x % 10) as u8 + b'0';
    match pad_byte {
        b'0' => {
            let x1 = (x / 10) as u8 + b'0';
            buffer_append_bytes(b, &[x1, x2]);
        }
        b'-' => {
            if x >= 10 {
                let x1 = (x / 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2]);
            } else {
                buffer_append_bytes(b, &[x2]);
            }
        }
        b'_' => {
            if x >= 10 {
                let x1 = (x / 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2]);
            } else {
                buffer_append_bytes(b, &[b' ', x2]);
            }
        }
        _ => {}
    }
}

fn strftime_append_pad_int3(b: &mut Buffer, x: i64, pad_byte: u8) {
    let x3 = (x % 10) as u8 + b'0';
    match pad_byte {
        b'0' => {
            let x1 = (x / 100 % 10) as u8 + b'0';
            let x2 = (x / 10 % 10) as u8 + b'0';
            buffer_append_bytes(b, &[x1, x2, x3]);
        }
        b'-' => {
            if x >= 100 {
                let x1 = (x / 100 % 10) as u8 + b'0';
                let x2 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2, x3]);
            } else if x >= 10 {
                let x2 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x2, x3]);
            } else {
                buffer_append_bytes(b, &[x3]);
            }
        }
        b'_' => {
            if x >= 100 {
                let x1 = (x / 100 % 10) as u8 + b'0';
                let x2 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2, x3]);
            } else if x >= 10 {
                let x2 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[b' ', x2, x3]);
            } else {
                buffer_append_bytes(b, &[b' ', b' ', x3]);
            }
        }
        _ => {}
    }
}

fn strftime_append_pad_int4(b: &mut Buffer, x: i64, pad_byte: u8) {
    if x >= 10000 {
        let s = x.to_string();
        buffer_append_string(b, &s);
        return;
    }
    let x4 = (x % 10) as u8 + b'0';
    match pad_byte {
        b'0' => {
            let x1 = (x / 1000) as u8 + b'0';
            let x2 = (x / 100 % 10) as u8 + b'0';
            let x3 = (x / 10 % 10) as u8 + b'0';
            buffer_append_bytes(b, &[x1, x2, x3, x4]);
        }
        b'-' => {
            if x >= 1000 {
                let x1 = (x / 1000) as u8 + b'0';
                let x2 = (x / 100 % 10) as u8 + b'0';
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2, x3, x4]);
            } else if x >= 100 {
                let x2 = (x / 100 % 10) as u8 + b'0';
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x2, x3, x4]);
            } else if x >= 10 {
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x3, x4]);
            } else {
                buffer_append_bytes(b, &[x4]);
            }
        }
        b'_' => {
            if x >= 1000 {
                let x1 = (x / 1000) as u8 + b'0';
                let x2 = (x / 100 % 10) as u8 + b'0';
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[x1, x2, x3, x4]);
            } else if x >= 100 {
                let x2 = (x / 100 % 10) as u8 + b'0';
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[b' ', x2, x3, x4]);
            } else if x >= 10 {
                let x3 = (x / 10 % 10) as u8 + b'0';
                buffer_append_bytes(b, &[b' ', b' ', x3, x4]);
            } else {
                buffer_append_bytes(b, &[b' ', b' ', b' ', x4]);
            }
        }
        _ => {}
    }
}

// strftime_append_tz_hhmm appends the time zone offset in +hhmm form (e.g., -0400).
fn strftime_append_tz_hhmm(b: &mut Buffer, offset: i32) {
    let mut sign = b'+' as u8;
    let mut o = offset;
    if o < 0 {
        sign = b'-';
        o = -o;
    }
    let h = o / 3600;
    let m = (o % 3600) / 60;
    buffer_append_bytes(
        b,
        &[
            sign,
            (h / 10) as u8 + b'0',
            (h % 10) as u8 + b'0',
            (m / 10) as u8 + b'0',
            (m % 10) as u8 + b'0',
        ],
    );
}

// strftime_append_tz_hm appends the time zone offset in +hh:mm form (e.g., -04:00).
fn strftime_append_tz_hm(b: &mut Buffer, offset: i32) {
    let mut sign = b'+' as u8;
    let mut o = offset;
    if o < 0 {
        sign = b'-';
        o = -o;
    }
    let h = o / 3600;
    let m = (o % 3600) / 60;
    buffer_append_bytes(
        b,
        &[
            sign,
            (h / 10) as u8 + b'0',
            (h % 10) as u8 + b'0',
            b':',
            (m / 10) as u8 + b'0',
            (m % 10) as u8 + b'0',
        ],
    );
}

// strftime_append_tz_hms appends the time zone offset in +hh:mm:ss form (e.g., -04:00:00).
fn strftime_append_tz_hms(b: &mut Buffer, offset: i32) {
    let mut sign = b'+' as u8;
    let mut o = offset;
    if o < 0 {
        sign = b'-';
        o = -o;
    }
    let mut s = o;
    let mut m = s / 60;
    let h = m / 60;
    s %= 60;
    m %= 60;
    buffer_append_bytes(
        b,
        &[
            sign,
            (h / 10) as u8 + b'0',
            (h % 10) as u8 + b'0',
            b':',
            (m / 10) as u8 + b'0',
            (m % 10) as u8 + b'0',
            b':',
            (s / 10) as u8 + b'0',
            (s % 10) as u8 + b'0',
        ],
    );
}

// strftime_append_tz_colonized appends the time zone offset with colons only to
// the necessary precision (e.g., -04, +05:30, or +05:30:15).
fn strftime_append_tz_colonized(b: &mut Buffer, offset: i32) {
    let mut sign = b'+' as u8;
    let mut o = offset;
    if o < 0 {
        sign = b'-';
        o = -o;
    }
    let mut s = o;
    let mut m = s / 60;
    let h = m / 60;
    s %= 60;
    m %= 60;
    let h1 = (h / 10) as u8 + b'0';
    let h2 = (h % 10) as u8 + b'0';
    if s != 0 {
        // if non-zero seconds, minutes must be shown as well
        let m1 = (m / 10) as u8 + b'0';
        let m2 = (m % 10) as u8 + b'0';
        let s1 = (s / 10) as u8 + b'0';
        let s2 = (s % 10) as u8 + b'0';
        buffer_append_bytes(b, &[sign, h1, h2, b':', m1, m2, b':', s1, s2]);
    } else if m != 0 {
        // if zero seconds, then only append minutes if non-zero
        let m1 = (m / 10) as u8 + b'0';
        let m2 = (m % 10) as u8 + b'0';
        buffer_append_bytes(b, &[sign, h1, h2, b':', m1, m2]);
    } else {
        // both seconds and minutes are zero, append only hour
        buffer_append_bytes(b, &[sign, h1, h2]);
    }
}

// Buffer mirrors the Odin counting/writing buffer. `buf` is the destination
// buffer (can be None; None means bytes are only counted).
pub struct Buffer {
    buf: Option<Vec<u8>>, // the pointer to the destination buffer (can be nil)
    pub len: usize,       // total appended bytes (counted even if buf is nil)
}

impl Buffer {
    pub fn new_counting() -> Buffer {
        Buffer { buf: None, len: 0 }
    }

    pub fn with_capacity(cap: usize) -> Buffer {
        Buffer {
            buf: Some(Vec::with_capacity(cap)),
            len: 0,
        }
    }

    pub fn new() -> Buffer {
        Buffer::with_capacity(0)
    }

    // into_string converts the appended bytes into an owned string.
    pub fn into_string(self) -> String {
        String::from_utf8(self.buf.unwrap_or_default()).expect("strftime output is UTF-8")
    }
}

// buffer_append is the core:strconv-style appending proc group over Buffer:
// buffer_append_string for strings, buffer_append_bytes for byte sequences.
fn buffer_append_string(b: &mut Buffer, v: &str) {
    buffer_append_bytes(b, v.as_bytes())
}

fn buffer_append_bytes(b: &mut Buffer, v: &[u8]) {
    if let Some(buf) = &mut b.buf {
        buf.extend_from_slice(v);
    }
    b.len += v.len();
}

// Date_Time_Zero is the zero value of the datetime stand-in, used when the
// provided time cannot be converted to components.
const Date_Time_Zero: crate::time::Date_Time = crate::time::Date_Time {
    date: crate::time::Date {
        year: 0,
        month: 0,
        day: 0,
    },
    time: crate::time::Clock {
        hour: 0,
        minute: 0,
        second: 0,
        nano: 0,
    },
};
