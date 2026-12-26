use crate::default::*;
use crate::distributions::*;
use crate::exp::*;
use crate::normal::*;
use crate::rand::*;
use crate::rand_pcg::*;
use crate::rand_xoshiro256::*;

struct Scripted {
    values: Vec<u64>,
    used: usize,
    sm: u64,
}

impl Random_Generator for Scripted {
    fn read_bytes(&mut self, p: &mut [u8]) -> bool {
        let v: u64;
        if self.used < self.values.len() {
            v = self.values[self.used];
        } else {
            self.sm = self.sm.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.sm;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            v = z ^ (z >> 31);
        }
        self.used += 1;
        let bytes = v.to_le_bytes();
        let mut i = 0usize;
        while i < p.len() {
            let n = if p.len() - i < 8 { p.len() - i } else { 8 };
            let mut j = 0usize;
            while j < n {
                p[i + j] = bytes[j];
                j += 1;
            }
            i += 8;
        }
        return true;
    }

    fn reset_bytes(&mut self, _p: &[u8]) {
        return;
    }

    fn query_info(&self) -> Generator_Query_Info {
        return Generator_Query_Info::default();
    }
}

fn scripted(s: &mut Scripted) -> Generator<'_> {
    return s;
}

type Script_State = Scripted;

fn script_generator(s: &mut Script_State) -> Generator<'_> {
    return s;
}

struct Mock_State {
    value: u64,
    step: u64,
}

impl Random_Generator for Mock_State {
    fn read_bytes(&mut self, p: &mut [u8]) -> bool {
        let bytes = self.value.to_le_bytes();
        let mut i = 0usize;
        while i < p.len() {
            let n = if p.len() - i < 8 { p.len() - i } else { 8 };
            let mut j = 0usize;
            while j < n {
                p[i + j] = bytes[j];
                j += 1;
            }
            i += 8;
        }
        self.value = self.value.wrapping_add(self.step);
        return true;
    }

    fn reset_bytes(&mut self, _p: &[u8]) {
        return;
    }

    fn query_info(&self) -> Generator_Query_Info {
        return Generator_Query_Info::default();
    }
}

fn mock_generator(state: &mut Mock_State) -> Generator<'_> {
    return state;
}

fn xoshiro<'a>(state: &'a mut Xoshiro256_Random_State, seed: u64) -> Generator<'a> {
    reset_u64(seed, state);
    return state;
}

fn chi_square_equal(counts: &[i64]) -> f64 {
    let mut n = 0i64;
    let mut i = 0usize;
    while i < counts.len() {
        n += counts[i];
        i += 1;
    }
    if n == 0 {
        return 0.0;
    }
    let k = counts.len() as f64;
    let exp = n as f64 / k;
    let mut stat = 0.0f64;
    i = 0;
    while i < counts.len() {
        let d = counts[i] as f64 - exp;
        stat += (d * d) / exp;
        i += 1;
    }
    return stat;
}

fn expect_u64_bit_balance(name: &str, gen: &mut dyn Random_Generator, samples: i64) {
    reset_u64(13, gen);
    let mut ones = [0i64; 64];
    let mut i = 0i64;
    while i < samples {
        let v = uint64(gen);
        let mut b = 0usize;
        while b < 64 {
            ones[b] += ((v >> b) & 1) as i64;
            b += 1;
        }
        i += 1;
    }
    let mu = samples as f64 * 0.5;
    let sigma = ((samples as f64) * 0.25).sqrt();
    let limit = 6.0 * sigma;
    let mut b = 0usize;
    while b < 64 {
        let diff = (ones[b] as f64 - mu).abs();
        assert!(
            diff <= limit,
            "rng '{}': u64 bit {} imbalance: ones={} samples={} diff={:.1} limit={:.1}",
            name,
            b,
            ones[b],
            samples,
            diff,
            limit
        );
        b += 1;
    }
    return;
}

fn expect_quaternion_sign_uniformity(name: &str, gen: &mut dyn Random_Generator, iterations: i64) {
    let mut counts = [0i64; 16];
    let mut i = 0i64;
    while i < iterations {
        let x = float64_range(-10.0, 10.0, gen);
        let y = float64_range(-10.0, 10.0, gen);
        let z = float64_range(-10.0, 10.0, gen);
        let w = float64_range(-10.0, 10.0, gen);
        let mut idx = 0usize;
        if x >= 0.0 {
            idx |= 1;
        }
        if y >= 0.0 {
            idx |= 2;
        }
        if z >= 0.0 {
            idx |= 4;
        }
        if w >= 0.0 {
            idx |= 8;
        }
        counts[idx] += 1;
        i += 1;
    }
    let chi = chi_square_equal(&counts);
    assert!(
        chi < 55.0,
        "rng '{}': 4D sign chi-square too high: {:.3} (counts={:?})",
        name,
        chi,
        counts
    );
    return;
}

fn rand_determinism(name: &str, gen: &mut dyn Random_Generator) {
    reset_u64(13, gen);
    let first_value = int127(gen);
    reset_u64(13, gen);
    let second_value = int127(gen);
    assert_eq!(
        first_value, second_value,
        "rng '{}' is non-deterministic.",
        name
    );
    return;
}

fn rand_issue_5881(name: &str, gen: &mut dyn Random_Generator) {
    expect_u64_bit_balance(name, gen, 200_000);
    expect_quaternion_sign_uniformity(name, gen, 200_000);
    return;
}

#[test]
fn test_prngs() {
    let mut default_state = Default_Random_State::default();
    let default_gen = default_random_generator(&mut default_state);
    rand_determinism("default", default_gen);
    rand_issue_5881("default", default_gen);

    let mut pcg_state = PCG_Random_State::default();
    let pcg_gen = pcg_random_generator(&mut pcg_state);
    rand_determinism("pcg64", pcg_gen);

    let mut xoshiro_state = Xoshiro256_Random_State::default();
    let xoshiro_gen = xoshiro256_random_generator(&mut xoshiro_state);
    rand_determinism("xoshiro**", xoshiro_gen);
    rand_issue_5881("xoshiro**", xoshiro_gen);
    return;
}

#[test]
fn test_default_rand_determinism_user_set() {
    let mut rng_state_1 = create_u64(13);
    let mut rng_state_2 = create_u64(13);
    let rng_1 = default_random_generator(&mut rng_state_1);
    let rng_2 = default_random_generator(&mut rng_state_2);
    let first_value = int127(rng_1);
    let second_value = int127(rng_2);
    assert_eq!(
        first_value, second_value,
        "User-set default random number generator is non-deterministic."
    );
    return;
}

#[test]
fn test_issue_5978() {
    let mut state = Default_Random_State::default();
    let gen = default_random_generator(&mut state);
    let cases: [(u64, i32); 2] = [(13, 1), (27, 5)];
    let s: [i32; 2] = [1, 5];
    let mut i = 0usize;
    while i < cases.len() {
        reset_u64(cases[i].0, gen);
        let got = choice_bit_set(&s, gen);
        assert_eq!(
            got.0, cases[i].1,
            "choice_bit_set returned {} with seed {}, expected {}",
            got.0, cases[i].0, cases[i].1
        );
        i += 1;
    }
    return;
}

#[test]
fn test_xoshiro256_vectors() {
    let cases: [(u64, [u64; 4]); 4] = [
        (
            0,
            [
                0x99ec5f36cb75f2b4,
                0xbf6e1f784956452a,
                0x1a5f849d4933e6e0,
                0x6aa594f1262d2d2c,
            ],
        ),
        (
            1,
            [
                0xb3f2af6d0fc710c5,
                0x853b559647364cea,
                0x92f89756082a4514,
                0x642e1c7bc266a3a7,
            ],
        ),
        (
            42,
            [
                0x15780b2e0c2ec716,
                0x6104d9866d113a7e,
                0xae17533239e499a1,
                0xecb8ad4703b360a1,
            ],
        ),
        (
            u64::MAX,
            [
                0x8f5520d52a7ead08,
                0xc476a018caa1802d,
                0x81de31c0d260469e,
                0xbf658d7e065f3c2f,
            ],
        ),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let mut state = Xoshiro256_Random_State::default();
        let gen = xoshiro(&mut state, cases[ci].0);
        let mut i = 0usize;
        while i < 4 {
            let got = uint64(gen);
            assert_eq!(
                got, cases[ci].1[i],
                "xoshiro256 seed {:x} output {}: expected {:x}, got {:x}",
                cases[ci].0, i, cases[ci].1[i], got
            );
            i += 1;
        }
        ci += 1;
    }

    let mut state = Xoshiro256_Random_State { s: [1, 2, 3, 4] };
    let gen = xoshiro256_random_generator(&mut state);
    let wants: [u64; 4] = [11520, 0, 1509978240, 1215971899390074240];
    let mut i = 0usize;
    while i < wants.len() {
        assert_eq!(uint64(gen), wants[i]);
        i += 1;
    }
    return;
}

