//! - `core:time/datetime` (`datetime.rs`): calendar engine using the Reingold/Dershowitz proleptic Gregorian formulas, validated `Date`/`Clock`/`DateTime`/`Delta`, ordinal and component conversions, date/datetime/delta arithmetic, validation helpers, bounds, day/year helpers, and the `TZ_*` data types needed by timezone support. - `core:time/iso8601` and `core:time/rfc3339` (`iso8601.rs`, `rfc3339.rs`): parsing into UTC/offset/components with consumed length and leap-second flag, plus RFC 3339 formatting with offset and optional fractional nanoseconds. - `core:time/timezone` (`timezone.rs`): TZif v1-block-skipping v2/v3 parsing (RFC 8536), POSIX TZ string/RRULE parsing, loading zones from system zoneinfo or a buffer, nearest-transition lookup, UTC/local conversions, shortname/DST queries and `datetime_to_str`.
//! - Wall-clock basics already covered by `util/utils` and/or `std` (`now`, `sleep`, `diff`, `since`, `accurate_sleep`, `read_cycle_counter`). - TSC/cycle-counter internals, `core:time/perf` tick internals and platform-specific tick implementations. `Stopwatch` uses `std::time::Instant` as its monotonic source. - Existing `strftime` and calendar utility helpers in `util/utils`. - The system timezone loader uses zoneinfo files plus `TZDIR`/`TZ` on all platforms and queries the Windows local timezone through `GetTimeZoneInformation` on Windows; support code is private.
//! Timezone ownership is managed by Rust `Option<TZ_Region>` rather than manual `region_destroy`/`rrule_destroy` pointers.

#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::needless_return, clippy::question_mark)]
#![warn(missing_docs)]

pub mod datetime;
pub mod iso8601;
pub mod rfc3339;
pub mod time;
pub mod timezone;

pub use datetime::{
    add_days_to_date, add_delta_to_date, add_delta_to_datetime, components_to_date,
    components_to_datetime, components_to_ordinal, date_to_ordinal, day_number, day_of_week,
    days_remaining, is_leap_year, last_day_of_month, new_year, normalize_delta, ordinal_to_date,
    ordinal_to_datetime, subtract_dates, subtract_datetimes, subtract_deltas,
    unsafe_date_to_ordinal, unsafe_ordinal_to_date, unsafe_ordinal_to_year, validate_date,
    validate_datetime, validate_hour_minute_second, validate_ordinal, validate_time,
    validate_year_month_day, year_end, year_range, Clock, Date, DateTime, Delta, Error, Month,
    Ordinal, TZ_Date_Kind, TZ_RRule, TZ_Record, TZ_Region, TZ_Transition_Date, Weekday, MAX_DATE,
    MAX_ORD, MIN_DATE, MIN_ORD,
};
pub use iso8601::*;
pub use rfc3339::*;
pub use time::*;
pub use timezone::*;

#[cfg(test)]
mod datetime_test;
#[cfg(test)]
mod iso8601_test;
#[cfg(test)]
mod rfc3339_test;
#[cfg(test)]
mod time_test;
#[cfg(test)]
mod timezone_test;
