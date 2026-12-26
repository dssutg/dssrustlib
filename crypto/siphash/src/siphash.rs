// SipHash reference: <https://github.com/veorq/SipHash> and <https://www.aumasson.jp/siphash/siphash.pdf>.

/// KEY_SIZE is the SipHash key size in bytes.
pub const KEY_SIZE: usize = 16;
/// DIGEST_SIZE is the SipHash tag size in bytes.
pub const DIGEST_SIZE: usize = 8;
/// BLOCK_SIZE is the SipHash internal block size in bytes.
pub const BLOCK_SIZE: usize = 8;

/// Context is a SipHash instance.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    /// v0..v3 are the four 64-bit state values.
    pub v0: u64,
    /// v1 is the second state value.
    pub v1: u64,
    /// v2 is the third state value.
    pub v2: u64,
    /// v3 is the fourth state value.
    pub v3: u64,
    /// k0 and k1 are the split 128-bit key words.
    pub k0: u64,
    /// k1 is the upper key word.
    pub k1: u64,
    /// c_rounds is the number of compression rounds per message block.
    pub c_rounds: usize,
    /// d_rounds is the number of finalization rounds.
    pub d_rounds: usize,
    /// buf holds the current partial 8-byte block.
    pub buf: [u8; BLOCK_SIZE],
    /// last_block is the number of valid bytes in buf.
    pub last_block: usize,
    /// total_length is the total message length absorbed so far.
    pub total_length: u64,
    /// is_initialized is true between init and final/reset.
    pub is_initialized: bool,
}

impl Default for Context {
    fn default() -> Self {
        return Context {
            v0: 0,
            v1: 0,
            v2: 0,
            v3: 0,
            k0: 0,
            k1: 0,
            c_rounds: 0,
            d_rounds: 0,
            buf: [0u8; BLOCK_SIZE],
            last_block: 0,
            total_length: 0,
            is_initialized: false,
        };
    }
}

