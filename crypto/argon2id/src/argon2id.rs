// Implementation based on RFC 9106, Monocypher (CC0-1.0), and the reference code (CC0-1.0).

use crate::blake2b;

/// MAX_INPUT_SIZE is the maximum size of the various inputs (password, salt, secret, ad) in bytes.
pub const MAX_INPUT_SIZE: u64 = (1u64 << 32) - 1;

/// MIN_PARALLELISM is the minimum allowed parallelism.
pub const MIN_PARALLELISM: u32 = 1;
/// MAX_PARALLELISM is the maximum allowed parallelism.
pub const MAX_PARALLELISM: u32 = (1u32 << 24) - 1;

/// MIN_TAG_SIZE is the minimum digest size in bytes.
pub const MIN_TAG_SIZE: u64 = 4;
/// MAX_TAG_SIZE is the maximum digest size in bytes.
pub const MAX_TAG_SIZE: u64 = (1u64 << 32) - 1;

/// RECOMMENDED_TAG_SIZE is the recommended tag size in bytes.
pub const RECOMMENDED_TAG_SIZE: usize = 32; // 256-bits
/// RECOMMENDED_SALT_SIZE is the recommended salt size in bytes.
pub const RECOMMENDED_SALT_SIZE: usize = 16; // 128-bits

const V_RFC9106: u32 = 0x13;
const Y_ID: u32 = 0x02;
const BLOCK_SIZE_BYTES: usize = 1024;
const BLOCK_SIZE_U64: usize = 128;

/// Parameters is an Argon2id parameter set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parameters {
    /// memory_size is the memory size `m` in KiB.
    pub memory_size: u32,
    /// passes is the iteration count `t`.
    pub passes: u32,
    /// parallelism is the number of lanes `p`.
    pub parallelism: u32,
}

/// PARAMS_RFC9106 is the first recommended "uniformly safe" parameter set per RFC 9106.
pub const PARAMS_RFC9106: Parameters = Parameters {
    memory_size: 2 * 1024 * 1024, // 2 GiB
    passes: 1,
    parallelism: 4,
};

/// PARAMS_RFC9106_SMALL is the second recommended "uniformly safe" parameter set per RFC 9106 tailored for memory constrained environments.
pub const PARAMS_RFC9106_SMALL: Parameters = Parameters {
    memory_size: 64 * 1024, // 64 MiB
    passes: 3,
    parallelism: 4,
};

/// PARAMS_OWASP is one of the recommended parameter sets from the OWASP Password Storage Cheat Sheet (as of 2026/02). The cheat sheet contains additional variations to this parameter set with various trade-offs between `memory_size` and `passes` that are intended to provide equivalent security.
/// See: <https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html>
pub const PARAMS_OWASP: Parameters = Parameters {
    memory_size: 19 * 1024, // 19 MiB
    passes: 2,
    parallelism: 1,
};

/// PARAMS_OWASP_SMALL is equivalent in strength to PARAMS_OWASP, but trades off less memory use for more CPU usage.
pub const PARAMS_OWASP_SMALL: Parameters = Parameters {
    memory_size: 7 * 1024, // 7 MiB
    passes: 5,
    parallelism: 1,
};

// Block is one 1024-byte Argon2 working-memory block.
type Block = [u64; BLOCK_SIZE_U64];

// put_u32_le writes a little-endian u32 at the start of dst.
fn put_u32_le(dst: &mut [u8], value: u32) {
    dst[0] = (value & 0xff) as u8;
    dst[1] = ((value >> 8) & 0xff) as u8;
    dst[2] = ((value >> 16) & 0xff) as u8;
    dst[3] = ((value >> 24) & 0xff) as u8;
    return;
}

// put_u64_le writes a little-endian u64 at the start of dst.
fn put_u64_le(dst: &mut [u8], value: u64) {
    put_u32_le(dst, (value & 0xffff_ffff) as u32);
    put_u32_le(&mut dst[4..], (value >> 32) as u32);
    return;
}

