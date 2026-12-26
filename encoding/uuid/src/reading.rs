// UUID parsing, inspection and timestamp extraction.

use crate::common::identifier_to_u128_be;
use crate::common::Read_Error;
use crate::common::Variant_Type;
use crate::common::EXPECTED_LENGTH;
use crate::common::GREGORIAN_TO_UNIX_OFFSET;
use crate::common::VARIANT_BYTE_INDEX;
use crate::common::VERSION_7_COUNTER_MASK;
use crate::common::VERSION_7_COUNTER_SHIFT;
use crate::common::VERSION_7_TIME_MASK;
use crate::common::VERSION_7_TIME_SHIFT;
use crate::common::VERSION_BYTE_INDEX;
use crate::time::from_nanoseconds;
use crate::time::Time;
use crate::Identifier;

/// Converts a string in the 8-4-4-4-12 format to a UUID.
/// Returns the converted identifier and [`Read_Error::None`], or an all-zero identifier together with the error on failure. Separators are checked before hexadecimal digits, and only exact-length inputs are accepted.
pub fn read(string: &str) -> (Identifier, Read_Error) {
    return read_bytes(string.as_bytes());
}

// read_bytes is the byte-level implementation shared by `read` and the exhaustive every-byte test.
pub(crate) fn read_bytes(bytes: &[u8]) -> (Identifier, Read_Error) {
    // Only exact-length strings are acceptable.
    if bytes.len() != EXPECTED_LENGTH {
        return ([0u8; 16], Read_Error::Invalid_Length);
    }

    // Check ahead to see if the separators are in the right places.
    if bytes[8] != b'-' || bytes[13] != b'-' || bytes[18] != b'-' || bytes[23] != b'-' {
        return ([0u8; 16], Read_Error::Invalid_Separator);
    }

    let mut id: Identifier = [0u8; 16];
    let mut index: usize = 0;
    let mut octet_index: usize = 0;
    let chunks: [usize; 5] = [8, 4, 4, 4, 12];

    for chunk in chunks {
        let mut i = index;
        while i < index + chunk {
            let high = read_nibble(bytes[i]);
            let low = read_nibble(bytes[i + 1]);

            if (high | low) > 0x0F {
                return ([0u8; 16], Read_Error::Invalid_Hexadecimal);
            }

            id[octet_index] = low | (high << 4);
            octet_index += 1;
            i += 2;
        }
        index += chunk + 1;
    }

    return (id, Read_Error::None);
}

// read_nibble converts an ASCII hexadecimal digit to its 4-bit value, or returns 0xFF for a non-hexadecimal byte.
fn read_nibble(nibble: u8) -> u8 {
    match nibble {
        b'0'..=b'9' => return nibble - b'0',
        b'A'..=b'F' => return nibble - b'A' + 10,
        b'a'..=b'f' => return nibble - b'a' + 10,
        _ => return 0xFF,
    }
}

/// Returns the version number from the version nibble of a UUID.
pub fn version(id: Identifier) -> usize {
    return ((id[VERSION_BYTE_INDEX] >> 4) & 0x0F) as usize;
}

/// Returns the [`Variant_Type`] encoded in the variant bits of a UUID.
pub fn variant(id: Identifier) -> Variant_Type {
    let byte = id[VARIANT_BYTE_INDEX];
    if byte & 0x80 == 0 {
        return Variant_Type::Reserved_Apollo_NCS;
    }
    if byte & 0xC0 == 0x80 {
        return Variant_Type::RFC_4122;
    }
    if byte & 0xE0 == 0xC0 {
        return Variant_Type::Reserved_Microsoft_COM;
    }
    return Variant_Type::Reserved_Future;
}

/// Returns the 14-bit clock sequence field of a version 1 or version 6 UUID.
pub fn clock_seq(id: Identifier) -> u16 {
    let high = (id[8] & 0x3F) as u16;
    let low = id[9] as u16;
    return low | (high << 8);
}

/// Returns the 48-bit node field of a version 1 or version 6 UUID.
pub fn node(id: Identifier) -> [u8; 6] {
    return [id[10], id[11], id[12], id[13], id[14], id[15]];
}

/// Returns the raw timestamp of a version 1 UUID in 100-nanosecond intervals since 1582-10-15.
pub fn raw_time_v1(id: Identifier) -> u64 {
    let t = identifier_to_u128_be(id);
    let low = (t >> 96) as u64;
    let mid = ((t >> 80) & 0xFFFF) as u64;
    let high = ((t >> 64) & 0x0FFF) as u64;
    return low | (mid << 32) | (high << 48);
}

/// Returns the timestamp of a version 1 UUID and whether it falls within [`Time`]'s range (1677-09-21 to 2262-04-11).
/// When the timestamp is out of range, the returned time is `Time { _nsec: 0 }` and the boolean is false; [`raw_time_v1`] still reads it.
pub fn time_v1(id: Identifier) -> (Time, bool) {
    let raw = raw_time_v1(id) as i128;
    let nanoseconds = (raw - GREGORIAN_TO_UNIX_OFFSET) * 100;
    return to_time(nanoseconds);
}

/// Returns the raw timestamp of a version 6 UUID in 100-nanosecond intervals since 1582-10-15.
pub fn raw_time_v6(id: Identifier) -> u64 {
    let t = identifier_to_u128_be(id);
    return (((t >> 80) << 12) | ((t >> 64) & 0x0FFF)) as u64;
}

/// Returns the timestamp of a version 6 UUID and whether it falls within [`Time`]'s range (1677-09-21 to 2262-04-11).
/// When the timestamp is out of range, the returned time is `Time { _nsec: 0 }` and the boolean is false; [`raw_time_v6`] still reads it.
pub fn time_v6(id: Identifier) -> (Time, bool) {
    let raw = raw_time_v6(id) as i128;
    let nanoseconds = (raw - GREGORIAN_TO_UNIX_OFFSET) * 100;
    return to_time(nanoseconds);
}

/// Returns the raw timestamp of a version 7 UUID in milliseconds since the Unix epoch.
pub fn raw_time_v7(id: Identifier) -> u64 {
    let t = identifier_to_u128_be(id);
    let time_bits = t & VERSION_7_TIME_MASK;
    return (time_bits >> VERSION_7_TIME_SHIFT) as u64;
}

/// Returns the timestamp of a version 7 UUID and whether it falls within [`Time`]'s range (1677-09-21 to 2262-04-11).
/// When the timestamp is out of range, the returned time is `Time { _nsec: 0 }` and the boolean is false; [`raw_time_v7`] still reads it.
pub fn time_v7(id: Identifier) -> (Time, bool) {
    let nanoseconds = (raw_time_v7(id) as i128) * 1_000_000;
    return to_time(nanoseconds);
}

/// Returns the 12-bit counter value of a version 7 UUID.
/// The UUID must have been generated with a counter; otherwise these bits are random.
pub fn counter_v7(id: Identifier) -> u16 {
    let t = identifier_to_u128_be(id);
    let counter_bits = t & VERSION_7_COUNTER_MASK;
    return (counter_bits >> VERSION_7_COUNTER_SHIFT) as u16;
}

// to_time checks the representable i64 nanosecond range before constructing a Time, returning the zero Time and false when outside it.
fn to_time(nanoseconds: i128) -> (Time, bool) {
    let minimum = i64::MIN as i128;
    let maximum = i64::MAX as i128;
    if nanoseconds < minimum || nanoseconds > maximum {
        return (Time { _nsec: 0 }, false);
    }
    return (from_nanoseconds(nanoseconds as i64), true);
}
