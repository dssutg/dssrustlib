// This uses the bitsliced 64-bit general purpose register SWAR AES round function from the inlined ct64 module.

use crate::ct64;

// Implementation is an AES round implementation selector for AEGIS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Implementation {
    /// Portable bitsliced implementation.
    #[default]
    Portable,
    ///
    Hardware,
}

/// DEFAULT_IMPLEMENTATION is the implementation that will be used by default if possible.
pub const DEFAULT_IMPLEMENTATION: Implementation = Implementation::Hardware;

/// KEY_SIZE_128L is the AEGIS-128L key size in bytes.
pub const KEY_SIZE_128L: usize = 16;
/// KEY_SIZE_256 is the AEGIS-256 key size in bytes.
pub const KEY_SIZE_256: usize = 32;
/// IV_SIZE_128L is the AEGIS-128L IV size in bytes.
pub const IV_SIZE_128L: usize = 16;
/// IV_SIZE_256 is the AEGIS-256 IV size in bytes.
pub const IV_SIZE_256: usize = 32;
/// TAG_SIZE_128 is the AEGIS-128L or AEGIS-256 128-bit tag size in bytes.
pub const TAG_SIZE_128: usize = 16;
/// TAG_SIZE_256 is the AEGIS-128L or AEGIS-256 256-bit tag size in bytes.
pub const TAG_SIZE_256: usize = 32;

const RATE_128L: usize = 32;
const RATE_256: usize = 16;
const RATE_MAX: usize = RATE_128L;

const C0: [u8; 16] = [
    0x00, 0x01, 0x01, 0x02, 0x03, 0x05, 0x08, 0x0d, 0x15, 0x22, 0x37, 0x59, 0x90, 0xe9, 0x79, 0x62,
];
const C1: [u8; 16] = [
    0xdb, 0x3d, 0x18, 0x55, 0x6d, 0xc2, 0x2f, 0xf1, 0x20, 0x11, 0x31, 0x42, 0x73, 0xb5, 0x28, 0xdd,
];

/// Context is a keyed AEGIS-128L or AEGIS-256 instance.
#[derive(Default)]
pub struct Context {
    _key: [u8; KEY_SIZE_256],
    _key_len: usize,
    _impl: Implementation,
    _is_initialized: bool,
}

// State_SW is the portable software state.
#[derive(Default)]
struct State_SW {
    s0_0: u64,
    s0_1: u64,
    s1_0: u64,
    s1_1: u64,
    s2_0: u64,
    s2_1: u64,
    s3_0: u64,
    s3_1: u64,
    s4_0: u64,
    s4_1: u64,
    s5_0: u64,
    s5_1: u64,
    s6_0: u64,
    s6_1: u64,
    s7_0: u64,
    s7_1: u64,
    q_k: [u64; 8],
    q_b: [u64; 8],
    rate: usize,
}

/// is_hardware_accelerated returns true if and only if hardware accelerated AEGIS is supported.
pub fn is_hardware_accelerated() -> bool {
    return false;
}

// zero_state clears the portable state.
fn zero_state(st: &mut State_SW) {
    *st = State_SW::default();
    return;
}

// compare_constant_time returns true if and only if a and b are equal, accumulating XOR differences without early exit on content.
fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v = 0u8;
    let mut i = 0usize;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let eq = ((v as u32).wrapping_sub(1) >> 31) & 1;
    return eq == 1;
}

// validate_common_slice_sizes enforces the tag and IV size rules.
fn validate_common_slice_sizes(ctx: &Context, tag: &[u8], iv: &[u8], aad: &[u8], text: &[u8]) {
    match tag.len() {
        TAG_SIZE_128 => {}
        TAG_SIZE_256 => {}
        _ => {
            panic!("crypto/aegis: invalid tag size");
        }
    }

    let iv_ok: bool;
    match ctx._key_len {
        KEY_SIZE_128L => {
            iv_ok = iv.len() == IV_SIZE_128L;
        }
        KEY_SIZE_256 => {
            iv_ok = iv.len() == IV_SIZE_256;
        }
        _ => {
            iv_ok = false;
        }
    }
    assert!(iv_ok, "crypto/aegis: invalid IV size");
    let _ = aad;
    let _ = text;
    return;
}

