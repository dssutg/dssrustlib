use crate::ct64;

// Implementation is an AES round implementation selector for Deoxys-II.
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

/// KEY_SIZE is the Deoxys-II-256 key size in bytes.
pub const KEY_SIZE: usize = 32;
/// IV_SIZE is the Deoxys-II-256 IV size in bytes (120 bits).
pub const IV_SIZE: usize = 15;
/// TAG_SIZE is the Deoxys-II-256 tag size in bytes.
pub const TAG_SIZE: usize = 16;

const PREFIX_AD_BLOCK: u8 = 0b0010;
const PREFIX_AD_FINAL: u8 = 0b0110;
const PREFIX_MSG_BLOCK: u8 = 0b0000;
const PREFIX_MSG_FINAL: u8 = 0b0100;
const PREFIX_TAG: u8 = 0b0001;
const PREFIX_SHIFT: u8 = 4;

const BC_ROUNDS: usize = 16;
const BLOCK_SIZE: usize = 16;
const TWEAK_SIZE: usize = 16;

const RCONS: [u8; 17] = [
    0x2f, 0x5e, 0xbc, 0x63, 0xc6, 0x97, 0x35, 0x6a, 0xd4, 0xb3, 0x7d, 0xfa, 0xef, 0xc5, 0x91, 0x39,
    0x72,
];

/// Context is a keyed Deoxys-II-256 instance.
#[derive(Default)]
pub struct Context {
    _subkeys: [[u8; 16]; BC_ROUNDS + 1],
    _impl: Implementation,
    _is_initialized: bool,
}

// State_SW holds the tweakkey schedule scratch and bitsliced state.
#[derive(Default)]
struct State_SW {
    q_stk: [u64; 8],
    q_b: [u64; 8],
}

/// is_hardware_accelerated returns true if and only if hardware accelerated Deoxys-II is supported.
pub fn is_hardware_accelerated() -> bool {
    return false;
}

// zero_u8 clears a byte slice safely in place of volatile zero_explicit.
fn zero_u8(data: &mut [u8]) {
    ct64::zero_u8(data);
    return;
}