// get_u64_le reads a little-endian u64 from the start of src.
fn get_u64_le(src: &[u8]) -> u64 {
    let lo = (src[0] as u64)
        | ((src[1] as u64) << 8)
        | ((src[2] as u64) << 16)
        | ((src[3] as u64) << 24);
    let hi = (src[4] as u64)
        | ((src[5] as u64) << 8)
        | ((src[6] as u64) << 16)
        | ((src[7] as u64) << 24);
    return lo | (hi << 32);
}

// zero_bytes overwrites a byte buffer with zeros.
fn zero_bytes(buf: &mut [u8]) {
    let mut i = 0usize;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    std::hint::black_box(buf);
    return;
}

// zero_block overwrites one working-memory block with zeros.
fn zero_block(block: &mut Block) {
    let mut i = 0usize;
    while i < block.len() {
        block[i] = 0;
        i += 1;
    }
    std::hint::black_box(block);
    return;
}

// xor_block XORs src into dst.
fn xor_block(dst: &mut Block, src: &Block) {
    let mut i = 0usize;
    while i < BLOCK_SIZE_U64 {
        dst[i] ^= src[i];
        i += 1;
    }
    return;
}

// blake2b_update_u32le updates a BLAKE2b context with a little-endian u32.
fn blake2b_update_u32le(ctx: &mut blake2b::Context, value: u32) {
    let mut tmp = [0u8; 4];
    put_u32_le(&mut tmp, value);
    blake2b::update(ctx, &tmp);
    zero_bytes(&mut tmp);
    return;
}

// h_prime implements the variable-length hash function H' from RFC 9106 section 3.3.
// Let V_i be a 64-byte block and W_i be its first 32 bytes. Then:
// if T <= 64: H'^T(A) = H^T(LE32(T) || A) else: r = ceil(T/32)-2 V_1 = H^(64)(LE32(T) || A) V_i = H^(64)(V_{i-1}) V_{r+1} = H^(T-32*r)(V_r) H'^T(A) = W_1 || W_2 || ... || W_r || V_{r+1}
fn h_prime(dst: &mut [u8], src: &[u8]) {
    let t = dst.len();
    let mut ctx = blake2b::Context::default();
    let digest_size: usize = if t < blake2b::DIGEST_SIZE {
        t
    } else {
        blake2b::DIGEST_SIZE
    };
    blake2b::init_with(&mut ctx, digest_size);
    blake2b_update_u32le(&mut ctx, t as u32);
    blake2b::update(&mut ctx, src);
    blake2b::r#final(&mut ctx, dst);

    if t > 64 {
        let r: usize = ((t as u64 + 31) >> 5) as usize - 2;
        let mut i: usize = 1;
        let mut off_in: usize = 0;
        let mut off_out: usize = 32;
        while i < r {
            let mut src_block = [0u8; 64];
            let mut j = 0usize;
            while j < 64 {
                src_block[j] = dst[off_in + j];
                j += 1;
            }
            blake2b::init_with(&mut ctx, blake2b::DIGEST_SIZE);
            blake2b::update(&mut ctx, &src_block);
            blake2b::r#final(&mut ctx, &mut dst[off_out..]);
            zero_bytes(&mut src_block);
            i += 1;
            off_in += 32;
            off_out += 32;
        }
        let mut src_block = [0u8; 64];
        let mut j = 0usize;
        while j < 64 {
            src_block[j] = dst[off_in + j];
            j += 1;
        }
        let last_size = t - 32 * r;
        blake2b::init_with(&mut ctx, last_size);
        blake2b::update(&mut ctx, &src_block);
        blake2b::r#final(&mut ctx, &mut dst[off_out..]);
        zero_bytes(&mut src_block);
    }
    return;
}