/// init initializes a [Context] with the provided key, for AEGIS-128L or AEGIS-256.
pub fn init(ctx: &mut Context, key: &[u8], impl_kind: Implementation) {
    match key.len() {
        KEY_SIZE_128L => {}
        KEY_SIZE_256 => {}
        _ => {
            panic!("crypto/aegis: invalid key size");
        }
    }

    let mut i = 0usize;
    while i < key.len() {
        ctx._key[i] = key[i];
        i += 1;
    }
    ctx._key_len = key.len();
    ctx._impl = impl_kind;
    if ctx._impl == Implementation::Hardware && !is_hardware_accelerated() {
        ctx._impl = Implementation::Portable;
    }
    ctx._is_initialized = true;
    return;
}

// update_sw_128l is one AEGIS-128L update step.
fn update_sw_128l(st: &mut State_SW, m0_0: u64, m0_1: u64, m1_0: u64, m1_1: u64) {
    let p = ct64::xor_interleaved(st.s0_0, st.s0_1, m0_0, m0_1);
    st.q_k[0] = p.0;
    st.q_k[4] = p.1;
    st.q_k[1] = st.s1_0;
    st.q_k[5] = st.s1_1;
    st.q_k[2] = st.s2_0;
    st.q_k[6] = st.s2_1;
    st.q_k[3] = st.s3_0;
    st.q_k[7] = st.s3_1;
    ct64::orthogonalize(&mut st.q_k);

    st.q_b[0] = st.s7_0;
    st.q_b[4] = st.s7_1;
    st.q_b[1] = st.s0_0;
    st.q_b[5] = st.s0_1;
    st.q_b[2] = st.s1_0;
    st.q_b[6] = st.s1_1;
    st.q_b[3] = st.s2_0;
    st.q_b[7] = st.s2_1;
    ct64::orthogonalize(&mut st.q_b);

    ct64::sub_bytes(&mut st.q_b);
    ct64::shift_rows(&mut st.q_b);
    ct64::mix_columns(&mut st.q_b);
    ct64::add_round_key(&mut st.q_b, &st.q_k);
    ct64::orthogonalize(&mut st.q_b);

    st.s0_0 = st.q_b[0];
    st.s0_1 = st.q_b[4];
    st.s1_0 = st.q_b[1];
    st.s1_1 = st.q_b[5];
    st.s2_0 = st.q_b[2];
    st.s2_1 = st.q_b[6];
    let s3_0 = st.q_b[3];
    let s3_1 = st.q_b[7];

    let p = ct64::xor_interleaved(st.s4_0, st.s4_1, m1_0, m1_1);
    st.q_k[0] = p.0;
    st.q_k[4] = p.1;
    st.q_k[1] = st.s5_0;
    st.q_k[5] = st.s5_1;
    st.q_k[2] = st.s6_0;
    st.q_k[6] = st.s6_1;
    st.q_k[3] = st.s7_0;
    st.q_k[7] = st.s7_1;
    ct64::orthogonalize(&mut st.q_k);

    st.q_b[0] = st.s3_0;
    st.q_b[4] = st.s3_1;
    st.q_b[1] = st.s4_0;
    st.q_b[5] = st.s4_1;
    st.q_b[2] = st.s5_0;
    st.q_b[6] = st.s5_1;
    st.q_b[3] = st.s6_0;
    st.q_b[7] = st.s6_1;
    ct64::orthogonalize(&mut st.q_b);

    ct64::sub_bytes(&mut st.q_b);
    ct64::shift_rows(&mut st.q_b);
    ct64::mix_columns(&mut st.q_b);
    ct64::add_round_key(&mut st.q_b, &st.q_k);
    ct64::orthogonalize(&mut st.q_b);

    st.s3_0 = s3_0;
    st.s3_1 = s3_1;
    st.s4_0 = st.q_b[0];
    st.s4_1 = st.q_b[4];
    st.s5_0 = st.q_b[1];
    st.s5_1 = st.q_b[5];
    st.s6_0 = st.q_b[2];
    st.s6_1 = st.q_b[6];
    st.s7_0 = st.q_b[3];
    st.s7_1 = st.q_b[7];
    return;
}

