//!

use crate::rand::{Generator, Generator_Query_Info, Random_Generator};
#[cfg(unix)]
use std::io::Read;

const RNG_SEED_SIZE: usize = 32;
const RNG_OUTPUT_PER_ITER: usize = 1024 - RNG_SEED_SIZE;

const CHACHA_SIGMA_0: u32 = 0x61707865;
const CHACHA_SIGMA_1: u32 = 0x3320646e;
const CHACHA_SIGMA_2: u32 = 0x79622d32;
const CHACHA_SIGMA_3: u32 = 0x6b206574;
const CHACHA_ROUNDS: usize = 8;

///
#[derive(Clone, Copy)]
pub struct Default_Random_State {
    buf: [u8; 1024],
    off: usize,
    seeded: bool,
}

impl Default for Default_Random_State {
    fn default() -> Self {
        return Default_Random_State {
            buf: [0u8; 1024],
            off: 0,
            seeded: false,
        };
    }
}

/// Fills `buf` with entropy without requiring a generator state.
/// Reads from the operating system CSPRNG: `/dev/urandom` on Unix and `BCryptGenRandom` on Windows. On other targets it falls back to a clock-seeded splitmix64 stream. Returns `true` when the buffer was filled; on Unix and Windows it returns `false` if the operating system entropy source cannot be read. An empty buffer is trivially filled.
pub fn fill_entropy(buf: &mut [u8]) -> bool {
    if buf.is_empty() {
        return true;
    }
    #[cfg(any(unix, windows))]
    {
        return fill_os_entropy(buf);
    }
    #[cfg(not(any(unix, windows)))]
    {
        return fill_fallback_entropy(buf);
    }
}

#[cfg(unix)]
fn fill_os_entropy(buf: &mut [u8]) -> bool {
    let file = std::fs::File::open("/dev/urandom");
    match file {
        Ok(mut f) => match f.read_exact(buf) {
            Ok(_) => return true,
            Err(_) => return false,
        },
        Err(_) => return false,
    }
}