// gb is the GB mixing function from RFC 9106 (Figure 19):
// a = (a + b + 2 * trunc(a) * trunc(b)) mod 2^64 d = (d XOR a) >>> 32 c = (c + d + 2 * trunc(c) * trunc(d)) mod 2^64 b = (b XOR c) >>> 24 ...
fn gb(a_in: u64, b_in: u64, c_in: u64, d_in: u64) -> (u64, u64, u64, u64) {
    let mut a = a_in;
    let mut b = b_in;
    let mut c = c_in;
    let mut d = d_in;

    let a_lo = (a as u32) as u64;
    let b_lo = (b as u32) as u64;
    a = a.wrapping_add(b).wrapping_add((a_lo * b_lo) << 1);
    d = (d ^ a).rotate_left(32);
    let c_lo = (c as u32) as u64;
    let d_lo = (d as u32) as u64;
    c = c.wrapping_add(d).wrapping_add((c_lo * d_lo) << 1);
    b = (b ^ c).rotate_left(40);

    let a_lo = (a as u32) as u64;
    let b_lo = (b as u32) as u64;
    a = a.wrapping_add(b).wrapping_add((a_lo * b_lo) << 1);
    d = (d ^ a).rotate_left(48);
    let c_lo = (c as u32) as u64;
    let d_lo = (d as u32) as u64;
    c = c.wrapping_add(d).wrapping_add((c_lo * d_lo) << 1);
    b = (b ^ c).rotate_left(1);

    return (a, b, c, d);
}

// perm_p applies permutation P to the 16 u64 words selected by idx. The column indices follow RFC 9106 Figures 17 and 18.
fn perm_p(b: &mut Block, idx: &[usize; 16]) {
    let mut v_0 = b[idx[0]];
    let mut v_1 = b[idx[1]];
    let mut v_2 = b[idx[2]];
    let mut v_3 = b[idx[3]];
    let mut v_4 = b[idx[4]];
    let mut v_5 = b[idx[5]];
    let mut v_6 = b[idx[6]];
    let mut v_7 = b[idx[7]];
    let mut v_8 = b[idx[8]];
    let mut v_9 = b[idx[9]];
    let mut v_10 = b[idx[10]];
    let mut v_11 = b[idx[11]];
    let mut v_12 = b[idx[12]];
    let mut v_13 = b[idx[13]];
    let mut v_14 = b[idx[14]];
    let mut v_15 = b[idx[15]];

    let t = gb(v_0, v_4, v_8, v_12);
    v_0 = t.0;
    v_4 = t.1;
    v_8 = t.2;
    v_12 = t.3;
    let t = gb(v_1, v_5, v_9, v_13);
    v_1 = t.0;
    v_5 = t.1;
    v_9 = t.2;
    v_13 = t.3;
    let t = gb(v_2, v_6, v_10, v_14);
    v_2 = t.0;
    v_6 = t.1;
    v_10 = t.2;
    v_14 = t.3;
    let t = gb(v_3, v_7, v_11, v_15);
    v_3 = t.0;
    v_7 = t.1;
    v_11 = t.2;
    v_15 = t.3;

    let t = gb(v_0, v_5, v_10, v_15);
    v_0 = t.0;
    v_5 = t.1;
    v_10 = t.2;
    v_15 = t.3;
    let t = gb(v_1, v_6, v_11, v_12);
    v_1 = t.0;
    v_6 = t.1;
    v_11 = t.2;
    v_12 = t.3;
    let t = gb(v_2, v_7, v_8, v_13);
    v_2 = t.0;
    v_7 = t.1;
    v_8 = t.2;
    v_13 = t.3;
    let t = gb(v_3, v_4, v_9, v_14);
    v_3 = t.0;
    v_4 = t.1;
    v_9 = t.2;
    v_14 = t.3;

    b[idx[0]] = v_0;
    b[idx[1]] = v_1;
    b[idx[2]] = v_2;
    b[idx[3]] = v_3;
    b[idx[4]] = v_4;
    b[idx[5]] = v_5;
    b[idx[6]] = v_6;
    b[idx[7]] = v_7;
    b[idx[8]] = v_8;
    b[idx[9]] = v_9;
    b[idx[10]] = v_10;
    b[idx[11]] = v_11;
    b[idx[12]] = v_12;
    b[idx[13]] = v_13;
    b[idx[14]] = v_14;
    b[idx[15]] = v_15;
    return;
}

