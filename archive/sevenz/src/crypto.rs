//! 7-Zip AES-256 key derivation, key cache and CBC helpers.
//! The AES block cipher and SHA-256 implementations are inlined under `deps`.

#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::common::{Error, General_Error, SevenZ_Error, AES_POWER_MAX};
use crate::deps::aes::aes;
use crate::deps::sha2::sha2;

/// AES-256 key length in bytes.
pub const AES_KEY_SIZE: usize = 32;
/// AES block length in bytes.
pub const AES_BLOCK_SIZE: usize = 16;
/// Largest salt stored in an AES coder's properties.
pub const AES_SALT_MAX: usize = 16;
/// Largest IV stored in an AES coder's properties.
pub const AES_IV_MAX: usize = 16;
/// The raw-key power value marking an unhashed key.
pub const AES_POWER_RAW: i32 = 0x3F;
/// Number of cached derived keys in a key cache.
pub const KEY_CACHE_SIZE: usize = 4;
/// Bytes used by the UTF-16 escaping scheme.
pub const ESCAPE_BASE: u32 = 0xEF00;
/// First escaped UTF-16 code unit.
pub const ESCAPE_FIRST: u32 = 0xEF80;
/// Last escaped UTF-16 code unit.
pub const ESCAPE_LAST: u32 = 0xEFFF;

/// Writes a little-endian 16-bit value.
pub fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.push(value as u8);
    out.push((value >> 8) as u8);
    return;
}

/// Writes a little-endian 32-bit value.
pub fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.push(value as u8);
    out.push((value >> 8) as u8);
    out.push((value >> 16) as u8);
    out.push((value >> 24) as u8);
    return;
}

/// Writes a little-endian 64-bit value.
pub fn put_u64(out: &mut Vec<u8>, value: u64) {
    put_u32(out, value as u32);
    put_u32(out, (value >> 32) as u32);
    return;
}

/// Reads a little-endian 16-bit value from `data` at `pos`.
pub fn get_u16(data: &[u8], pos: usize) -> u16 {
    return (data[pos] as u16) | ((data[pos + 1] as u16) << 8);
}

/// Reads a little-endian 32-bit value from `data` at `pos`.
pub fn get_u32(data: &[u8], pos: usize) -> u32 {
    return (data[pos] as u32)
        | ((data[pos + 1] as u32) << 8)
        | ((data[pos + 2] as u32) << 16)
        | ((data[pos + 3] as u32) << 24);
}

/// Reads a little-endian 64-bit value from `data` at `pos`.
pub fn get_u64(data: &[u8], pos: usize) -> u64 {
    return (get_u32(data, pos) as u64) | ((get_u32(data, pos + 4) as u64) << 32);
}

