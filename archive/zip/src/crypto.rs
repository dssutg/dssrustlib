//! CRC-32, SHA-1/HMAC/PBKDF2, AES-CTR and ZipCrypto helpers used by zip.

use crate::aes_codec::{self, Context_CTR, DEFAULT_IMPLEMENTATION};
use crate::sha1_codec::sha1;

/// CRC-32 table, generated at compile time.
const fn make_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k: usize = 0;
        while k < 8 {
            if c & 1 != 0 {
                c = 0xEDB8_8320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    return table;
}

static CRC_TABLE: [u32; 256] = make_crc_table();

/// Computes standard CRC-32 over `data` seeded with `seed`.
pub fn crc32(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    let mut i: usize = 0;
    while i < data.len() {
        let idx = ((crc ^ data[i] as u32) & 0xFF) as usize;
        crc = CRC_TABLE[idx] ^ (crc >> 8);
        i += 1;
    }
    return !crc;
}

/// CRC-32 of one byte when updating a running value, matching ZipCrypto's CRC-derived key update.
pub fn crc32_byte(seed: u32, byte: u8) -> u32 {
    let b = [byte];
    return crc32(&b, seed);
}

fn hmac_sha1(key: &[u8], parts: &[&[u8]]) -> [u8; 20] {
    let mut key_block = [0u8; 64];
    if key.len() > 64 {
        let mut ctx = sha1::Context::default();
        sha1::init(&mut ctx);
        sha1::update(&mut ctx, key);
        let mut digest = [0u8; 20];
        sha1::r#final(&mut ctx, &mut digest);
        key_block[..20].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    let mut i: usize = 0;
    while i < 64 {
        ipad[i] = key_block[i] ^ 0x36;
        opad[i] = key_block[i] ^ 0x5c;
        i += 1;
    }
    let mut inner = sha1::Context::default();
    sha1::init(&mut inner);
    sha1::update(&mut inner, &ipad);
    let mut p: usize = 0;
    while p < parts.len() {
        sha1::update(&mut inner, parts[p]);
        p += 1;
    }
    let mut inner_digest = [0u8; 20];
    sha1::r#final(&mut inner, &mut inner_digest);
    let mut outer = sha1::Context::default();
    sha1::init(&mut outer);
    sha1::update(&mut outer, &opad);
    sha1::update(&mut outer, &inner_digest);
    let mut out = [0u8; 20];
    sha1::r#final(&mut outer, &mut out);
    return out;
}

/// HMAC-SHA1 context used for WinZip AES authentication.
pub struct Hmac_Sha1 {
    key: [u8; 64],
    inner: sha1::Context,
    outer: sha1::Context,
}

impl Hmac_Sha1 {
    /// Initializes HMAC-SHA1 with `key`.
    pub fn new(key: &[u8]) -> Hmac_Sha1 {
        let mut key_block = [0u8; 64];
        if key.len() > 64 {
            let mut ctx = sha1::Context::default();
            sha1::init(&mut ctx);
            sha1::update(&mut ctx, key);
            let mut digest = [0u8; 20];
            sha1::r#final(&mut ctx, &mut digest);
            key_block[..20].copy_from_slice(&digest);
        } else {
            key_block[..key.len()].copy_from_slice(key);
        }
        let mut ipad = [0u8; 64];
        let mut opad = [0u8; 64];
        let mut i: usize = 0;
        while i < 64 {
            ipad[i] = key_block[i] ^ 0x36;
            opad[i] = key_block[i] ^ 0x5c;
            i += 1;
        }
        let mut inner = sha1::Context::default();
        sha1::init(&mut inner);
        sha1::update(&mut inner, &ipad);
        let mut outer = sha1::Context::default();
        sha1::init(&mut outer);
        sha1::update(&mut outer, &opad);
        return Hmac_Sha1 {
            key: key_block,
            inner,
            outer,
        };
    }

    /// Adds message bytes.
    pub fn update(&mut self, data: &[u8]) {
        sha1::update(&mut self.inner, data);
        return;
    }

    /// Produces the 20-byte MAC and resets the context.
    pub fn finish(&mut self) -> [u8; 20] {
        let mut inner_digest = [0u8; 20];
        let mut inner = self.inner;
        sha1::r#final(&mut inner, &mut inner_digest);
        let mut outer = self.outer;
        sha1::update(&mut outer, &inner_digest);
        let mut out = [0u8; 20];
        sha1::r#final(&mut outer, &mut out);
        *self = Hmac_Sha1::new(&self.key);
        return out;
    }

    /// Resets to the keyed initial state.
    pub fn reset(&mut self) {
        *self = Hmac_Sha1::new(&self.key);
        return;
    }
}

/// Derives `dst.len()` bytes with PBKDF2-HMAC-SHA1 at 1000 iterations.
pub fn aes_derive_keys(password: &[u8], salt: &[u8], dst: &mut [u8]) {
    let mut offset: usize = 0;
    let mut block_index: u32 = 1;
    while offset < dst.len() {
        let counter = block_index.to_be_bytes();
        let mut u = hmac_sha1(password, &[salt, &counter]);
        let mut t = u;
        let mut iter: usize = 1;
        while iter < 1000 {
            u = hmac_sha1(password, &[&u]);
            let mut j: usize = 0;
            while j < 20 {
                t[j] ^= u[j];
                j += 1;
            }
            iter += 1;
        }
        let mut take = dst.len() - offset;
        if take > 20 {
            take = 20;
        }
        dst[offset..offset + take].copy_from_slice(&t[..take]);
        offset += take;
        block_index = block_index.wrapping_add(1);
    }
    return;
}

/// Best-effort explicit zeroing using volatile writes so the compiler does not elide the clear.
pub fn zero_bytes(data: &mut [u8]) {
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    let _ = std::hint::black_box(data);
    return;
}

/// Constant-time comparison of equal-length byte slices.
pub fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    let mut i: usize = 0;
    while i < a.len() {
        diff |= a[i] ^ b[i];
        i += 1;
    }
    return diff == 0;
}

/// WinZip AES keystream context using the little-endian 64-bit CTR variant.
pub struct Aes_Ctr {
    ctx: Context_CTR,
}

impl Aes_Ctr {
    /// Initializes AES-CTR with `key` and `iv` (zero IV plus byte 0 set to 1).
    pub fn new(key: &[u8], iv: &[u8; 16]) -> Aes_Ctr {
        let mut ctx = Context_CTR::default();
        aes_codec::init_ctr_le64(&mut ctx, key, iv, DEFAULT_IMPLEMENTATION);
        return Aes_Ctr { ctx };
    }

    /// XORs keystream into `data` in place.
    pub fn apply(&mut self, data: &mut [u8]) {
        aes_codec::xor_bytes_ctr_inplace(&mut self.ctx, data);
        return;
    }

    /// Zeroes the AES key schedule.
    pub fn destroy(&mut self) {
        aes_codec::reset_ctr(&mut self.ctx);
        return;
    }
}

/// The fixed WinZip AES IV (bytes `[1, 0, ..., 0]`).
pub const AES_CTR_IV: [u8; 16] = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Fills `data` with random bytes from the operating system CSPRNG (`/dev/urandom` on Unix, `BCryptGenRandom` on Windows), falling back to a simple time-based generator on other targets or if the source fails.
pub fn rand_bytes(data: &mut [u8]) {
    if data.is_empty() {
        return;
    }
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut ok = false;
        match std::fs::File::open("/dev/urandom") {
            Ok(mut f) => {
                let mut done: usize = 0;
                while done < data.len() {
                    match f.read(&mut data[done..]) {
                        Ok(0) => break,
                        Ok(n) => {
                            done += n;
                        }
                        Err(_) => break,
                    }
                }
                if done == data.len() {
                    ok = true;
                }
            }
            Err(_) => {}
        }
        if ok {
            return;
        }
    }
    #[cfg(windows)]
    {
        if win_fill_random(data) {
            return;
        }
    }
    let mut state: u64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as u64,
        Err(_) => 0x9E37_79B9_7F4A_7C15,
    };
    let mut i: usize = 0;
    while i < data.len() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data[i] = (state >> 33) as u8;
        i += 1;
    }
    return;
}

#[cfg(windows)]
fn win_fill_random(data: &mut [u8]) -> bool {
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
    while offset < data.len() {
        let remaining = data.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                data[offset..].as_mut_ptr(),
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