// update_sw_256 is one AEGIS-256 update step.
fn update_sw_256(st: &mut State_SW, m_0: u64, m_1: u64) {
    let p = ct64::xor_interleaved(st.s0_0, st.s0_1, m_0, m_1);
    st.q_k[0] = p.0;
    st.q_k[4] = p.1;
    st.q_k[1] = st.s1_0;
    st.q_k[5] = st.s1_1;
    st.q_k[2] = st.s2_0;
    st.q_k[6] = st.s2_1;
    st.q_k[3] = st.s3_0;
    st.q_k[7] = st.s3_1;
    ct64::orthogonalize(&mut st.q_k);

    st.q_b[0] = st.s5_0;
    st.q_b[4] = st.s5_1;
    st.q_b[1] = st.s0_0;
    st.q_b[5] = st.s0_1;
    st.q_b[2] = st.s1_0;
    st.q_b[6] = st.s1_1;
    st.q_b[3] = st.s2_0;
    st.q_b[7] = st.s2_1;
    ct64::orthogonalize(&mut st.q_b);

    ct64::sub_bytes(&mut st.q_b);
    ct64::shift_rows(&mut st.q_b);
    ct64::mix_columns(&mut st.q_b);
    ct64::add_round_key(&mut st.q_b, &st.q_k);
    ct64::orthogonalize(&mut st.q_b);

    st.s0_0 = st.q_b[0];
    st.s0_1 = st.q_b[4];
    st.s1_0 = st.q_b[1];
    st.s1_1 = st.q_b[5];
    st.s2_0 = st.q_b[2];
    st.s2_1 = st.q_b[6];
    let s3_0 = st.q_b[3];
    let s3_1 = st.q_b[7];

    st.q_k[0] = st.s4_0;
    st.q_k[4] = st.s4_1;
    st.q_k[1] = st.s5_0;
    st.q_k[5] = st.s5_1;
    ct64::orthogonalize(&mut st.q_k);

    st.q_b[0] = st.s3_0;
    st.q_b[4] = st.s3_1;
    st.q_b[1] = st.s4_0;
    st.q_b[5] = st.s4_1;
    ct64::orthogonalize(&mut st.q_b);

    ct64::sub_bytes(&mut st.q_b);
    ct64::shift_rows(&mut st.q_b);
    ct64::mix_columns(&mut st.q_b);
    ct64::add_round_key(&mut st.q_b, &st.q_k);
    ct64::orthogonalize(&mut st.q_b);

    st.s3_0 = s3_0;
    st.s3_1 = s3_1;
    st.s4_0 = st.q_b[0];
    st.s4_1 = st.q_b[4];
    st.s5_0 = st.q_b[1];
    st.s5_1 = st.q_b[5];
    return;
}

