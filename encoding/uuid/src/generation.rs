// UUID generation for versions 1, 4, 6, 7 and 8.

use crate::common::identifier_from_u128_be;
use crate::common::random_fill;
use crate::common::stamp;
use crate::common::BIG_CLOCK_ERROR;
use crate::common::GREGORIAN_TO_UNIX_OFFSET;
use crate::common::VERSION_7_BIG_COUNTER_ERROR;
use crate::common::VERSION_7_COUNTER_SHIFT;
use crate::common::VERSION_7_EARLY_TIME_ERROR;
use crate::common::VERSION_7_TIME_SHIFT;
use crate::hash;
use crate::stamping::stamp_v8_slice;
use crate::time::now;
use crate::time::to_unix_nanoseconds;
use crate::time::Time;
use crate::Algorithm;
use crate::Identifier;

/// Generates a version 1 UUID.
/// `clock_seq` is the clock sequence that must be initialized to a random number once in the lifetime of a system. `node` is an optional 48-bit spatially unique identifier, normally the IEEE 802 address; if none is provided, 47 random bits are used with the multicast bit set as RFC 9562 §6.10 requires. `timestamp` is the time to encode, or `None` to use the current time.
pub fn generate_v1(clock_seq: u16, node: Option<[u8; 6]>, timestamp: Option<Time>) -> Identifier {
    let t = gregorian_intervals(timestamp);
    let time_fields = ((t & 0xFFFF_FFFF) << 96) | (((t >> 32) & 0xFFFF) << 80) | ((t >> 48) << 64);
    return generate_gregorian(time_fields, 1, Some(clock_seq), node);
}

/// Generates a version 4 UUID.
/// The UUID is pseudorandom except for the six predetermined version and variant bits.
pub fn generate_v4() -> Identifier {
    let mut result: Identifier = [0u8; 16];
    random_fill(&mut result);
    return stamp(result, 4);
}

/// Generates a version 6 UUID.
/// `clock_seq` is the version 1 clock sequence, now optional; if unspecified it is replaced with random bits. `node` is an optional 48-bit spatially unique identifier; if none is provided, 47 random bits are used with the multicast bit set as RFC 9562 §6.10 requires. `timestamp` is the time to encode, or `None` to use the current time.
pub fn generate_v6(
    clock_seq: Option<u16>,
    node: Option<[u8; 6]>,
    timestamp: Option<Time>,
) -> Identifier {
    let t = gregorian_intervals(timestamp);
    let time_fields = ((t >> 12) << 80) | ((t & 0x0FFF) << 64);
    return generate_gregorian(time_fields, 6, clock_seq, node);
}

/// Generates a basic version 7 UUID.
/// The UUID is pseudorandom except for the six predetermined version and variant bits and a 48-bit millisecond timestamp. It is designed to sort by time, since its highest bits come from the timestamp at creation.
/// `timestamp` must not be earlier than 1970-01-01, or `None` selects the current time.
pub fn generate_v7_basic(timestamp: Option<Time>) -> Identifier {
    let milliseconds = unix_milliseconds(timestamp);
    let mut result = identifier_from_u128_be(milliseconds << VERSION_7_TIME_SHIFT);
    random_fill(&mut result[6..]);
    return stamp(result, 7);
}

/// Generates a version 7 UUID with an incremented 12-bit counter.
/// `counter` cannot exceed 4,095 (`0xFFF`). The UUID is pseudorandom except for the predetermined version and variant bits, the 48-bit millisecond timestamp, and the 12 bits of counter state. `timestamp` must not be earlier than 1970-01-01, or `None` selects the current time.
pub fn generate_v7_with_counter(counter: u16, timestamp: Option<Time>) -> Identifier {
    assert!(counter <= 0x0FFF, "{}", VERSION_7_BIG_COUNTER_ERROR);
    let milliseconds = unix_milliseconds(timestamp);
    let value =
        (milliseconds << VERSION_7_TIME_SHIFT) | ((counter as u128) << VERSION_7_COUNTER_SHIFT);
    let mut result = identifier_from_u128_be(value);
    random_fill(&mut result[8..]);
    return stamp(result, 7);
}

