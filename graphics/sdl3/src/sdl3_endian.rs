use crate::*;

/// SDL constant `LIL_ENDIAN`.
pub const LIL_ENDIAN: i32 = 1234;

/// SDL constant `BIG_ENDIAN`.
pub const BIG_ENDIAN: i32 = 4321;

/// SDL constant `BYTEORDER`.
#[cfg(target_endian = "little")]
pub const BYTEORDER: i32 = 1234;
/// SDL constant `BYTEORDER`.
#[cfg(target_endian = "big")]
pub const BYTEORDER: i32 = 4321;

/// Unconditionally byte-swaps a 16-bit value.
pub fn Swap16(x: u16) -> u16 {
    return x.swap_bytes();
}
/// Unconditionally byte-swaps a 32-bit value.
pub fn Swap32(x: u32) -> u32 {
    return x.swap_bytes();
}
/// Unconditionally byte-swaps a 64-bit value.
pub fn Swap64(x: u64) -> u64 {
    return x.swap_bytes();
}
/// Unconditionally byte-swaps the bit pattern of a 32-bit float.
pub fn SwapFloat(x: f32) -> f32 {
    return f32::from_bits(x.to_bits().swap_bytes());
}
/// Converts a little-endian 16-bit value to native byte order.
pub fn Swap16LE(x: u16) -> u16 {
    #[cfg(target_endian = "little")]
    {
        return x;
    }
    #[cfg(target_endian = "big")]
    {
        return Swap16(x);
    }
}
/// Converts a little-endian 32-bit value to native byte order.
pub fn Swap32LE(x: u32) -> u32 {
    #[cfg(target_endian = "little")]
    {
        return x;
    }
    #[cfg(target_endian = "big")]
    {
        return Swap32(x);
    }
}
/// Converts a little-endian 64-bit value to native byte order.
pub fn Swap64LE(x: u64) -> u64 {
    #[cfg(target_endian = "little")]
    {
        return x;
    }
    #[cfg(target_endian = "big")]
    {
        return Swap64(x);
    }
}
/// Converts a little-endian float to native byte order.
pub fn SwapFloatLE(x: f32) -> f32 {
    #[cfg(target_endian = "little")]
    {
        return x;
    }
    #[cfg(target_endian = "big")]
    {
        return SwapFloat(x);
    }
}
/// Converts a big-endian 16-bit value to native byte order.
pub fn Swap16BE(x: u16) -> u16 {
    #[cfg(target_endian = "little")]
    {
        return Swap16(x);
    }
    #[cfg(target_endian = "big")]
    {
        return x;
    }
}
/// Converts a big-endian 32-bit value to native byte order.
pub fn Swap32BE(x: u32) -> u32 {
    #[cfg(target_endian = "little")]
    {
        return Swap32(x);
    }
    #[cfg(target_endian = "big")]
    {
        return x;
    }
}
/// Converts a big-endian 64-bit value to native byte order.
pub fn Swap64BE(x: u64) -> u64 {
    #[cfg(target_endian = "little")]
    {
        return Swap64(x);
    }
    #[cfg(target_endian = "big")]
    {
        return x;
    }
}
/// Converts a big-endian float to native byte order.
pub fn SwapFloatBE(x: f32) -> f32 {
    #[cfg(target_endian = "little")]
    {
        return SwapFloat(x);
    }
    #[cfg(target_endian = "big")]
    {
        return x;
    }
}