// init_sw initializes the portable state from key and IV.
fn init_sw(ctx: &Context, st: &mut State_SW, iv: &[u8]) {
    match ctx._key_len {
        KEY_SIZE_128L => {
            let key = ct64::load_interleaved(&ctx._key[0..16]);
            let ivp = ct64::load_interleaved(iv);
            let p = ct64::xor_interleaved(key.0, key.1, ivp.0, ivp.1);
            st.s0_0 = p.0;
            st.s0_1 = p.1;
            let p = ct64::load_interleaved(&C1);
            st.s1_0 = p.0;
            st.s1_1 = p.1;
            let p = ct64::load_interleaved(&C0);
            st.s2_0 = p.0;
            st.s2_1 = p.1;
            st.s3_0 = st.s1_0;
            st.s3_1 = st.s1_1;
            st.s4_0 = st.s0_0;
            st.s4_1 = st.s0_1;
            let p = ct64::xor_interleaved(key.0, key.1, st.s2_0, st.s2_1);
            st.s5_0 = p.0;
            st.s5_1 = p.1;
            let p = ct64::xor_interleaved(key.0, key.1, st.s1_0, st.s1_1);
            st.s6_0 = p.0;
            st.s6_1 = p.1;
            st.s7_0 = st.s5_0;
            st.s7_1 = st.s5_1;
            st.rate = RATE_128L;

            let mut r = 0usize;
            while r < 10 {
                update_sw_128l(st, ivp.0, ivp.1, key.0, key.1);
                r += 1;
            }
        }
        KEY_SIZE_256 => {
            let k0 = ct64::load_interleaved(&ctx._key[0..16]);
            let k1 = ct64::load_interleaved(&ctx._key[16..32]);
            let n0 = ct64::load_interleaved(&iv[0..16]);
            let n1 = ct64::load_interleaved(&iv[16..32]);

            let p = ct64::xor_interleaved(k0.0, k0.1, n0.0, n0.1);
            st.s0_0 = p.0;
            st.s0_1 = p.1;
            let p = ct64::xor_interleaved(k1.0, k1.1, n1.0, n1.1);
            st.s1_0 = p.0;
            st.s1_1 = p.1;
            let p = ct64::load_interleaved(&C1);
            st.s2_0 = p.0;
            st.s2_1 = p.1;
            let p = ct64::load_interleaved(&C0);
            st.s3_0 = p.0;
            st.s3_1 = p.1;
            let p = ct64::xor_interleaved(k0.0, k0.1, st.s3_0, st.s3_1);
            st.s4_0 = p.0;
            st.s4_1 = p.1;
            let p = ct64::xor_interleaved(k1.0, k1.1, st.s2_0, st.s2_1);
            st.s5_0 = p.0;
            st.s5_1 = p.1;
            st.rate = RATE_256;

            let u0_0 = st.s0_0;
            let u0_1 = st.s0_1;
            let u1_0 = st.s1_0;
            let u1_1 = st.s1_1;
            let mut r = 0usize;
            while r < 4 {
                update_sw_256(st, k0.0, k0.1);
                update_sw_256(st, k1.0, k1.1);
                update_sw_256(st, u0_0, u0_1);
                update_sw_256(st, u1_0, u1_1);
                r += 1;
            }
        }
        _ => {
            panic!("crypto/aegis: invalid key size");
        }
    }
    return;
}

// absorb_sw_128l absorbs one 32-byte AAD block.
fn absorb_sw_128l(st: &mut State_SW, ai: &[u8]) {
    let a = ct64::load_interleaved(&ai[0..16]);
    let b = ct64::load_interleaved(&ai[16..32]);
    update_sw_128l(st, a.0, a.1, b.0, b.1);
    return;
}

// absorb_sw_256 absorbs one 16-byte AAD block.
fn absorb_sw_256(st: &mut State_SW, ai: &[u8]) {
    let m = ct64::load_interleaved(&ai[0..16]);
    update_sw_256(st, m.0, m.1);
    return;
}

// absorb_sw absorbs all associated data.
fn absorb_sw(st: &mut State_SW, aad: &[u8]) {
    let mut ai = aad;
    let mut l = aad.len();
    match st.rate {
        RATE_128L => {
            while l >= RATE_128L {
                absorb_sw_128l(st, &ai[0..RATE_128L]);
                ai = &ai[RATE_128L..];
                l -= RATE_128L;
            }
        }
        RATE_256 => {
            while l >= RATE_256 {
                absorb_sw_256(st, &ai[0..RATE_256]);
                ai = &ai[RATE_256..];
                l -= RATE_256;
            }
        }
        _ => {}
    }

    // Pad out the remainder with 0s till it is rate sized.
    if l > 0 {
        let mut tmp = [0u8; RATE_MAX];
        let mut i = 0usize;
        while i < l {
            tmp[i] = ai[i];
            i += 1;
        }
        match st.rate {
            RATE_128L => {
                absorb_sw_128l(st, &tmp);
            }
            RATE_256 => {
                absorb_sw_256(st, &tmp[0..RATE_256]);
            }
            _ => {}
        }
    }
    return;
}