#[test]
fn test_pcg_vectors() {
    let cases: [(u64, [u64; 4]); 3] = [
        (
            1,
            [
                0x4b6ce3c55f577cc1,
                0xba08a217f4570873,
                0x129e5daa0e49fa97,
                0xd3cd39cf85037b27,
            ],
        ),
        (
            42,
            [
                0xe6c607db23420574,
                0xb06395c16eb6d1d1,
                0x5ed54b1672e133c6,
                0xceeec502b3cf5125,
            ],
        ),
        (
            u64::MAX,
            [
                0xf9dd7f7580917e07,
                0xfef151f77e45b63f,
                0x6b9108409d8a574d,
                0x5dd506e622aded7a,
            ],
        ),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let mut state = PCG_Random_State::default();
        let gen = pcg_random_generator(&mut state);
        reset_u64(cases[ci].0, gen);
        let mut i = 0usize;
        while i < 4 {
            let got = uint64(gen);
            assert_eq!(
                got, cases[ci].1[i],
                "pcg seed {:x} output {}: expected {:x}, got {:x}",
                cases[ci].0, i, cases[ci].1[i], got
            );
            i += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn test_read_lengths() {
    let outputs: [u64; 3] = [0x15780b2e0c2ec716, 0x6104d9866d113a7e, 0xae17533239e499a1];
    let mut stream = [0u8; 24];
    let mut i = 0usize;
    while i < 24 {
        stream[i] = (outputs[i / 8] >> (8 * (i % 8))) as u8;
        i += 1;
    }

    let mut n = 0usize;
    while n <= 24 {
        let mut state = Xoshiro256_Random_State::default();
        let gen = xoshiro(&mut state, 42);
        let mut buf = [0u8; 24];
        let mut want = [0u8; 24];
        let mut j = 0usize;
        while j < n {
            want[j] = stream[j];
            j += 1;
        }
        assert_eq!(read(&mut buf[..n], gen), n);
        assert_eq!(buf, want, "read of {} bytes", n);
        n += 1;
    }

    let mut state = Xoshiro256_Random_State::default();
    let gen = xoshiro(&mut state, 42);
    let mut buf = [0u8; 8];
    assert_eq!(read(&mut buf[..4], gen), 4);
    assert_eq!(read(&mut buf[4..], gen), 4);
    assert_eq!(
        buf,
        [
            stream[0], stream[1], stream[2], stream[3], stream[8], stream[9], stream[10],
            stream[11]
        ]
    );
    return;
}

#[test]
fn test_float_edges() {
    let cases: [(u64, f64, f32); 7] = [
        (0, 0.0, 0.0),
        (
            u64::MAX,
            1.0 - 1.0 / ((1u64 << 53) as f64),
            1.0 - 1.0 / ((1u32 << 24) as f32),
        ),
        (1u64 << 63, 0.0, 0.0),
        (1u64 << 53, 0.0, 0.0),
        (1u64 << 51, 0.25, 0.0),
        (1u64 << 24, 1.0 / ((1u64 << 29) as f64), 0.0),
        (1u64 << 22, 1.0 / ((1u64 << 31) as f64), 0.25),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let mut s64 = Scripted {
            values: vec![cases[i].0],
            used: 0,
            sm: 0,
        };
        let got64 = float64(scripted(&mut s64));
        assert!(
            got64 == cases[i].1 && s64.used == 1,
            "float64 with {:x}: expected {}, got {}",
            cases[i].0,
            cases[i].1,
            got64
        );
        let mut s32 = Scripted {
            values: vec![cases[i].0],
            used: 0,
            sm: 0,
        };
        let got32 = float32(scripted(&mut s32));
        assert!(
            got32 == cases[i].2 && s32.used == 1,
            "float32 with {:x}: expected {}, got {}",
            cases[i].0,
            cases[i].2,
            got32
        );
        i += 1;
    }
    return;
}

#[test]
fn test_max_rejection() {
    let ns31: [u64; 5] = [3, 5, 10, 1000, (1u64 << 31) - 1];
    let mut i = 0usize;
    while i < ns31.len() {
        let n = ns31[i];
        let limit = (1u64 << 31) - (1u64 << 31) % n - 1;
        let mut s = Scripted {
            values: vec![limit + 1, limit],
            used: 0,
            sm: 0,
        };
        let got = int31_max(n as i32, scripted(&mut s));
        assert!(
            got as u64 == limit % n && s.used == 2,
            "int31_max({}): expected {} after 2 draws, got {} after {}",
            n,
            limit % n,
            got,
            s.used
        );
        i += 1;
    }
    let ns63: [u64; 5] = [3, 5, 10, 1000, (1u64 << 63) - 1];
    i = 0;
    while i < ns63.len() {
        let n = ns63[i];
        let limit = (1u64 << 63) - (1u64 << 63) % n - 1;
        let mut s = Scripted {
            values: vec![limit + 1, limit],
            used: 0,
            sm: 0,
        };
        let got = int63_max(n as i64, scripted(&mut s));
        assert!(
            got as u64 == limit % n && s.used == 2,
            "int63_max({}): expected {} after 2 draws, got {} after {}",
            n,
            limit % n,
            got,
            s.used
        );
        i += 1;
    }
    let ns127: [u128; 3] = [3, 10, (1u128 << 127) - 1];
    i = 0;
    while i < ns127.len() {
        let n = ns127[i];
        let limit = (1u128 << 127) - (1u128 << 127) % n - 1;
        let over = limit + 1;
        let mut s = Scripted {
            values: vec![
                (over >> 64) as u64,
                over as u64,
                (limit >> 64) as u64,
                limit as u64,
            ],
            used: 0,
            sm: 0,
        };
        let got = int127_max(n as i128, scripted(&mut s));
        assert!(
            got as u128 == limit % n && s.used == 4,
            "int127_max({}): expected {} after 4 draws, got {} after {}",
            n,
            limit % n,
            got,
            s.used
        );
        i += 1;
    }

    let ns32: [u64; 5] = [3, 5, 10, 1000, u32::MAX as u64];
    i = 0;
    while i < ns32.len() {
        let n = ns32[i];
        let threshold = (1u64 << 32) % n;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = uint32_max(n as u32, scripted(&mut s));
        assert!(
            got as u64 == (threshold + 7) % n && s.used == 2,
            "uint32_max({}): expected {} after 2 draws, got {} after {}",
            n,
            (threshold + 7) % n,
            got,
            s.used
        );
        i += 1;
    }
    let ns64: [u64; 5] = [3, 5, 10, 1000, u64::MAX];
    i = 0;
    while i < ns64.len() {
        let n = ns64[i];
        let threshold = (u64::MAX % n + 1) % n;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = uint64_max(n, scripted(&mut s));
        assert!(
            got == (threshold + 7) % n && s.used == 2,
            "uint64_max({}): expected {} after 2 draws, got {} after {}",
            n,
            (threshold + 7) % n,
            got,
            s.used
        );
        i += 1;
    }
    let ns128: [u128; 4] = [3, 10, (1u128 << 100) + 1, u128::MAX];
    i = 0;
    while i < ns128.len() {
        let n = ns128[i];
        let threshold = (u128::MAX % n + 1) % n;
        let under = threshold - 1;
        let mut s = Scripted {
            values: vec![
                (under >> 64) as u64,
                under as u64,
                (threshold >> 64) as u64,
                threshold as u64,
            ],
            used: 0,
            sm: 0,
        };
        let got = uint128_max(n, scripted(&mut s));
        assert!(
            got == threshold % n && s.used == 4,
            "uint128_max({}): expected {} after 4 draws, got {} after {}",
            n,
            threshold % n,
            got,
            s.used
        );
        i += 1;
    }

    let mut pow2_31 = Scripted {
        values: vec![u64::MAX],
        used: 0,
        sm: 0,
    };
    assert_eq!(int31_max(8, scripted(&mut pow2_31)), 7);
    let mut pow2_64 = Scripted {
        values: vec![u64::MAX],
        used: 0,
        sm: 0,
    };
    assert_eq!(
        uint64_max(1u64 << 40, scripted(&mut pow2_64)),
        (1u64 << 40) - 1
    );

    let mut seed = 1u64;
    while seed <= 20 {
        let mut a = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut b = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut c = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut d = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        assert_eq!(
            int_max(1000, scripted(&mut a)),
            int63_max(1000, scripted(&mut b)) as isize
        );
        assert_eq!(
            uint_max(1000, scripted(&mut c)),
            uint64_max(1000, scripted(&mut d)) as usize
        );
        seed += 1;
    }
    return;
}

#[test]
fn test_range_rejection() {
    let c32u: [[u32; 2]; 4] = [[10, 13], [5, 1005], [0, u32::MAX], [1, u32::MAX]];
    let mut i = 0usize;
    while i < c32u.len() {
        let c = c32u[i];
        let r = (c[1] - c[0]) as u64;
        let threshold = (1u64 << 32) % r;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = uint32_range(c[0], c[1], scripted(&mut s));
        let want = c[0] as u64 + (threshold + 7) % r;
        assert!(
            got as u64 == want && s.used == 2,
            "uint32_range({}, {}): expected {} after 2 draws, got {} after {}",
            c[0],
            c[1],
            want,
            got,
            s.used
        );
        i += 1;
    }
    let c32i: [[i32; 2]; 5] = [
        [-5, 5],
        [-3, 0],
        [i32::MIN, i32::MAX],
        [i32::MIN, i32::MIN + 3],
        [i32::MAX - 3, i32::MAX],
    ];
    i = 0;
    while i < c32i.len() {
        let c = c32i[i];
        let r = (c[1] as i64 - c[0] as i64) as u64;
        let threshold = (1u64 << 32) % r;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = int32_range(c[0], c[1], scripted(&mut s));
        let want = c[0] as i64 + ((threshold + 7) % r) as i64;
        assert!(
            got as i64 == want && s.used == 2,
            "int32_range({}, {}): expected {} after 2 draws, got {} after {}",
            c[0],
            c[1],
            want,
            got,
            s.used
        );
        i += 1;
    }
    let c64u: [[u64; 2]; 4] = [[10, 13], [5, 1005], [0, u64::MAX], [1, u64::MAX]];
    i = 0;
    while i < c64u.len() {
        let c = c64u[i];
        let r = c[1] - c[0];
        let threshold = (u64::MAX % r + 1) % r;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = uint64_range(c[0], c[1], scripted(&mut s));
        let want = c[0] + (threshold + 7) % r;
        assert!(
            got == want && s.used == 2,
            "uint64_range({}, {}): expected {} after 2 draws, got {} after {}",
            c[0],
            c[1],
            want,
            got,
            s.used
        );
        i += 1;
    }
    let c64i: [[i64; 2]; 5] = [
        [-5, 5],
        [-3, 0],
        [i64::MIN, i64::MAX],
        [i64::MIN, i64::MIN + 3],
        [i64::MAX - 3, i64::MAX],
    ];
    i = 0;
    while i < c64i.len() {
        let c = c64i[i];
        let r = (c[1] as i128 - c[0] as i128) as u64;
        let threshold = (u64::MAX % r + 1) % r;
        let mut s = Scripted {
            values: vec![threshold - 1, threshold + 7],
            used: 0,
            sm: 0,
        };
        let got = int64_range(c[0], c[1], scripted(&mut s));
        let want = c[0] as i128 + ((threshold + 7) % r) as i128;
        assert!(
            got as i128 == want && s.used == 2,
            "int64_range({}, {}): expected {} after 2 draws, got {} after {}",
            c[0],
            c[1],
            want,
            got,
            s.used
        );
        i += 1;
    }
    let c128: [[i128; 2]; 3] = [
        [-5, 5],
        [-(1i128 << 100), (1i128 << 100) + 5],
        [i128::MIN, i128::MAX],
    ];
    i = 0;
    while i < c128.len() {
        let c = c128[i];
        let r = (c[1] as u128).wrapping_sub(c[0] as u128);
        let threshold = (u128::MAX % r + 1) % r;
        let under = threshold - 1;
        let over = threshold + 7;
        let mut s = Scripted {
            values: vec![
                (under >> 64) as u64,
                under as u64,
                (over >> 64) as u64,
                over as u64,
            ],
            used: 0,
            sm: 0,
        };
        let got = int128_range(c[0], c[1], scripted(&mut s));
        let want = c[0].wrapping_add((over % r) as i128);
        assert!(
            got == want && s.used == 4,
            "int128_range({}, {}): expected {} after 4 draws, got {} after {}",
            c[0],
            c[1],
            want,
            got,
            s.used
        );

        let mut us = Scripted {
            values: vec![
                (under >> 64) as u64,
                under as u64,
                (over >> 64) as u64,
                over as u64,
            ],
            used: 0,
            sm: 0,
        };
        let ulo = (c[0] as u128).wrapping_add(1u128 << 127);
        let uhi = (c[1] as u128).wrapping_add(1u128 << 127);
        let ugot = uint128_range(ulo, uhi, scripted(&mut us));
        let uwant = ulo.wrapping_add(over % r);
        assert!(
            ugot == uwant && us.used == 4,
            "uint128_range({}, {}): expected {} after 4 draws, got {} after {}",
            ulo,
            uhi,
            uwant,
            ugot,
            us.used
        );
        i += 1;
    }

    let mut seed = 1u64;
    while seed <= 20 {
        let mut a = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut b = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut c = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        let mut d = Scripted {
            values: vec![],
            used: 0,
            sm: seed,
        };
        assert_eq!(
            int_range(-500, 500, scripted(&mut a)),
            int64_range(-500, 500, scripted(&mut b)) as isize
        );
        assert_eq!(
            uint_range(7, 1007, scripted(&mut c)),
            uint64_range(7, 1007, scripted(&mut d)) as usize
        );
        seed += 1;
    }
    return;
}

#[test]
fn test_integer_bounds() {
    let mut state = Xoshiro256_Random_State::default();
    let gen = xoshiro(&mut state, 99);
    let mut iter = 0usize;
    while iter < 2000 {
        let ns31: [i64; 5] = [1, 2, 3, 7, (1i64 << 31) - 1];
        let mut i = 0usize;
        while i < ns31.len() {
            let n = ns31[i];
            let v = int31_max(n as i32, gen);
            assert!(0 <= v && (v as i64) < n, "int31_max({}): got {}", n, v);
            i += 1;
        }
        let ns63: [i64; 4] = [1, 3, (1i64 << 40) + 1, i64::MAX];
        i = 0;
        while i < ns63.len() {
            let n = ns63[i];
            let v = int63_max(n, gen);
            assert!(0 <= v && v < n, "int63_max({}): got {}", n, v);
            i += 1;
        }
        let c32: [[i32; 2]; 3] = [[-5, 5], [i32::MIN, i32::MAX], [-1, 0]];
        i = 0;
        while i < c32.len() {
            let c = c32[i];
            let v = int32_range(c[0], c[1], gen);
            assert!(
                c[0] <= v && v < c[1],
                "int32_range({}, {}): got {}",
                c[0],
                c[1],
                v
            );
            i += 1;
        }
        let c64: [[i64; 2]; 3] = [[-5, 5], [i64::MIN, i64::MAX], [i64::MIN, 0]];
        i = 0;
        while i < c64.len() {
            let c = c64[i];
            let v = int64_range(c[0], c[1], gen);
            assert!(
                c[0] <= v && v < c[1],
                "int64_range({}, {}): got {}",
                c[0],
                c[1],
                v
            );
            i += 1;
        }
        let cu64: [[u64; 2]; 3] = [[0, 1], [3, 10], [1, u64::MAX]];
        i = 0;
        while i < cu64.len() {
            let c = cu64[i];
            let v = uint64_range(c[0], c[1], gen);
            assert!(
                c[0] <= v && v < c[1],
                "uint64_range({}, {}): got {}",
                c[0],
                c[1],
                v
            );
            i += 1;
        }
        let v = int128_range(-(1i128 << 100), 1i128 << 90, gen);
        assert!(
            -(1i128 << 100) <= v && v < (1i128 << 90),
            "int128_range: got {}",
            v
        );
        iter += 1;
    }
    return;
}

fn perm_index(p: &[isize]) -> usize {
    return (p[0] * 2 + if p[1] > p[2] { 1 } else { 0 }) as usize;
}

#[test]
fn test_perm_shuffle() {
    let mut state = Xoshiro256_Random_State::default();
    let gen = xoshiro(&mut state, 7);
    let mut n = 0isize;
    while n <= 40 {
        let p = perm(n, gen);
        let mut data: Vec<isize> = Vec::with_capacity(n as usize);
        let mut i = 0isize;
        while i < n {
            data.push(i);
            i += 1;
        }
        shuffle(&mut data, gen);
        let mut seen_p: Vec<bool> = Vec::with_capacity(n as usize);
        let mut seen_s: Vec<bool> = Vec::with_capacity(n as usize);
        i = 0;
        while i < n {
            seen_p.push(false);
            seen_s.push(false);
            i += 1;
        }
        let mut ok = p.len() == n as usize;
        i = 0;
        while i < n {
            let pi = p[i as usize];
            let di = data[i as usize];
            if pi < 0 || pi >= n || seen_p[pi as usize] || di < 0 || di >= n || seen_s[di as usize]
            {
                ok = false;
                break;
            }
            seen_p[pi as usize] = true;
            seen_s[di as usize] = true;
            i += 1;
        }
        assert!(
            ok,
            "perm/shuffle({}) is not a permutation: {:?}, {:?}",
            n, p, data
        );
        n += 1;
    }

    const N: i64 = 60_000;
    let mut perms = [0i64; 6];
    let mut shuffles = [0i64; 6];
    let mut k = 0i64;
    while k < N {
        let p = perm(3, gen);
        perms[perm_index(&p)] += 1;
        let mut d: [isize; 3] = [0, 1, 2];
        shuffle(&mut d, gen);
        shuffles[perm_index(&d)] += 1;
        k += 1;
    }
    let chi_perm = chi_square_equal(&perms);
    let chi_shuffle = chi_square_equal(&shuffles);
    assert!(
        chi_perm < 30.0,
        "perm(3) chi-square {}: {:?}",
        chi_perm,
        perms
    );
    assert!(
        chi_shuffle < 30.0,
        "shuffle of 3 chi-square {}: {:?}",
        chi_shuffle,
        shuffles
    );
    return;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Flags {
    #[default]
    A,
    B = 10,
    C,
}

#[test]
fn test_choice() {
    let mut state = Xoshiro256_Random_State::default();
    let gen = xoshiro(&mut state, 11);

    let data: [i32; 3] = [10, 20, 30];
    let mut counts = [0i64; 3];
    let mut i = 0usize;
    while i < 3000 {
        let v = choice(&data, gen);
        assert!(v == 10 || v == 20 || v == 30, "choice: got {}", v);
        if v == 10 || v == 20 || v == 30 {
            counts[(v / 10 - 1) as usize] += 1;
        }
        i += 1;
    }
    assert!(
        counts[0] > 800 && counts[1] > 800 && counts[2] > 800,
        "choice counts: {:?}",
        counts
    );
    let empty: [i32; 0] = [];
    assert_eq!(choice(&empty, gen), 0);

    let mut set_counts = [0i64; 2];
    let mut k = 0usize;
    while k < 2000 {
        let got = choice_bit_set(&[Flags::B, Flags::C], gen);
        assert!(
            got.1 && (got.0 == Flags::B || got.0 == Flags::C),
            "choice_bit_set({{.B, .C}}): got {:?}, {}",
            got.0,
            got.1
        );
        if got.0 == Flags::B {
            set_counts[0] += 1;
        } else if got.0 == Flags::C {
            set_counts[1] += 1;
        }
        k += 1;
    }
    assert!(
        set_counts[0] > 800 && set_counts[1] > 800,
        "choice_bit_set counts: {:?}",
        set_counts
    );

    let only = choice_bit_set(&[Flags::C], gen);
    assert!(only.1 && only.0 == Flags::C);
    let none = choice_bit_set(&[] as &[Flags], gen);
    assert!(!none.1 && none.0 == Flags::A);
    return;
}

fn close_inverse_cdf(name: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 4.0 * f64::EPSILON * want.abs(),
        "{}: expected {}, got {}",
        name,
        want,
        got
    );
    return;
}

#[test]
fn test_inverse_cdf_distributions() {
    const Q1: u64 = 1u64 << 51;
    const Q3: u64 = 3u64 << 51;

    let mut s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "exponential(2)",
        float64_exponential(2.0, scripted(&mut s)),
        0.14384103622589045,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "pareto(3)",
        float64_pareto(3.0, scripted(&mut s)),
        1.100642416298209,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "weibull(2, 1.5)",
        float64_weibull(2.0, 1.5, scripted(&mut s)),
        0.8715758634060475,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "laplace(1, 2) at 0.25",
        float64_laplace(1.0, 2.0, scripted(&mut s)),
        -0.38629436111989063,
    );
    s = Scripted {
        values: vec![Q3],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "laplace(1, 2) at 0.75",
        float64_laplace(1.0, 2.0, scripted(&mut s)),
        2.386294361119891,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "gompertz(0.5, 2)",
        float64_gompertz(0.5, 2.0, scripted(&mut s)),
        0.22724322433382405,
    );
    s = Scripted {
        values: vec![Q3],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "cauchy_lorentz(1, 2)",
        float64_cauchy_lorentz(1.0, 2.0, scripted(&mut s)),
        3.0,
    );
    s = Scripted {
        values: vec![Q3],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "log_cauchy_lorentz(0, 1)",
        float64_log_cauchy_lorentz(0.0, 1.0, scripted(&mut s)),
        2.718281828459045,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "triangular(0, 4, 1) at 0.25",
        float64_triangular(0.0, 4.0, Some(1.0), scripted(&mut s)),
        1.0,
    );
    s = Scripted {
        values: vec![Q3],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "triangular(0, 4, 1) at 0.75",
        float64_triangular(0.0, 4.0, Some(1.0), scripted(&mut s)),
        2.267949192431123,
    );
    s = Scripted {
        values: vec![Q1],
        used: 0,
        sm: 0,
    };
    close_inverse_cdf(
        "triangular(2, 6, nil) at 0.25",
        float64_triangular(2.0, 6.0, None, scripted(&mut s)),
        2.0 + std::f64::consts::SQRT_2,
    );
    return;
}

fn draw_norm(gen: &mut dyn Random_Generator) -> f64 {
    return norm_float64(gen);
}
fn draw_exp(gen: &mut dyn Random_Generator) -> f64 {
    return exp_float64(gen);
}
fn draw_normal(gen: &mut dyn Random_Generator) -> f64 {
    return float64_normal(3.0, 2.0, gen);
}
fn draw_log_normal(gen: &mut dyn Random_Generator) -> f64 {
    return float64_log_normal(0.5, 2.0, gen).ln();
}
fn draw_exponential(gen: &mut dyn Random_Generator) -> f64 {
    return float64_exponential(4.0, gen);
}
fn draw_gamma_half(gen: &mut dyn Random_Generator) -> f64 {
    return float64_gamma(0.5, 2.0, gen);
}
fn draw_gamma_1(gen: &mut dyn Random_Generator) -> f64 {
    return float64_gamma(1.0, 3.0, gen);
}
fn draw_gamma_9(gen: &mut dyn Random_Generator) -> f64 {
    return float64_gamma(9.0, 0.5, gen);
}
fn draw_beta_2_5(gen: &mut dyn Random_Generator) -> f64 {
    return float64_beta(2.0, 5.0, gen);
}
fn draw_beta_half(gen: &mut dyn Random_Generator) -> f64 {
    return float64_beta(0.5, 0.5, gen);
}
fn draw_triangular(gen: &mut dyn Random_Generator) -> f64 {
    return float64_triangular(0.0, 4.0, Some(1.0), gen);
}

#[test]
fn test_distribution_moments() {
    const N: i64 = 50_000;
    struct Check {
        name: &'static str,
        draw: fn(&mut dyn Random_Generator) -> f64,
        mean: f64,
        variance: f64,
    }
    let checks: [Check; 11] = [
        Check {
            name: "norm_float64",
            draw: draw_norm,
            mean: 0.0,
            variance: 1.0,
        },
        Check {
            name: "exp_float64",
            draw: draw_exp,
            mean: 1.0,
            variance: 1.0,
        },
        Check {
            name: "normal(3, 2)",
            draw: draw_normal,
            mean: 3.0,
            variance: 4.0,
        },
        Check {
            name: "ln log_normal(0.5, 2)",
            draw: draw_log_normal,
            mean: 0.5,
            variance: 4.0,
        },
        Check {
            name: "exponential(4)",
            draw: draw_exponential,
            mean: 0.25,
            variance: 0.0625,
        },
        Check {
            name: "gamma(0.5, 2)",
            draw: draw_gamma_half,
            mean: 1.0,
            variance: 2.0,
        },
        Check {
            name: "gamma(1, 3)",
            draw: draw_gamma_1,
            mean: 3.0,
            variance: 9.0,
        },
        Check {
            name: "gamma(9, 0.5)",
            draw: draw_gamma_9,
            mean: 4.5,
            variance: 2.25,
        },
        Check {
            name: "beta(2, 5)",
            draw: draw_beta_2_5,
            mean: 2.0 / 7.0,
            variance: 10.0 / 392.0,
        },
        Check {
            name: "beta(0.5, 0.5)",
            draw: draw_beta_half,
            mean: 0.5,
            variance: 0.125,
        },
        Check {
            name: "triangular(0, 4, 1)",
            draw: draw_triangular,
            mean: 5.0 / 3.0,
            variance: 13.0 / 18.0,
        },
    ];
    let mut i = 0usize;
    while i < checks.len() {
        let c = &checks[i];
        let mut state = Xoshiro256_Random_State::default();
        let gen = xoshiro(&mut state, 1000 + i as u64);
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        let mut k = 0i64;
        while k < N {
            let x = (c.draw)(gen);
            sum += x;
            sum_sq += x * x;
            k += 1;
        }
        let mean = sum / N as f64;
        let variance = sum_sq / N as f64 - mean * mean;
        assert!(
            (mean - c.mean).abs() <= 6.0 * (c.variance / N as f64).sqrt(),
            "{}: mean {}, expected {}",
            c.name,
            mean,
            c.mean
        );
        assert!(
            (variance - c.variance).abs() <= 0.1 * c.variance,
            "{}: variance {}, expected {}",
            c.name,
            variance,
            c.variance
        );
        i += 1;
    }

    let mut state = Xoshiro256_Random_State::default();
    let gen = xoshiro(&mut state, 2000);
    let mut sum_cos = 0.0f64;
    let mut sum_sin = 0.0f64;
    let mut in_range = true;
    let mut k = 0i64;
    while k < N {
        let x = float64_von_mises(1.0, 2.0, gen);
        in_range = in_range && 0.0 <= x && x < std::f64::consts::TAU;
        sum_cos += (x - 1.0).cos();
        sum_sin += (x - 1.0).sin();
        k += 1;
    }
    assert!(in_range, "von_mises(1, 2) left [0, 2pi)");
    assert!(
        (sum_cos / N as f64 - 0.697774657964008).abs() <= 0.02,
        "von_mises(1, 2): mean cos {}, expected 0.6978",
        sum_cos / N as f64
    );
    assert!(
        (sum_sin / N as f64).abs() <= 0.02,
        "von_mises(1, 2): mean sin {}, expected 0",
        sum_sin / N as f64
    );
    return;
}

fn nextafter_f64(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f64::from_bits(x.to_bits() + 1);
    }
    return f64::from_bits(x.to_bits() - 1);
}

fn nextafter_f32(x: f32, y: f32) -> f32 {
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f32::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f32::from_bits(x.to_bits() + 1);
    }
    return f32::from_bits(x.to_bits() - 1);
}

