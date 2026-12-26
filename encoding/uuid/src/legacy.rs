//! Versions 3 and 5 UUID generation, both of which use legacy (MD5 and SHA-1) hashes that are no longer considered secure.

pub use crate::Identifier;
pub use crate::VARIANT_BYTE_INDEX;
pub use crate::VERSION_BYTE_INDEX;

use crate::hash;
use crate::Algorithm;

/// Generates a version 3 UUID from a namespace and byte-slice name using MD5.
/// The namespace can be any [`Identifier`], including the `Namespace_*` constants from the crate root.
pub fn generate_v3_bytes(namespace: Identifier, name: &[u8]) -> Identifier {
    let mut context = hash::empty_context();
    hash::init(&mut context, Algorithm::Insecure_MD5);
    hash::update(&mut context, &namespace[..]);
    hash::update(&mut context, name);

    let mut result: Identifier = [0u8; 16];
    hash::finalize(&mut context, &mut result);
    result[VERSION_BYTE_INDEX] &= 0x0F;
    result[VERSION_BYTE_INDEX] |= 0x30;
    result[VARIANT_BYTE_INDEX] &= 0x3F;
    result[VARIANT_BYTE_INDEX] |= 0x80;
    return result;
}

/// Generates a version 3 UUID from a namespace and string name using MD5.
/// The namespace can be any [`Identifier`], including the `Namespace_*` constants from the crate root.
pub fn generate_v3_string(namespace: Identifier, name: &str) -> Identifier {
    return generate_v3_bytes(namespace, name.as_bytes());
}

/// Generates a version 3 UUID from a namespace and string name using MD5.
/// Use [`generate_v3_bytes`] for byte-slice names.
pub fn generate_v3(namespace: Identifier, name: &str) -> Identifier {
    return generate_v3_string(namespace, name);
}

/// Generates a version 5 UUID from a namespace and byte-slice name using SHA-1.
/// The namespace can be any [`Identifier`], including the `Namespace_*` constants from the crate root.
pub fn generate_v5_bytes(namespace: Identifier, name: &[u8]) -> Identifier {
    let mut context = hash::empty_context();
    hash::init(&mut context, Algorithm::Insecure_SHA1);
    hash::update(&mut context, &namespace[..]);
    hash::update(&mut context, name);

    let mut digest = [0u8; 20];
    hash::finalize(&mut context, &mut digest);
    let mut result: Identifier = [0u8; 16];
    let mut i: usize = 0;
    while i < 16 {
        result[i] = digest[i];
        i += 1;
    }
    result[VERSION_BYTE_INDEX] &= 0x0F;
    result[VERSION_BYTE_INDEX] |= 0x50;
    result[VARIANT_BYTE_INDEX] &= 0x3F;
    result[VARIANT_BYTE_INDEX] |= 0x80;
    return result;
}

/// Generates a version 5 UUID from a namespace and string name using SHA-1.
/// The namespace can be any [`Identifier`], including the `Namespace_*` constants from the crate root.
pub fn generate_v5_string(namespace: Identifier, name: &str) -> Identifier {
    return generate_v5_bytes(namespace, name.as_bytes());
}

/// Generates a version 5 UUID from a namespace and string name using SHA-1.
/// Use [`generate_v5_bytes`] for byte-slice names.
pub fn generate_v5(namespace: Identifier, name: &str) -> Identifier {
    return generate_v5_string(namespace, name);
}