// z_sw_128l returns the two 16-byte keystream blocks.
fn z_sw_128l(st: &State_SW) -> (u64, u64, u64, u64) {
    let a = ct64::and_interleaved(st.s2_0, st.s2_1, st.s3_0, st.s3_1);
    let b = ct64::xor_interleaved(st.s1_0, st.s1_1, a.0, a.1);
    let z0 = ct64::xor_interleaved(st.s6_0, st.s6_1, b.0, b.1);

    let a = ct64::and_interleaved(st.s6_0, st.s6_1, st.s7_0, st.s7_1);
    let b = ct64::xor_interleaved(st.s5_0, st.s5_1, a.0, a.1);
    let z1 = ct64::xor_interleaved(st.s2_0, st.s2_1, b.0, b.1);

    return (z0.0, z0.1, z1.0, z1.1);
}

// z_sw_256 returns the 16-byte keystream block.
fn z_sw_256(st: &State_SW) -> (u64, u64) {
    let a = ct64::and_interleaved(st.s2_0, st.s2_1, st.s3_0, st.s3_1);
    let b = ct64::xor_interleaved(st.s5_0, st.s5_1, a.0, a.1);
    let c = ct64::xor_interleaved(st.s4_0, st.s4_1, b.0, b.1);
    return ct64::xor_interleaved(st.s1_0, st.s1_1, c.0, c.1);
}

// enc_sw_128l encrypts one 32-byte block.
fn enc_sw_128l(st: &mut State_SW, ci: &mut [u8], xi: &[u8]) {
    let z = z_sw_128l(st);
    let t0 = ct64::load_interleaved(&xi[0..16]);
    let t1 = ct64::load_interleaved(&xi[16..32]);
    update_sw_128l(st, t0.0, t0.1, t1.0, t1.1);

    let out0 = ct64::xor_interleaved(t0.0, t0.1, z.0, z.1);
    let out1 = ct64::xor_interleaved(t1.0, t1.1, z.2, z.3);
    ct64::store_interleaved(&mut ci[0..16], out0.0, out0.1);
    ct64::store_interleaved(&mut ci[16..32], out1.0, out1.1);
    return;
}

// enc_sw_256 encrypts one 16-byte block.
fn enc_sw_256(st: &mut State_SW, ci: &mut [u8], xi: &[u8]) {
    let z = z_sw_256(st);
    let x = ct64::load_interleaved(&xi[0..16]);
    update_sw_256(st, x.0, x.1);
    let c = ct64::xor_interleaved(x.0, x.1, z.0, z.1);
    ct64::store_interleaved(&mut ci[0..16], c.0, c.1);
    return;
}

// enc_sw encrypts plaintext into ciphertext.
fn enc_sw(st: &mut State_SW, dst: &mut [u8], src: &[u8]) {
    let mut ci_off = 0usize;
    let mut xi_off = 0usize;
    let mut l = src.len();
    match st.rate {
        RATE_128L => {
            while l >= RATE_128L {
                let mut tmp_c = [0u8; RATE_128L];
                enc_sw_128l(st, &mut tmp_c, &src[xi_off..xi_off + RATE_128L]);
                dst[ci_off..ci_off + RATE_128L].copy_from_slice(&tmp_c);
                ci_off += RATE_128L;
                xi_off += RATE_128L;
                l -= RATE_128L;
            }
        }
        RATE_256 => {
            while l >= RATE_256 {
                let mut tmp_c = [0u8; RATE_256];
                enc_sw_256(st, &mut tmp_c, &src[xi_off..xi_off + RATE_256]);
                dst[ci_off..ci_off + RATE_256].copy_from_slice(&tmp_c);
                ci_off += RATE_256;
                xi_off += RATE_256;
                l -= RATE_256;
            }
        }
        _ => {}
    }

    // Pad out the remainder with 0s till it is rate sized.
    if l > 0 {
        let mut tmp = [0u8; RATE_MAX];
        let mut i = 0usize;
        while i < l {
            tmp[i] = src[xi_off + i];
            i += 1;
        }
        match st.rate {
            RATE_128L => {
                let mut out = [0u8; RATE_128L];
                enc_sw_128l(st, &mut out, &tmp);
                let mut j = 0usize;
                while j < l {
                    dst[ci_off + j] = out[j];
                    j += 1;
                }
            }
            RATE_256 => {
                let mut out = [0u8; RATE_256];
                enc_sw_256(st, &mut out, &tmp[0..RATE_256]);
                let mut j = 0usize;
                while j < l {
                    dst[ci_off + j] = out[j];
                    j += 1;
                }
            }
            _ => {}
        }
    }
    return;
}