// g_rounds applies the compression function G's permutation P to each row and then to each column of the 8x8 matrix of 16-byte registers.
fn g_rounds(b: &mut Block) {
    let mut i = 0usize;
    while i < 128 {
        let idx: [usize; 16] = [
            i,
            i + 1,
            i + 2,
            i + 3,
            i + 4,
            i + 5,
            i + 6,
            i + 7,
            i + 8,
            i + 9,
            i + 10,
            i + 11,
            i + 12,
            i + 13,
            i + 14,
            i + 15,
        ];
        perm_p(b, &idx);
        i += 16;
    }
    let mut i = 0usize;
    while i < 16 {
        let idx: [usize; 16] = [
            i,
            i + 1,
            i + 16,
            i + 17,
            i + 32,
            i + 33,
            i + 48,
            i + 49,
            i + 64,
            i + 65,
            i + 80,
            i + 81,
            i + 96,
            i + 97,
            i + 112,
            i + 113,
        ];
        perm_p(b, &idx);
        i += 2;
    }
    return;
}

/// derive invokes Argon2id with the specified parameter set and inputs and writes the derived key to dst, using the default empty secret and associated data and leaving working-memory sanitization enabled.
pub fn derive(parameters: &Parameters, password: &[u8], salt: &[u8], dst: &mut [u8]) {
    derive_with(parameters, password, salt, dst, &[], &[], true);
    return;
}