#[test]
fn test_float_range_bounds() {
    let c64: [[f64; 2]; 16] = [
        [-1.0, -1.0],
        [0.0, 0.0],
        [5.0, 5.0],
        [-2.0, -1.0],
        [1.0, 2.0],
        [0.0, 1.0],
        [-1.0, 0.0],
        [0.0, 5e-324],
        [-5e-324, 0.0],
        [-5e-324, 5e-324],
        [1.0, nextafter_f64(1.0, 2.0)],
        [-3.0, nextafter_f64(-3.0, 0.0)],
        [-f64::MAX, f64::MAX],
        [-1e308, 1e308],
        [-f64::MAX, -1e300],
        [1e300, f64::MAX],
    ];
    let c32: [[f32; 2]; 16] = [
        [-1.0, -1.0],
        [0.0, 0.0],
        [5.0, 5.0],
        [-2.0, -1.0],
        [1.0, 2.0],
        [0.0, 1.0],
        [-1.0, 0.0],
        [0.0, 1e-45],
        [-1e-45, 0.0],
        [-1e-45, 1e-45],
        [1.0, nextafter_f32(1.0, 2.0)],
        [-3.0, nextafter_f32(-3.0, 0.0)],
        [-f32::MAX, f32::MAX],
        [-3e38, 3e38],
        [-f32::MAX, -1e36],
        [1e36, f32::MAX],
    ];
    let values: [u64; 4] = [0, u64::MAX, 1u64 << 52, 1u64 << 23];
    let mut vi = 0usize;
    while vi < values.len() {
        let value = values[vi];
        let mut state = Mock_State { value, step: 0 };
        let gen = mock_generator(&mut state);
        let mut i = 0usize;
        while i < c64.len() {
            let c = c64[i];
            let v = float64_range(c[0], c[1], gen);
            let ok = if c[0] == c[1] {
                v == c[0]
            } else {
                c[0] <= v && v < c[1]
            };
            assert!(
                ok,
                "float64_range({}, {}) with generator {:x}: got {}",
                c[0], c[1], value, v
            );
            i += 1;
        }
        i = 0;
        while i < c32.len() {
            let c = c32[i];
            let v = float32_range(c[0], c[1], gen);
            let ok = if c[0] == c[1] {
                v == c[0]
            } else {
                c[0] <= v && v < c[1]
            };
            assert!(
                ok,
                "float32_range({}, {}) with generator {:x}: got {}",
                c[0], c[1], value, v
            );
            i += 1;
        }
        vi += 1;
    }

    let mut half64 = Mock_State {
        value: 1u64 << 52,
        step: 0,
    };
    assert_eq!(
        float64_range(-f64::MAX, f64::MAX, mock_generator(&mut half64)),
        0.0
    );
    let mut half32 = Mock_State {
        value: 1u64 << 23,
        step: 0,
    };
    assert_eq!(
        float32_range(-f32::MAX, f32::MAX, mock_generator(&mut half32)),
        0.0
    );
    return;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Aliased(u8);

impl Aliased {
    const A: Aliased = Aliased(0);
    const B: Aliased = Aliased(0);
    const C: Aliased = Aliased(2);
}

impl Enum_Choice for Aliased {
    const VALUES: &'static [Aliased] = &[Aliased::A, Aliased::B, Aliased::C];
}

#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wide {
    X = (1u64 << 63) + 5,
    Y,
    Z,
}