fn read_u64_le(data: &[u8], off: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i = 0;
    while i < 8 {
        v |= (data[off + i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

// compare_constant_time returns true iff a and b have equal length and equal contents, without an early data-dependent exit.
fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v: u8 = 0;
    let mut i = 0;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    return v == 0;
}

// compress performs one SipHash SipRound sequence on the context state.
fn compress(ctx: &mut Context) {
    ctx.v0 = ctx.v0.wrapping_add(ctx.v1);
    ctx.v1 = ctx.v1.rotate_left(13);
    ctx.v1 ^= ctx.v0;
    ctx.v0 = ctx.v0.rotate_left(32);
    ctx.v2 = ctx.v2.wrapping_add(ctx.v3);
    ctx.v3 = ctx.v3.rotate_left(16);
    ctx.v3 ^= ctx.v2;
    ctx.v0 = ctx.v0.wrapping_add(ctx.v3);
    ctx.v3 = ctx.v3.rotate_left(21);
    ctx.v3 ^= ctx.v0;
    ctx.v2 = ctx.v2.wrapping_add(ctx.v1);
    ctx.v1 = ctx.v1.rotate_left(17);
    ctx.v1 ^= ctx.v2;
    ctx.v2 = ctx.v2.rotate_left(32);
    return;
}

// block processes every complete 8-byte block in buf.
fn block(ctx: &mut Context, buf: &[u8]) {
    let mut off = 0usize;
    while off + BLOCK_SIZE <= buf.len() {
        let m = read_u64_le(buf, off);
        ctx.v3 ^= m;
        let mut i = 0;
        while i < ctx.c_rounds {
            compress(ctx);
            i += 1;
        }
        ctx.v0 ^= m;
        off += BLOCK_SIZE;
    }
    return;
}

fn collect_output(dst: &mut [u8], hash: u64) {
    assert!(dst.len() >= DIGEST_SIZE, "crypto/siphash: invalid tag size");
    let bytes = hash.to_le_bytes();
    let mut i = 0;
    while i < DIGEST_SIZE {
        dst[i] = bytes[i];
        i += 1;
    }
    return;
}

/// sum_string_1_3 will hash the given message with the key and return the computed hash as a u64 using SipHash-1-3.
pub fn sum_string_1_3(msg: &str, key: &str) -> u64 {
    return sum_bytes_1_3(msg.as_bytes(), key.as_bytes());
}

/// sum_bytes_1_3 will hash the given message with the key and return the computed hash as a u64 using SipHash-1-3.
pub fn sum_bytes_1_3(msg: &[u8], key: &[u8]) -> u64 {
    let mut ctx = Context::default();
    let mut hash: u64 = 0;
    init(&mut ctx, key, 1, 3);
    update(&mut ctx, msg);
    r#final(&mut ctx, &mut hash);
    return hash;
}

/// sum_string_to_buffer_1_3 will hash the given message with the key and write the computed hash into the provided destination buffer.
pub fn sum_string_to_buffer_1_3(msg: &str, key: &str, dst: &mut [u8]) {
    sum_bytes_to_buffer_1_3(msg.as_bytes(), key.as_bytes(), dst);
    return;
}

/// sum_bytes_to_buffer_1_3 will hash the given message with the key and write the computed hash into the provided destination buffer.
pub fn sum_bytes_to_buffer_1_3(msg: &[u8], key: &[u8], dst: &mut [u8]) {
    let hash = sum_bytes_1_3(msg, key);
    collect_output(dst, hash);
    return;
}

/// sum_1_3 hashes msg with key using SipHash-1-3 and returns the u64 tag.
pub fn sum_1_3(msg: &[u8], key: &[u8]) -> u64 {
    return sum_bytes_1_3(msg, key);
}

/// verify_u64_1_3 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-1-3.
pub fn verify_u64_1_3(tag: u64, msg: &[u8], key: &[u8]) -> bool {
    return sum_bytes_1_3(msg, key) == tag;
}

/// verify_bytes_1_3 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-1-3.
pub fn verify_bytes_1_3(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    let mut derived_tag = [0u8; DIGEST_SIZE];
    sum_bytes_to_buffer_1_3(msg, key, &mut derived_tag);
    return compare_constant_time(&derived_tag, tag);
}

/// verify_1_3 verifies a byte-slice tag with SipHash-1-3.
pub fn verify_1_3(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    return verify_bytes_1_3(tag, msg, key);
}

/// sum_string_2_4 will hash the given message with the key and return the computed hash as a u64 using SipHash-2-4.
pub fn sum_string_2_4(msg: &str, key: &str) -> u64 {
    return sum_bytes_2_4(msg.as_bytes(), key.as_bytes());
}

/// sum_bytes_2_4 will hash the given message with the key and return the computed hash as a u64 using SipHash-2-4.
pub fn sum_bytes_2_4(msg: &[u8], key: &[u8]) -> u64 {
    let mut ctx = Context::default();
    let mut hash: u64 = 0;
    init(&mut ctx, key, 2, 4);
    update(&mut ctx, msg);
    r#final(&mut ctx, &mut hash);
    return hash;
}

/// sum_string_to_buffer_2_4 will hash the given message with the key and write the computed hash into the provided destination buffer using SipHash-2-4.
pub fn sum_string_to_buffer_2_4(msg: &str, key: &str, dst: &mut [u8]) {
    sum_bytes_to_buffer_2_4(msg.as_bytes(), key.as_bytes(), dst);
    return;
}

/// sum_bytes_to_buffer_2_4 will hash the given message with the key and write the computed hash into the provided destination buffer using SipHash-2-4.
pub fn sum_bytes_to_buffer_2_4(msg: &[u8], key: &[u8], dst: &mut [u8]) {
    let hash = sum_bytes_2_4(msg, key);
    collect_output(dst, hash);
    return;
}

/// sum_2_4 hashes msg with key using SipHash-2-4 and returns the u64 tag.
pub fn sum_2_4(msg: &[u8], key: &[u8]) -> u64 {
    return sum_bytes_2_4(msg, key);
}

/// verify_u64_2_4 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-2-4.
pub fn verify_u64_2_4(tag: u64, msg: &[u8], key: &[u8]) -> bool {
    return sum_bytes_2_4(msg, key) == tag;
}

/// verify_bytes_2_4 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-2-4.
pub fn verify_bytes_2_4(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    let mut derived_tag = [0u8; DIGEST_SIZE];
    sum_bytes_to_buffer_2_4(msg, key, &mut derived_tag);
    return compare_constant_time(&derived_tag, tag);
}

/// verify_2_4 verifies a byte-slice tag with SipHash-2-4.
pub fn verify_2_4(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    return verify_bytes_2_4(tag, msg, key);
}

/// sum_string_4_8 will hash the given message with the key and return the computed hash as a u64 using SipHash-4-8.
pub fn sum_string_4_8(msg: &str, key: &str) -> u64 {
    return sum_bytes_4_8(msg.as_bytes(), key.as_bytes());
}

/// sum_bytes_4_8 will hash the given message with the key and return the computed hash as a u64 using SipHash-4-8.
pub fn sum_bytes_4_8(msg: &[u8], key: &[u8]) -> u64 {
    let mut ctx = Context::default();
    let mut hash: u64 = 0;
    init(&mut ctx, key, 4, 8);
    update(&mut ctx, msg);
    r#final(&mut ctx, &mut hash);
    return hash;
}

/// sum_string_to_buffer_4_8 will hash the given message with the key and write the computed hash into the provided destination buffer using SipHash-4-8.
pub fn sum_string_to_buffer_4_8(msg: &str, key: &str, dst: &mut [u8]) {
    sum_bytes_to_buffer_4_8(msg.as_bytes(), key.as_bytes(), dst);
    return;
}

/// sum_bytes_to_buffer_4_8 will hash the given message with the key and write the computed hash into the provided destination buffer using SipHash-4-8.
pub fn sum_bytes_to_buffer_4_8(msg: &[u8], key: &[u8], dst: &mut [u8]) {
    let hash = sum_bytes_4_8(msg, key);
    collect_output(dst, hash);
    return;
}

/// sum_4_8 hashes msg with key using SipHash-4-8 and returns the u64 tag.
pub fn sum_4_8(msg: &[u8], key: &[u8]) -> u64 {
    return sum_bytes_4_8(msg, key);
}

/// verify_u64_4_8 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-4-8.
pub fn verify_u64_4_8(tag: u64, msg: &[u8], key: &[u8]) -> bool {
    return sum_bytes_4_8(msg, key) == tag;
}

/// verify_bytes_4_8 will check if the supplied tag matches with the output you will get from the provided message and key using SipHash-4-8.
pub fn verify_bytes_4_8(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    let mut derived_tag = [0u8; DIGEST_SIZE];
    sum_bytes_to_buffer_4_8(msg, key, &mut derived_tag);
    return compare_constant_time(&derived_tag, tag);
}

/// verify_4_8 verifies a byte-slice tag with SipHash-4-8.
pub fn verify_4_8(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    return verify_bytes_4_8(tag, msg, key);
}

///
pub fn sum_string(msg: &str, key: &str) -> u64 {
    return sum_string_2_4(msg, key);
}

///
pub fn sum_bytes(msg: &[u8], key: &[u8]) -> u64 {
    return sum_bytes_2_4(msg, key);
}

/// sum_string_to_buffer hashes a string message with SipHash-2-4 and writes the tag into dst.
pub fn sum_string_to_buffer(msg: &str, key: &str, dst: &mut [u8]) {
    sum_string_to_buffer_2_4(msg, key, dst);
    return;
}

/// sum_bytes_to_buffer hashes a byte-slice message with SipHash-2-4 and writes the tag into dst.
pub fn sum_bytes_to_buffer(msg: &[u8], key: &[u8], dst: &mut [u8]) {
    sum_bytes_to_buffer_2_4(msg, key, dst);
    return;
}

///
pub fn sum(msg: &[u8], key: &[u8]) -> u64 {
    return sum_bytes_2_4(msg, key);
}

/// verify_bytes verifies a byte-slice tag using SipHash-2-4.
pub fn verify_bytes(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    return verify_bytes_2_4(tag, msg, key);
}

/// verify_u64 verifies a u64 tag using SipHash-2-4.
pub fn verify_u64(tag: u64, msg: &[u8], key: &[u8]) -> bool {
    return verify_u64_2_4(tag, msg, key);
}

///
pub fn verify(tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    return verify_bytes_2_4(tag, msg, key);
}

/// init initializes a Context with the key and rounds setup. Key must be 16 bytes; (c_rounds, d_rounds) must be (1,3), (2,4), or (4,8).
pub fn init(ctx: &mut Context, key: &[u8], c_rounds: usize, d_rounds: usize) {
    assert!(key.len() == KEY_SIZE, "crypto/siphash; invalid key size");
    ctx.c_rounds = c_rounds;
    ctx.d_rounds = d_rounds;
    let is_valid_setting = (ctx.c_rounds == 1 && ctx.d_rounds == 3)
        || (ctx.c_rounds == 2 && ctx.d_rounds == 4)
        || (ctx.c_rounds == 4 && ctx.d_rounds == 8);
    assert!(is_valid_setting, "crypto/siphash: incorrect rounds set up");
    ctx.k0 = read_u64_le(key, 0);
    ctx.k1 = read_u64_le(key, 8);
    ctx.v0 = 0x736f6d6570736575 ^ ctx.k0;
    ctx.v1 = 0x646f72616e646f6d ^ ctx.k1;
    ctx.v2 = 0x6c7967656e657261 ^ ctx.k0;
    ctx.v3 = 0x7465646279746573 ^ ctx.k1;
    ctx.last_block = 0;
    ctx.total_length = 0;
    ctx.buf = [0u8; BLOCK_SIZE];
    ctx.is_initialized = true;
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx.is_initialized);
    ctx.total_length = ctx.total_length.wrapping_add(data.len() as u64);
    let mut p = data;

    if ctx.last_block > 0 {
        let room = BLOCK_SIZE - ctx.last_block;
        let n = if p.len() < room { p.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.buf[ctx.last_block + i] = p[i];
            i += 1;
        }
        ctx.last_block += n;
        if ctx.last_block == BLOCK_SIZE {
            let block_buf = ctx.buf;
            block(ctx, &block_buf);
            ctx.last_block = 0;
        }
        p = &p[n..];
    }
    if p.len() >= BLOCK_SIZE {
        let n = p.len() & !(BLOCK_SIZE - 1);
        block(ctx, &p[..n]);
        p = &p[n..];
    }
    if !p.is_empty() {
        let mut i = 0;
        while i < p.len() {
            ctx.buf[i] = p[i];
            i += 1;
        }
        ctx.last_block = p.len();
    }
    return;
}

/// r#final finalizes the Context, writes the u64 tag through dst, and calls reset on the Context.
pub fn r#final(ctx: &mut Context, dst: &mut u64) {
    assert!(ctx.is_initialized);

    let mut tmp = [0u8; BLOCK_SIZE];
    let mut i = 0;
    while i < ctx.last_block {
        tmp[i] = ctx.buf[i];
        i += 1;
    }
    tmp[7] = (ctx.total_length & 0xff) as u8;
    block(ctx, &tmp);

    ctx.v2 ^= 0xff;
    let mut r = 0;
    while r < ctx.d_rounds {
        compress(ctx);
        r += 1;
    }

    *dst = ctx.v0 ^ ctx.v1 ^ ctx.v2 ^ ctx.v3;
    reset(ctx);
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    ctx.k0 = 0;
    ctx.k1 = 0;
    ctx.v0 = 0;
    ctx.v1 = 0;
    ctx.v2 = 0;
    ctx.v3 = 0;
    ctx.last_block = 0;
    ctx.total_length = 0;
    ctx.buf = [0u8; BLOCK_SIZE];
    ctx.c_rounds = 0;
    ctx.d_rounds = 0;
    ctx.is_initialized = false;
    return;
}
