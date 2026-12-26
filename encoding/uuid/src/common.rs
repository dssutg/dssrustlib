// Shared types, constants, namespace identifiers and private helpers for the UUID implementation.

/// A RFC 4122 universally unique identifier, stored as 16 bytes in network (big-endian) order.
pub type Identifier = [u8; 16];

/// The byte length of the textual 8-4-4-4-12 UUID representation.
pub const EXPECTED_LENGTH: usize = 8 + 4 + 4 + 4 + 12 + 4;

/// The index of the byte containing the version nibble in an identifier.
pub const VERSION_BYTE_INDEX: usize = 6;

/// The index of the byte containing the variant bits in an identifier.
pub const VARIANT_BYTE_INDEX: usize = 8;

/// The number of 100-nanosecond intervals between 1582-10-15 and 1970-01-01.
pub(crate) const GREGORIAN_TO_UNIX_OFFSET: i128 = 141427 * 24 * 60 * 60 * 1000 * 1000 * 10;

/// Mask selecting the 48-bit millisecond timestamp of a version 7 UUID.
pub const VERSION_7_TIME_MASK: u128 = 0xffff_ffff_ffff_0000_0000_0000_0000_0000;

/// Bit position of the 48-bit timestamp within a version 7 UUID.
pub const VERSION_7_TIME_SHIFT: u32 = 80;

/// Mask selecting the 12-bit counter field of a version 7 UUID.
pub const VERSION_7_COUNTER_MASK: u128 = 0x0000_0000_0000_0fff_0000_0000_0000_0000;

/// Bit position of the 12-bit counter field within a version 7 UUID.
pub const VERSION_7_COUNTER_SHIFT: u32 = 64;

/// Panic message when the runtime random source is not cryptographic.
pub(crate) const NO_CSPRNG_ERROR: &str =
    "The context random generator is not cryptographic. See the documentation for an example of how to set one up.";

/// Panic message for a clock sequence larger than 14 bits.
pub(crate) const BIG_CLOCK_ERROR: &str =
    "The clock sequence can only hold 14 bits of data, therefore no number greater than 16,383 (0x3FFF).";

/// Panic message for a version 7 counter larger than 12 bits.
pub(crate) const VERSION_7_BIG_COUNTER_ERROR: &str =
    "This implementation of the version 7 UUID counter can only hold 12 bits of data, therefore no number greater than 4,095 (0xFFF).";

/// Panic message for a version 7 timestamp before the Unix epoch.
pub(crate) const VERSION_7_EARLY_TIME_ERROR: &str =
    "The version 7 UUID timestamp counts milliseconds since 1970-01-01, therefore no time before then.";

/// The error result of [`read`](crate::read).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read_Error {
    /// The string is a valid UUID and no error occurred.
    None,
    /// The string was not exactly [`EXPECTED_LENGTH`] bytes long.
    Invalid_Length,
    /// A character outside the hexadecimal alphabet was found.
    Invalid_Hexadecimal,
    /// One of the four separators was missing or in the wrong position.
    Invalid_Separator,
}

/// The variant type encoded by the top bits of byte 8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant_Type {
    /// No variant bits are set (not returned by [`variant`](crate::variant)).
    Unknown,
    /// Apollo NCS compatibility variant, bit pattern `0b0xx`.
    Reserved_Apollo_NCS,
    /// RFC 4122/9562 variant, bit pattern `0b10x`.
    RFC_4122,
    /// Microsoft COM compatibility variant, bit pattern `0b110`.
    Reserved_Microsoft_COM,
    /// Reserved for future variants, bit pattern `0b111`.
    Reserved_Future,
}

