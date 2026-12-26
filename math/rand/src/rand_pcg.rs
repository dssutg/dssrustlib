//!

use crate::rand::{Generator, Generator_Query_Info, Random_Generator};

/// The state for a PCG64 RXS-M-XS pseudorandom generator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PCG_Random_State {
    /// The 64-bit LCG state.
    pub state: u64,
    /// The LCG increment (always odd).
    pub inc: u64,
}

fn read_u64(r: &mut PCG_Random_State) -> u64 {
    let old_state = r.state;
    r.state = old_state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(r.inc | 1);
    let xor_shifted =
        (((old_state >> 59).wrapping_add(5)) ^ old_state).wrapping_mul(12605985483714917081);
    let rot = old_state >> 59;
    let shift = rot.wrapping_neg() & 63;
    return (xor_shifted >> rot) | (xor_shifted << shift);
}

fn init(r: &mut PCG_Random_State, seed: u64) {
    let mut s = seed;
    if s == 0 {
        s = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as u64,
            Err(_) => 0,
        };
    }
    r.state = 0;
    r.inc = (s << 1) | 1;
    let _ = read_u64(r);
    r.state = r.state.wrapping_add(s);
    let _ = read_u64(r);
    return;
}

impl Random_Generator for PCG_Random_State {
    fn read_bytes(&mut self, p: &mut [u8]) -> bool {
        if self.state == 0 && self.inc == 0 {
            init(self, 0);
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
            bits: Generator_Query_Info::RESETTABLE,
        };
    }
}

/// Return a generator backed by the given PCG state.
pub fn pcg_random_generator(state: &mut PCG_Random_State) -> Generator<'_> {
    return state;
}