impl Default for Wide {
    fn default() -> Self {
        return Wide::X;
    }
}

impl Enum_Choice for Wide {
    const VALUES: &'static [Wide] = &[Wide::X, Wide::Y, Wide::Z];
}

#[test]
fn test_choice_enum_aliases() {
    let mut state = Mock_State { value: 0, step: 1 };
    let gen = mock_generator(&mut state);
    let mut seen_aliased = [0i64; 3];
    let mut seen_wide = [0i64; 3];
    let mut i = 0usize;
    while i < 30 {
        let a = choice_enum::<Aliased>(gen);
        assert!(
            a == Aliased::A || a == Aliased::C,
            "choice_enum(Aliased): got {}",
            a.0
        );
        if a.0 < 3 {
            seen_aliased[a.0 as usize] += 1;
        }
        let w = choice_enum::<Wide>(gen);
        assert!(
            w >= Wide::X && w <= Wide::Z,
            "choice_enum(Wide): got {:?}",
            w
        );
        if w >= Wide::X && w <= Wide::Z {
            seen_wide[(w as u64 - Wide::X as u64) as usize] += 1;
        }
        i += 1;
    }
    assert!(
        seen_aliased[0] > 0 && seen_aliased[2] > 0,
        "choice_enum(Aliased): values seen {:?}",
        seen_aliased
    );
    assert!(
        seen_wide[0] > 0 && seen_wide[1] > 0 && seen_wide[2] > 0,
        "choice_enum(Wide): values seen {:?}",
        seen_wide
    );
    return;
}