// dec_sw_128l decrypts one 32-byte block.
fn dec_sw_128l(st: &mut State_SW, xi: &mut [u8], ci: &[u8]) {
    let z = z_sw_128l(st);
    let t0 = ct64::load_interleaved(&ci[0..16]);
    let t1 = ct64::load_interleaved(&ci[16..32]);
    let out0 = ct64::xor_interleaved(t0.0, t0.1, z.0, z.1);
    let out1 = ct64::xor_interleaved(t1.0, t1.1, z.2, z.3);
    update_sw_128l(st, out0.0, out0.1, out1.0, out1.1);
    ct64::store_interleaved(&mut xi[0..16], out0.0, out0.1);
    ct64::store_interleaved(&mut xi[16..32], out1.0, out1.1);
    return;
}

// dec_sw_256 decrypts one 16-byte block.
fn dec_sw_256(st: &mut State_SW, xi: &mut [u8], ci: &[u8]) {
    let z = z_sw_256(st);
    let c = ct64::load_interleaved(&ci[0..16]);
    let x = ct64::xor_interleaved(c.0, c.1, z.0, z.1);
    update_sw_256(st, x.0, x.1);
    ct64::store_interleaved(&mut xi[0..16], x.0, x.1);
    return;
}

// dec_partial_sw_128l handles a final partial 128L block.
fn dec_partial_sw_128l(st: &mut State_SW, xn: &mut [u8], cn: &[u8]) {
    let mut tmp = [0u8; RATE_128L];
    let z = z_sw_128l(st);
    let mut i = 0usize;
    while i < cn.len() {
        tmp[i] = cn[i];
        i += 1;
    }

    let t0 = ct64::load_interleaved(&tmp[0..16]);
    let t1 = ct64::load_interleaved(&tmp[16..32]);
    let out0 = ct64::xor_interleaved(t0.0, t0.1, z.0, z.1);
    let out1 = ct64::xor_interleaved(t1.0, t1.1, z.2, z.3);
    ct64::store_interleaved(&mut tmp[0..16], out0.0, out0.1);
    ct64::store_interleaved(&mut tmp[16..32], out1.0, out1.1);
    i = 0;
    while i < xn.len() {
        xn[i] = tmp[i];
        i += 1;
    }

    let mut off = xn.len();
    while off < RATE_128L {
        tmp[off] = 0;
        off += 1;
    }
    let a = ct64::load_interleaved(&tmp[0..16]);
    let b = ct64::load_interleaved(&tmp[16..32]);
    update_sw_128l(st, a.0, a.1, b.0, b.1);
    ct64::zero_u8(&mut tmp);
    return;
}

// dec_partial_sw_256 handles a final partial 256 block.
fn dec_partial_sw_256(st: &mut State_SW, xn: &mut [u8], cn: &[u8]) {
    let mut tmp = [0u8; RATE_256];
    let z = z_sw_256(st);
    let mut i = 0usize;
    while i < cn.len() {
        tmp[i] = cn[i];
        i += 1;
    }
    let c = ct64::load_interleaved(&tmp[0..16]);
    let x = ct64::xor_interleaved(c.0, c.1, z.0, z.1);
    ct64::store_interleaved(&mut tmp[0..16], x.0, x.1);
    i = 0;
    while i < xn.len() {
        xn[i] = tmp[i];
        i += 1;
    }
    let mut off = xn.len();
    while off < RATE_256 {
        tmp[off] = 0;
        off += 1;
    }
    let a = ct64::load_interleaved(&tmp[0..16]);
    update_sw_256(st, a.0, a.1);
    ct64::zero_u8(&mut tmp);
    return;
}