/// Zeroes `data` and passes it through `black_box` so the stores are not elided in ordinary optimisation builds.
pub fn zero_bytes(data: &mut [u8]) {
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

/// Decodes one UTF-8 rune from `data` starting at `pos`.
pub fn utf8_decode(data: &[u8], pos: usize) -> (u32, usize) {
    if pos >= data.len() {
        return (0xFFFD, 0);
    }
    let b0 = data[pos];
    if b0 < 0x80 {
        return (b0 as u32, 1);
    }
    if b0 & 0xE0 == 0xC0 {
        if pos + 1 >= data.len() {
            return (0xFFFD, 1);
        }
        let b1 = data[pos + 1];
        if b1 & 0xC0 != 0x80 {
            return (0xFFFD, 1);
        }
        let value = ((b0 & 0x1F) as u32) << 6 | (b1 & 0x3F) as u32;
        if value < 0x80 {
            return (0xFFFD, 1);
        }
        return (value, 2);
    }
    if b0 & 0xF0 == 0xE0 {
        if pos + 2 >= data.len() {
            return (0xFFFD, 1);
        }
        let b1 = data[pos + 1];
        let b2 = data[pos + 2];
        if b1 & 0xC0 != 0x80 || b2 & 0xC0 != 0x80 {
            return (0xFFFD, 1);
        }
        let value = ((b0 & 0x0F) as u32) << 12 | ((b1 & 0x3F) as u32) << 6 | (b2 & 0x3F) as u32;
        if value < 0x800 || (value >= 0xD800 && value < 0xE000) {
            return (0xFFFD, 1);
        }
        return (value, 3);
    }
    if b0 & 0xF8 == 0xF0 {
        if pos + 3 >= data.len() {
            return (0xFFFD, 1);
        }
        let b1 = data[pos + 1];
        let b2 = data[pos + 2];
        let b3 = data[pos + 3];
        if b1 & 0xC0 != 0x80 || b2 & 0xC0 != 0x80 || b3 & 0xC0 != 0x80 {
            return (0xFFFD, 1);
        }
        let value = ((b0 & 0x07) as u32) << 18
            | ((b1 & 0x3F) as u32) << 12
            | ((b2 & 0x3F) as u32) << 6
            | (b3 & 0x3F) as u32;
        if value < 0x10000 || value > 0x10FFFF {
            return (0xFFFD, 1);
        }
        return (value, 4);
    }
    return (0xFFFD, 1);
}

/// Appends a path or password as 7z's escaped UTF-16LE, including its terminator.
pub fn append_name(out: &mut Vec<u8>, name: &[u8]) {
    let mut i: usize = 0;
    while i < name.len() {
        let result = utf8_decode(name, i);
        let rune = result.0;
        let count = result.1;
        if (rune == 0xFFFD && count == 1) || (rune >= ESCAPE_FIRST && rune <= ESCAPE_LAST) {
            let mut k: usize = 0;
            while k < count {
                let value = ESCAPE_BASE + name[i + k] as u32;
                put_u16(out, value as u16);
                k += 1;
            }
        } else if rune >= 0x10000 {
            let value = rune - 0x10000;
            put_u16(out, (0xD800 + (value >> 10)) as u16);
            put_u16(out, (0xDC00 + (value & 0x3FF)) as u16);
        } else {
            put_u16(out, rune as u16);
        }
        i += count;
    }
    put_u16(out, 0);
    return;
}

/// Converts a password to its 7z UTF-16LE bytes without the terminator.
pub fn password_utf16(password: &str) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(password.len() * 2 + 2);
    append_name(&mut out, password.as_bytes());
    if out.len() >= 2 {
        out.truncate(out.len() - 2);
    }
    return out;
}

/// One cached derived key.
pub struct Cached_Key {
    password: Vec<u8>,
    salt: [u8; AES_SALT_MAX],
    salt_size: usize,
    power: i32,
    key: [u8; AES_KEY_SIZE],
    valid: bool,
}

impl Default for Cached_Key {
    fn default() -> Self {
        return Cached_Key {
            password: Vec::new(),
            salt: [0u8; AES_SALT_MAX],
            salt_size: 0,
            power: 0,
            key: [0u8; AES_KEY_SIZE],
            valid: false,
        };
    }
}

/// A small ring cache of derived AES keys and the reader/writer's derivation budget.
pub struct Key_Cache {
    /// Cached entries.
    pub entries: [Cached_Key; KEY_CACHE_SIZE],
    /// Next slot to replace.
    pub next: usize,
    /// Number of derivations performed.
    pub derivations: i32,
    /// Maximum derivations; zero means unlimited for internal writer keys.
    pub limit: i32,
}

impl Default for Key_Cache {
    fn default() -> Self {
        return Key_Cache::new(0);
    }
}

impl Key_Cache {
    /// Creates an empty key cache with the given derivation limit.
    pub fn new(limit: i32) -> Key_Cache {
        return Key_Cache {
            entries: [
                Cached_Key::default(),
                Cached_Key::default(),
                Cached_Key::default(),
                Cached_Key::default(),
            ],
            next: 0,
            derivations: 0,
            limit,
        };
    }

    /// Zeros and removes all cached keys.
    pub fn destroy(&mut self) {
        let mut i: usize = 0;
        while i < self.entries.len() {
            self.entries[i].password.clear();
            self.entries[i].key = [0u8; AES_KEY_SIZE];
            self.entries[i].valid = false;
            self.entries[i].salt = [0u8; AES_SALT_MAX];
            self.entries[i].salt_size = 0;
            self.entries[i].power = 0;
            i += 1;
        }
        self.next = 0;
        return;
    }
}