/// Namespace identifier for fully-qualified domain names.
pub const Namespace_DNS: Identifier = [
    0x6b, 0xa7, 0xb8, 0x10, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

/// Namespace identifier for URLs.
pub const Namespace_URL: Identifier = [
    0x6b, 0xa7, 0xb8, 0x11, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

/// Namespace identifier for ISO object identifiers (OIDs).
pub const Namespace_OID: Identifier = [
    0x6b, 0xa7, 0xb8, 0x12, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

/// Namespace identifier for X.500 distinguished names.
pub const Namespace_X500: Identifier = [
    0x6b, 0xa7, 0xb8, 0x14, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

// stamp sets the version nibble and RFC 4122 variant bits on an identifier.
pub(crate) fn stamp(id: Identifier, version: u8) -> Identifier {
    let mut result = id;
    result[VERSION_BYTE_INDEX] = (result[VERSION_BYTE_INDEX] & 0x0F) | (version << 4);
    result[VARIANT_BYTE_INDEX] = (result[VARIANT_BYTE_INDEX] & 0x3F) | 0x80;
    return result;
}

pub(crate) fn identifier_from_u128_be(value: u128) -> Identifier {
    return value.to_be_bytes();
}

pub(crate) fn identifier_to_u128_be(id: Identifier) -> u128 {
    return u128::from_be_bytes(id);
}

// random_fill fills `bytes` with random data from the OS-backed source.
pub(crate) fn random_fill(bytes: &mut [u8]) {
    random_fill_impl(bytes);
    return;
}

#[allow(dead_code)]
fn csp_rng_error_message() -> &'static str {
    return NO_CSPRNG_ERROR;
}

#[cfg(unix)]
fn random_fill_impl(bytes: &mut [u8]) {
    use std::fs::File;
    use std::io::Read;

    if bytes.is_empty() {
        return;
    }

    let mut file = match File::open("/dev/urandom") {
        Ok(file) => file,
        Err(_) => panic!("{}", NO_CSPRNG_ERROR),
    };

    let mut offset: usize = 0;
    while offset < bytes.len() {
        let result = file.read(&mut bytes[offset..]);
        match result {
            Ok(0) => panic!("The random generator failed to fill the UUID."),
            Ok(n) => offset += n,
            Err(err) => {
                if err.kind() == std::io::ErrorKind::Interrupted {
                    // Retry an interrupted read.
                } else {
                    panic!("The random generator failed to fill the UUID.");
                }
            }
        }
    }
    return;
}

#[cfg(windows)]
fn random_fill_impl(bytes: &mut [u8]) {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(
            h_algorithm: *mut std::ffi::c_void,
            pb_buffer: *mut u8,
            cb_buffer: u32,
            dw_flags: u32,
        ) -> i32;
    }

    if bytes.is_empty() {
        return;
    }

    let mut offset = 0usize;
    while offset < bytes.len() {
        let remaining = bytes.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                bytes[offset..].as_mut_ptr(),
                chunk,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status != 0 {
            panic!("The random generator failed to fill the UUID.");
        }
        offset += chunk as usize;
    }
    return;
}

#[cfg(not(any(unix, windows)))]
fn random_fill_impl(bytes: &mut [u8]) {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher;
    use std::hash::Hasher;

    // On targets without `/dev/urandom`, this portable fallback mixes fresh standard-library OS-seeded RandomState keys with the process id, current time and a block counter. Its output quality is only as good as the standard library's RandomState seeding on that target.
    let mut offset: usize = 0;
    let mut block: u64 = 0;
    while offset < bytes.len() {
        let state = RandomState::new();
        let mut hasher = state.build_hasher();
        hasher.write_u64(block);
        hasher.write_u64(std::process::id() as u64);
        hasher.write_u128(super::time::now()._nsec as u128 ^ (block as u128).wrapping_shl(64));
        let word = hasher.finish();
        let word_bytes = word.to_le_bytes();
        let mut i: usize = 0;
        while i < 8 && offset < bytes.len() {
            bytes[offset] = word_bytes[i];
            offset += 1;
            i += 1;
        }
        block = block.wrapping_add(1);
    }
    return;
}
