// Rust port of utils/time_test.odin: 1 test with the same name, inputs, and
// expected values as the Odin original.

use crate::time::{hour12_to_24_format, make_hour12_from_24};

#[test]
fn test_hour12() {
    for hour24 in 0..24i64 {
        let hour12 = make_hour12_from_24(hour24);
        assert!(
            hour12_to_24_format(hour12) == hour24,
            "bad conversion for hour {}",
            hour24
        );
    }
}