/// Derives a 32-byte AES key and stores it in the cache.
/// The cache returns a hit without consuming the derivation budget; a miss increments the derivation count and fails with `Limit_Exceeded` once the limit is reached.
pub fn aes_key(
    keys: &mut Key_Cache,
    password: &[u8],
    power: i32,
    salt: &[u8],
) -> Result<[u8; AES_KEY_SIZE], Error> {
    let encoded = password_utf16_bytes(password);
    let mut i: usize = 0;
    while i < keys.entries.len() {
        let entry = &keys.entries[i];
        if entry.valid
            && entry.power == power
            && entry.password.len() == encoded.len()
            && slices_equal(&entry.password, &encoded)
            && entry.salt_size == salt.len()
            && slices_equal(&entry.salt[..entry.salt_size], salt)
        {
            return Ok(entry.key);
        }
        i += 1;
    }
    if keys.limit > 0 && keys.derivations >= keys.limit {
        return Err(Error::General(General_Error::Limit_Exceeded));
    }
    keys.derivations += 1;
    let key = match derive_key(power, salt, &encoded) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let slot_index = keys.next;
    keys.next = (keys.next + 1) % KEY_CACHE_SIZE;
    let slot = &mut keys.entries[slot_index];
    zero_bytes(&mut slot.password);
    zero_bytes(&mut slot.key);
    slot.password = encoded;
    slot.salt = [0u8; AES_SALT_MAX];
    let n = if salt.len() > AES_SALT_MAX {
        AES_SALT_MAX
    } else {
        salt.len()
    };
    let mut k: usize = 0;
    while k < n {
        slot.salt[k] = salt[k];
        k += 1;
    }
    slot.salt_size = n;
    slot.power = power;
    slot.key = key;
    slot.valid = true;
    return Ok(key);
}

fn password_utf16_bytes(password: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(password.len() * 2 + 2);
    append_name(&mut out, password);
    if out.len() >= 2 {
        out.truncate(out.len() - 2);
    }
    return out;
}

fn slices_equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Derives a key using 7-Zip's SHA-256 iteration scheme.
pub fn derive_key(power: i32, salt: &[u8], password: &[u8]) -> Result<[u8; AES_KEY_SIZE], Error> {
    let mut key = [0u8; AES_KEY_SIZE];
    if power == AES_POWER_RAW {
        let mut n: usize = 0;
        let mut i: usize = 0;
        while i < salt.len() && n < key.len() {
            key[n] = salt[i];
            n += 1;
            i += 1;
        }
        i = 0;
        while i < password.len() && n < key.len() {
            key[n] = password[i];
            n += 1;
            i += 1;
        }
        return Ok(key);
    }
    if power < 0 || power > AES_POWER_MAX {
        return Err(Error::General(General_Error::Limit_Exceeded));
    }
    let mut buf: Vec<u8> = Vec::with_capacity(salt.len() + password.len() + 8);
    buf.extend_from_slice(salt);
    buf.extend_from_slice(password);
    let counter_pos = buf.len();
    let mut z: usize = 0;
    while z < 8 {
        buf.push(0);
        z += 1;
    }
    let mut ctx = sha2::Context_256::default();
    sha2::init_256(&mut ctx);
    let rounds: u64 = 1u64 << (power as u32);
    let mut round: u64 = 0;
    while round < rounds {
        sha2::update(&mut ctx, &buf);
        let mut c: usize = 0;
        while c < 8 {
            let value = buf[counter_pos + c].wrapping_add(1);
            buf[counter_pos + c] = value;
            if value != 0 {
                break;
            }
            c += 1;
        }
        round += 1;
    }
    sha2::r#final(&mut ctx, &mut key);
    zero_bytes(&mut buf);
    return Ok(key);
}

static FALLBACK_RAND_STATE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

/// Fills `out` with random bytes from the operating system CSPRNG (`/dev/urandom` on Unix, `BCryptGenRandom` on Windows), falling back to a time-seeded PRNG on other targets or if the source fails.
pub fn rand_bytes(out: &mut [u8]) {
    if out.is_empty() {
        return;
    }
    #[cfg(unix)]
    {
        match File::open("/dev/urandom") {
            Ok(mut file) => match file.read_exact(out) {
                Ok(()) => return,
                Err(_) => {}
            },
            Err(_) => {}
        }
    }
    #[cfg(windows)]
    {
        if win_fill_random(out) {
            return;
        }
    }
    let nanos = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as u64,
        Err(_) => 0,
    };
    let mut state = nanos ^ FALLBACK_RAND_STATE.fetch_add(1, Ordering::Relaxed);
    let mut i: usize = 0;
    while i < out.len() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        out[i] = (state >> 56) as u8;
        i += 1;
    }
    return;
}

#[cfg(windows)]
fn win_fill_random(out: &mut [u8]) -> bool {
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

    let mut offset = 0usize;
    while offset < out.len() {
        let remaining = out.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                out[offset..].as_mut_ptr(),
                chunk,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status != 0 {
            return false;
        }
        offset += chunk as usize;
    }
    return true;
}