#[cfg(windows)]
fn fill_os_entropy(buf: &mut [u8]) -> bool {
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
    while offset < buf.len() {
        let remaining = buf.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                buf[offset..].as_mut_ptr(),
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

#[cfg(not(any(unix, windows)))]
fn fill_fallback_entropy(buf: &mut [u8]) -> bool {
    let mut seed = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as u64,
        Err(_) => 0,
    };
    let mut i = 0usize;
    while i < buf.len() {
        seed = seed.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^= z >> 31;
        let bytes = z.to_le_bytes();
        let mut j = 0usize;
        while j < 8 && i + j < buf.len() {
            buf[i + j] = bytes[j];
            j += 1;
        }
        i += 8;
    }
    return true;
}

/// Alias for [`fill_entropy`].
pub fn fill_random(buf: &mut [u8]) -> bool {
    return fill_entropy(buf);
}

/// Alias for [`fill_entropy`].
pub fn read_entropy(buf: &mut [u8]) -> bool {
    return fill_entropy(buf);
}

fn quarter_round(a: u32, b: u32, c: u32, d: u32) -> (u32, u32, u32, u32) {
    let mut a = a;
    let mut b = b;
    let mut c = c;
    let mut d = d;

    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(16);

    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(12);

    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(8);

    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(7);

    return (a, b, c, d);
}

fn chacha8rand_refill(r: &mut Default_Random_State) {
    assert!(r.seeded, "chacha8rand/BUG: unseeded refill");

    let mut k = [0u32; 8];
    let mut ki = 0usize;
    while ki < 8 {
        let off = RNG_OUTPUT_PER_ITER + ki * 4;
        k[ki] = u32::from_le_bytes([r.buf[off], r.buf[off + 1], r.buf[off + 2], r.buf[off + 3]]);
        ki += 1;
    }
    let s4 = k[0];
    let s5 = k[1];
    let s6 = k[2];
    let s7 = k[3];
    let s8 = k[4];
    let s9 = k[5];
    let s10 = k[6];
    let s11 = k[7];
    let mut s12: u32 = 0;
    let s13: u32 = 0;
    let s14: u32 = 0;
    let s15: u32 = 0;

    let mut dst = [0u32; 256];

    let q1 = quarter_round(CHACHA_SIGMA_1, s5, s9, s13);
    let p1 = q1.0;
    let p5 = q1.1;
    let p9 = q1.2;
    let p13 = q1.3;
    let q2 = quarter_round(CHACHA_SIGMA_2, s6, s10, s14);
    let p2 = q2.0;
    let p6 = q2.1;
    let p10 = q2.2;
    let p14 = q2.3;
    let q3 = quarter_round(CHACHA_SIGMA_3, s7, s11, s15);
    let p3 = q3.0;
    let p7 = q3.1;
    let p11 = q3.2;
    let p15 = q3.3;

    let mut g = 0usize;
    while g < 4 {
        let mut n = 0usize;
        while n < 4 {
            let q0 = quarter_round(CHACHA_SIGMA_0, s4, s8, s12);
            let p0 = q0.0;
            let p4 = q0.1;
            let p8 = q0.2;
            let p12 = q0.3;

            let d1 = quarter_round(p0, p5, p10, p15);
            let mut x0 = d1.0;
            let mut x5 = d1.1;
            let mut x10 = d1.2;
            let mut x15 = d1.3;
            let d2 = quarter_round(p1, p6, p11, p12);
            let mut x1 = d2.0;
            let mut x6 = d2.1;
            let mut x11 = d2.2;
            let mut x12 = d2.3;
            let d3 = quarter_round(p2, p7, p8, p13);
            let mut x2 = d3.0;
            let mut x7 = d3.1;
            let mut x8 = d3.2;
            let mut x13 = d3.3;
            let d4 = quarter_round(p3, p4, p9, p14);
            let mut x3 = d4.0;
            let mut x4 = d4.1;
            let mut x9 = d4.2;
            let mut x14 = d4.3;

            let mut i = CHACHA_ROUNDS - 2;
            while i > 0 {
                let c1 = quarter_round(x0, x4, x8, x12);
                x0 = c1.0;
                x4 = c1.1;
                x8 = c1.2;
                x12 = c1.3;
                let c2 = quarter_round(x1, x5, x9, x13);
                x1 = c2.0;
                x5 = c2.1;
                x9 = c2.2;
                x13 = c2.3;
                let c3 = quarter_round(x2, x6, x10, x14);
                x2 = c3.0;
                x6 = c3.1;
                x10 = c3.2;
                x14 = c3.3;
                let c4 = quarter_round(x3, x7, x11, x15);
                x3 = c4.0;
                x7 = c4.1;
                x11 = c4.2;
                x15 = c4.3;

                let d1 = quarter_round(x0, x5, x10, x15);
                x0 = d1.0;
                x5 = d1.1;
                x10 = d1.2;
                x15 = d1.3;
                let d2 = quarter_round(x1, x6, x11, x12);
                x1 = d2.0;
                x6 = d2.1;
                x11 = d2.2;
                x12 = d2.3;
                let d3 = quarter_round(x2, x7, x8, x13);
                x2 = d3.0;
                x7 = d3.1;
                x8 = d3.2;
                x13 = d3.3;
                let d4 = quarter_round(x3, x4, x9, x14);
                x3 = d4.0;
                x4 = d4.1;
                x9 = d4.2;
                x14 = d4.3;

                i -= 2;
            }

            let base = g * 64 + n;
            dst[base] = x0;
            dst[base + 4] = x1;
            dst[base + 8] = x2;
            dst[base + 12] = x3;
            dst[base + 16] = x4.wrapping_add(s4);
            dst[base + 20] = x5.wrapping_add(s5);
            dst[base + 24] = x6.wrapping_add(s6);
            dst[base + 28] = x7.wrapping_add(s7);
            dst[base + 32] = x8.wrapping_add(s8);
            dst[base + 36] = x9.wrapping_add(s9);
            dst[base + 40] = x10.wrapping_add(s10);
            dst[base + 44] = x11.wrapping_add(s11);
            dst[base + 48] = x12;
            dst[base + 52] = x13.wrapping_add(s13);
            dst[base + 56] = x14.wrapping_add(s14);
            dst[base + 60] = x15.wrapping_add(s15);

            s12 = s12.wrapping_add(1);
            n += 1;
        }
        g += 1;
    }

    let mut i = 0usize;
    while i < 256 {
        let bytes = dst[i].to_le_bytes();
        r.buf[i * 4] = bytes[0];
        r.buf[i * 4 + 1] = bytes[1];
        r.buf[i * 4 + 2] = bytes[2];
        r.buf[i * 4 + 3] = bytes[3];
        i += 1;
    }
    r.off = 0;
    return;
}

impl Random_Generator for Default_Random_State {
    fn read_bytes(&mut self, p: &mut [u8]) -> bool {
        if !self.seeded {
            let mut seed = [0u8; RNG_SEED_SIZE];
            let filled = fill_entropy(&mut seed);
            assert!(filled, "default random state could not gather entropy");
            let start = RNG_OUTPUT_PER_ITER;
            let mut i = 0usize;
            while i < RNG_SEED_SIZE {
                self.buf[start + i] = seed[i];
                i += 1;
            }
            self.off = RNG_OUTPUT_PER_ITER;
            self.seeded = true;
        }

        assert!(
            self.off <= RNG_OUTPUT_PER_ITER,
            "chacha8rand/BUG: outputed key material"
        );
        if self.off >= RNG_OUTPUT_PER_ITER {
            chacha8rand_refill(self);
        }

        assert!(
            self.off <= RNG_OUTPUT_PER_ITER - 8,
            "chacha8rand/BUG: less than 8-bytes of output available"
        );
        assert!(
            self.off % 8 == 0,
            "chacha8rand/BUG: buffered output is not a multiple of 8-bytes"
        );

        let p_len = p.len();
        if p_len == 8 {
            let mut i = 0usize;
            while i < 8 {
                p[i] = self.buf[self.off + i];
                self.buf[self.off + i] = 0;
                i += 1;
            }
            self.off += 8;
            return true;
        }

        let mut remaining = p_len;
        let mut p_off = 0usize;
        while remaining > 0 {
            let sz = if remaining < RNG_OUTPUT_PER_ITER - self.off {
                remaining
            } else {
                RNG_OUTPUT_PER_ITER - self.off
            };
            let mut i = 0usize;
            while i < sz {
                p[p_off + i] = self.buf[self.off + i];
                i += 1;
            }
            p_off += sz;
            remaining -= sz;
            let rounded_sz = ((sz + 7) / 8) * 8;
            let new_off = self.off + rounded_sz;
            if new_off < RNG_OUTPUT_PER_ITER {
                let mut j = 0usize;
                while j < rounded_sz {
                    self.buf[self.off + j] = 0;
                    j += 1;
                }
                self.off = new_off;
            } else {
                chacha8rand_refill(self);
            }
        }
        return true;
    }

    fn reset_bytes(&mut self, p: &[u8]) {
        if p.len() == 0 {
            self.seeded = false;
            return;
        }
        let start = RNG_OUTPUT_PER_ITER;
        let mut i = 0usize;
        while i < RNG_SEED_SIZE {
            self.buf[start + i] = 0;
            i += 1;
        }
        let n = if p.len() < RNG_SEED_SIZE {
            p.len()
        } else {
            RNG_SEED_SIZE
        };
        i = 0;
        while i < n {
            self.buf[start + i] = p[i];
            i += 1;
        }
        self.seeded = true;
        self.off = RNG_OUTPUT_PER_ITER;
        return;
    }

    fn query_info(&self) -> Generator_Query_Info {
        return Generator_Query_Info {
            bits: Generator_Query_Info::UNIFORM
                | Generator_Query_Info::CRYPTOGRAPHIC
                | Generator_Query_Info::RESETTABLE,
        };
    }
}

/// Return a generator backed by the given ChaCha8Rand state.
pub fn default_random_generator(state: &mut Default_Random_State) -> Generator<'_> {
    return state;
}

/// Create a default generator state seeded from a `u64`.
pub fn create_u64(seed: u64) -> Default_Random_State {
    let mut state = Default_Random_State::default();
    state.reset_bytes(&seed.to_le_bytes());
    return state;
}

/// Create a default generator state seeded from a byte slice.
pub fn create_bytes(seed: &[u8]) -> Default_Random_State {
    let mut state = Default_Random_State::default();
    state.reset_bytes(seed);
    return state;
}