///
pub fn derive_with(
    parameters: &Parameters,
    password: &[u8],
    salt: &[u8],
    dst: &mut [u8],
    secret: &[u8],
    ad: &[u8],
    sanitize: bool,
) {
    if password.len() as u64 > MAX_INPUT_SIZE {
        panic!("crypto/argon2id: invalid password size");
    }
    if salt.len() as u64 > MAX_INPUT_SIZE {
        panic!("crypto/argon2id: invalid salt size");
    }
    if secret.len() as u64 > MAX_INPUT_SIZE {
        panic!("crypto/argon2id: invalid secret size");
    }
    if ad.len() as u64 > MAX_INPUT_SIZE {
        panic!("crypto/argon2id: invalid ad size");
    }
    let l = dst.len() as u64;
    if !(MIN_TAG_SIZE..=MAX_TAG_SIZE).contains(&l) {
        panic!("crypto/argon2id: invalid dst size");
    }

    let p = parameters.parallelism;
    let t = parameters.passes;
    let m = parameters.memory_size as u64;
    if !(MIN_PARALLELISM..=MAX_PARALLELISM).contains(&p) {
        panic!("crypto/argon2id: invalid parallelism");
    }
    if t < 1 {
        panic!("crypto/argon2id: invalid passes");
    }
    if m < 8 * (p as u64) {
        panic!("crypto/argon2id: insufficient memory size");
    }
    if m * (BLOCK_SIZE_BYTES as u64) > isize::MAX as u64 {
        panic!("crypto/argon2id: excessive memory size");
    }

    // Allocate the memory as m' 1024-byte blocks, where m' is derived as:
    // m' = 4 * p * floor(m / 4p)
    // For p lanes, the memory is organized in a matrix B[i][j] of blocks with p rows (lanes) and q = m' / p columns.
    let m_ = 4u64 * (p as u64) * (m / (4u64 * (p as u64)));
    let mut blocks = vec![[0u64; BLOCK_SIZE_U64]; m_ as usize];

    let mut block_buf = [0u8; BLOCK_SIZE_BYTES];
    let segment_size = (m_ / (p as u64) / 4) as u32;
    let lane_size = segment_size * 4;

    // Establish H_0 as the 64-byte value shown below. If K, X, or S has zero length, it is just absent, but its length field remains.
    // H_0 = H^(64)(LE32(p) || LE32(T) || LE32(m) || LE32(t) || LE32(v) || LE32(y) || LE32(length(P)) || P || LE32(length(S)) || S || LE32(length(K)) || K || LE32(length(X)) || X)
    {
        let mut ctx = blake2b::Context::default();
        blake2b::init_with(&mut ctx, blake2b::DIGEST_SIZE);
        blake2b_update_u32le(&mut ctx, p);
        blake2b_update_u32le(&mut ctx, dst.len() as u32);
        blake2b_update_u32le(&mut ctx, parameters.memory_size);
        blake2b_update_u32le(&mut ctx, t);
        blake2b_update_u32le(&mut ctx, V_RFC9106);
        blake2b_update_u32le(&mut ctx, Y_ID);
        blake2b_update_u32le(&mut ctx, password.len() as u32);
        blake2b::update(&mut ctx, password);
        blake2b_update_u32le(&mut ctx, salt.len() as u32);
        blake2b::update(&mut ctx, salt);
        blake2b_update_u32le(&mut ctx, secret.len() as u32);
        blake2b::update(&mut ctx, secret);
        blake2b_update_u32le(&mut ctx, ad.len() as u32);
        blake2b::update(&mut ctx, ad);

        let mut h_0 = [0u8; blake2b::DIGEST_SIZE + 8];
        blake2b::r#final(&mut ctx, &mut h_0[..blake2b::DIGEST_SIZE]);

        // Compute B[i][0] for all i in [0, p): B[i][0] = H'^(1024)(H_0 || LE32(0) || LE32(i)) Compute B[i][1] for all i in [0, p): B[i][1] = H'^(1024)(H_0 || LE32(1) || LE32(i))
        let mut lane = 0u32;
        while lane < p {
            let mut i = 0u32;
            while i < 2 {
                put_u32_le(&mut h_0[blake2b::DIGEST_SIZE..], i);
                put_u32_le(&mut h_0[blake2b::DIGEST_SIZE + 4..], lane);
                h_prime(&mut block_buf, &h_0);
                let block_index = (lane * lane_size + i) as usize;
                let mut j = 0usize;
                while j < BLOCK_SIZE_U64 {
                    blocks[block_index][j] = get_u64_le(&block_buf[j * 8..]);
                    j += 1;
                }
                i += 1;
            }
            lane += 1;
        }
        zero_bytes(&mut h_0);
    }

    // Compute B[i][j] for all i in [0, p) and all j in [2, q). The computation proceeds slicewise (Section 3.4): first blocks from slice 0 are computed for all lanes, then slice 1, etc.
    // B[i][j] = G(B[i][j-1], B[l][z])
    // For passes t > 1, blocks are computed as the old value XORed with the new one:
    // B[i][0] = G(B[i][q-1], B[l][z]) XOR B[i][0]; B[i][j] = G(B[i][j-1], B[l][z]) XOR B[i][j];
    let mut constant_time = true; // Start with constant-time indexing.
    let mut tmp: Block = [0u64; BLOCK_SIZE_U64];
    let mut index_block: Block = [0u64; BLOCK_SIZE_U64];
    let mut pass = 0u32;
    while pass < t {
        let mut slice = 0u32;
        while slice < 4 {
            // The first slice of the first pass has blocks 0 and 1 pre-filled.
            let pass_offset: u32 = if pass == 0 && slice == 0 { 2 } else { 0 };
            let slice_offset = slice * segment_size;

            // 3.4.1.3. Argon2id: If pass == 0 and slice is 0 or 1, compute J_1 and J_2 as for Argon2i; otherwise compute them as for Argon2d.
            if slice == 2 {
                constant_time = false;
            }

            // Each segment can be processed in parallel, as long as each loop iteration completes before proceeding to the next. For simplicity this runs serially instead of using threads.
            let mut segment = 0u32;
            while segment < p {
                let mut index_ctr: u64 = 1;
                let mut block = pass_offset;
                while block < segment_size {
                    // Current and previous blocks (indices, not pointers).
                    let lane_offset = segment * lane_size;
                    let segment_start = lane_offset + slice_offset;
                    let current = segment_start + block;
                    let mut previous = segment_start.wrapping_sub(1);
                    if block == 0 && slice_offset == 0 {
                        previous = previous.wrapping_add(lane_size);
                    } else {
                        previous = previous.wrapping_add(block);
                    }

                    let index_seed = if constant_time {
                        // 3.4.1.2. Argon2i: For each segment, compute Z = LE64(r) || LE64(l) || LE64(sl) || LE64(m') || LE64(t) || LE64(y), then generate the pseudorandom index words by applying G to Z || LE64(i) || ZERO(968).
                        if block == pass_offset || (block & 127) == 0 {
                            let mut z = 0usize;
                            while z < BLOCK_SIZE_U64 {
                                index_block[z] = 0;
                                z += 1;
                            }
                            index_block[0] = pass as u64;
                            index_block[1] = segment as u64;
                            index_block[2] = slice as u64;
                            index_block[3] = (lane_size * p) as u64;
                            index_block[4] = t as u64; // passes
                            index_block[5] = Y_ID as u64;
                            index_block[6] = index_ctr;
                            index_ctr += 1;

                            tmp = index_block;
                            g_rounds(&mut index_block);
                            xor_block(&mut index_block, &tmp);
                            tmp = index_block;
                            g_rounds(&mut index_block);
                            xor_block(&mut index_block, &tmp);
                        }
                        index_block[(block % 128) as usize]
                    } else {
                        // 3.4.1.1. Argon2d: J_1 is the first 32 bits of B[i][j-1], and J_2 is the next 32 bits of B[i][j-1].
                        blocks[previous as usize][0]
                    };

                    // 3.4.2. Mapping J_1 and J_2 to reference block index [l][z].
                    // l = J_2 mod p is the lane of the referenced block. For pass 0 slice 0 the block comes from the current lane. The reference set W contains the finished segments and (for the current lane) the current segment excluding B[i][j-1]. The nonuniform mapping is:
                    // J_1 -> |W|(1 - J_1^2 / 2^64)
                    // approximated without floating point as:
                    // x = J_1^2 / 2^32 y = (|W| * x) / 2^32 zz = |W| - 1 - y
                    let next_slice: u32 = ((slice + 1) % 4) * segment_size;
                    let mut window_start: u32 = 0;
                    let nb_segments: u32;
                    let mut lane: u32 = ((index_seed >> 32) % (p as u64)) as u32;
                    if pass == 0 {
                        nb_segments = slice;
                        if slice == 0 {
                            lane = segment;
                        }
                    } else {
                        window_start = next_slice;
                        nb_segments = 3;
                    }
                    let mut window_size = nb_segments * segment_size;
                    if lane == segment {
                        window_size = window_size.wrapping_add(block.wrapping_sub(1));
                    } else if block == 0 {
                        window_size = window_size.wrapping_add(u32::MAX);
                    }

                    let j1 = index_seed & 0xffff_ffff;
                    let x = (j1 * j1) >> 32;
                    let y = ((window_size as u64) * x) >> 32;
                    let z = (window_size as u64).wrapping_sub(1).wrapping_sub(y);
                    let ref_index = ((window_start as u64 + z) % (lane_size as u64)) as u32;
                    let reference: u32 = lane * lane_size + ref_index;

                    tmp = blocks[previous as usize];
                    xor_block(&mut tmp, &blocks[reference as usize]);
                    if pass == 0 {
                        blocks[current as usize] = tmp;
                    } else {
                        xor_block(&mut blocks[current as usize], &tmp);
                    }
                    g_rounds(&mut tmp);
                    xor_block(&mut blocks[current as usize], &tmp);
                    block += 1;
                }
                segment += 1;
            }
            slice += 1;
        }
        pass += 1;
    }
    zero_block(&mut tmp);
    zero_block(&mut index_block);

    // After t steps, the final block C is the XOR of the last column:
    // C = B[0][q-1] XOR B[1][q-1] XOR ... XOR B[p-1][q-1]
    let mut idx = lane_size - 1;
    let mut last_block = blocks[idx as usize];
    let mut lane = 1u32;
    while lane < p {
        idx = idx.wrapping_add(lane_size);
        let next = &mut blocks[idx as usize];
        xor_block(next, &last_block);
        last_block = *next;
        lane += 1;
    }

    let mut i = 0usize;
    while i < BLOCK_SIZE_U64 {
        put_u64_le(&mut block_buf[i * 8..], last_block[i]);
        i += 1;
    }

    // The output tag is computed as H'^T(C).
    h_prime(dst, &block_buf);
    zero_bytes(&mut block_buf);

    // Sanitize the working memory. While the RFC implies that this is optional, the reference code defaults to enabling it. An opt-out is provided because this can be expensive when m is large.
    if sanitize {
        let mut bi = 0usize;
        while bi < blocks.len() {
            zero_block(&mut blocks[bi]);
            bi += 1;
        }
    }
    return;
}