/// Encrypts one raw AES-256-CBC block sequence with zero padding.
/// `iv` is updated to the last ciphertext block.
pub fn cbc_encrypt_packed(
    key: &[u8; AES_KEY_SIZE],
    iv: &mut [u8; AES_BLOCK_SIZE],
    plain: &[u8],
) -> Vec<u8> {
    let mut ctx = aes::Context_ECB::default();
    aes::init_ecb(&mut ctx, key, aes::DEFAULT_IMPLEMENTATION);
    let padded_len = (plain.len() + AES_BLOCK_SIZE - 1) & !(AES_BLOCK_SIZE - 1);
    let mut out: Vec<u8> = vec![0u8; padded_len];
    let mut offset: usize = 0;
    let mut block = [0u8; AES_BLOCK_SIZE];
    while offset < padded_len {
        let mut k: usize = 0;
        while k < AES_BLOCK_SIZE {
            let src_index = offset + k;
            let value = if src_index < plain.len() {
                plain[src_index]
            } else {
                0
            };
            block[k] = value ^ iv[k];
            k += 1;
        }
        let mut dst = [0u8; AES_BLOCK_SIZE];
        aes::encrypt_ecb(&mut ctx, &mut dst, &block);
        let mut j: usize = 0;
        while j < AES_BLOCK_SIZE {
            out[offset + j] = dst[j];
            iv[j] = dst[j];
            j += 1;
        }
        offset += AES_BLOCK_SIZE;
    }
    aes::reset_ecb(&mut ctx);
    zero_bytes(&mut block);
    return out;
}

/// Decrypts a ciphertext that is a multiple of the AES block size with AES-256-CBC. `iv` is updated to the last ciphertext block.
pub fn cbc_decrypt_packed(
    key: &[u8; AES_KEY_SIZE],
    iv: &mut [u8; AES_BLOCK_SIZE],
    data: &[u8],
) -> Result<Vec<u8>, Error> {
    if data.len() % AES_BLOCK_SIZE != 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let mut ctx = aes::Context_ECB::default();
    aes::init_ecb(&mut ctx, key, aes::DEFAULT_IMPLEMENTATION);
    let mut out: Vec<u8> = vec![0u8; data.len()];
    let mut offset: usize = 0;
    while offset < data.len() {
        let cipher_block = &data[offset..offset + AES_BLOCK_SIZE];
        let mut plain_block = [0u8; AES_BLOCK_SIZE];
        aes::decrypt_ecb(&mut ctx, &mut plain_block, cipher_block);
        let mut k: usize = 0;
        while k < AES_BLOCK_SIZE {
            out[offset + k] = plain_block[k] ^ iv[k];
            iv[k] = cipher_block[k];
            k += 1;
        }
        offset += AES_BLOCK_SIZE;
    }
    aes::reset_ecb(&mut ctx);
    return Ok(out);
}

/// Builds an AES coder's properties: power and optional salt and IV.
/// Returns the number of bytes written into `out`.
pub fn aes_properties(out: &mut [u8], power: i32, salt: &[u8], iv: &[u8]) -> usize {
    let mut b0 = power as u8;
    let mut b1: u8 = 0;
    if salt.len() > 0 {
        b0 |= 0x80;
        b1 |= ((salt.len() - 1) as u8) << 4;
    }
    if iv.len() > 0 {
        b0 |= 0x40;
        b1 |= (iv.len() - 1) as u8;
    }
    out[0] = b0;
    out[1] = b1;
    let mut size: usize = 2;
    let mut i: usize = 0;
    while i < salt.len() {
        out[size] = salt[i];
        size += 1;
        i += 1;
    }
    i = 0;
    while i < iv.len() {
        out[size] = iv[i];
        size += 1;
        i += 1;
    }
    return size;
}

/// Writes a little-endian u32 into the front of `out`.
pub fn put_u32_slice(out: &mut [u8], value: u32) {
    out[0] = value as u8;
    out[1] = (value >> 8) as u8;
    out[2] = (value >> 16) as u8;
    out[3] = (value >> 24) as u8;
    return;
}

/// Writes a little-endian u64 into the front of `out`.
pub fn put_u64_slice(out: &mut [u8], value: u64) {
    put_u32_slice(&mut out[0..4], value as u32);
    put_u32_slice(&mut out[4..8], (value >> 32) as u32);
    return;
}
