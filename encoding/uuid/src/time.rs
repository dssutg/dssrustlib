//! Workspace crates are independent, so this module provides the same epoch-based, zone-agnostic UNIX-nanosecond representation and the small set of helpers the package and its tests use.

use std::time::SystemTime;
use std::time::UNIX_EPOCH;

///
pub type Duration = i64;

/// A point in time measured in nanoseconds since the UNIX epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Nanoseconds since 1970-01-01 00:00:00 UTC.
    pub _nsec: i64,
}

/// Returns the current wall-clock time in UNIX nanoseconds.
pub fn now() -> Time {
    let now = SystemTime::now();
    match now.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            let ns = duration.as_nanos();
            let max = i64::MAX as u128;
            if ns > max {
                return Time { _nsec: i64::MAX };
            }
            return Time { _nsec: ns as i64 };
        }
        Err(err) => {
            let duration = err.duration();
            let ns = duration.as_nanos();
            let max = i64::MAX as u128;
            if ns > max {
                return Time { _nsec: i64::MIN };
            }
            return Time {
                _nsec: -(ns as i64),
            };
        }
    }
}

/// Builds a [`Time`] from Unix seconds and nanoseconds.
#[allow(clippy::manual_range_contains)]
pub fn unix(sec: i64, nsec: i64) -> Time {
    let mut seconds = sec;
    let mut nanos = nsec;
    if nanos < 0 || nanos >= 1_000_000_000 {
        let n = nanos / 1_000_000_000;
        seconds = seconds.wrapping_add(n);
        nanos -= n * 1_000_000_000;
        if nanos < 0 {
            nanos += 1_000_000_000;
            seconds = seconds.wrapping_sub(1);
        }
    }
    return Time {
        _nsec: seconds.wrapping_mul(1_000_000_000).wrapping_add(nanos),
    };
}

/// Builds a [`Time`] directly from Unix nanoseconds.
pub fn from_nanoseconds(nsec: i64) -> Time {
    return Time { _nsec: nsec };
}

/// Returns the Unix timestamp of `t` in nanoseconds.
pub fn to_unix_nanoseconds(t: Time) -> i64 {
    return t._nsec;
}

/// Returns the duration from `start` to `end` in nanoseconds.
pub fn diff(start: Time, end: Time) -> Duration {
    return end._nsec.wrapping_sub(start._nsec);
}
