// Tests for core `core:time` extras and the shared time types.

use crate::datetime::{self, Month, Weekday};
use crate::time::*;

#[test]
fn test_time_and_date_formatting() {
    let mut buf = [0u8; 64];
    {
        let now = Time { _nsec: i64::MIN };
        let d: Duration = now._nsec;

        assert!(time_to_string_hms(now, &mut buf) == "00:12:44", "min hms");
        assert!(
            to_string_hms_12(now, &mut buf, DEFAULT_AMPM) == "12:12:44 am",
            "min hms 12"
        );
        assert!(
            to_string_hms_12(now, &mut buf, ["㏂", "㏘"]) == "12:12:44㏂",
            "min hms 12 unicode"
        );
        assert!(
            duration_to_string_hms(d, &mut buf) == "00:12:44",
            "min duration hms"
        );

        assert!(
            to_string_yyyy_mm_dd(now, &mut buf) == "1677-09-21",
            "min yyyy-mm-dd"
        );
        assert!(
            to_string_yy_mm_dd(now, &mut buf) == "77-09-21",
            "min yy-mm-dd"
        );
        assert!(
            to_string_dd_mm_yyyy(now, &mut buf) == "21-09-1677",
            "min dd-mm-yyyy"
        );
        assert!(
            to_string_dd_mm_yy(now, &mut buf) == "21-09-77",
            "min dd-mm-yy"
        );
        assert!(
            to_string_mm_dd_yyyy(now, &mut buf) == "09-21-1677",
            "min mm-dd-yyyy"
        );
        assert!(
            to_string_mm_dd_yy(now, &mut buf) == "09-21-77",
            "min mm-dd-yy"
        );
    }
    {
        let now = Time { _nsec: i64::MAX }; // 2262-04-11 23:47:16.854775807 +0000 UTC
        let d: Duration = now._nsec;

        assert!(time_to_string_hms(now, &mut buf) == "23:47:16", "max hms");
        assert!(
            to_string_hms_12(now, &mut buf, DEFAULT_AMPM) == "11:47:16 pm",
            "max hms 12"
        );
        assert!(
            to_string_hms_12(now, &mut buf, ["㏂", "㏘"]) == "11:47:16㏘",
            "max hms 12 unicode"
        );
        assert!(
            duration_to_string_hms(d, &mut buf) == "23:47:16",
            "max duration hms"
        );

        assert!(
            to_string_yyyy_mm_dd(now, &mut buf) == "2262-04-11",
            "max yyyy-mm-dd"
        );
        assert!(
            to_string_yy_mm_dd(now, &mut buf) == "62-04-11",
            "max yy-mm-dd"
        );
        assert!(
            to_string_dd_mm_yyyy(now, &mut buf) == "11-04-2262",
            "max dd-mm-yyyy"
        );
        assert!(
            to_string_dd_mm_yy(now, &mut buf) == "11-04-62",
            "max dd-mm-yy"
        );
        assert!(
            to_string_mm_dd_yyyy(now, &mut buf) == "04-11-2262",
            "max mm-dd-yyyy"
        );
        assert!(
            to_string_mm_dd_yy(now, &mut buf) == "04-11-62",
            "max mm-dd-yy"
        );
    }
    return;
}

#[test]
fn test_time_to_datetime_roundtrip() {
    // Roundtrip a time through time_to_datetime to DateTime and back. Select 1024 evenly-distributed points throughout the positive signed 64-bit number line.
    let n: i64 = 1024;
    let mut i: i64 = 0;
    while i <= n {
        let ns = i * (i64::MAX / n);
        let x = unix(0, ns);

        let y_res = time_to_datetime(x);
        assert!(y_res.1, "Time<{}> failed to convert to DateTime", ns);
        let y = y_res.0;

        let z_res = compound_to_time(&y);
        assert!(z_res.1, "DateTime failed to convert to Time");
        let z = z_res.0;

        assert!(
            x == z,
            "Roundtrip conversion of Time to DateTime and back failed: got {:?}, expected {:?}",
            z,
            x
        );
        i += 1;
    }

    let extra_times = [
        Time {
            _nsec: -1_000_000_000,
        },
        Time {
            _nsec: -1041335972130000000,
        },
        Time { _nsec: 0 },
    ];
    for t in extra_times {
        let dt_res = time_to_datetime(t);
        assert!(dt_res.1, "extra time should convert");
        let back = compound_to_time(&dt_res.0);
        assert!(back.1, "extra datetime should convert back");
        assert!(back.0 == t, "extra roundtrip mismatch");
    }
    return;
}

