// Rust port of bcd_test.rs: 8 tests with the same names, inputs, and
// expected values as the originals (including the 100k-iteration benches,
// ported unchanged). The original's `defer delete` frees map onto owned Rust
// allocations; the package ships no allocator-tracking tests in the original, so none
// are dropped here.

use crate::bcd::*;

#[test]
fn test_bcd_round_trip() {
    // (input, end, want)
    let cases: [(&str, u8, &str); 7] = [
        ("", 0xF, ""), // empty input -> terminated immediately
        ("0", 0xF, "0"),
        ("1", 0xF, "1"),
        ("12", 0xF, "12"),
        ("123", 0xF, "123"),
        ("0123456789", 0xF, "0123456789"),
        ("1a2b3", 0xF, "123"),
    ];

    for (input, end, want) in cases {
        {
            let mut buf = vec![0u8; (input.len() + 1) / 2 + 1];
            string_to_bcd_slice_be(&mut buf, input, end);
            let got = bcd_to_string_be(&buf);
            assert!(
                got == want,
                "BE round-trip: input={:?} end=0x{:X} => got {:?} want {:?}",
                input,
                end,
                got,
                want
            );
        }

        {
            let mut buf = vec![0u8; (input.len() + 1) / 2 + 1];
            string_to_bcd_slice_le(&mut buf, input, end);
            let got = bcd_to_string_le(&buf);
            assert!(
                got == want,
                "LE round-trip: input={:?} end=0x{:X} => got {:?} want {:?}",
                input,
                end,
                got,
                want
            );
        }
    }
}

#[test]
fn test_bcd_be_vs_le_encoding_differences() {
    let input = "1234";
    let mut be = vec![0u8; (input.len() + 1) / 2 + 1];
    let mut le = vec![0u8; (input.len() + 1) / 2 + 1];
    string_to_bcd_slice_be(&mut be, input, 0xF);
    string_to_bcd_slice_le(&mut le, input, 0xF);

    // bcd_to_string* should return same textual digits for both.
    let be_s = bcd_to_string_be(&be);
    let le_s = bcd_to_string_le(&le);
    assert!(
        be_s == le_s,
        "BE and LE round-trip mismatch: BE={:?} LE={:?}",
        be_s,
        le_s
    );

    // but raw bytes should differ (nibble ordering).
    assert!(be != le, "got equal bytes for BE and LE; want different");
}

#[test]
fn test_bcd_to_string_stops_on_nibble_greater_than_9() {
    // BE: high nibble valid, low nibble > 9 should stop after high digit.
    let be: [u8; 1] = [0x1A];
    let s = bcd_to_string_be(&be);
    assert!(
        s == "1",
        "bcd_to_string_be did not stop at invalid low nibble: got {:?} want {:?}",
        s,
        "1"
    );

    // LE: low=0x1, high=0xA should yield "1" then stop.
    let le: [u8; 1] = [0xA1];
    let s2 = bcd_to_string_le(&le);
    assert!(
        s2 == "1",
        "bcd_to_string_le did not stop at invalid nibble: got {:?} want {:?}",
        s2,
        "1"
    );
}

#[test]
fn bench_string_to_bcd_slice_be() {
    let str = "0123456789012345678901234567890123456789";
    let mut buf = vec![0u8; (str.len() + 1) / 2 + 1];

    let iters = 100_000;
    for _ in 0..iters {
        string_to_bcd_slice_be(&mut buf, str, 0xF);
    }
}

#[test]
fn bench_string_to_bcd_slice_le() {
    let str = "0123456789012345678901234567890123456789";
    let mut buf = vec![0u8; (str.len() + 1) / 2 + 1];

    let iters = 100_000;
    for _ in 0..iters {
        string_to_bcd_slice_le(&mut buf, str, 0xF);
    }
}

#[test]
fn bench_bcd_to_string_be() {
    let mut bcd: [u8; 20] = [0; 20];
    for i in 0..10 {
        bcd[i] = (((2 * i) & 0xF) << 4 | ((2 * i + 1) & 0xF)) as u8;
    }

    let iters = 100_000;
    for _ in 0..iters {
        // The original: defer delete(s) inside the loop body.
        let _s = bcd_to_string_be(&bcd);
    }
}

#[test]
fn bench_bcd_to_string_le() {
    let mut bcd: [u8; 20] = [0; 20];
    for i in 0..10 {
        bcd[i] = (((2 * i + 1) & 0xF) << 4 | ((2 * i) & 0xF)) as u8;
    }

    let iters = 100_000;
    for _ in 0..iters {
        // The original: defer delete(s) inside the loop body.
        let _s = bcd_to_string_le(&bcd);
    }
}

// test_bcd_behavior_parity locks in BCD behavior that mirrors the Go tests.
#[test]
fn test_bcd_behavior_parity() {
    // Round trip through string_to_bcd_slice_be / bcd_to_string_be.
    let mut buf = vec![0u8; 4];
    string_to_bcd_slice_be(&mut buf, "1234", 0xFF);
    let got = bcd_to_string_be(&buf);
    assert!(got == "1234", "be round trip got {:?}", got);

    // BE vs LE encode the same digits differently.
    let mut be_buf = [0u8; 3];
    let mut le_buf = [0u8; 3];
    string_to_bcd_slice_be(&mut be_buf, "12", 0xFF);
    string_to_bcd_slice_le(&mut le_buf, "12", 0xFF);
    assert!(
        be_buf[0] == 0x12 && le_buf[0] == 0x21,
        "be={:02X} le={:02X}",
        be_buf[0],
        le_buf[0]
    );

    // Decoding stops on a nibble greater than 9.
    let bad: [u8; 1] = [0x9A];
    let got2 = bcd_to_string_be(&bad);
    assert!(got2 == "9", "nibble > 9 stop got {:?}", got2);
}