// zero_u64 clears a u64 array safely in place of volatile zero_explicit.
fn zero_u64(data: &mut [u64]) {
    ct64::zero_u64(data);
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

// validate_common_slice_sizes enforces the tag and IV sizes.
fn validate_common_slice_sizes(tag: &[u8], iv: &[u8], aad: &[u8], text: &[u8]) {
    assert!(tag.len() == TAG_SIZE, "crypto/deoxysii: invalid tag size");
    assert!(iv.len() == IV_SIZE, "crypto/deoxysii: invalid IV size");
    let _ = aad;
    let _ = text;
    return;
}

// lfsr2 applies the LFSR2 byte transform to each byte of the block: (x7||x6||x5||x4||x3||x2||x1||x0) -> (x6||x5||x4||x3||x2||x1||x0||x7 ^ x5).
fn lfsr2(tk: &[u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    let mut i = 0usize;
    while i < 16 {
        let b = tk[i];
        out[i] = (b << 1) | (((b >> 7) ^ (b >> 5)) & 1);
        i += 1;
    }
    return out;
}

// lfsr3 applies the LFSR3 byte transform to each byte of the block: (x7||x6||x5||x4||x3||x2||x1||x0) -> (x0 ^ x6||x7||x6||x5||x4||x3||x2||x1).
fn lfsr3(tk: &[u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    let mut i = 0usize;
    while i < 16 {
        let b = tk[i];
        out[i] = (b >> 1) | (((b << 7) ^ (b << 1)) & 0x80);
        i += 1;
    }
    return out;
}

// h is the byte shuffle used by the Deoxys-II tweak schedule.
fn h(tk: &[u8; 16]) -> [u8; 16] {
    const IDX: [usize; 16] = [
        0x01, 0x06, 0x0b, 0x0c, 0x05, 0x0a, 0x0f, 0x00, 0x09, 0x0e, 0x03, 0x04, 0x0d, 0x02, 0x07,
        0x08,
    ];
    let mut out = [0u8; 16];
    let mut i = 0usize;
    while i < 16 {
        out[i] = tk[IDX[i]];
        i += 1;
    }
    return out;
}

// rcon builds the round-constant block for round `rd`.
fn rcon(rd: usize) -> [u8; 16] {
    let rc = RCONS[rd];
    return [1, 2, 4, 8, rc, rc, rc, rc, 0, 0, 0, 0, 0, 0, 0, 0];
}

// derive_ks derives the constant component of each subtweakkey.
// The key schedule is:
// STK_i = TK1_i ^ TK2_i ^ TK3_i ^ RC_i
// TK1_i = h(TK1_(i-1)) TK2_i = h(LFSR2(TK2_(i-1))) TK3_i = h(LFSR3(TK2_(i-1)))
// where KT = K || T, W3 = KT[:16], W2 = KT[16:32], W1 = KT[32:], TK1_0 = W1, TK2_0 = W2, TK3_0 = W3. As `K` is fixed per Context, the XORs of TK3_0 .. TK3_n, TK2_0 .. TK2_n and RC_i are precomputed here as subkey_i = TK3_i ^ TK2_i ^ RC_i.
fn derive_ks(ctx: &mut Context, key: &[u8]) {
    let mut tk2 = [0u8; 16];
    let mut tk3 = [0u8; 16];
    let mut i = 0usize;
    while i < 16 {
        tk2[i] = key[16 + i];
        tk3[i] = key[i];
        i += 1;
    }

    // subkey_0 does not apply LFSR2/3 or H.
    let rc0 = rcon(0);
    i = 0;
    while i < 16 {
        ctx._subkeys[0][i] = tk2[i] ^ tk3[i] ^ rc0[i];
        i += 1;
    }

    // Precompute k_1 .. k_16.
    let mut round = 1usize;
    while round <= BC_ROUNDS {
        tk2 = lfsr2(&tk2);
        tk2 = h(&tk2);
        tk3 = lfsr3(&tk3);
        tk3 = h(&tk3);
        let rc = rcon(round);
        i = 0;
        while i < 16 {
            ctx._subkeys[round][i] = tk2[i] ^ tk3[i] ^ rc[i];
            i += 1;
        }
        round += 1;
    }
    return;
}

/// init initializes a [Context] with the provided key.
pub fn init(ctx: &mut Context, key: &[u8], impl_kind: Implementation) {
    assert!(key.len() == KEY_SIZE, "crypto/deoxysii: invalid key size");

    ctx._impl = impl_kind;
    if ctx._impl == Implementation::Hardware && !is_hardware_accelerated() {
        ctx._impl = Implementation::Portable;
    }
    derive_ks(ctx, key);
    ctx._is_initialized = true;
    return;
}

// auth_tweak builds a tweak for absorbing blocks with the given prefix.
fn auth_tweak(dst: &mut [u8; TWEAK_SIZE], prefix: u8, block_nr: usize) {
    ct64::put_u64be(&mut dst[8..16], block_nr as u64);
    ct64::put_u64le(&mut dst[0..8], (prefix as u64) << PREFIX_SHIFT);
    return;
}

// enc_tweak builds a tweak for encryption with the given tag and block number.
fn enc_tweak(dst: &mut [u8; TWEAK_SIZE], tag: &[u8; 16], block_nr: usize) {
    let mut tmp = [0u8; 8];
    ct64::put_u64be(&mut tmp[0..8], block_nr as u64);
    let mut i = 0usize;
    while i < 16 {
        dst[i] = tag[i];
        i += 1;
    }
    dst[0] |= 0x80;
    i = 0;
    while i < 8 {
        dst[i + 8] ^= tmp[i];
        i += 1;
    }
    return;
}

// enc_plaintext sets up the fixed `0^8 || N` plaintext state for four parallel blocks.
fn enc_plaintext(dst: &mut [u64; 8], iv: &[u8]) {
    let mut tmp = [0u8; BLOCK_SIZE];
    tmp[0] = 0;
    let mut i = 0usize;
    while i < 15 {
        tmp[1 + i] = iv[i];
        i += 1;
    }
    let q = ct64::load_interleaved(&tmp);
    i = 0;
    while i < 4 {
        dst[i] = q.0;
        dst[i + 4] = q.1;
        i += 1;
    }
    ct64::orthogonalize(dst);
    return;
}

// bc_x4 runs the Deoxys-BC-384 tweakable block cipher on up to four blocks.
fn bc_x4(
    ctx: &Context,
    dst: &mut [u8],
    tweaks: &[[u8; TWEAK_SIZE]; 4],
    q_stk: &mut [u64; 8],
    q_b: &mut [u64; 8],
    n: usize,
) {
    let mut tk1s = [[0u8; TWEAK_SIZE]; 4];
    let mut j = 0usize;
    while j < n {
        tk1s[j] = tweaks[j];
        j += 1;
    }

    // Deoxys-BC-384
    let mut i = 0usize;
    while i <= BC_ROUNDS {
        let sk = ctx._subkeys[i];
        j = 0;
        while j < n {
            if i != 0 {
                tk1s[j] = h(&tk1s[j]);
            }
            let mut buf = [0u8; BLOCK_SIZE];
            let mut b = 0usize;
            while b < BLOCK_SIZE {
                buf[b] = sk[b] ^ tk1s[j][b];
                b += 1;
            }
            let pair = ct64::load_interleaved(&buf);
            q_stk[j] = pair.0;
            q_stk[j + 4] = pair.1;
            j += 1;
        }
        ct64::orthogonalize(q_stk);

        if i != 0 {
            ct64::sub_bytes(q_b);
            ct64::shift_rows(q_b);
            ct64::mix_columns(q_b);
        }
        ct64::add_round_key(q_b, q_stk);
        i += 1;
    }

    ct64::orthogonalize(q_b);
    let mut i = 0usize;
    while i < n {
        ct64::store_interleaved(
            &mut dst[i * BLOCK_SIZE..i * BLOCK_SIZE + BLOCK_SIZE],
            q_b[i],
            q_b[i + 4],
        );
        i += 1;
    }
    return;
}

// bc_absorb absorbs whole blocks into the authentication accumulator `dst`.
fn bc_absorb(
    ctx: &Context,
    st: &mut State_SW,
    dst: &mut [u8],
    src: &[u8],
    tweak_prefix: u8,
    stk_block_nr: usize,
) -> usize {
    let mut tweaks = [[0u8; TWEAK_SIZE]; 4];
    let mut tmp = [0u8; BLOCK_SIZE * 4];

    let mut nr_blocks = src.len() / BLOCK_SIZE;
    let mut src_off = 0usize;
    let mut stk = stk_block_nr;
    while nr_blocks > 0 {
        // Derive the tweak(s), orthogonalize the plaintext.
        let n = if nr_blocks < 4 { nr_blocks } else { 4 };
        let mut i = 0usize;
        while i < n {
            auth_tweak(&mut tweaks[i], tweak_prefix, stk + i);
            let pair = ct64::load_interleaved(&src[src_off + i * BLOCK_SIZE..]);
            st.q_b[i] = pair.0;
            st.q_b[i + 4] = pair.1;
            i += 1;
        }
        src_off += n * BLOCK_SIZE;
        ct64::orthogonalize(&mut st.q_b);

        // Deoxys-BC-384
        bc_x4(ctx, &mut tmp, &tweaks, &mut st.q_stk, &mut st.q_b, n);

        // XOR in the existing Auth/tag
        i = 0;
        while i < n {
            let mut b = 0usize;
            while b < BLOCK_SIZE {
                dst[b] ^= tmp[i * BLOCK_SIZE + b];
                b += 1;
            }
            i += 1;
        }

        stk += n;
        nr_blocks -= n;
    }

    zero_u8(&mut tweaks[0]);
    let mut ti = 0usize;
    while ti < 4 {
        zero_u8(&mut tweaks[ti]);
        ti += 1;
    }
    zero_u8(&mut tmp);
    return stk;
}

// bc_final applies the tag tweak to finish the authentication value.
fn bc_final(ctx: &Context, st: &mut State_SW, dst: &mut [u8], iv: &[u8]) {
    let mut tweaks = [[0u8; TWEAK_SIZE]; 4];
    tweaks[0][0] = PREFIX_TAG << PREFIX_SHIFT;
    let mut i = 0usize;
    while i < 15 {
        tweaks[0][1 + i] = iv[i];
        i += 1;
    }

    let pair = ct64::load_interleaved(&dst[0..BLOCK_SIZE]);
    st.q_b[0] = pair.0;
    st.q_b[4] = pair.1;
    ct64::orthogonalize(&mut st.q_b);
    bc_x4(ctx, dst, &tweaks, &mut st.q_stk, &mut st.q_b, 1);
    return;
}

// bc_encrypt encrypts whole blocks by XORing with the BC keystream.
fn bc_encrypt(
    ctx: &Context,
    st: &mut State_SW,
    dst: &mut [u8],
    src: &[u8],
    q_n: &[u64; 8],
    tweak_tag: &[u8; 16],
    stk_block_nr: usize,
) -> usize {
    let mut tweaks = [[0u8; TWEAK_SIZE]; 4];
    let mut tmp = [0u8; BLOCK_SIZE * 4];

    let mut nr_blocks = src.len() / BLOCK_SIZE;
    let mut src_off = 0usize;
    let mut dst_off = 0usize;
    let mut stk = stk_block_nr;
    while nr_blocks > 0 {
        let n = if nr_blocks < 4 { nr_blocks } else { 4 };
        let mut i = 0usize;
        while i < n {
            enc_tweak(&mut tweaks[i], tweak_tag, stk + i);
            i += 1;
        }
        st.q_b = *q_n; // The plaintext is always `0^8 || N`

        // Deoxys-BC-384
        bc_x4(ctx, &mut tmp, &tweaks, &mut st.q_stk, &mut st.q_b, n);

        // XOR the ciphertext
        i = 0;
        while i < n {
            let mut b = 0usize;
            while b < BLOCK_SIZE {
                dst[dst_off + i * BLOCK_SIZE + b] =
                    src[src_off + i * BLOCK_SIZE + b] ^ tmp[i * BLOCK_SIZE + b];
                b += 1;
            }
            i += 1;
        }

        src_off += n * BLOCK_SIZE;
        dst_off += n * BLOCK_SIZE;
        stk += n;
        nr_blocks -= n;
    }

    let mut ti = 0usize;
    while ti < 4 {
        zero_u8(&mut tweaks[ti]);
        ti += 1;
    }
    zero_u8(&mut tmp);
    return stk;
}

// e_ref implements Algorithm 3 (authenticated encryption).
fn e_ref(ctx: &Context, dst: &mut [u8], tag: &mut [u8], iv: &[u8], aad: &[u8], plaintext: &[u8]) {
    let mut st = State_SW::default();

    // Associated data: Auth <- 0^n for i = 0 to la - 1 do Auth <- Auth ^ EK(0010 || i, A_i+1) if A_* != nil then Auth <- Auth ^ EK(0110 || la, pad10*(A_*))
    let mut auth = [0u8; TAG_SIZE];
    let n = bc_absorb(ctx, &mut st, &mut auth, aad, PREFIX_AD_BLOCK, 0);
    let aad_rest = &aad[n * BLOCK_SIZE..];
    if aad_rest.len() > 0 {
        let mut a_star = [0u8; BLOCK_SIZE];
        let l = aad_rest.len();
        let mut i = 0usize;
        while i < l {
            a_star[i] = aad_rest[i];
            i += 1;
        }
        a_star[l] = 0x80;
        let _ = bc_absorb(ctx, &mut st, &mut auth, &a_star, PREFIX_AD_FINAL, n);
        zero_u8(&mut a_star);
    }

    // Message authentication and tag generation: tag <- Auth for j = 0 to l - 1 do tag <- tag ^ EK(0000 || j, M_j+1) if M_* != nil then tag <- tag ^ EK(0100 || l, pad10*(M_*)) tag <- EK(0001 || 0^4 || N, tag)
    let m = plaintext;
    let n = bc_absorb(ctx, &mut st, &mut auth, m, PREFIX_MSG_BLOCK, 0);
    let m_rest = &m[n * BLOCK_SIZE..];
    if m_rest.len() > 0 {
        let mut m_star = [0u8; BLOCK_SIZE];
        let l = m_rest.len();
        let mut i = 0usize;
        while i < l {
            m_star[i] = m_rest[i];
            i += 1;
        }
        m_star[l] = 0x80;
        let _ = bc_absorb(ctx, &mut st, &mut auth, &m_star, PREFIX_MSG_FINAL, n);
        zero_u8(&mut m_star);
    }
    bc_final(ctx, &mut st, &mut auth, iv);

    // Message encryption: C_j <- M_j ^ EK(1 || tag ^ j, 0^8 || N) if M_* != nil then C_* <- M_* ^ EK(1 || tag ^ l, 0^8 || N)
    let mut q_iv = [0u64; 8];
    enc_plaintext(&mut q_iv, iv);

    let m = plaintext;
    let n = bc_encrypt(ctx, &mut st, dst, m, &q_iv, &auth, 0);
    let m_rest = &m[n * BLOCK_SIZE..];
    if m_rest.len() > 0 {
        let mut m_star = [0u8; BLOCK_SIZE];
        let l = m_rest.len();
        let mut i = 0usize;
        while i < l {
            m_star[i] = m_rest[i];
            i += 1;
        }
        m_star[l] = 0x80;
        let src_copy = m_star;
        let _ = bc_encrypt(ctx, &mut st, &mut m_star, &src_copy, &q_iv, &auth, n);
        dst[n * BLOCK_SIZE..n * BLOCK_SIZE + l].copy_from_slice(&m_star[0..l]);
        zero_u8(&mut m_star);
    }

    let mut i = 0usize;
    while i < TAG_SIZE {
        tag[i] = auth[i];
        i += 1;
    }
    zero_u64(&mut st.q_stk);
    zero_u64(&mut st.q_b);
    return;
}

// d_ref implements Algorithm 4 (authenticated decryption).
fn d_ref(
    ctx: &Context,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    let mut st = State_SW::default();

    // Message decryption: for j = 0 to l - 1 do M_j <- C_j ^ EK(1 || tag ^ j, 0^8 || N) if C_* != nil then M_* <- C_* ^ EK(1 || tag ^ l, 0^8 || N)
    let mut q_iv = [0u64; 8];
    enc_plaintext(&mut q_iv, iv);

    let mut auth = [0u8; TAG_SIZE];
    let mut i = 0usize;
    while i < TAG_SIZE {
        auth[i] = tag[i];
        i += 1;
    }

    let n = bc_encrypt(ctx, &mut st, dst, ciphertext, &q_iv, &auth, 0);
    let ct_rest = &ciphertext[n * BLOCK_SIZE..];
    if ct_rest.len() > 0 {
        let mut m_star = [0u8; BLOCK_SIZE];
        let l = ct_rest.len();
        i = 0;
        while i < l {
            m_star[i] = ct_rest[i];
            i += 1;
        }
        let src_copy = m_star;
        let _ = bc_encrypt(ctx, &mut st, &mut m_star, &src_copy, &q_iv, &auth, n);
        dst[n * BLOCK_SIZE..n * BLOCK_SIZE + l].copy_from_slice(&m_star[0..l]);
        zero_u8(&mut m_star);
    }

    // Associated data: Auth <- 0 for i = 0 to la - 1 do Auth <- Auth ^ EK(0010 || i, A_i+1) if A_* != nil then Auth <- Auth ^ EK(0110 || la, pad10*(A_*))
    let mut i = 0usize;
    while i < TAG_SIZE {
        auth[i] = 0;
        i += 1;
    }
    let n = bc_absorb(ctx, &mut st, &mut auth, aad, PREFIX_AD_BLOCK, 0);
    let aad_rest = &aad[n * BLOCK_SIZE..];
    if aad_rest.len() > 0 {
        let mut a_star = [0u8; BLOCK_SIZE];
        let l = aad_rest.len();
        let mut i = 0usize;
        while i < l {
            a_star[i] = aad_rest[i];
            i += 1;
        }
        a_star[l] = 0x80;
        let _ = bc_absorb(ctx, &mut st, &mut auth, &a_star, PREFIX_AD_FINAL, n);
        zero_u8(&mut a_star);
    }

    // Message authentication and tag generation: tag0 <- Auth for j = 0 to l - 1 do tag0 <- tag0 ^ EK(0000 || j, M_j+1) if M_* != nil then tag0 <- tag0 ^ EK(0100 || l, pad10*(M_*)) tag0 <- EK(0001 || 0^4 || N, tag0)
    let m = &dst[0..ciphertext.len()];
    let n = bc_absorb(ctx, &mut st, &mut auth, m, PREFIX_MSG_BLOCK, 0);
    let m_rest = &m[n * BLOCK_SIZE..];
    if m_rest.len() > 0 {
        let mut m_star = [0u8; BLOCK_SIZE];
        let l = m_rest.len();
        let mut i = 0usize;
        while i < l {
            m_star[i] = m_rest[i];
            i += 1;
        }
        m_star[l] = 0x80;
        let _ = bc_absorb(ctx, &mut st, &mut auth, &m_star, PREFIX_MSG_FINAL, n);
        zero_u8(&mut m_star);
    }
    bc_final(ctx, &mut st, &mut auth, iv);

    // Tag verification: if tag0 = tag then return plaintext else false.
    let ok = compare_constant_time(&auth, tag);
    zero_u8(&mut auth);
    zero_u64(&mut st.q_stk);
    zero_u64(&mut st.q_b);
    return ok;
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
    validate_common_slice_sizes(tag, iv, aad, plaintext);
    assert!(
        dst.len() == plaintext.len(),
        "crypto/deoxysii: invalid destination ciphertext size"
    );

    match ctx._impl {
        Implementation::Hardware => {
            panic!("crypto/deoxysii: hardware implementation unsupported");
        }
        Implementation::Portable => {
            e_ref(ctx, dst, tag, iv, aad, plaintext);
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
    validate_common_slice_sizes(tag, iv, aad, ciphertext);
    assert!(
        dst.len() == ciphertext.len(),
        "crypto/deoxysii: invalid destination plaintext size"
    );

    let ok: bool;
    match ctx._impl {
        Implementation::Hardware => {
            panic!("crypto/deoxysii: hardware implementation unsupported");
        }
        Implementation::Portable => {
            ok = d_ref(ctx, dst, iv, aad, ciphertext, tag);
        }
    }
    if !ok {
        zero_u8(dst);
    }
    return ok;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    let mut i = 0usize;
    while i < ctx._subkeys.len() {
        zero_u8(&mut ctx._subkeys[i]);
        i += 1;
    }
    ctx._is_initialized = false;
    return;
}