// dec_sw decrypts ciphertext into plaintext.
fn dec_sw(st: &mut State_SW, dst: &mut [u8], src: &[u8]) {
    let mut xi_off = 0usize;
    let mut ci_off = 0usize;
    let mut l = src.len();
    match st.rate {
        RATE_128L => {
            while l >= RATE_128L {
                let mut tmp_x = [0u8; RATE_128L];
                dec_sw_128l(st, &mut tmp_x, &src[ci_off..ci_off + RATE_128L]);
                dst[xi_off..xi_off + RATE_128L].copy_from_slice(&tmp_x);
                xi_off += RATE_128L;
                ci_off += RATE_128L;
                l -= RATE_128L;
            }
        }
        RATE_256 => {
            while l >= RATE_256 {
                let mut tmp_x = [0u8; RATE_256];
                dec_sw_256(st, &mut tmp_x, &src[ci_off..ci_off + RATE_256]);
                dst[xi_off..xi_off + RATE_256].copy_from_slice(&tmp_x);
                xi_off += RATE_256;
                ci_off += RATE_256;
                l -= RATE_256;
            }
        }
        _ => {}
    }

    // Process the remainder.
    if l > 0 {
        match st.rate {
            RATE_128L => {
                let mut tmp_x = [0u8; RATE_128L];
                dec_partial_sw_128l(st, &mut tmp_x[0..l], &src[ci_off..ci_off + l]);
                dst[xi_off..xi_off + l].copy_from_slice(&tmp_x[0..l]);
            }
            RATE_256 => {
                let mut tmp_x = [0u8; RATE_256];
                dec_partial_sw_256(st, &mut tmp_x[0..l], &src[ci_off..ci_off + l]);
                dst[xi_off..xi_off + l].copy_from_slice(&tmp_x[0..l]);
            }
            _ => {}
        }
    }
    return;
}

// finalize_sw computes and writes the authentication tag.
fn finalize_sw(st: &mut State_SW, tag: &mut [u8], ad_len: usize, msg_len: usize) {
    let mut tmp = [0u8; 16];
    ct64::put_u64le(&mut tmp[0..8], (ad_len as u64) * 8);
    ct64::put_u64le(&mut tmp[8..16], (msg_len as u64) * 8);
    let mut t = ct64::load_interleaved(&tmp);

    let t0_0: u64;
    let t0_1: u64;
    let t1_0: u64;
    let t1_1: u64;
    match st.rate {
        RATE_128L => {
            let p = ct64::xor_interleaved(st.s2_0, st.s2_1, t.0, t.1);
            t.0 = p.0;
            t.1 = p.1;
            let mut r = 0usize;
            while r < 7 {
                update_sw_128l(st, t.0, t.1, t.0, t.1);
                r += 1;
            }

            let a = ct64::xor_interleaved(st.s0_0, st.s0_1, st.s1_0, st.s1_1);
            let b = ct64::xor_interleaved(a.0, a.1, st.s2_0, st.s2_1);
            let c = ct64::xor_interleaved(b.0, b.1, st.s3_0, st.s3_1);
            t0_0 = c.0;
            t0_1 = c.1;

            let d = ct64::xor_interleaved(st.s4_0, st.s4_1, st.s5_0, st.s5_1);
            let mut e = ct64::xor_interleaved(d.0, d.1, st.s6_0, st.s6_1);
            if tag.len() == TAG_SIZE_256 {
                let f = ct64::xor_interleaved(e.0, e.1, st.s7_0, st.s7_1);
                e.0 = f.0;
                e.1 = f.1;
            }
            t1_0 = e.0;
            t1_1 = e.1;
        }
        RATE_256 => {
            let p = ct64::xor_interleaved(st.s3_0, st.s3_1, t.0, t.1);
            t.0 = p.0;
            t.1 = p.1;
            let mut r = 0usize;
            while r < 7 {
                update_sw_256(st, t.0, t.1);
                r += 1;
            }

            let a = ct64::xor_interleaved(st.s0_0, st.s0_1, st.s1_0, st.s1_1);
            let b = ct64::xor_interleaved(a.0, a.1, st.s2_0, st.s2_1);
            t0_0 = b.0;
            t0_1 = b.1;

            let c = ct64::xor_interleaved(st.s3_0, st.s3_1, st.s4_0, st.s4_1);
            let d = ct64::xor_interleaved(c.0, c.1, st.s5_0, st.s5_1);
            t1_0 = d.0;
            t1_1 = d.1;
        }
        _ => {
            panic!("crypto/aegis: invalid rate");
        }
    }
    match tag.len() {
        TAG_SIZE_128 => {
            let x = ct64::xor_interleaved(t0_0, t0_1, t1_0, t1_1);
            ct64::store_interleaved(&mut tag[0..16], x.0, x.1);
        }
        TAG_SIZE_256 => {
            ct64::store_interleaved(&mut tag[0..16], t0_0, t0_1);
            ct64::store_interleaved(&mut tag[16..32], t1_0, t1_1);
        }
        _ => {
            panic!("crypto/aegis: invalid tag size");
        }
    }
    return;
}