fn date_component_roundtrip_test(moment: &datetime::DateTime) {
    let converted = components_to_time(
        moment.year,
        moment.month as i64,
        moment.day as i64,
        moment.hour as i64,
        moment.minute as i64,
        moment.second as i64,
        0,
    );
    assert!(converted.1, "Couldn't convert date components into date");

    let date_value = date(converted.0);
    let clock_value = clock_from_time(converted.0);
    let yyyy = date_value.0;
    let mm = date_value.1 as i8;
    let dd = date_value.2;
    let hh = clock_value.0;
    let mi = clock_value.1;
    let ss = clock_value.2;

    let ok = moment.year == yyyy
        && moment.month == mm
        && moment.day == dd as i8
        && moment.hour == hh as i8
        && moment.minute == mi as i8
        && moment.second == ss as i8;
    assert!(
        ok,
        "Expected {:04}-{:02}-{:02} {:02}:{:02}:{:02}, got {:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        moment.year,
        moment.month,
        moment.day,
        moment.hour,
        moment.minute,
        moment.second,
        yyyy,
        mm,
        dd,
        hh,
        mi,
        ss
    );
    return;
}

#[test]
fn test_component_to_time_roundtrip() {
    // Roundtrip a datetime through datetime_to_time to Time and back to its components.
    const MONTH_DAYS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let year_start: i64 = 1900;
    let year_end: i64 = 2024;
    let mut year = year_start;
    while year <= year_end {
        let mut month: i64 = 1;
        while month <= 12 {
            let mut days = MONTH_DAYS[(month - 1) as usize];
            if month == 2 && datetime::is_leap_year(year) {
                days += 1;
            }
            let mut day: i64 = 1;
            while day <= days {
                let d_res = datetime::components_to_datetime(year, month, day, 0, 0, 0, 0);
                let d = match d_res {
                    Ok(value) => value,
                    Err(err) => panic!("components_to_datetime failed: {:?}", err),
                };
                date_component_roundtrip_test(&d);
                day += 1;
            }
            month += 1;
        }
        year += 1;
    }
    return;
}

#[test]
fn test_duration_unit_conversions() {
    let d: Duration = Hour + 30 * Minute + 250 * Millisecond;
    assert!(
        duration_nanoseconds(d) == 5_400_250_000_000,
        "duration_nanoseconds"
    );
    assert!(
        (duration_seconds(d) - 5400.25).abs() < 1e-9,
        "duration_seconds"
    );
    assert!(
        (duration_minutes(d) - 90.00416666666666).abs() < 1e-6,
        "duration_minutes"
    );
    assert!(
        (duration_hours(d) - 1.5000694444444444).abs() < 1e-9,
        "duration_hours"
    );
    assert!(
        (duration_milliseconds(d) - 5_400_250.0).abs() < 1e-3,
        "duration_milliseconds"
    );
    assert!(
        (duration_microseconds(d) - 5_400_250_000.0).abs() < 1.0,
        "duration_microseconds"
    );
    assert!(
        (duration_seconds(-1_500_000_000) - (-1.5)).abs() < 1e-9,
        "negative duration_seconds"
    );
    return;
}

#[test]
fn test_duration_round_and_truncate() {
    assert!(
        duration_round(1_500_000_000, Second) == 2 * Second,
        "halfway rounds away from zero"
    );
    assert!(
        duration_round(1_499_999_999, Second) == Second,
        "just below halfway rounds down"
    );
    assert!(
        duration_round(1_600_000_000, Second) == 2 * Second,
        "above halfway rounds up"
    );
    assert!(
        duration_round(400_000_000, Second) == 0,
        "below halfway rounds to zero"
    );
    assert!(
        duration_round(-1_500_000_000, Second) == -2 * Second,
        "negative halfway rounds away from zero"
    );
    assert!(
        duration_round(-1_499_999_999, Second) == -Second,
        "negative below halfway rounds toward zero"
    );
    assert!(
        duration_round(123, 0) == 123,
        "non-positive unit leaves duration unchanged"
    );
    assert!(
        duration_round(123, -Second) == 123,
        "negative unit leaves duration unchanged"
    );
    assert!(
        duration_round(MAX_DURATION, 10) == MAX_DURATION,
        "positive rounding saturates at MAX_DURATION"
    );
    assert!(
        duration_round(MIN_DURATION, 10) == MIN_DURATION,
        "negative rounding saturates at MIN_DURATION"
    );

    assert!(
        duration_truncate(1_999_999_999, Second) == Second,
        "positive truncate"
    );
    assert!(
        duration_truncate(-1_999_999_999, Second) == -Second,
        "negative truncate"
    );
    assert!(
        duration_truncate(123, 0) == 123,
        "truncate non-positive unit unchanged"
    );
    return;
}