#[test]
fn test_zipf() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 1,
    };
    let created = zipf_create(2.0, 1.0, 100, script_generator(&mut state));
    let mut z = created.0;
    assert!(created.1);
    const N: i64 = 20_000;
    let mut zeros = 0i64;
    let mut above = 0i64;
    let mut i = 0i64;
    while i < N {
        let k = zipf_uint64(&mut z);
        if k == 0 {
            zeros += 1;
        }
        if k > 100 {
            above += 1;
        }
        i += 1;
    }
    let mut total = 0.0f64;
    let mut k = 1i64;
    while k <= 101 {
        total += 1.0 / ((k * k) as f64);
        k += 1;
    }
    let p0 = 1.0 / total;
    assert_eq!(above, 0);
    assert!(
        (zeros as f64 - N as f64 * p0).abs() < 6.0 * (N as f64 * p0 * (1.0 - p0)).sqrt(),
        "zipf_uint64(s=2, v=1, imax=100): {} zeros in {} draws, expected about {:.0}",
        zeros,
        N,
        N as f64 * p0
    );

    let edges: [[f64; 3]; 5] = [
        [5.0, 1e6, 10.0],
        [10.0, 1e6, 0.0],
        [1.001, 1e6, 3.0],
        [2.0, 1.0, 0.0],
        [50.0, 1.0, 3.0],
    ];
    let mut ei = 0usize;
    while ei < edges.len() {
        let e = edges[ei];
        let firsts: [u64; 2] = [0, u64::MAX];
        let mut fi = 0usize;
        while fi < firsts.len() {
            let mut edge_state = Script_State {
                values: vec![firsts[fi]],
                used: 0,
                sm: 2,
            };
            let created_edge =
                zipf_create(e[0], e[1], e[2] as u64, script_generator(&mut edge_state));
            let mut ze = created_edge.0;
            assert!(
                created_edge.1,
                "zipf_create({}, {}, {}) failed",
                e[0], e[1], e[2]
            );
            let k = zipf_uint64(&mut ze);
            assert!(
                k <= e[2] as u64,
                "zipf_uint64(s={}, v={}, imax={}) with first draw {:x}: got {}",
                e[0],
                e[1],
                e[2],
                firsts[fi],
                k
            );
            fi += 1;
        }
        ei += 1;
    }

    let underflow = zipf_create(300.0, 1e6, 10, script_generator(&mut state));
    assert!(!underflow.1);
    return;
}

#[test]
#[should_panic(expected = "float64_gamma: alpha must be finite, and alpha and beta must be > 0.0")]
fn test_gamma_nan_alpha() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 3,
    };
    let _ = float64_gamma(f64::NAN, 1.0, script_generator(&mut state));
    return;
}

#[test]
#[should_panic(expected = "float64_gamma: alpha must be finite, and alpha and beta must be > 0.0")]
fn test_gamma_inf_alpha() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 3,
    };
    let _ = float64_gamma(f64::INFINITY, 1.0, script_generator(&mut state));
    return;
}

#[test]
#[should_panic(expected = "float64_beta: alpha and beta must be finite and > 0.0")]
fn test_beta_nan_alpha() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 3,
    };
    let _ = float64_beta(f64::NAN, 1.0, script_generator(&mut state));
    return;
}

#[test]
#[should_panic(expected = "float64_von_mises: kappa must be >= 0.0")]
fn test_von_mises_nan_kappa() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 3,
    };
    let _ = float64_von_mises(0.0, f64::NAN, script_generator(&mut state));
    return;
}

#[test]
fn test_von_mises_range() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 4,
    };
    let gen = script_generator(&mut state);
    let params: [[f64; 2]; 5] = [
        [0.0, 1.0],
        [1.0, 4.0],
        [0.0, 100.0],
        [std::f64::consts::TAU - 0.01, 50.0],
        [-3.0, 2.0],
    ];
    let mut pi = 0usize;
    while pi < params.len() {
        let p = params[pi];
        let mut outside = 0i64;
        let mut i = 0usize;
        while i < 10_000 {
            let r = float64_von_mises(p[0], p[1], gen);
            if !(r >= 0.0 && r < std::f64::consts::TAU) {
                outside += 1;
            }
            i += 1;
        }
        assert_eq!(
            outside, 0,
            "float64_von_mises({}, {}): {} of 10000 draws outside [0, TAU)",
            p[0], p[1], outside
        );
        pi += 1;
    }
    return;
}

#[test]
fn test_beta_tiny_shapes() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 5,
    };
    let gen = script_generator(&mut state);
    const N: i64 = 20_000;
    let mut sum = 0.0f64;
    let mut below = 0i64;
    let mut i = 0i64;
    while i < N {
        let x = float64_beta(0.001, 0.001, gen);
        sum += x;
        if x < 0.5 {
            below += 1;
        }
        i += 1;
    }
    assert!(
        (sum / N as f64 - 0.5).abs() < 0.02,
        "float64_beta(0.001, 0.001): mean {}, expected 0.5",
        sum / N as f64
    );
    assert!(
        (below as f64 / N as f64 - 0.5).abs() < 0.02,
        "float64_beta(0.001, 0.001): P(X < 0.5) = {}, expected 0.5",
        below as f64 / N as f64
    );
    return;
}

#[test]
fn test_gamma_huge_alpha() {
    let mut state = Script_State {
        values: vec![],
        used: 0,
        sm: 6,
    };
    let gen = script_generator(&mut state);
    const N: i64 = 20_000;
    const ALPHA: f64 = 1e18;
    let mut sum = 0.0f64;
    let mut sum2 = 0.0f64;
    let mut i = 0i64;
    while i < N {
        let z = (float64_gamma(ALPHA, 1.0, gen) - ALPHA) / ALPHA.sqrt();
        sum += z;
        sum2 += z * z;
        i += 1;
    }
    let mean = sum / N as f64;
    let variance = sum2 / N as f64 - mean * mean;
    assert!(
        mean.abs() < 0.05,
        "float64_gamma(1e18, 1): standardized mean {}, expected 0",
        mean
    );
    assert!(
        (variance - 1.0).abs() < 0.06,
        "float64_gamma(1e18, 1): standardized variance {}, expected 1",
        variance
    );
    return;
}

#[test]
fn test_distribution_edge_draws() {
    let mut zero = Script_State {
        values: vec![0],
        used: 0,
        sm: 7,
    };
    assert!(!float64_laplace(0.0, 1.0, script_generator(&mut zero)).is_infinite());

    let mut exp_tail = Script_State {
        values: vec![0xFFFFFF00, 0],
        used: 0,
        sm: 8,
    };
    assert!(!exp_float64(script_generator(&mut exp_tail)).is_infinite());
    let mut norm_tail_up = Script_State {
        values: vec![0x7FFFFF80, 0, 0],
        used: 0,
        sm: 9,
    };
    assert!(!norm_float64(script_generator(&mut norm_tail_up)).is_infinite());
    let mut norm_tail_down = Script_State {
        values: vec![0x80000000, 0, 0],
        used: 0,
        sm: 10,
    };
    assert!(!norm_float64(script_generator(&mut norm_tail_down)).is_infinite());

    let mut half = Script_State {
        values: vec![1u64 << 52],
        used: 0,
        sm: 11,
    };
    assert_eq!(
        float32_pareto(2.0, script_generator(&mut half)),
        std::f64::consts::SQRT_2 as f32
    );

    let mut tiny = Script_State {
        values: vec![1],
        used: 0,
        sm: 12,
    };
    assert_eq!(
        float32_triangular(0.0, 1.0, None, script_generator(&mut tiny)),
        (1.0f64 / ((1u64 << 27) as f64)) as f32
    );
    let mut wide = Script_State {
        values: vec![1u64 << 52, 1u64 << 52],
        used: 0,
        sm: 13,
    };
    assert_eq!(
        float64_triangular(-f64::MAX, f64::MAX, None, script_generator(&mut wide)),
        0.0
    );
    assert_eq!(
        float64_triangular(-f64::MAX, f64::MAX, Some(0.0), script_generator(&mut wide)),
        0.0
    );

    let mut gompertz = Script_State {
        values: vec![1],
        used: 0,
        sm: 14,
    };
    assert_eq!(
        float64_gompertz(1.0, 1.0, script_generator(&mut gompertz)),
        1.0 / ((1u64 << 53) as f64)
    );
    return;
}