/// Generates a basic version 7 UUID.
/// Use [`generate_v7_with_counter`] for the counter form.
pub fn generate_v7(timestamp: Option<Time>) -> Identifier {
    return generate_v7_basic(timestamp);
}

/// Generates a version 8 UUID by hashing a namespace and byte-slice name with a selected hash algorithm.
/// The namespace can be any [`Identifier`], including the provided `Namespace_*` constants. The algorithm must produce a digest of at least 128 bits, per RFC 9562.
pub fn generate_v8_hash_bytes(
    namespace: Identifier,
    name: &[u8],
    algorithm: Algorithm,
) -> Identifier {
    assert!(
        hash::digest_size(algorithm) >= 16,
        "Per RFC 9562, the hashing algorithm used must generate a digest of 128 bits or larger."
    );

    let mut digest = [0u8; hash::MAX_DIGEST_SIZE];
    let mut context = hash::empty_context();
    hash::init(&mut context, algorithm);
    hash::update(&mut context, &namespace[..]);
    hash::update(&mut context, name);
    hash::finalize(&mut context, &mut digest);
    return stamp_v8_slice(&digest[..]);
}

/// Generates a version 8 UUID by hashing a namespace and string name with a selected hash algorithm.
/// The namespace can be any [`Identifier`], including the provided `Namespace_*` constants. The algorithm must produce a digest of at least 128 bits, per RFC 9562.
pub fn generate_v8_hash_string(
    namespace: Identifier,
    name: &str,
    algorithm: Algorithm,
) -> Identifier {
    return generate_v8_hash_bytes(namespace, name.as_bytes(), algorithm);
}

/// Generates a version 8 UUID by hashing a namespace and string name with a selected hash algorithm.
/// Use [`generate_v8_hash_bytes`] for byte-slice names.
pub fn generate_v8_hash(namespace: Identifier, name: &str, algorithm: Algorithm) -> Identifier {
    return generate_v8_hash_string(namespace, name, algorithm);
}

// generate_gregorian builds a version-specific Gregorian UUID from the already-positioned 128-bit time fields, randomizing or copying the clock sequence and node fields before stamping version and variant bits.
fn generate_gregorian(
    time_fields: u128,
    version: u8,
    clock_seq: Option<u16>,
    node: Option<[u8; 6]>,
) -> Identifier {
    let mut result = identifier_from_u128_be(time_fields);

    match clock_seq {
        Some(realized_clock_seq) => {
            assert!(realized_clock_seq <= 0x3FFF, "{}", BIG_CLOCK_ERROR);
            result[8] = (realized_clock_seq >> 8) as u8;
            result[9] = realized_clock_seq as u8;
        }
        None => {
            random_fill(&mut result[8..10]);
        }
    }

    match node {
        Some(realized_node) => {
            let mut i: usize = 0;
            while i < 6 {
                result[10 + i] = realized_node[i];
                i += 1;
            }
        }
        None => {
            random_fill(&mut result[10..16]);
            result[10] |= 0x01;
        }
    }

    return stamp(result, version);
}

// gregorian_intervals converts an optional Unix-nanosecond timestamp into the number of 100-nanosecond intervals since 1582-10-15.
fn gregorian_intervals(timestamp: Option<Time>) -> u128 {
    let time = match timestamp {
        Some(value) => value,
        None => now(),
    };
    let nanoseconds = to_unix_nanoseconds(time);
    let intervals = GREGORIAN_TO_UNIX_OFFSET + floor_div(nanoseconds, 100) as i128;
    return intervals as u128;
}

// unix_milliseconds converts an optional Unix-nanosecond timestamp into milliseconds since 1970-01-01, panicking for negative timestamps as RFC 9562 version 7 requires.
fn unix_milliseconds(timestamp: Option<Time>) -> u128 {
    let time = match timestamp {
        Some(value) => value,
        None => now(),
    };
    let nanoseconds = to_unix_nanoseconds(time);
    assert!(nanoseconds >= 0, "{}", VERSION_7_EARLY_TIME_ERROR);
    return (nanoseconds / 1_000_000) as u128;
}

fn floor_div(x: i64, y: i64) -> i64 {
    let quotient = x / y;
    let remainder = x % y;
    if (remainder > 0 && y < 0) || (remainder < 0 && y > 0) {
        return quotient - 1;
    }
    return quotient;
}