#[test]
fn test_clock_helpers() {
    let precise = precise_clock_from_time(Time { _nsec: 0 });
    assert!(
        precise == (0, 0, 0, 0),
        "epoch precise clock should be midnight"
    );

    let t = unix(86_400 + 3661, 123_456_789);
    let hms = clock_from_time(t);
    assert!(hms == (1, 1, 1), "clock_from_time");
    let p = precise_clock_from_time(t);
    assert!(p == (1, 1, 1, 123_456_789), "precise_clock_from_time");

    let secs = clock_from_seconds(86_400 * 2 + 45);
    assert!(secs == (0, 0, 45), "clock_from_seconds wraps days");

    let d: Duration = 3 * Hour + 2 * Minute + 5 * Second;
    assert!(clock_from_duration(d) == (3, 2, 5), "clock_from_duration");
    let pd = precise_clock_from_duration(1_000_000_007);
    assert!(pd == (0, 0, 1, 7), "precise_clock_from_duration");
    return;
}

#[test]
fn test_stopwatch() {
    let mut sw = Stopwatch::default();
    assert!(!sw.running, "stopwatch starts stopped");
    assert!(
        stopwatch_duration(&sw) == 0,
        "fresh stopwatch duration is zero"
    );

    stopwatch_start(&mut sw);
    assert!(sw.running, "stopwatch reports running");
    std::thread::sleep(std::time::Duration::from_millis(2));
    let running_duration = stopwatch_duration(&sw);
    assert!(
        running_duration >= 1_000_000,
        "running stopwatch counts elapsed time"
    );

    stopwatch_stop(&mut sw);
    assert!(!sw.running, "stopwatch stopped");
    let stopped_duration = stopwatch_duration(&sw);
    assert!(
        stopped_duration >= 1_000_000,
        "stopped stopwatch keeps accumulated time"
    );

    let hm = clock_from_stopwatch(&sw);
    let pm = precise_clock_from_stopwatch(&sw);
    assert!(hm.0 >= 0 && hm.1 >= 0 && hm.2 >= 0, "stopwatch clock");
    assert!(pm.3 >= 0, "stopwatch precise clock");

    stopwatch_reset(&mut sw);
    assert!(!sw.running, "reset stops stopwatch");
    assert!(
        stopwatch_duration(&sw) == 0,
        "reset clears accumulated time"
    );
    return;
}

#[test]
fn test_unix_and_date_helpers() {
    assert!(
        unix(0, 1_500_000_000)
            == Time {
                _nsec: 1_500_000_000,
            },
        "unix normalizes overflow nanos"
    );
    assert!(
        unix(0, -1) == Time { _nsec: -1 },
        "unix normalizes negative nanos"
    );
    assert!(
        unix(1, -1_000_000_000) == Time { _nsec: 0 },
        "unix borrows a second"
    );
    assert!(
        from_nanoseconds(42) == Time { _nsec: 42 },
        "from_nanoseconds"
    );
    assert!(
        to_unix_seconds(Time {
            _nsec: 1_500_000_000
        }) == 1,
        "seconds"
    );
    assert!(
        to_unix_seconds(Time { _nsec: -1 }) == 0,
        "truncating division for pre-epoch subsecond"
    );
    assert!(
        time_add(Time { _nsec: 10 }, 5) == Time { _nsec: 15 },
        "time_add"
    );

    let converted = components_to_time(2000, 2, 29, 12, 0, 0, 0);
    assert!(converted.1, "components_to_time succeeded");
    let t = converted.0;
    let d = date(t);
    assert!(d == (2000, Month::February, 29), "date components");
    assert!(year(t) == 2000, "year");
    assert!(month(t) == Month::February, "month");
    assert!(day(t) == 29, "day");
    assert!(weekday(t) == Weekday::Tuesday, "2000-02-29 was Tuesday");

    let dt_res = time_to_datetime(t);
    assert!(dt_res.1, "time_to_datetime");
    let dt = dt_res.0;
    assert!(
        dt.year == 2000
            && dt.month == 2
            && dt.day == 29
            && dt.hour == 12
            && dt.minute == 0
            && dt.second == 0
            && dt.nano == 0,
        "time_to_datetime fields"
    );

    let max_res = components_to_time(2262, 4, 11, 23, 47, 16, 854_775_807);
    assert!(max_res.1, "max time components convert");
    assert!(max_res.0._nsec == i64::MAX, "max time is i64::MAX");

    let out = components_to_time(9999, 12, 31, 23, 59, 59, 0);
    assert!(!out.1, "year 9999 is outside i64 nanosecond range");

    let invalid = components_to_time(2023, 2, 29, 0, 0, 0, 0);
    assert!(!invalid.1, "invalid date components rejected");
    return;
}