#[test]
fn test_chacha8rand_vectors() {
    let seed = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ123456";
    let want: [u64; 372] = [
        0xb773b6063d4616a5,
        0x1160af22a66abc3c,
        0x8c2599d9418d287c,
        0x7ee07e037edc5cd6,
        0xcfaa9ee02d1c16ad,
        0x0e090eef8febea79,
        0x3c82d271128b5b3e,
        0x9c5addc11252a34f,
        0xdf79bb617d6ceea6,
        0x36d553591f9d736a,
        0xeef0d14e181ee01f,
        0x089bfc760ae58436,
        0xd9e52b59cc2ad268,
        0xeb2fb4444b1b8aba,
        0x4f95c8a692c46661,
        0xc3c6323217cae62c,
        0x91ebb4367f4e2e7e,
        0x784cf2c6a0ec9bc6,
        0x5c34ec5c34eabe20,
        0x4f0a8f515570daa8,
        0xfc35dcb4113d6bf2,
        0x5b0da44c645554bc,
        0x6d963da3db21d9e1,
        0xeeaefc3150e500f3,
        0x2d37923dda3750a5,
        0x380d7a626d4bc8b0,
        0xeeaf68ede3d7ee49,
        0xf4356695883b717c,
        0x846a9021392495a4,
        0x8e8510549630a61b,
        0x18dc02545dbae493,
        0x0f8f9ff0a65a3d43,
        0xccf065f7190ff080,
        0xfd76d1aa39673330,
        0x95d232936cba6433,
        0x6c7456d1070cbd17,
        0x462acfdaff8c6562,
        0x5bafab866d34fc6a,
        0x0c862f78030a2988,
        0xd39a83e407c3163d,
        0xc00a2b7b45f22ebf,
        0x564307c62466b1a9,
        0x257e0424b0c072d4,
        0x6fb55e99496c28fe,
        0xae9873a88f5cd4e0,
        0x4657362ac60d3773,
        0x1c83f91ecdf23e8e,
        0x6fdc0792c15387c0,
        0x36dad2a30dfd2b5c,
        0xa4b593290595bdb7,
        0x4de18934e4cc02c5,
        0xcdc0d604f015e3a7,
        0xfba0dbf69ad80321,
        0x60e8bea3d139de87,
        0xd18a4d851ef48756,
        0x6366447c2215f34a,
        0x05682e97d3d007ee,
        0x4c0e8978c6d54ab2,
        0xcf1e9f6a6712edc2,
        0x061439414c80cfd3,
        0xd1a8b6e2745c0ead,
        0x31a7918d45c410e8,
        0xabcc61ad90216eec,
        0x4040d92d2032a71a,
        0x3cd2f66ffb40cd68,
        0xdcd051c07295857a,
        0xeab55cbcd9ab527e,
        0x18471dce781bdaac,
        0xf7f08cd144dc7252,
        0x5804e0b13d7f40d1,
        0x5cb1a446e4b2d35b,
        0xe6d4a728d2138a06,
        0x05223e40ca60dad8,
        0x2d61ec3206ac6a68,
        0xab692356874c17b8,
        0xc30954417676de1c,
        0x4f1ace3732225624,
        0xfba9510813988338,
        0x997f200f52752e11,
        0x1116aaafe86221fa,
        0x07ce3b5cb2a13519,
        0x2956bc72bc458314,
        0x4188b7926140eb78,
        0x56ca6dbfd4adea4d,
        0x7fe3c22349340ce5,
        0x35c08f9c37675f8a,
        0x11e1c7fbef5ed521,
        0x98adc8464ec1bc75,
        0xd163b2c73d1203f8,
        0x8c761ee043a2f3f3,
        0x24b99d6accecd7b7,
        0x793e31aa112f0370,
        0x8e87dc2a19285139,
        0x4247ae04f7096e25,
        0x514f3122926fe20f,
        0xdc6fb3f045d2a7e9,
        0x15cb30cecdd18eba,
        0xcbc7fdecf6900274,
        0x3fb5c696dc8ba021,
        0xd1664417c8d274e6,
        0x05f7e445ea457278,
        0xf920bbca1b9db657,
        0x0c1950b4da22cb99,
        0xf875baf1af09e292,
        0xbed3d7b84250f838,
        0xf198e8080fd74160,
        0xc9eda51d9b7ea703,
        0xf709ef55439bf8f6,
        0xd20c74feebf116fc,
        0x305668eb146d7546,
        0x829af3ec10d89787,
        0x15b8f9697b551dbc,
        0xfc823c6c8e64b8c9,
        0x345585e8183b40bc,
        0x674b4171d6581368,
        0x1234d81cd670e9f7,
        0x0e505210d8a55e19,
        0xe8258d69eeeca0dc,
        0x05d4c452e8baf67e,
        0xe8dbe30116a45599,
        0x1cf08ce1b1176f00,
        0xccf7d0a4b81ecb49,
        0x303fea136b2c430e,
        0x861d6c139c06c871,
        0x5f41df72e05e0487,
        0x25bd7e1e1ae26b1d,
        0xbe9f4004d662a41d,
        0x65bf58d483188546,
        0xd1b27cff69db13cc,
        0x01a6663372c1bb36,
        0x578dd7577b727f4d,
        0x19c78f066c083cf6,
        0xdbe014d4f9c391bb,
        0x97fbb2dd1d13ffb3,
        0x31c91e0af9ef8d4f,
        0x094dfc98402a43ba,
        0x069bd61bea37b752,
        0x5b72d762e8d986ca,
        0x72ee31865904bc85,
        0xd1f5fdc5cd36c33e,
        0xba9b4980a8947cad,
        0xece8f05eac49ab43,
        0x65fe1184abae38e7,
        0x2d7cb9dea5d31452,
        0xcc71489476e467e3,
        0x4c03a258a578c68c,
        0x00efdf9ecb0fd8fc,
        0x9924cad471e2666d,
        0x87f8668318f765e9,
        0xcb4dc57c1b55f5d8,
        0xd373835a86604859,
        0xe526568b5540e482,
        0x1f39040f08586fec,
        0xb764f3f00293f8e6,
        0x049443a2f6bd50a8,
        0x76fec88697d3941a,
        0x3efb70d039bae7a2,
        0xe2f4611368eca8a8,
        0x7c007a96e01d2425,
        0xbbcce5768e69c5bf,
        0x784fb4985c42aac3,
        0xf72b5091aa223874,
        0x3630333fb1e62e07,
        0x8e7319ebdebbb8de,
        0x2a3982bca959fa00,
        0xb2b98b9f964ba9b3,
        0xf7e31014adb71951,
        0xebd0fca3703acc82,
        0xec654e2a2fe6419a,
        0xb326132d55a52e2c,
        0x2248c57f44502978,
        0x32710c2f342daf16,
        0x0517b47b5acb2bec,
        0x4c7a718fca270937,
        0xd69142bed0bcc541,
        0xe40ebcb8ff52ce88,
        0x3e44a2dbc9f828d4,
        0xc74c2f4f8f873f58,
        0x3dbf648eb799e45b,
        0x33f22475ee0e86f8,
        0x1eb4f9ee16d47f65,
        0x40f8d2b8712744e3,
        0xb886b4da3cb14572,
        0x2086326fbdd6f64d,
        0xcc3de5907dd882b9,
        0xa2e8b49a5ee909df,
        0xdbfb8e7823964c10,
        0x70dd6089ef0df8d5,
        0x30141663cdd9c99f,
        0x04b805325c240365,
        0x7483d80314ac12d6,
        0x2b271cb91aa7f5f9,
        0x97e2245362abddf0,
        0x5a84f614232a9fab,
        0xf71125fcda4b7fa2,
        0x1ca5a61d74b27267,
        0x38cc6a9b3adbcb45,
        0xdde1bb85dc653e39,
        0xe9d0c8fa64f89fd4,
        0x02c5fb1ecd2b4188,
        0xf2bd137bca5756e5,
        0xadefe25d121be155,
        0x56cd1c3c5d893a8e,
        0x4c50d337beb65bb9,
        0x918c5151675cf567,
        0xaba649ffcfb56a1e,
        0x20c74ab26a2247cd,
        0x71166bac853c08da,
        0xb07befe2e584fc5d,
        0xda45ff2a588dbf32,
        0xdb98b03c4d75095e,
        0x60285ae1aaa65a4c,
        0xf93b686a263140b8,
        0xde469752ee1c180e,
        0xcec232dc04129aae,
        0xeb916baa1835ea04,
        0xd49c21c8b64388ff,
        0x72a82d9658864888,
        0x003348ef7eac66a8,
        0x7f6f67e655b209eb,
        0x532ffb0b7a941b25,
        0xd940ade6128deede,
        0xdf24f2a1af89fe23,
        0x95aa3b4988195ae0,
        0x3da649404f94be4a,
        0x692dad132c3f7e27,
        0x40aee76ecaaa9eb8,
        0x1294a01e09655024,
        0x6df797abdba4e4f5,
        0xea2fb6024c1d7032,
        0x5f4e0492295489fc,
        0x57972914ea22e06a,
        0x9a8137d133aad473,
        0xa2e6dd6ae7cdf2f3,
        0x9f42644f18086647,
        0x16d03301c170bd3e,
        0x908c416fa546656d,
        0xe081503be22e123e,
        0x077cf09116c4cc72,
        0xcbd25cd264b7f229,
        0x3db2f468ec594031,
        0x46c00e734c9badd5,
        0xd0ec0ac72075d861,
        0x3037cb3cf80b7630,
        0x574c3d7b3a2721c6,
        0xae99906a0076824b,
        0xb175a5418b532e70,
        0xd8b3e251ee231ddd,
        0xb433eec25dca1966,
        0x530f30dc5cff9a93,
        0x9ff03d98b53cd335,
        0xafc4225076558cdf,
        0xef81d3a28284402a,
        0x110bdbf51c110a28,
        0x9ae1b255d027e8f6,
        0x7de3e0aa24688332,
        0xe483c3ecd2067ee2,
        0xf829328b276137e6,
        0xa413ccad57562cad,
        0xe6118e8b496acb1f,
        0x8288dca6da5ec01f,
        0xa53777dc88c17255,
        0x8a00f1e0d5716eda,
        0x618e6f47b7a720a8,
        0x9e3907b0c692a841,
        0x978b42ca963f34f3,
        0x75e4b0cd98a7d7ef,
        0xde4dbd6e0b5f4752,
        0x0252e4153f34493f,
        0x50f0e7d803734ef9,
        0x237766a38ed167ee,
        0x4124414001ee39a0,
        0xd08df643e535bb21,
        0x34f575b5a9a80b74,
        0x2c343af87297f755,
        0xcd8b6d99d821f7cb,
        0xe376fd7256fc48ae,
        0xe1b06e7334352885,
        0xfa87b26f86c169eb,
        0x36c1604665a971de,
        0xdba147c2239c8e80,
        0x6b208e69fc7f0e24,
        0x8795395b6f2b60c3,
        0x05dabee9194907f4,
        0xb98175142f5ed902,
        0x5e1701e2021ddc81,
        0x0875aba2755eed08,
        0x778d83289251de95,
        0x3bfbe46a039ecb31,
        0xb24704fce4cbd7f9,
        0x6985ffe9a7c91e3d,
        0xc8efb13df249dabb,
        0xb1037e64b0f4c9f6,
        0x55f69fd197d6b7c3,
        0x672589d71d68a90c,
        0xbebdb8224f50a77e,
        0x3f589f80007374a7,
        0xd307f4635954182a,
        0xcff5850c10d4fd90,
        0xc6da02dfb6408e15,
        0x93daeef1e2b1a485,
        0x65d833208aeea625,
        0xe2b13fa13ed3b5fa,
        0x67053538130fb68e,
        0xc1042f6598218fa9,
        0xee5badca749b8a2e,
        0x6d22a3f947dae37d,
        0xb62c6d1657f4dbaf,
        0x6e007de69704c20b,
        0x1af2b913fc3841d8,
        0xdc0e47348e2e8e22,
        0x9b1ddef1cf958b22,
        0x632ed6b0233066b8,
        0xddd02d3311bed8f2,
        0xf147cfe1834656e9,
        0x399aaa49d511597a,
        0x6b14886979ec0309,
        0x64fc4ac36b5afb97,
        0xb82f78e07f7cf081,
        0x10925c9a323d0e1b,
        0xf451c79ee13c63f6,
        0x7c2fc180317876c7,
        0x35a12bd9eecb7d22,
        0x335654a539621f90,
        0xcc32a3f35db581f0,
        0xc60748a80b2369cb,
        0x7c4dd3b08591156b,
        0xac1ced4b6de22291,
        0xa32cfa2df134def5,
        0x627108918dea2a53,
        0x0555b1608fcb4ff4,
        0x143ee7ac43aaa33c,
        0xdae90ce7cf4fc218,
        0x4d68fc2582bcf4b5,
        0x37094e1849135d71,
        0xf7857e09f3d49fd8,
        0x007538c503768be7,
        0xedf648ba2f6be601,
        0xaa347664dd72513e,
        0xbe63893c6ef23b86,
        0x130b85710605af97,
        0xdd765c6b1ef6ab56,
        0xf3249a629a97dc6b,
        0x2a114f9020fab8e5,
        0x5a69e027cfc6ad08,
        0x3c4ccb36f1a5e050,
        0x2e9e7d596834f0a5,
        0x2430be6858fce789,
        0xe90b862f2466e597,
        0x895e2884f159a9ec,
        0x26ab8fa4902fcb57,
        0xa6efff5c54e1fa50,
        0x333ac4e5811a8255,
        0xa58d515f02498611,
        0xfe5a09dcb25c6ef4,
        0x03898988ab5f5818,
        0x289ff6242af6c617,
        0x3d9dd59fd381ea23,
        0x52d7d93d8a8aae51,
        0xc76a123d511f786f,
        0xf68901edaf00c46c,
        0x8c630871b590de80,
        0x05209c308991e091,
        0x1f809f99b4788177,
        0x11170c2eb6c19fd8,
        0x44433c779062ba58,
        0xc0acb51af1874c45,
        0x9f2e134284809fa1,
        0xedb523bd15c619fa,
        0x02d97fd53ecc23c0,
        0xacaf05a34462374c,
        0xddd9c6d34bffa11f,
    ];
    let mut state = create_bytes(seed);
    let gen = default_random_generator(&mut state);
    let mut i = 0usize;
    while i < want.len() {
        let got = uint64(gen);
        assert_eq!(
            got, want[i],
            "chacha8rand output {}: expected {:x}, got {:x}",
            i, want[i], got
        );
        i += 1;
    }
    return;
}

