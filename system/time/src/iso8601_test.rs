// Tests for `core:time/iso8601`.

use crate::iso8601::*;
use crate::time::Time;

struct ISO8601_Test {
    iso_8601: &'static str,
    datetime: Time,
    apply_offset: bool,
    utc_offset: i64,
    consumed: usize,
    is_leap: bool,
}

const ISO8601_TESTS: [ISO8601_Test; 11] = [
    ISO8601_Test {
        iso_8601: "1985-04-12T23:20:50.003362",
        datetime: Time {
            _nsec: 482196050003362000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 26,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1985-04-12t23:20:50.003362",
        datetime: Time {
            _nsec: 482196050003362000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 26,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1985-04-12 23:20:50.003362",
        datetime: Time {
            _nsec: 482196050003362000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 26,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1996-12-19T16:39:57-08:00",
        datetime: Time {
            _nsec: 851013597000000000,
        },
        apply_offset: false,
        utc_offset: -480,
        consumed: 25,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1996-12-19T16:39:57-08:00",
        datetime: Time {
            _nsec: 851042397000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 25,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1996-12-20T00:39:57Z",
        datetime: Time {
            _nsec: 851042397000000000,
        },
        apply_offset: false,
        utc_offset: 0,
        consumed: 20,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1990-12-31T23:59:60Z",
        datetime: Time {
            _nsec: 662687999000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 20,
        is_leap: true,
    },
    ISO8601_Test {
        iso_8601: "1990-12-31T15:59:60-08:00",
        datetime: Time {
            _nsec: 662687999000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 25,
        is_leap: true,
    },
    ISO8601_Test {
        iso_8601: "1937-01-01 12:00:27.87+00:20",
        datetime: Time {
            _nsec: -1041335972130000000,
        },
        apply_offset: false,
        utc_offset: 20,
        consumed: 28,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1937-01-01 12:00:27.87+00:20",
        datetime: Time {
            _nsec: -1041337172130000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 28,
        is_leap: false,
    },
    ISO8601_Test {
        iso_8601: "1970-01-01T00:00:00Z",
        datetime: Time { _nsec: 0 },
        apply_offset: true,
        utc_offset: 0,
        consumed: 20,
        is_leap: false,
    },
];

#[test]
fn test_parse_iso8601_string() {
    for test in ISO8601_TESTS {
        let mut is_leap = false;
        if test.apply_offset {
            let res = iso8601_to_time_utc(test.iso_8601, Some(&mut is_leap));
            let parsed = res.0;
            let consumed = res.1;
            assert!(
                test.consumed == consumed,
                "[apply offset] Parsing failed: {} -> {} (nsec: {}). Expected {} consumed, got {}",
                test.iso_8601,
                parsed._nsec,
                parsed._nsec,
                test.consumed,
                consumed
            );

            if test.consumed == consumed {
                assert!(
                    test.datetime == parsed,
                    "Time didn't match. Expected {:?} ({}), got {:?} ({})",
                    test.datetime,
                    test.datetime._nsec,
                    parsed,
                    parsed._nsec
                );
                assert!(test.is_leap == is_leap, "Expected a leap second, got none");
            }
        } else {
            let res = iso8601_to_time_and_offset(test.iso_8601, None);
            let parsed = res.0;
            let offset = res.1;
            let consumed = res.2;
            assert!(
                test.consumed == consumed,
                "Parsing failed: {} -> {} (nsec: {}), offset: {}. Expected {} consumed, got {}",
                test.iso_8601,
                parsed._nsec,
                parsed._nsec,
                offset,
                test.consumed,
                consumed
            );

            if test.consumed == consumed {
                assert!(
                    test.datetime == parsed,
                    "Time didn't match. Expected {:?} ({}), got {:?} ({})",
                    test.datetime,
                    test.datetime._nsec,
                    parsed,
                    parsed._nsec
                );
                assert!(
                    test.utc_offset == offset,
                    "UTC offset didn't match. Expected {}, got {}",
                    test.utc_offset,
                    offset
                );
                assert!(test.is_leap == is_leap, "Expected a leap second, got none");
            }
        }
    }
    return;
}

#[test]
fn test_iso8601_components_and_failures() {
    let components = iso8601_to_components("1985-04-12T23:20:50.003362");
    assert!(components.3 == 26, "consumed length");
    assert!(components.1 == 0, "default offset is zero");
    assert!(!components.2, "not leap");
    assert!(
        components.0.year == 1985
            && components.0.month == 4
            && components.0.day == 12
            && components.0.hour == 23
            && components.0.minute == 20
            && components.0.second == 50
            && components.0.nano == 3_362_000,
        "fractional components"
    );

    let failed = iso8601_to_components("1985-04-12T23:20:50");
    assert!(failed.3 == 0, "too-short input consumed nothing");

    let bad_month = iso8601_to_components("1985-13-12T23:20:50Z");
    assert!(bad_month.3 == 0, "invalid month consumed nothing");

    let bad_offset = iso8601_to_time_and_offset("1985-04-12T23:20:50+05", None);
    assert!(bad_offset.2 == 0, "truncated offset fails");

    let mut leap_flag = true;
    let invalid_moment = iso8601_to_time_and_offset("1985-04-12T23:20:60Z", Some(&mut leap_flag));
    assert!(
        invalid_moment.2 == 0,
        "minute 20 second 60 is not a leap second"
    );
    return;
}
