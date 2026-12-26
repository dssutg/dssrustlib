// KEY_SIZE is the (X)ChaCha20 key size in bytes.
pub(crate) const KEY_SIZE: usize = 32;
// IV_SIZE is the ChaCha20 IV size in bytes.
pub(crate) const IV_SIZE: usize = 12;
// XIV_SIZE is the XChaCha20 IV size in bytes.
pub(crate) const XIV_SIZE: usize = 24;

// MAX_CTR_IETF is the maximum counter value for the IETF flavor ChaCha20.
pub(crate) const MAX_CTR_IETF: u32 = 0xffff_ffff;
// BLOCK_SIZE is the (X)ChaCha20 block size in bytes.
pub(crate) const BLOCK_SIZE: usize = 64;
// STATE_SIZE_U32 is the (X)ChaCha20 state size in u32s.
pub(crate) const STATE_SIZE_U32: usize = 16;
// ROUNDS is the (X)ChaCha20 round count.
pub(crate) const ROUNDS: usize = 20;

// SIGMA_0 is sigma[0:4].
pub(crate) const SIGMA_0: u32 = 0x6170_7865;
// SIGMA_1 is sigma[4:8].
pub(crate) const SIGMA_1: u32 = 0x3320_646e;
// SIGMA_2 is sigma[8:12].
pub(crate) const SIGMA_2: u32 = 0x7962_2d32;
// SIGMA_3 is sigma[12:16].
pub(crate) const SIGMA_3: u32 = 0x6b20_6574;

// ERR_CTR_EXHAUSTED is the panic message when the keystream per IV is spent.
const ERR_CTR_EXHAUSTED: &str = "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached";

// Context is a ChaCha20 or XChaCha20 instance.
pub(crate) struct Context {
    pub(crate) _s: [u32; STATE_SIZE_U32],
    pub(crate) _buffer: [u8; BLOCK_SIZE],
    pub(crate) _off: usize,
    pub(crate) _is_ietf_flavor: bool,
    pub(crate) _is_initialized: bool,
    pub(crate) _is_exhausted: bool,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            _s: [0u32; STATE_SIZE_U32],
            _buffer: [0u8; BLOCK_SIZE],
            _off: 0,
            _is_ietf_flavor: false,
            _is_initialized: false,
            _is_exhausted: false,
        };
    }
}

// get_u32le reads a little-endian u32 from the first four bytes.
pub(crate) fn get_u32le(data: &[u8]) -> u32 {
    let b0 = data[0] as u32;
    let b1 = data[1] as u32;
    let b2 = data[2] as u32;
    let b3 = data[3] as u32;
    return b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
}

// put_u32le writes a little-endian u32 to the first four bytes.
pub(crate) fn put_u32le(data: &mut [u8], v: u32) {
    data[0] = (v & 0xff) as u8;
    data[1] = ((v >> 8) & 0xff) as u8;
    data[2] = ((v >> 16) & 0xff) as u8;
    data[3] = ((v >> 24) & 0xff) as u8;
    return;
}

// zero_u32 is the safe zeroing stand-in for `crypto.zero_explicit`.
pub(crate) fn zero_u32(data: &mut [u32]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// zero_u8 is the byte-slice counterpart of [zero_u32].
pub(crate) fn zero_u8(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// init initializes a Context for ChaCha20 with the provided key and IV.
// WARNING: This ONLY handles ChaCha20. XChaCha20 sub-key and IV derivation is handled by the caller, so that the HChaCha call can be suitably accelerated.
pub(crate) fn init(ctx: &mut Context, key: &[u8], iv: &[u8], is_xchacha: bool) {
    assert!(key.len() == KEY_SIZE, "chacha20: invalid key size");
    assert!(iv.len() == IV_SIZE, "chacha20: invalid IV size");

    ctx._s[0] = SIGMA_0;
    ctx._s[1] = SIGMA_1;
    ctx._s[2] = SIGMA_2;
    ctx._s[3] = SIGMA_3;
    ctx._s[4] = get_u32le(&key[0..4]);
    ctx._s[5] = get_u32le(&key[4..8]);
    ctx._s[6] = get_u32le(&key[8..12]);
    ctx._s[7] = get_u32le(&key[12..16]);
    ctx._s[8] = get_u32le(&key[16..20]);
    ctx._s[9] = get_u32le(&key[20..24]);
    ctx._s[10] = get_u32le(&key[24..28]);
    ctx._s[11] = get_u32le(&key[28..32]);
    ctx._s[12] = 0;
    ctx._s[13] = get_u32le(&iv[0..4]);
    ctx._s[14] = get_u32le(&iv[4..8]);
    ctx._s[15] = get_u32le(&iv[8..12]);

    ctx._off = BLOCK_SIZE;
    ctx._is_ietf_flavor = !is_xchacha;
    ctx._is_initialized = true;
    ctx._is_exhausted = false;
    return;
}

// seek seeks the (X)ChaCha20 stream counter to the specified block.
pub(crate) fn seek(ctx: &mut Context, block_nr: u64) {
    assert!(ctx._is_initialized);
    if ctx._is_ietf_flavor {
        assert!(
            block_nr <= MAX_CTR_IETF as u64,
            "crypto/chacha20: attempted to seek past maximum counter"
        );
    } else {
        ctx._s[13] = (block_nr >> 32) as u32;
    }
    ctx._s[12] = block_nr as u32;
    ctx._off = BLOCK_SIZE;
    ctx._is_exhausted = false;
    return;
}

// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub(crate) fn reset(ctx: &mut Context) {
    zero_u32(&mut ctx._s);
    zero_u8(&mut ctx._buffer);
    ctx._is_initialized = false;
    return;
}

// check_counter_limit enforces the maximum consumed keystream per IV.
// While all modern "standard" definitions of ChaCha20 use the IETF 32-bit counter, for XChaCha20 historical implementations allow for a 64-bit counter. The final block is the one with the maximum counter value; the counter wraps around after it, so once it is consumed, refuse to generate more keystream until `seek` or `init`.
pub(crate) fn check_counter_limit(ctx: &mut Context, nr_blocks: usize) {
    let ctr_ok: bool;
    let is_final: bool;
    if ctx._is_ietf_flavor {
        let new_ctr = (ctx._s[12] as u64) + (nr_blocks as u64);
        ctr_ok = new_ctr <= (MAX_CTR_IETF as u64) + 1;
        is_final = new_ctr == (MAX_CTR_IETF as u64) + 1;
    } else {
        let ctr = ((ctx._s[13] as u64) << 32) | (ctx._s[12] as u64);
        let new_ctr = ctr.wrapping_add(nr_blocks as u64);
        let carry = new_ctr < ctr;
        ctr_ok = !carry || new_ctr == 0;
        is_final = carry;
    }

    assert!(ctr_ok && !ctx._is_exhausted, "{}", ERR_CTR_EXHAUSTED);
    ctx._is_exhausted = is_final;
    return;
}
