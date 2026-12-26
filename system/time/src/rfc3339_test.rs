// Tests for `core:time/rfc3339`.

use crate::rfc3339::*;
use crate::time::Time;

struct RFC3339_Test {
    rfc_3339: &'static str,
    datetime: Time,
    apply_offset: bool,
    utc_offset: i64,
    consumed: usize,
    is_leap: bool,
}

const RFC3339_TESTS: [RFC3339_Test; 10] = [
    RFC3339_Test {
        rfc_3339: "1985-04-12 23:20:50.52Z",
        datetime: Time {
            _nsec: 482196050520000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 23,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1985-04-12 23:20:50.52z",
        datetime: Time {
            _nsec: 482196050520000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 23,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1996-12-19 16:39:57-08:00",
        datetime: Time {
            _nsec: 851013597000000000,
        },
        apply_offset: false,
        utc_offset: -480,
        consumed: 25,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1996-12-19 16:39:57-08:00",
        datetime: Time {
            _nsec: 851042397000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 25,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1996-12-20 00:39:57Z",
        datetime: Time {
            _nsec: 851042397000000000,
        },
        apply_offset: false,
        utc_offset: 0,
        consumed: 20,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1990-12-31 23:59:60Z",
        datetime: Time {
            _nsec: 662687999000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 20,
        is_leap: true,
    },
    RFC3339_Test {
        rfc_3339: "1990-12-31 15:59:60-08:00",
        datetime: Time {
            _nsec: 662687999000000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 25,
        is_leap: true,
    },
    RFC3339_Test {
        rfc_3339: "1937-01-01 12:00:27.87+00:20",
        datetime: Time {
            _nsec: -1041335972130000000,
        },
        apply_offset: false,
        utc_offset: 20,
        consumed: 28,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1937-01-01 12:00:27.87+00:20",
        datetime: Time {
            _nsec: -1041337172130000000,
        },
        apply_offset: true,
        utc_offset: 0,
        consumed: 28,
        is_leap: false,
    },
    RFC3339_Test {
        rfc_3339: "1970-01-01T00:00:00Z",
        datetime: Time { _nsec: 0 },
        apply_offset: true,
        utc_offset: 0,
        consumed: 20,
        is_leap: false,
    },
];

#[test]
fn test_parse_rfc3339_string() {
    for test in RFC3339_TESTS {
        let mut is_leap = false;
        if test.apply_offset {
            let res = rfc3339_to_time_utc(test.rfc_3339, Some(&mut is_leap));
            let parsed = res.0;
            let consumed = res.1;
            assert!(
                test.consumed == consumed,
                "[apply offset] Parsing failed: {} -> {} (nsec: {}). Expected {} consumed, got {}",
                test.rfc_3339,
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
            let res = rfc3339_to_time_and_offset(test.rfc_3339, None);
            let parsed = res.0;
            let offset = res.1;
            let consumed = res.2;
            assert!(
                test.consumed == consumed,
                "Parsing failed: {} -> {} (nsec: {}), offset: {}. Expected {} consumed, got {}",
                test.rfc_3339,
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
fn test_print_rfc3339() {
    struct TestCase {
        printed: &'static str,
        time_nsec: i64,
        utc_offset: i64,
    }

    let tests = [
        TestCase {
            printed: "1985-04-12T23:20:50.52Z",
            time_nsec: 482196050520000000,
            utc_offset: 0,
        },
        TestCase {
            printed: "1985-04-12T23:20:50.52001905Z",
            time_nsec: 482196050520019050,
            utc_offset: 0,
        },
        TestCase {
            printed: "1996-12-19T16:39:57-08:00",
            time_nsec: 851013597000000000,
            utc_offset: -480,
        },
        TestCase {
            printed: "1996-12-20T00:39:57Z",
            time_nsec: 851042397000000000,
            utc_offset: 0,
        },
        TestCase {
            printed: "1937-01-01T12:00:27.87+00:20",
            time_nsec: -1041335972130000000,
            utc_offset: 20,
        },
    ];

    for test in tests {
        let timestamp = Time {
            _nsec: test.time_nsec,
        };
        let printed_res = time_to_rfc3339(timestamp, test.utc_offset, true);
        assert!(printed_res.1, "expected printing to work fine");
        assert!(
            printed_res.0 == test.printed,
            "expected is {}, printed is {}",
            test.printed,
            printed_res.0
        );
    }
    return;
}

#[test]
fn test_rfc3339_formatting_options_and_failures() {
    let epoch = Time { _nsec: 0 };
    let basic = time_to_rfc3339(epoch, 0, true);
    assert!(basic.1, "epoch formats");
    assert!(basic.0 == "1970-01-01T00:00:00Z", "epoch string");

    let positive_offset = time_to_rfc3339(epoch, 5 * 60 + 30, true);
    assert!(positive_offset.1, "positive offset formats");
    assert!(
        positive_offset.0 == "1970-01-01T00:00:00+05:30",
        "positive offset string"
    );

    let with_fraction = Time {
        _nsec: 482196050520000000,
    };
    let without_nanos = time_to_rfc3339(with_fraction, 0, false);
    assert!(without_nanos.1, "no-nanos formats");
    assert!(
        without_nanos.0 == "1985-04-12T23:20:50Z",
        "include_nanos false omits fractional part"
    );

    let failed = time_to_rfc3339(Time { _nsec: 0 }, 0, true);
    assert!(failed.1, "valid time succeeds");

    let parse_failed = rfc3339_to_time_and_offset("not-a-date", None);
    assert!(parse_failed.2 == 0, "invalid RFC string consumed 0");

    let components = rfc3339_to_components("1985-04-12 23:20:50.52Z");
    assert!(components.3 == 23, "components consumed length");
    assert!(components.0.nano == 520_000_000, "hundredths nanos");
    return;
}