#[test]
fn test_chacha8rand_bytes() {
    let seed = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ123456";
    let want: [u64; 372] = [
        0xb773b6063d4616a5,
        0x1160af22a66abc3c,
        0x8c2599d9418d287c,
        0x7ee07e037edc5cd6,
        0xcfaa9ee02d1c16ad,
        0x0e090eef8febea79,
        0x3c82d271128b5b3e,
        0x9c5addc11252a34f,
        0xdf79bb617d6ceea6,
        0x36d553591f9d736a,
        0xeef0d14e181ee01f,
        0x089bfc760ae58436,
        0xd9e52b59cc2ad268,
        0xeb2fb4444b1b8aba,
        0x4f95c8a692c46661,
        0xc3c6323217cae62c,
        0x91ebb4367f4e2e7e,
        0x784cf2c6a0ec9bc6,
        0x5c34ec5c34eabe20,
        0x4f0a8f515570daa8,
        0xfc35dcb4113d6bf2,
        0x5b0da44c645554bc,
        0x6d963da3db21d9e1,
        0xeeaefc3150e500f3,
        0x2d37923dda3750a5,
        0x380d7a626d4bc8b0,
        0xeeaf68ede3d7ee49,
        0xf4356695883b717c,
        0x846a9021392495a4,
        0x8e8510549630a61b,
        0x18dc02545dbae493,
        0x0f8f9ff0a65a3d43,
        0xccf065f7190ff080,
        0xfd76d1aa39673330,
        0x95d232936cba6433,
        0x6c7456d1070cbd17,
        0x462acfdaff8c6562,
        0x5bafab866d34fc6a,
        0x0c862f78030a2988,
        0xd39a83e407c3163d,
        0xc00a2b7b45f22ebf,
        0x564307c62466b1a9,
        0x257e0424b0c072d4,
        0x6fb55e99496c28fe,
        0xae9873a88f5cd4e0,
        0x4657362ac60d3773,
        0x1c83f91ecdf23e8e,
        0x6fdc0792c15387c0,
        0x36dad2a30dfd2b5c,
        0xa4b593290595bdb7,
        0x4de18934e4cc02c5,
        0xcdc0d604f015e3a7,
        0xfba0dbf69ad80321,
        0x60e8bea3d139de87,
        0xd18a4d851ef48756,
        0x6366447c2215f34a,
        0x05682e97d3d007ee,
        0x4c0e8978c6d54ab2,
        0xcf1e9f6a6712edc2,
        0x061439414c80cfd3,
        0xd1a8b6e2745c0ead,
        0x31a7918d45c410e8,
        0xabcc61ad90216eec,
        0x4040d92d2032a71a,
        0x3cd2f66ffb40cd68,
        0xdcd051c07295857a,
        0xeab55cbcd9ab527e,
        0x18471dce781bdaac,
        0xf7f08cd144dc7252,
        0x5804e0b13d7f40d1,
        0x5cb1a446e4b2d35b,
        0xe6d4a728d2138a06,
        0x05223e40ca60dad8,
        0x2d61ec3206ac6a68,
        0xab692356874c17b8,
        0xc30954417676de1c,
        0x4f1ace3732225624,
        0xfba9510813988338,
        0x997f200f52752e11,
        0x1116aaafe86221fa,
        0x07ce3b5cb2a13519,
        0x2956bc72bc458314,
        0x4188b7926140eb78,
        0x56ca6dbfd4adea4d,
        0x7fe3c22349340ce5,
        0x35c08f9c37675f8a,
        0x11e1c7fbef5ed521,
        0x98adc8464ec1bc75,
        0xd163b2c73d1203f8,
        0x8c761ee043a2f3f3,
        0x24b99d6accecd7b7,
        0x793e31aa112f0370,
        0x8e87dc2a19285139,
        0x4247ae04f7096e25,
        0x514f3122926fe20f,
        0xdc6fb3f045d2a7e9,
        0x15cb30cecdd18eba,
        0xcbc7fdecf6900274,
        0x3fb5c696dc8ba021,
        0xd1664417c8d274e6,
        0x05f7e445ea457278,
        0xf920bbca1b9db657,
        0x0c1950b4da22cb99,
        0xf875baf1af09e292,
        0xbed3d7b84250f838,
        0xf198e8080fd74160,
        0xc9eda51d9b7ea703,
        0xf709ef55439bf8f6,
        0xd20c74feebf116fc,
        0x305668eb146d7546,
        0x829af3ec10d89787,
        0x15b8f9697b551dbc,
        0xfc823c6c8e64b8c9,
        0x345585e8183b40bc,
        0x674b4171d6581368,
        0x1234d81cd670e9f7,
        0x0e505210d8a55e19,
        0xe8258d69eeeca0dc,
        0x05d4c452e8baf67e,
        0xe8dbe30116a45599,
        0x1cf08ce1b1176f00,
        0xccf7d0a4b81ecb49,
        0x303fea136b2c430e,
        0x861d6c139c06c871,
        0x5f41df72e05e0487,
        0x25bd7e1e1ae26b1d,
        0xbe9f4004d662a41d,
        0x65bf58d483188546,
        0xd1b27cff69db13cc,
        0x01a6663372c1bb36,
        0x578dd7577b727f4d,
        0x19c78f066c083cf6,
        0xdbe014d4f9c391bb,
        0x97fbb2dd1d13ffb3,
        0x31c91e0af9ef8d4f,
        0x094dfc98402a43ba,
        0x069bd61bea37b752,
        0x5b72d762e8d986ca,
        0x72ee31865904bc85,
        0xd1f5fdc5cd36c33e,
        0xba9b4980a8947cad,
        0xece8f05eac49ab43,
        0x65fe1184abae38e7,
        0x2d7cb9dea5d31452,
        0xcc71489476e467e3,
        0x4c03a258a578c68c,
        0x00efdf9ecb0fd8fc,
        0x9924cad471e2666d,
        0x87f8668318f765e9,
        0xcb4dc57c1b55f5d8,
        0xd373835a86604859,
        0xe526568b5540e482,
        0x1f39040f08586fec,
        0xb764f3f00293f8e6,
        0x049443a2f6bd50a8,
        0x76fec88697d3941a,
        0x3efb70d039bae7a2,
        0xe2f4611368eca8a8,
        0x7c007a96e01d2425,
        0xbbcce5768e69c5bf,
        0x784fb4985c42aac3,
        0xf72b5091aa223874,
        0x3630333fb1e62e07,
        0x8e7319ebdebbb8de,
        0x2a3982bca959fa00,
        0xb2b98b9f964ba9b3,
        0xf7e31014adb71951,
        0xebd0fca3703acc82,
        0xec654e2a2fe6419a,
        0xb326132d55a52e2c,
        0x2248c57f44502978,
        0x32710c2f342daf16,
        0x0517b47b5acb2bec,
        0x4c7a718fca270937,
        0xd69142bed0bcc541,
        0xe40ebcb8ff52ce88,
        0x3e44a2dbc9f828d4,
        0xc74c2f4f8f873f58,
        0x3dbf648eb799e45b,
        0x33f22475ee0e86f8,
        0x1eb4f9ee16d47f65,
        0x40f8d2b8712744e3,
        0xb886b4da3cb14572,
        0x2086326fbdd6f64d,
        0xcc3de5907dd882b9,
        0xa2e8b49a5ee909df,
        0xdbfb8e7823964c10,
        0x70dd6089ef0df8d5,
        0x30141663cdd9c99f,
        0x04b805325c240365,
        0x7483d80314ac12d6,
        0x2b271cb91aa7f5f9,
        0x97e2245362abddf0,
        0x5a84f614232a9fab,
        0xf71125fcda4b7fa2,
        0x1ca5a61d74b27267,
        0x38cc6a9b3adbcb45,
        0xdde1bb85dc653e39,
        0xe9d0c8fa64f89fd4,
        0x02c5fb1ecd2b4188,
        0xf2bd137bca5756e5,
        0xadefe25d121be155,
        0x56cd1c3c5d893a8e,
        0x4c50d337beb65bb9,
        0x918c5151675cf567,
        0xaba649ffcfb56a1e,
        0x20c74ab26a2247cd,
        0x71166bac853c08da,
        0xb07befe2e584fc5d,
        0xda45ff2a588dbf32,
        0xdb98b03c4d75095e,
        0x60285ae1aaa65a4c,
        0xf93b686a263140b8,
        0xde469752ee1c180e,
        0xcec232dc04129aae,
        0xeb916baa1835ea04,
        0xd49c21c8b64388ff,
        0x72a82d9658864888,
        0x003348ef7eac66a8,
        0x7f6f67e655b209eb,
        0x532ffb0b7a941b25,
        0xd940ade6128deede,
        0xdf24f2a1af89fe23,
        0x95aa3b4988195ae0,
        0x3da649404f94be4a,
        0x692dad132c3f7e27,
        0x40aee76ecaaa9eb8,
        0x1294a01e09655024,
        0x6df797abdba4e4f5,
        0xea2fb6024c1d7032,
        0x5f4e0492295489fc,
        0x57972914ea22e06a,
        0x9a8137d133aad473,
        0xa2e6dd6ae7cdf2f3,
        0x9f42644f18086647,
        0x16d03301c170bd3e,
        0x908c416fa546656d,
        0xe081503be22e123e,
        0x077cf09116c4cc72,
        0xcbd25cd264b7f229,
        0x3db2f468ec594031,
        0x46c00e734c9badd5,
        0xd0ec0ac72075d861,
        0x3037cb3cf80b7630,
        0x574c3d7b3a2721c6,
        0xae99906a0076824b,
        0xb175a5418b532e70,
        0xd8b3e251ee231ddd,
        0xb433eec25dca1966,
        0x530f30dc5cff9a93,
        0x9ff03d98b53cd335,
        0xafc4225076558cdf,
        0xef81d3a28284402a,
        0x110bdbf51c110a28,
        0x9ae1b255d027e8f6,
        0x7de3e0aa24688332,
        0xe483c3ecd2067ee2,
        0xf829328b276137e6,
        0xa413ccad57562cad,
        0xe6118e8b496acb1f,
        0x8288dca6da5ec01f,
        0xa53777dc88c17255,
        0x8a00f1e0d5716eda,
        0x618e6f47b7a720a8,
        0x9e3907b0c692a841,
        0x978b42ca963f34f3,
        0x75e4b0cd98a7d7ef,
        0xde4dbd6e0b5f4752,
        0x0252e4153f34493f,
        0x50f0e7d803734ef9,
        0x237766a38ed167ee,
        0x4124414001ee39a0,
        0xd08df643e535bb21,
        0x34f575b5a9a80b74,
        0x2c343af87297f755,
        0xcd8b6d99d821f7cb,
        0xe376fd7256fc48ae,
        0xe1b06e7334352885,
        0xfa87b26f86c169eb,
        0x36c1604665a971de,
        0xdba147c2239c8e80,
        0x6b208e69fc7f0e24,
        0x8795395b6f2b60c3,
        0x05dabee9194907f4,
        0xb98175142f5ed902,
        0x5e1701e2021ddc81,
        0x0875aba2755eed08,
        0x778d83289251de95,
        0x3bfbe46a039ecb31,
        0xb24704fce4cbd7f9,
        0x6985ffe9a7c91e3d,
        0xc8efb13df249dabb,
        0xb1037e64b0f4c9f6,
        0x55f69fd197d6b7c3,
        0x672589d71d68a90c,
        0xbebdb8224f50a77e,
        0x3f589f80007374a7,
        0xd307f4635954182a,
        0xcff5850c10d4fd90,
        0xc6da02dfb6408e15,
        0x93daeef1e2b1a485,
        0x65d833208aeea625,
        0xe2b13fa13ed3b5fa,
        0x67053538130fb68e,
        0xc1042f6598218fa9,
        0xee5badca749b8a2e,
        0x6d22a3f947dae37d,
        0xb62c6d1657f4dbaf,
        0x6e007de69704c20b,
        0x1af2b913fc3841d8,
        0xdc0e47348e2e8e22,
        0x9b1ddef1cf958b22,
        0x632ed6b0233066b8,
        0xddd02d3311bed8f2,
        0xf147cfe1834656e9,
        0x399aaa49d511597a,
        0x6b14886979ec0309,
        0x64fc4ac36b5afb97,
        0xb82f78e07f7cf081,
        0x10925c9a323d0e1b,
        0xf451c79ee13c63f6,
        0x7c2fc180317876c7,
        0x35a12bd9eecb7d22,
        0x335654a539621f90,
        0xcc32a3f35db581f0,
        0xc60748a80b2369cb,
        0x7c4dd3b08591156b,
        0xac1ced4b6de22291,
        0xa32cfa2df134def5,
        0x627108918dea2a53,
        0x0555b1608fcb4ff4,
        0x143ee7ac43aaa33c,
        0xdae90ce7cf4fc218,
        0x4d68fc2582bcf4b5,
        0x37094e1849135d71,
        0xf7857e09f3d49fd8,
        0x007538c503768be7,
        0xedf648ba2f6be601,
        0xaa347664dd72513e,
        0xbe63893c6ef23b86,
        0x130b85710605af97,
        0xdd765c6b1ef6ab56,
        0xf3249a629a97dc6b,
        0x2a114f9020fab8e5,
        0x5a69e027cfc6ad08,
        0x3c4ccb36f1a5e050,
        0x2e9e7d596834f0a5,
        0x2430be6858fce789,
        0xe90b862f2466e597,
        0x895e2884f159a9ec,
        0x26ab8fa4902fcb57,
        0xa6efff5c54e1fa50,
        0x333ac4e5811a8255,
        0xa58d515f02498611,
        0xfe5a09dcb25c6ef4,
        0x03898988ab5f5818,
        0x289ff6242af6c617,
        0x3d9dd59fd381ea23,
        0x52d7d93d8a8aae51,
        0xc76a123d511f786f,
        0xf68901edaf00c46c,
        0x8c630871b590de80,
        0x05209c308991e091,
        0x1f809f99b4788177,
        0x11170c2eb6c19fd8,
        0x44433c779062ba58,
        0xc0acb51af1874c45,
        0x9f2e134284809fa1,
        0xedb523bd15c619fa,
        0x02d97fd53ecc23c0,
        0xacaf05a34462374c,
        0xddd9c6d34bffa11f,
    ];
    let mut state = create_bytes(seed);
    let gen = default_random_generator(&mut state);
    let mut buf: Vec<u8> = Vec::with_capacity(want.len() * 8);
    let mut i = 0usize;
    while i < want.len() * 8 {
        buf.push(0);
        i += 1;
    }
    let n = read(&mut buf, gen);
    assert_eq!(
        n,
        buf.len(),
        "insufficient output: got {} (expected {})",
        n,
        buf.len()
    );
    let mut k = 0usize;
    while k < want.len() {
        let mut b = [0u8; 8];
        let mut j = 0usize;
        while j < 8 {
            b[j] = buf[k * 8 + j];
            j += 1;
        }
        let actual = u64::from_le_bytes(b);
        assert_eq!(
            actual, want[k],
            "chacha8rand bulk output {}: expected {:x}, got {:x}",
            k, want[k], actual
        );
        k += 1;
    }

    let mut state2 = create_bytes(seed);
    let gen2 = default_random_generator(&mut state2);
    let mut tmp = [0u8; 8];
    let mut off = 0usize;
    let mut len = 1usize;
    while len < 8 {
        let got = read(&mut tmp[..len], gen2);
        assert_eq!(got, len);
        let mut j = 0usize;
        while j < len {
            assert_eq!(tmp[j], buf[off + j]);
            j += 1;
        }
        off += 8;
        len += 1;
    }
    return;
}

