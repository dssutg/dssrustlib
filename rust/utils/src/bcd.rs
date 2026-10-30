// BCD (Binary Coded Digits) conversions.
//
// Port of `utils/bcd.odin`. The nibble writers come from the ported
// `nibble_array_builder` module; allocation-returning procs return owned
// `String`/`Vec<u8>`. Note the deliberately crossed `low`/`high` names of the
// Little Endian decoders — they are kept exactly as in the Odin source.

use crate::nibble_array_builder::{make_nibble_array_builder, write_nibble_be, write_nibble_le};

// string_to_bcd_slice_be converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Big Endian order
// (first digit in the high nibble, second - low). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
pub fn string_to_bcd_slice_be(arr: &mut [u8], s: &str, end: u8) {
    let mut b = make_nibble_array_builder(arr);
    for c in s.chars() {
        if c >= '0' && c <= '9' {
            write_nibble_be(&mut b, (c as u8) - b'0');
        }
    }
    write_nibble_be(&mut b, end & 0xF); // terminate BCD
}

// string_to_bcd_slice_le converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Little Endian order
// (first digit in the low nibble, second - high). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
pub fn string_to_bcd_slice_le(arr: &mut [u8], s: &str, end: u8) {
    let mut b = make_nibble_array_builder(arr);
    for c in s.chars() {
        if c >= '0' && c <= '9' {
            write_nibble_le(&mut b, (c as u8) - b'0');
        }
    }
    write_nibble_le(&mut b, end & 0xF); // terminate BCD
}

// bcd_to_string_be returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned string is allocated with allocator, so the caller must delete it.
pub fn bcd_to_string_be(bcd: &[u8]) -> String {
    let mut out = vec![0u8; bcd.len() * 2];
    let mut out_len: usize = 0;

    for d in bcd {
        let (high, low) = (*d >> 4, *d & 0xF);

        // Decode high.
        if high > 9 {
            break;
        }
        out[out_len] = high + b'0';
        out_len += 1;

        // Decode low.
        if low > 9 {
            break;
        }
        out[out_len] = low + b'0';
        out_len += 1;
    }

    String::from_utf8(out[..out_len].to_vec()).expect("BCD digits are ASCII")
}

// bcd_to_bytes_be converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned slice is allocated with allocator, so the caller must delete it.
pub fn bcd_to_bytes_be(bcd: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; bcd.len() * 2];
    let mut out_len: usize = 0;

    for d in bcd {
        let (high, low) = (*d >> 4, *d & 0xF);

        // Decode high.
        if high > 9 {
            break;
        }
        out[out_len] = high + b'0';
        out_len += 1;

        // Decode low.
        if low > 9 {
            break;
        }
        out[out_len] = low + b'0';
        out_len += 1;
    }

    out[..out_len].to_vec()
}

// bcd_to_string_le returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Little Endian
// (first digit in the LSB nibble, second - MSB).
// The returned string is allocated with allocator, so the caller must delete it.
pub fn bcd_to_string_le(bcd: &[u8]) -> String {
    let mut out = vec![0u8; bcd.len() * 2];
    let mut out_len: usize = 0;

    for d in bcd {
        let (low, high) = (*d >> 4, *d & 0xF);

        // Decode high.
        if high > 9 {
            break;
        }
        out[out_len] = high + b'0';
        out_len += 1;

        // Decode low.
        if low > 9 {
            break;
        }
        out[out_len] = low + b'0';
        out_len += 1;
    }

    String::from_utf8(out[..out_len].to_vec()).expect("BCD digits are ASCII")
}

// bcd_to_bytes_le converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Little
// Endian (first digit in the LSB nibble, second - MSB).
// The returned slice is allocated with allocator, so the caller must delete it.
pub fn bcd_to_bytes_le(bcd: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; bcd.len() * 2];
    let mut out_len: usize = 0;

    for d in bcd {
        let (low, high) = (*d >> 4, *d & 0xF);

        // Decode high.
        if high > 9 {
            break;
        }
        out[out_len] = high + b'0';
        out_len += 1;

        // Decode low.
        if low > 9 {
            break;
        }
        out[out_len] = low + b'0';
        out_len += 1;
    }

    out[..out_len].to_vec()
}
