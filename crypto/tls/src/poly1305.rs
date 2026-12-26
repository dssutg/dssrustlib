use crate::field_poly1305 as field;

/// KEY_SIZE is the Poly1305 key size in bytes.
pub(crate) const KEY_SIZE: usize = 32;
/// TAG_SIZE is the Poly1305 tag size in bytes.
pub(crate) const TAG_SIZE: usize = 16;

const BLOCK_SIZE: usize = 16;

// Context is a Poly1305 instance.
#[derive(Default)]
pub(crate) struct Context {
    _r: field::Tight_Field_Element,
    _a: field::Tight_Field_Element,
    _s: [u64; 2],
    _buffer: [u8; BLOCK_SIZE],
    _leftover: usize,
    _is_initialized: bool,
}

// get_u64le reads a little-endian u64 from the first eight bytes.
fn get_u64le(data: &[u8]) -> u64 {
    let mut v = 0u64;
    let mut i = 0usize;
    while i < 8 {
        v |= (data[i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

// put_u64le writes a little-endian u64 to the first eight bytes.
fn put_u64le(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[i] = ((v >> (i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

// add_u64 adds two u64s with carry returning (sum, carry_out).
fn add_u64(x: u64, y: u64, carry: u64) -> (u64, u64) {
    let a = x.wrapping_add(y);
    let c1 = if a < x { 1u64 } else { 0u64 };
    let b = a.wrapping_add(carry);
    let c2 = if b < a { 1u64 } else { 0u64 };
    return (b, c1 | c2);
}

// zero_explicit is the safe zeroing stand-in for `crypto.zero_explicit`.
fn zero_u64(data: &mut [u64]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

fn zero_u8(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

fn zero_field(data: &mut [u64; 3]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// compare_constant_time returns true if and only if a and b are equal, in constant time for equal-length inputs.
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

/// sum will compute the Poly1305 MAC with the key over `msg`, and write the computed tag to `dst`. It requires that the `dst` buffer is the tag size.
/// The key SHOULD be unique and MUST be unpredictable for each invocation.
pub(crate) fn sum(dst: &mut [u8], msg: &[u8], key: &[u8]) {
    let mut ctx = Context::default();
    init(&mut ctx, key);
    update(&mut ctx, msg);
    r#final(&mut ctx, dst);
    return;
}

/// verify will verify the Poly1305 tag computed with the key over `msg` and return true if and only if the tag is valid. It requires that the tag is correctly sized.
pub(crate) fn verify(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    let mut ctx = Context::default();
    let mut derived_tag = [0u8; TAG_SIZE];
    init(&mut ctx, key);
    update(&mut ctx, msg);
    r#final(&mut ctx, &mut derived_tag);
    let ok = compare_constant_time(&derived_tag, tag);
    zero_u8(&mut derived_tag);
    return ok;
}

/// init initializes a [Context] with the specified key. The key SHOULD be unique and MUST be unpredictable for each invocation.
pub(crate) fn init(ctx: &mut Context, key: &[u8]) {
    assert!(key.len() == KEY_SIZE, "crypto/poly1305: invalid key size");

    // r = le_bytes_to_num(key[0..15]) r = clamp(r) (r &= 0xffffffc0ffffffc0ffffffc0fffffff)
    let tmp_lo = get_u64le(&key[0..8]) & 0x0ffffffc0fffffffu64;
    let tmp_hi = get_u64le(&key[8..16]) & 0x0ffffffc0ffffffcu64;
    field::fe_from_u64s(&mut ctx._r, tmp_lo, tmp_hi);

    // s = le_bytes_to_num(key[16..31])
    ctx._s[0] = get_u64le(&key[16..24]);
    ctx._s[1] = get_u64le(&key[24..32]);

    // a = 0
    field::fe_zero(&mut ctx._a);

    // No leftover in buffer
    ctx._leftover = 0;

    ctx._is_initialized = true;
    return;
}

/// update adds more data to the [Context].
pub(crate) fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx._is_initialized);

    let mut msg = data;
    let mut msg_len = data.len();

    // Handle leftover
    if ctx._leftover > 0 {
        let left = BLOCK_SIZE - ctx._leftover;
        let want = if left < msg_len { left } else { msg_len };
        ctx._buffer[ctx._leftover..ctx._leftover + want].copy_from_slice(&msg[0..want]);
        msg_len -= want;
        msg = &msg[want..];
        ctx._leftover += want;
        if ctx._leftover < BLOCK_SIZE {
            return;
        }
        let block = ctx._buffer;
        blocks(ctx, &block, false);
        ctx._leftover = 0;
    }

    // Process full blocks
    if msg_len >= BLOCK_SIZE {
        let want = msg_len / BLOCK_SIZE * BLOCK_SIZE;
        blocks(ctx, &msg[0..want], false);
        msg = &msg[want..];
        msg_len -= want;
    }

    // Store leftover
    if msg_len > 0 {
        // While -donna does it this way, `ctx._leftover == 0` is an invariant at this point.
        ctx._buffer[ctx._leftover..ctx._leftover + msg_len].copy_from_slice(msg);
        ctx._leftover += msg_len;
    }
    return;
}

/// final finalizes the [Context], writes the tag to `dst`, and calls reset on the [Context].
pub(crate) fn r#final(ctx: &mut Context, dst: &mut [u8]) {
    assert!(ctx._is_initialized);
    assert!(
        dst.len() == TAG_SIZE,
        "poly1305: invalid destination tag size"
    );

    // Process remaining block
    if ctx._leftover > 0 {
        ctx._buffer[ctx._leftover] = 1;
        let mut i = ctx._leftover + 1;
        while i < BLOCK_SIZE {
            ctx._buffer[i] = 0;
            i += 1;
        }
        let block = ctx._buffer;
        blocks(ctx, &block, true);
    }

    // a += s (NOT mod p)
    let mut tmp = [0u8; 32];
    field::fe_to_bytes(&mut tmp, &ctx._a);

    let lo = get_u64le(&tmp[0..8]);
    let hi = get_u64le(&tmp[8..16]);
    let sum_lo = add_u64(lo, ctx._s[0], 0);
    let sum_hi = add_u64(hi, ctx._s[1], sum_lo.1);

    // return num_to_16_le_bytes(a)
    put_u64le(&mut dst[0..8], sum_lo.0);
    put_u64le(&mut dst[8..16], sum_hi.0);

    zero_u8(&mut tmp);
    reset(ctx);
    return;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub(crate) fn reset(ctx: &mut Context) {
    zero_field(&mut ctx._r);
    zero_field(&mut ctx._a);
    zero_u64(&mut ctx._s);
    zero_u8(&mut ctx._buffer);
    ctx._is_initialized = false;
    return;
}

// blocks absorbs whole 16-byte blocks into the accumulator.
fn blocks(ctx: &mut Context, msg: &[u8], final_flag: bool) {
    let mut n: field::Tight_Field_Element = [0, 0, 0];
    let mut data = msg;
    let mut data_len = data.len();
    let final_byte: u8 = if final_flag { 0 } else { 1 };
    let mut r_loose: field::Loose_Field_Element = [0, 0, 0];
    field::fe_relax(&mut r_loose, &ctx._r);
    while data_len >= BLOCK_SIZE {
        // n = le_bytes_to_num(msg[((i-1)*16)..*i*16] | [0x01])
        field::fe_from_bytes(&mut n, &data[0..BLOCK_SIZE], final_byte);

        // a += n
        let mut a_mid: field::Loose_Field_Element = [0, 0, 0];
        field::fe_add(&mut a_mid, &ctx._a, &n);

        // a = (r * a) % p
        field::fe_carry_mul(&mut ctx._a, &a_mid, &r_loose);

        data = &data[BLOCK_SIZE..];
        data_len -= BLOCK_SIZE;
    }
    zero_field(&mut r_loose);
    return;
}
