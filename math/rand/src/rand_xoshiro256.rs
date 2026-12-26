//! xoshiro256** pseudorandom generator.

use crate::rand::{Generator, Generator_Query_Info, Random_Generator};

/// The state for a xoshiro256** pseudorandom generator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Xoshiro256_Random_State {
    /// The four 64-bit state words.
    pub s: [u64; 4],
}

fn read_u64(r: &mut Xoshiro256_Random_State) -> u64 {
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        let nanos = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as u64,
            Err(_) => 0,
        };
        init(r, nanos);
    }

    // xoshiro256** output function and state transition
    let result = r.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
    let t = r.s[1] << 17;

    r.s[2] ^= r.s[0];
    r.s[3] ^= r.s[1];
    r.s[1] ^= r.s[2];
    r.s[0] ^= r.s[3];
    r.s[2] ^= t;
    r.s[3] = r.s[3].rotate_left(45);

    return result;
}

fn sm64_next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    return z ^ (z >> 31);
}

fn init(r: &mut Xoshiro256_Random_State, seed: u64) {
    let mut local_seed = seed;
    r.s[0] = sm64_next(&mut local_seed);
    r.s[1] = sm64_next(&mut local_seed);
    r.s[2] = sm64_next(&mut local_seed);
    r.s[3] = sm64_next(&mut local_seed);
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        r.s[0] = 1;
    }
    return;
}

impl Random_Generator for Xoshiro256_Random_State {
    fn read_bytes(&mut self, p: &mut [u8]) -> bool {
        if (self.s[0] | self.s[1] | self.s[2] | self.s[3]) == 0 {
            let nanos = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                Ok(d) => d.as_nanos() as u64,
                Err(_) => 0,
            };
            init(self, nanos);
        }
        let len = p.len();
        if len == 8 {
            let v = read_u64(self);
            let bytes = v.to_le_bytes();
            let mut i = 0usize;
            while i < 8 {
                p[i] = bytes[i];
                i += 1;
            }
            return true;
        }
        let n = len / 8;
        let mut i = 0usize;
        while i < n {
            let v = read_u64(self);
            let bytes = v.to_le_bytes();
            let mut j = 0usize;
            while j < 8 {
                p[i * 8 + j] = bytes[j];
                j += 1;
            }
            i += 1;
        }
        let rem = len % 8;
        if rem > 0 {
            let mut val = read_u64(self);
            let mut j = 0usize;
            while j < rem {
                p[len - rem + j] = val as u8;
                val >>= 8;
                j += 1;
            }
        }
        return true;
    }

    fn reset_bytes(&mut self, p: &[u8]) {
        let mut buf = [0u8; 8];
        let n = if p.len() < 8 { p.len() } else { 8 };
        let mut i = 0usize;
        while i < n {
            buf[i] = p[i];
            i += 1;
        }
        let seed = u64::from_le_bytes(buf);
        init(self, seed);
        return;
    }

    fn query_info(&self) -> Generator_Query_Info {
        return Generator_Query_Info {
            bits: Generator_Query_Info::UNIFORM | Generator_Query_Info::RESETTABLE,
        };
    }
}

/// Return a generator backed by the given xoshiro256** state.
pub fn xoshiro256_random_generator(state: &mut Xoshiro256_Random_State) -> Generator<'_> {
    return state;
}
