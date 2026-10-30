/*
Miniature stand-in for the `core:time` subset the logger uses: `Time` (the
same ns-since-epoch value Odin's core:time carries), `now`, the UTC
`time_to_datetime` breakdown used by `format_timestamp`, and the
`components_to_time` reverse used by the tests' fixed clock.
*/

use std::time::{SystemTime, UNIX_EPOCH};

// time.Time — Odin represents it as nanoseconds since the epoch.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
pub struct Time {
    pub ns: i64,
}

// time.now — wall-clock time (UTC reading; the logger renders it as UTC).
pub fn now() -> Time {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before the epoch");
    Time {
        ns: (d.as_secs() as i64) * 1_000_000_000 + (d.subsec_nanos() as i64),
    }
}

// The components `time_to_datetime` reports (UTC).
#[derive(Clone, Copy, Debug, Default)]
pub struct Datetime {
    pub year: i64,
    pub month: u8,
    pub day: u8,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub nano: i64,
}

// days_from_civil — Howard Hinnant's algorithm; days since 1970-01-01 from a
// civil date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = (m + 9) % 12; // [0, 11]
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146097 + doe - 719468
}

// civil_from_days — the inverse of days_from_civil.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    (y + (if m <= 2 { 1 } else { 0 }), m, d)
}

// time_to_datetime converts a `Time` into its UTC components. Mirrors the
// Odin core:time behavior for representable times (always Ok here).
pub fn time_to_datetime(t: Time) -> Option<Datetime> {
    let secs = t.ns.div_euclid(1_000_000_000);
    let nano = t.ns.rem_euclid(1_000_000_000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    Some(Datetime {
        year,
        month: month as u8,
        day: day as u8,
        hour: sod / 3600,
        minute: (sod % 3600) / 60,
        second: sod % 60,
        nano,
    })
}

// time.components_to_time — builds a `Time` from UTC components.
pub fn components_to_time(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nanosecond: i64,
) -> (Time, bool) {
    (
        Time {
            ns: days_from_civil(year, month, day) * 86_400 * 1_000_000_000
                + hour * 3_600 * 1_000_000_000
                + minute * 60 * 1_000_000_000
                + second * 1_000_000_000
                + nanosecond,
        },
        true,
    )
}