/// seal encrypts the plaintext and authenticates the aad and ciphertext, with the provided [Context] and `iv`, stores the output in `dst` and `tag`.
pub fn seal(
    ctx: &mut Context,
    dst: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) {
    assert!(ctx._is_initialized);
    validate_common_slice_sizes(ctx, tag, iv, aad, plaintext);
    assert!(
        dst.len() == plaintext.len(),
        "crypto/aegis: invalid destination ciphertext size"
    );

    match ctx._impl {
        Implementation::Hardware => {
            panic!("crypto/aegis: hardware implementation unsupported");
        }
        Implementation::Portable => {
            let mut st = State_SW::default();
            init_sw(ctx, &mut st, iv);

            let aad_len = aad.len();
            let pt_len = plaintext.len();
            if aad_len > 0 {
                absorb_sw(&mut st, aad);
            }
            if pt_len > 0 {
                enc_sw(&mut st, dst, plaintext);
            }
            finalize_sw(&mut st, tag, aad_len, pt_len);
            zero_state(&mut st);
        }
    }
    return;
}

/// open authenticates the aad and ciphertext, and decrypts the ciphertext, with the provided [Context], `iv`, and `tag`, and stores the output in `dst`, returning true if and only if the authentication was successful. If authentication fails, the destination buffer will be zeroed.
pub fn open(
    ctx: &mut Context,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    assert!(ctx._is_initialized);
    validate_common_slice_sizes(ctx, tag, iv, aad, ciphertext);
    assert!(
        dst.len() == ciphertext.len(),
        "crypto/aegis: invalid destination plaintext size"
    );

    let mut tmp = [0u8; TAG_SIZE_256];
    let aad_len = aad.len();
    let ct_len = ciphertext.len();

    match ctx._impl {
        Implementation::Hardware => {
            panic!("crypto/aegis: hardware implementation unsupported");
        }
        Implementation::Portable => {
            let mut st = State_SW::default();
            init_sw(ctx, &mut st, iv);

            if aad_len > 0 {
                absorb_sw(&mut st, aad);
            }
            if ct_len > 0 {
                dec_sw(&mut st, dst, ciphertext);
            }
            finalize_sw(&mut st, &mut tmp[0..tag.len()], aad_len, ct_len);
            zero_state(&mut st);
        }
    }

    let derived_tag = &tmp[0..tag.len()];
    let ok = compare_constant_time(tag, derived_tag);
    if !ok {
        ct64::zero_u8(&mut tmp[0..tag.len()]);
        ct64::zero_u8(dst);
    }
    ct64::zero_u8(&mut tmp);
    return ok;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    ct64::zero_u8(&mut ctx._key);
    ctx._key_len = 0;
    ctx._is_initialized = false;
    return;
}
