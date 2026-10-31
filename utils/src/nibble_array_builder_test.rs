// Rust port of nibble_array_builder_test.rs: 2 tests with the same
// names, inputs, and expected values as the originals. The original's
// `buf: [4]byte` maps onto `[0u8; 4]` (the original zeroes the backing array).

use crate::nibble_array_builder::{make_nibble_array_builder, write_nibble_be, write_nibble_le};

#[test]
fn test_write_nibble_be() {
    let mut buf = [0u8; 4];

    let mut b = make_nibble_array_builder(&mut buf);
    write_nibble_be(&mut b, 0xAA);
    write_nibble_be(&mut b, 0xBB);
    write_nibble_be(&mut b, 0xCC);
    write_nibble_be(&mut b, 0xDD);

    let want: [u8; 4] = [0xab, 0xcd, 0x00, 0x00];

    assert_eq!(buf, want, "buf: {:?}; want: {:?}", buf, want);
}

#[test]
fn test_write_nibble_le() {
    let mut buf = [0u8; 4];

    let mut b = make_nibble_array_builder(&mut buf);
    write_nibble_le(&mut b, 0xAA);
    write_nibble_le(&mut b, 0xBB);
    write_nibble_le(&mut b, 0xCC);
    write_nibble_le(&mut b, 0xDD);

    let want: [u8; 4] = [0xba, 0xdc, 0x00, 0x00];

    assert_eq!(buf, want, "buf: {:?}; want: {:?}", buf, want);
}
