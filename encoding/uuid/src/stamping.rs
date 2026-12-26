// Stamping arbitrary data as version 8 UUIDs.

use crate::common::stamp;
use crate::Identifier;

/// Stamps a 128-bit integer as a valid version 8 UUID.
/// Per the specification, all version 8 UUIDs are for experimental or vendor-specific purposes; this allows converting arbitrary data into custom UUIDs.
pub fn stamp_v8_int(integer: u128) -> Identifier {
    return stamp(integer.to_be_bytes(), 8);
}

/// Stamps an array of 16 bytes as a valid version 8 UUID.
/// Per the specification, all version 8 UUIDs are for experimental or vendor-specific purposes; this allows converting arbitrary data into custom UUIDs.
pub fn stamp_v8_array(array: [u8; 16]) -> Identifier {
    return stamp(array, 8);
}

/// Stamps a slice of bytes as a valid version 8 UUID.
/// If the slice is shorter than 16 bytes, only the available data is used and the remaining bytes are zero. If it is longer than 16 bytes, only the first 16 bytes are used. The underlying slice is not modified.
pub fn stamp_v8_slice(slice: &[u8]) -> Identifier {
    let mut result: Identifier = [0u8; 16];
    let mut limit = slice.len();
    if limit > 16 {
        limit = 16;
    }
    let mut i: usize = 0;
    while i < limit {
        result[i] = slice[i];
        i += 1;
    }
    return stamp(result, 8);
}

/// Stamps a slice of bytes as a valid version 8 UUID.
/// Use [`stamp_v8_int`] or [`stamp_v8_array`] for the integer and fixed-array forms.
pub fn stamp_v8(slice: &[u8]) -> Identifier {
    return stamp_v8_slice(slice);
}