#[test]
fn test_fill_entropy() {
    let sizes: [usize; 13] = [0, 1, 2, 7, 8, 9, 15, 16, 31, 32, 33, 64, 257];
    let mut si = 0usize;
    while si < sizes.len() {
        let len = sizes[si];
        let mut buf: Vec<u8> = Vec::with_capacity(len);
        let mut i = 0usize;
        while i < len {
            buf.push(0u8);
            i += 1;
        }
        let ok = fill_entropy(&mut buf);
        assert!(ok, "fill_entropy({}) returned false", len);
        assert_eq!(buf.len(), len, "fill_entropy({}) changed length", len);
        si += 1;
    }

    let mut empty: [u8; 0] = [];
    assert!(
        fill_entropy(&mut empty),
        "fill_entropy on empty buffer returned false"
    );

    let mut one = [0u8; 1];
    assert!(fill_random(&mut one), "fill_random(1) returned false");
    let mut seven = [0u8; 7];
    assert!(read_entropy(&mut seven), "read_entropy(7) returned false");
    let mut nine = [0u8; 9];
    assert!(fill_entropy(&mut nine), "fill_entropy(9) returned false");
    let mut large = [0u8; 4096];
    assert!(
        fill_entropy(&mut large),
        "fill_entropy(4096) returned false"
    );
    assert!(
        fill_entropy(&mut large),
        "repeated fill_entropy returned false"
    );
    return;
}
