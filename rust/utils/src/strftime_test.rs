// Rust port of utils/strftime_test.odin: 2 tests with the same names, inputs,
// and expected values as the Odin originals. Odin `time.unix(0, 0)` maps onto
// the zero `crate::time::Time`; the `defer delete(...)` allocator-tracking
// assertions are not portable to Rust (ownership frees deterministically) and
// are dropped. Port call adaptation: `strftime(format, tm, tz, initial_cap)` —
// the Odin defaulted `tm`/`tz`/`initial_cap` args are passed explicitly.

use crate::strftime::{strftime, Timezone};
use crate::time;

// t0 := time.unix(0, 0) — the UNIX epoch instant.
fn t0() -> time::Time {
    time::Time { _nsec: 0 }
}

#[test]
fn test_strftime() {
    let tz = Timezone::default();
    let t = t0();

    let s = strftime("%Y-%m-%d %H:%M:%S", Some(t), tz.clone(), None);
    assert_eq!(s, "1970-01-01 00:00:00", "got {:?}", s);

    let s2 = strftime(
        "%A, %B %d, %Y (week %V, day %j, %I:%M %p)",
        Some(t),
        tz.clone(),
        None,
    );
    assert_eq!(
        s2, "Thursday, January 01, 1970 (week 01, day 001, 12:00 AM)",
        "got {:?}",
        s2
    );

    let s3 = strftime("%e|%-d|%_d|%0d", Some(t), tz.clone(), None);
    assert_eq!(s3, " 1|1| 1|01", "got {:?}", s3);

    let s4 = strftime("%z|%Z", Some(t), tz.clone(), None);
    assert_eq!(s4, "+0000|UTC", "got {:?}", s4);

    // NOTE: the original Go implementation only recognizes %:z and %::z
    // when they appear at the very end of the format string, so we test
    // them separately.
    let s4a = strftime("%:z", Some(t), tz.clone(), None);
    assert_eq!(s4a, "+00:00", "got {:?}", s4a);

    let s4b = strftime("%::z", Some(t), tz.clone(), None);
    assert_eq!(s4b, "+00:00:00", "got {:?}", s4b);

    let s4c = strftime("%:::z", Some(t), tz.clone(), None);
    assert_eq!(s4c, "+00", "got {:?}", s4c);

    let s5 = strftime("%c", Some(t), tz.clone(), None);
    assert_eq!(s5, "Thu Jan  1 00:00:00 1970", "got {:?}", s5);

    let s6 = strftime("%s|%N", Some(t), tz.clone(), None);
    assert_eq!(s6, "0|0", "got {:?}", s6);
}

#[test]
fn test_strftime_timezone() {
    let t = t0();

    // Named timezone with a non-zero offset.
    let edt = Timezone {
        name: "EDT".to_string(),
        offset: -4 * 60 * 60,
    };

    let s = strftime("%z|%Z|%:::z", Some(t), edt.clone(), None);
    assert_eq!(s, "-0400|EDT|-04", "got {:?}", s);

    // %:z and %::z are only recognized at the very end of the format string
    // (a quirk inherited from the Go port), so test them separately.
    let s_z = strftime("%:z", Some(t), edt.clone(), None);
    assert_eq!(s_z, "-04:00", "got {:?}", s_z);

    let s_zz = strftime("%::z", Some(t), edt.clone(), None);
    assert_eq!(s_zz, "-04:00:00", "got {:?}", s_zz);

    // Offset-only timezone: %Z derives a numeric UTC label.
    let ist = Timezone {
        name: String::new(),
        offset: 5 * 60 * 60 + 30 * 60,
    };
    let s2 = strftime("%z|%Z|%:::z", Some(t), ist.clone(), None);
    assert_eq!(s2, "+0530|UTC+05:30|+05:30", "got {:?}", s2);

    // Sub-minute offsets are shown with %:::z only when non-zero seconds exist.
    let odd = Timezone {
        name: String::new(),
        offset: 5 * 60 * 60 + 30 * 60 + 15,
    };
    let s3 = strftime("%:::z|%::z", Some(t), odd.clone(), None);
    assert_eq!(s3, "+05:30:15|+05:30:15", "got {:?}", s3);

    // Default zero timezone is UTC.
    let s4 = strftime("%Z", Some(t), Timezone::default(), None);
    assert_eq!(s4, "UTC", "got {:?}", s4);

    // %:z and %::z are only recognized at the very end of the format string,
    // while %:::z is recognized anywhere (a quirk inherited from the Go port).
    let s5 = strftime("t=%:z|%:::z done", Some(t), edt, None);
    assert_eq!(s5, "t=%:z|-04 done", "got {:?}", s5);
}
