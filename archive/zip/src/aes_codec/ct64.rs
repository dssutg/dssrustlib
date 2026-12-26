// The bitsliced round core below is derived from BearSSL's `ct64` code:
// Copyright (c) 2016 Thomas Pornin <pornin@bolet.org> All rights reserved.
// Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
// 1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.
// THIS SOFTWARE IS PROVIDED BY THE AUTHORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

pub(crate) const KEY_SIZE_128: usize = 16;
pub(crate) const KEY_SIZE_192: usize = 24;
pub(crate) const KEY_SIZE_256: usize = 32;

pub(crate) const BLOCK_SIZE: usize = 16;

pub(crate) const ROUNDS_128: usize = 10;
pub(crate) const ROUNDS_192: usize = 12;
pub(crate) const ROUNDS_256: usize = 14;

pub(crate) const GHASH_KEY_SIZE: usize = 16;
pub(crate) const GHASH_BLOCK_SIZE: usize = 16;
pub(crate) const GHASH_TAG_SIZE: usize = 16;

// RCON is the AES keyschedule round constants.
pub(crate) const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

// STRIDE is the number of blocks processed in one bitsliced batch.
pub(crate) const STRIDE: usize = 4;

// get_u32le reads a little-endian u32 from the first four bytes of `data`.
pub(crate) fn get_u32le(data: &[u8]) -> u32 {
    let b0 = data[0] as u32;
    let b1 = data[1] as u32;
    let b2 = data[2] as u32;
    let b3 = data[3] as u32;
    return b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
}

// put_u32le writes `v` in little-endian order to the first four bytes.
pub(crate) fn put_u32le(data: &mut [u8], v: u32) {
    data[0] = (v & 0xff) as u8;
    data[1] = ((v >> 8) & 0xff) as u8;
    data[2] = ((v >> 16) & 0xff) as u8;
    data[3] = ((v >> 24) & 0xff) as u8;
    return;
}

// get_u32be reads a big-endian u32 from the first four bytes of `data`.
pub(crate) fn get_u32be(data: &[u8]) -> u32 {
    let b0 = data[0] as u32;
    let b1 = data[1] as u32;
    let b2 = data[2] as u32;
    let b3 = data[3] as u32;
    return (b0 << 24) | (b1 << 16) | (b2 << 8) | b3;
}

// put_u32be writes `v` in big-endian order to the first four bytes.
pub(crate) fn put_u32be(data: &mut [u8], v: u32) {
    data[0] = ((v >> 24) & 0xff) as u8;
    data[1] = ((v >> 16) & 0xff) as u8;
    data[2] = ((v >> 8) & 0xff) as u8;
    data[3] = (v & 0xff) as u8;
    return;
}

// get_u64le reads a little-endian u64 from the first eight bytes of `data`.
pub(crate) fn get_u64le(data: &[u8]) -> u64 {
    let lo = get_u32le(&data[0..4]) as u64;
    let hi = get_u32le(&data[4..8]) as u64;
    return lo | (hi << 32);
}

// put_u64le writes `v` in little-endian order to the first eight bytes.
pub(crate) fn put_u64le(data: &mut [u8], v: u64) {
    put_u32le(&mut data[0..4], (v & 0xffff_ffff) as u32);
    put_u32le(&mut data[4..8], ((v >> 32) & 0xffff_ffff) as u32);
    return;
}

// get_u64be reads a big-endian u64 from the first eight bytes of `data`.
pub(crate) fn get_u64be(data: &[u8]) -> u64 {
    let hi = get_u32be(&data[0..4]) as u64;
    let lo = get_u32be(&data[4..8]) as u64;
    return (hi << 32) | lo;
}

// put_u64be writes `v` in big-endian order to the first eight bytes.
pub(crate) fn put_u64be(data: &mut [u8], v: u64) {
    put_u32be(&mut data[0..4], ((v >> 32) & 0xffff_ffff) as u32);
    put_u32be(&mut data[4..8], (v & 0xffff_ffff) as u32);
    return;
}

// Context is a keyed AES (ECB) instance.
pub(crate) struct Context {
    _sk_exp: [u64; 120],
    _num_rounds: usize,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            _sk_exp: [0u64; 120],
            _num_rounds: 0,
        };
    }
}

impl Context {
    // init initializes a context for AES with the provided key.
    pub(crate) fn init(&mut self, key: &[u8]) {
        let mut skey = [0u64; 30];
        self._num_rounds = keysched(&mut skey, key);
        skey_expand(&mut self._sk_exp, &skey, self._num_rounds);
        return;
    }

    // encrypt_block sets `dst` to `AES-ECB-Encrypt(src)`.
    pub(crate) fn encrypt_block(&self, dst: &mut [u8], src: &[u8]) {
        let mut q = [0u64; 8];
        load_blockx1(&mut q, src);
        encrypt(&mut q, &self._sk_exp, self._num_rounds);
        store_blockx1(dst, &mut q);
        return;
    }

    // decrypt_block sets `dst` to `AES-ECB-Decrypt(src)`.
    pub(crate) fn decrypt_block(&self, dst: &mut [u8], src: &[u8]) {
        let mut q = [0u64; 8];
        load_blockx1(&mut q, src);
        decrypt(&mut q, &self._sk_exp, self._num_rounds);
        store_blockx1(dst, &mut q);
        return;
    }

    // encrypt_blocks encrypts up to STRIDE independent blocks in place with the bitsliced core. `blocks` is the caller's block array.
    pub(crate) fn encrypt_blocks_in_place(&self, blocks: &mut [[u8; BLOCK_SIZE]]) {
        let n = blocks.len();
        if n == 0 {
            return;
        }
        let mut q = [0u64; 8];
        let mut i = 0usize;
        while i < n {
            let pair = load_interleaved(&blocks[i]);
            q[i] = pair.0;
            q[i + 4] = pair.1;
            i += 1;
        }
        orthogonalize(&mut q);
        encrypt(&mut q, &self._sk_exp, self._num_rounds);
        orthogonalize(&mut q);
        i = 0;
        while i < n {
            store_interleaved(&mut blocks[i], q[i], q[i + 4]);
            i += 1;
        }
        return;
    }

    // reset sanitizes the Context. The Context must be re-initialized to be used again.
    pub(crate) fn reset(&mut self) {
        self._num_rounds = 0;
        zero_u64(&mut self._sk_exp);
        return;
    }
}

// zero_u64 is the safe zeroing stand-in for `crypto.zero_explicit`.
pub(crate) fn zero_u64(data: &mut [u64]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// zero_u8 is the byte-slice counterpart of [zero_u64].
pub(crate) fn zero_u8(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// zero_u32 is the u32-slice counterpart of [zero_u64].
pub(crate) fn zero_u32(data: &mut [u32]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// sub_bytes applies the AES S-box to every lane of the bitsliced state.
// This S-box implementation is a straightforward translation of the circuit described by Boyar and Peralta in "A new combinational logic minimization technique with applications to cryptology" (https://eprint.iacr.org/2009/191.pdf).
// Note that variables x* (input) and s* (output) are numbered in "reverse" order (x0 is the high bit, x7 is the low bit).
pub(crate) fn sub_bytes(q: &mut [u64; 8]) {
    let x0 = q[7];
    let x1 = q[6];
    let x2 = q[5];
    let x3 = q[4];
    let x4 = q[3];
    let x5 = q[2];
    let x6 = q[1];
    let x7 = q[0];

    // Top linear transformation.
    let y14 = x3 ^ x5;
    let y13 = x0 ^ x6;
    let y9 = x0 ^ x3;
    let y8 = x0 ^ x5;
    let t0 = x1 ^ x2;
    let y1 = t0 ^ x7;
    let y4 = y1 ^ x3;
    let y12 = y13 ^ y14;
    let y2 = y1 ^ x0;
    let y5 = y1 ^ x6;
    let y3 = y5 ^ y8;
    let t1 = x4 ^ y12;
    let y15 = t1 ^ x5;
    let y20 = t1 ^ x1;
    let y6 = y15 ^ x7;
    let y10 = y15 ^ t0;
    let y11 = y20 ^ y9;
    let y7 = x7 ^ y11;
    let y17 = y10 ^ y11;
    let y19 = y10 ^ y8;
    let y16 = t0 ^ y11;
    let y21 = y13 ^ y16;
    let y18 = x0 ^ y16;

    // Non-linear section.
    let t2 = y12 & y15;
    let t3 = y3 & y6;
    let t4 = t3 ^ t2;
    let t5 = y4 & x7;
    let t6 = t5 ^ t2;
    let t7 = y13 & y16;
    let t8 = y5 & y1;
    let t9 = t8 ^ t7;
    let t10 = y2 & y7;
    let t11 = t10 ^ t7;
    let t12 = y9 & y11;
    let t13 = y14 & y17;
    let t14 = t13 ^ t12;
    let t15 = y8 & y10;
    let t16 = t15 ^ t12;
    let t17 = t4 ^ t14;
    let t18 = t6 ^ t16;
    let t19 = t9 ^ t14;
    let t20 = t11 ^ t16;
    let t21 = t17 ^ y20;
    let t22 = t18 ^ y19;
    let t23 = t19 ^ y21;
    let t24 = t20 ^ y18;

    let t25 = t21 ^ t22;
    let t26 = t21 & t23;
    let t27 = t24 ^ t26;
    let t28 = t25 & t27;
    let t29 = t28 ^ t22;
    let t30 = t23 ^ t24;
    let t31 = t22 ^ t26;
    let t32 = t31 & t30;
    let t33 = t32 ^ t24;
    let t34 = t23 ^ t33;
    let t35 = t27 ^ t33;
    let t36 = t24 & t35;
    let t37 = t36 ^ t34;
    let t38 = t27 ^ t36;
    let t39 = t29 & t38;
    let t40 = t25 ^ t39;

    let t41 = t40 ^ t37;
    let t42 = t29 ^ t33;
    let t43 = t29 ^ t40;
    let t44 = t33 ^ t37;
    let t45 = t42 ^ t41;
    let z0 = t44 & y15;
    let z1 = t37 & y6;
    let z2 = t33 & x7;
    let z3 = t43 & y16;
    let z4 = t40 & y1;
    let z5 = t29 & y7;
    let z6 = t42 & y11;
    let z7 = t45 & y17;
    let z8 = t41 & y10;
    let z9 = t44 & y12;
    let z10 = t37 & y3;
    let z11 = t33 & y4;
    let z12 = t43 & y13;
    let z13 = t40 & y5;
    let z14 = t29 & y2;
    let z15 = t42 & y9;
    let z16 = t45 & y14;
    let z17 = t41 & y8;

    // Bottom linear transformation.
    let t46 = z15 ^ z16;
    let t47 = z10 ^ z11;
    let t48 = z5 ^ z13;
    let t49 = z9 ^ z10;
    let t50 = z2 ^ z12;
    let t51 = z2 ^ z5;
    let t52 = z7 ^ z8;
    let t53 = z0 ^ z3;
    let t54 = z6 ^ z7;
    let t55 = z16 ^ z17;
    let t56 = z12 ^ t48;
    let t57 = t50 ^ t53;
    let t58 = z4 ^ t46;
    let t59 = z3 ^ t54;
    let t60 = t46 ^ t57;
    let t61 = z14 ^ t57;
    let t62 = t52 ^ t58;
    let t63 = t49 ^ t58;
    let t64 = z4 ^ t59;
    let t65 = t61 ^ t62;
    let t66 = z1 ^ t63;
    let s0 = t59 ^ t63;
    let s6 = t56 ^ !t62;
    let s7 = t48 ^ !t60;
    let t67 = t64 ^ t65;
    let s3 = t53 ^ t66;
    let s4 = t51 ^ t66;
    let s5 = t47 ^ t65;
    let s1 = t64 ^ !s3;
    let s2 = t55 ^ !t67;

    q[7] = s0;
    q[6] = s1;
    q[5] = s2;
    q[4] = s3;
    q[3] = s4;
    q[2] = s5;
    q[1] = s6;
    q[0] = s7;
    return;
}

// inv_sub_bytes applies the inverse AES S-box to the bitsliced state.
// AES S-box is S(x) = A(I(x)) ^ 0x63 where I() is inversion in GF(256) and A() is a linear transform (0 is formally defined to be its own inverse). Since inversion is an involution, the inverse S-box can be computed from the S-box as iS(x) = B(S(B(x ^ 0x63)) ^ 0x63) where B() is the inverse of A(). The implementation reuses the forward S-box instead of duplicating it.
pub(crate) fn inv_sub_bytes(q: &mut [u64; 8]) {
    let mut q0 = !q[0];
    let mut q1 = !q[1];
    let mut q2 = q[2];
    let mut q3 = q[3];
    let mut q4 = q[4];
    let mut q5 = !q[5];
    let mut q6 = !q[6];
    let mut q7 = q[7];
    q[7] = q1 ^ q4 ^ q6;
    q[6] = q0 ^ q3 ^ q5;
    q[5] = q7 ^ q2 ^ q4;
    q[4] = q6 ^ q1 ^ q3;
    q[3] = q5 ^ q0 ^ q2;
    q[2] = q4 ^ q7 ^ q1;
    q[1] = q3 ^ q6 ^ q0;
    q[0] = q2 ^ q5 ^ q7;

    sub_bytes(q);

    q0 = !q[0];
    q1 = !q[1];
    q2 = q[2];
    q3 = q[3];
    q4 = q[4];
    q5 = !q[5];
    q6 = !q[6];
    q7 = q[7];
    q[7] = q1 ^ q4 ^ q6;
    q[6] = q0 ^ q3 ^ q5;
    q[5] = q7 ^ q2 ^ q4;
    q[4] = q6 ^ q1 ^ q3;
    q[3] = q5 ^ q0 ^ q2;
    q[2] = q4 ^ q7 ^ q1;
    q[1] = q3 ^ q6 ^ q0;
    q[0] = q2 ^ q5 ^ q7;
    return;
}

// orthogonalize spreads the four 32-bit words of each block into bit-sliced form suitable for the parallel S-box and column operations.
pub(crate) fn orthogonalize(q: &mut [u64; 8]) {
    const CL2: u64 = 0x5555_5555_5555_5555;
    const CH2: u64 = 0xaaaa_aaaa_aaaa_aaaa;
    let mut a = q[0];
    let mut b = q[1];
    q[0] = (a & CL2) | ((b & CL2) << 1);
    q[1] = ((a & CH2) >> 1) | (b & CH2);
    a = q[2];
    b = q[3];
    q[2] = (a & CL2) | ((b & CL2) << 1);
    q[3] = ((a & CH2) >> 1) | (b & CH2);
    a = q[4];
    b = q[5];
    q[4] = (a & CL2) | ((b & CL2) << 1);
    q[5] = ((a & CH2) >> 1) | (b & CH2);
    a = q[6];
    b = q[7];
    q[6] = (a & CL2) | ((b & CL2) << 1);
    q[7] = ((a & CH2) >> 1) | (b & CH2);

    const CL4: u64 = 0x3333_3333_3333_3333;
    const CH4: u64 = 0xcccc_cccc_cccc_cccc;
    a = q[0];
    b = q[2];
    q[0] = (a & CL4) | ((b & CL4) << 2);
    q[2] = ((a & CH4) >> 2) | (b & CH4);
    a = q[1];
    b = q[3];
    q[1] = (a & CL4) | ((b & CL4) << 2);
    q[3] = ((a & CH4) >> 2) | (b & CH4);
    a = q[4];
    b = q[6];
    q[4] = (a & CL4) | ((b & CL4) << 2);
    q[6] = ((a & CH4) >> 2) | (b & CH4);
    a = q[5];
    b = q[7];
    q[5] = (a & CL4) | ((b & CL4) << 2);
    q[7] = ((a & CH4) >> 2) | (b & CH4);

    const CL8: u64 = 0x0f0f_0f0f_0f0f_0f0f;
    const CH8: u64 = 0xf0f0_f0f0_f0f0_f0f0;
    a = q[0];
    b = q[4];
    q[0] = (a & CL8) | ((b & CL8) << 4);
    q[4] = ((a & CH8) >> 4) | (b & CH8);
    a = q[1];
    b = q[5];
    q[1] = (a & CL8) | ((b & CL8) << 4);
    q[5] = ((a & CH8) >> 4) | (b & CH8);
    a = q[2];
    b = q[6];
    q[2] = (a & CL8) | ((b & CL8) << 4);
    q[6] = ((a & CH8) >> 4) | (b & CH8);
    a = q[3];
    b = q[7];
    q[3] = (a & CL8) | ((b & CL8) << 4);
    q[7] = ((a & CH8) >> 4) | (b & CH8);
    return;
}

// interleave_in spreads four u32 words into two interleaved u64 values.
pub(crate) fn interleave_in(w0: u32, w1: u32, w2: u32, w3: u32) -> (u64, u64) {
    let mut x0 = w0 as u64;
    let mut x1 = w1 as u64;
    let mut x2 = w2 as u64;
    let mut x3 = w3 as u64;
    x0 |= x0 << 16;
    x1 |= x1 << 16;
    x2 |= x2 << 16;
    x3 |= x3 << 16;
    x0 &= 0x0000_ffff_0000_ffff;
    x1 &= 0x0000_ffff_0000_ffff;
    x2 &= 0x0000_ffff_0000_ffff;
    x3 &= 0x0000_ffff_0000_ffff;
    x0 |= x0 << 8;
    x1 |= x1 << 8;
    x2 |= x2 << 8;
    x3 |= x3 << 8;
    x0 &= 0x00ff_00ff_00ff_00ff;
    x1 &= 0x00ff_00ff_00ff_00ff;
    x2 &= 0x00ff_00ff_00ff_00ff;
    x3 &= 0x00ff_00ff_00ff_00ff;
    let q0 = x0 | (x2 << 8);
    let q1 = x1 | (x3 << 8);
    return (q0, q1);
}

// interleave_out is the inverse of [interleave_in].
pub(crate) fn interleave_out(q0: u64, q1: u64) -> (u32, u32, u32, u32) {
    let mut x0 = q0 & 0x00ff_00ff_00ff_00ff;
    let mut x1 = q1 & 0x00ff_00ff_00ff_00ff;
    let mut x2 = (q0 >> 8) & 0x00ff_00ff_00ff_00ff;
    let mut x3 = (q1 >> 8) & 0x00ff_00ff_00ff_00ff;
    x0 |= x0 >> 8;
    x1 |= x1 >> 8;
    x2 |= x2 >> 8;
    x3 |= x3 >> 8;
    x0 &= 0x0000_ffff_0000_ffff;
    x1 &= 0x0000_ffff_0000_ffff;
    x2 &= 0x0000_ffff_0000_ffff;
    x3 &= 0x0000_ffff_0000_ffff;
    let w0 = (x0 as u32) | ((x0 >> 16) as u32);
    let w1 = (x1 as u32) | ((x1 >> 16) as u32);
    let w2 = (x2 as u32) | ((x2 >> 16) as u32);
    let w3 = (x3 as u32) | ((x3 >> 16) as u32);
    return (w0, w1, w2, w3);
}

// rotr32 rotates a u64 by 32 bits.
fn rotr32(x: u64) -> u64 {
    return (x << 32) | (x >> 32);
}

// load_interleaved reads one little-endian AES block in interleaved form.
pub(crate) fn load_interleaved(src: &[u8]) -> (u64, u64) {
    let w0 = get_u32le(&src[0..4]);
    let w1 = get_u32le(&src[4..8]);
    let w2 = get_u32le(&src[8..12]);
    let w3 = get_u32le(&src[12..16]);
    return interleave_in(w0, w1, w2, w3);
}

// store_interleaved writes one interleaved AES block in little-endian form.
pub(crate) fn store_interleaved(dst: &mut [u8], a0: u64, a1: u64) {
    let out = interleave_out(a0, a1);
    put_u32le(&mut dst[0..4], out.0);
    put_u32le(&mut dst[4..8], out.1);
    put_u32le(&mut dst[8..12], out.2);
    put_u32le(&mut dst[12..16], out.3);
    return;
}

// xor_interleaved XORs two interleaved u64 pairs.
#[allow(dead_code)]
pub(crate) fn xor_interleaved(a0: u64, a1: u64, b0: u64, b1: u64) -> (u64, u64) {
    return (a0 ^ b0, a1 ^ b1);
}

// and_interleaved ANDs two interleaved u64 pairs.
#[allow(dead_code)]
pub(crate) fn and_interleaved(a0: u64, a1: u64, b0: u64, b1: u64) -> (u64, u64) {
    return (a0 & b0, a1 & b1);
}

// load_blockx1 loads and orthogonalizes one block into `q`.
pub(crate) fn load_blockx1(q: &mut [u64; 8], src: &[u8]) {
    assert!(src.len() == BLOCK_SIZE, "aes/ct64: invalid block size");
    let pair = load_interleaved(src);
    q[0] = pair.0;
    q[4] = pair.1;
    orthogonalize(q);
    return;
}

// store_blockx1 orthogonalizes `q` and writes one block to `dst`.
pub(crate) fn store_blockx1(dst: &mut [u8], q: &mut [u64; 8]) {
    assert!(dst.len() == BLOCK_SIZE, "aes/ct64: invalid block size");
    orthogonalize(q);
    store_interleaved(dst, q[0], q[4]);
    return;
}

// sub_word applies the AES S-box to a single 32-bit word.
pub(crate) fn sub_word(x: u32) -> u32 {
    let mut q = [x as u64, 0, 0, 0, 0, 0, 0, 0];
    orthogonalize(&mut q);
    sub_bytes(&mut q);
    orthogonalize(&mut q);
    let ret = q[0] as u32;
    return ret;
}

// keysched expands the key into the compact bitsliced round-key schedule and returns the number of rounds.
pub(crate) fn keysched(comp_skey: &mut [u64], key: &[u8]) -> usize {
    let key_len = key.len();
    let num_rounds: usize;
    match key_len {
        KEY_SIZE_128 => {
            num_rounds = ROUNDS_128;
        }
        KEY_SIZE_192 => {
            num_rounds = ROUNDS_192;
        }
        KEY_SIZE_256 => {
            num_rounds = ROUNDS_256;
        }
        _ => {
            panic!("crypto/aes: invalid AES key size");
        }
    }

    let mut skey = [0u32; 60];
    let nk = key_len >> 2;
    let nkf = (num_rounds + 1) << 2;
    let mut i = 0usize;
    while i < nk {
        skey[i] = get_u32le(&key[i << 2..(i << 2) + 4]);
        i += 1;
    }
    let mut tmp = skey[(key_len >> 2) - 1];
    let mut idx = nk;
    let mut j = 0usize;
    let mut k = 0usize;
    while idx < nkf {
        if j == 0 {
            tmp = (tmp << 24) | (tmp >> 8);
            tmp = sub_word(tmp) ^ (RCON[k] as u32);
        } else if nk > 6 && j == 4 {
            tmp = sub_word(tmp);
        }
        tmp ^= skey[idx - nk];
        skey[idx] = tmp;
        j += 1;
        if j == nk {
            j = 0;
            k += 1;
        }
        idx += 1;
    }

    let mut q = [0u64; 8];
    let mut si = 0usize;
    let mut sj = 0usize;
    while si < nkf {
        let pair = interleave_in(skey[si], skey[si + 1], skey[si + 2], skey[si + 3]);
        q[0] = pair.0;
        q[4] = pair.1;
        q[1] = q[0];
        q[2] = q[0];
        q[3] = q[0];
        q[5] = q[4];
        q[6] = q[4];
        q[7] = q[4];
        orthogonalize(&mut q);
        comp_skey[sj] = (q[0] & 0x1111_1111_1111_1111)
            | (q[1] & 0x2222_2222_2222_2222)
            | (q[2] & 0x4444_4444_4444_4444)
            | (q[3] & 0x8888_8888_8888_8888);
        comp_skey[sj + 1] = (q[4] & 0x1111_1111_1111_1111)
            | (q[5] & 0x2222_2222_2222_2222)
            | (q[6] & 0x4444_4444_4444_4444)
            | (q[7] & 0x8888_8888_8888_8888);
        si += 4;
        sj += 2;
    }

    zero_u32(&mut skey);
    zero_u64(&mut q);
    return num_rounds;
}

// skey_expand expands the compact round-key schedule into overlapping u64 round-key words ready for [add_round_key].
fn skey_expand(skey: &mut [u64], comp_skey: &[u64], num_rounds: usize) {
    let n = (num_rounds + 1) << 1;
    let mut u = 0usize;
    let mut v = 0usize;
    while u < n {
        let mut x0 = comp_skey[u];
        let mut x1 = x0;
        let mut x2 = x0;
        let mut x3 = x0;
        x0 &= 0x1111_1111_1111_1111;
        x1 &= 0x2222_2222_2222_2222;
        x2 &= 0x4444_4444_4444_4444;
        x3 &= 0x8888_8888_8888_8888;
        x1 >>= 1;
        x2 >>= 2;
        x3 >>= 3;
        skey[v] = (x0 << 4).wrapping_sub(x0);
        skey[v + 1] = (x1 << 4).wrapping_sub(x1);
        skey[v + 2] = (x2 << 4).wrapping_sub(x2);
        skey[v + 3] = (x3 << 4).wrapping_sub(x3);
        u += 1;
        v += 4;
    }
    return;
}

// add_round_key XORs one round key into the state.
pub(crate) fn add_round_key(q: &mut [u64; 8], sk: &[u64]) {
    assert!(sk.len() >= 8, "aes/ct64: invalid round key size");
    q[0] ^= sk[0];
    q[1] ^= sk[1];
    q[2] ^= sk[2];
    q[3] ^= sk[3];
    q[4] ^= sk[4];
    q[5] ^= sk[5];
    q[6] ^= sk[6];
    q[7] ^= sk[7];
    return;
}

// shift_rows is the AES ShiftRows step on the bitsliced state.
pub(crate) fn shift_rows(q: &mut [u64; 8]) {
    let mut i = 0usize;
    while i < 8 {
        let x = q[i];
        q[i] = (x & 0x0000_0000_0000_ffff)
            | ((x & 0x0000_0000_fff0_0000) >> 4)
            | ((x & 0x0000_0000_000f_0000) << 12)
            | ((x & 0x0000_ff00_0000_0000) >> 8)
            | ((x & 0x0000_00ff_0000_0000) << 8)
            | ((x & 0xf000_0000_0000_0000) >> 12)
            | ((x & 0x0fff_0000_0000_0000) << 4);
        i += 1;
    }
    return;
}

// inv_shift_rows is the inverse AES ShiftRows step.
pub(crate) fn inv_shift_rows(q: &mut [u64; 8]) {
    let mut i = 0usize;
    while i < 8 {
        let x = q[i];
        q[i] = (x & 0x0000_0000_0000_ffff)
            | ((x & 0x0000_0000_0fff_0000) << 4)
            | ((x & 0x0000_0000_f000_0000) >> 12)
            | ((x & 0x0000_00ff_0000_0000) << 8)
            | ((x & 0x0000_ff00_0000_0000) >> 8)
            | ((x & 0x000f_0000_0000_0000) << 12)
            | ((x & 0xfff0_0000_0000_0000) >> 4);
        i += 1;
    }
    return;
}

// mix_columns is the AES MixColumns step on the bitsliced state.
pub(crate) fn mix_columns(q: &mut [u64; 8]) {
    let q0 = q[0];
    let q1 = q[1];
    let q2 = q[2];
    let q3 = q[3];
    let q4 = q[4];
    let q5 = q[5];
    let q6 = q[6];
    let q7 = q[7];
    let r0 = (q0 >> 16) | (q0 << 48);
    let r1 = (q1 >> 16) | (q1 << 48);
    let r2 = (q2 >> 16) | (q2 << 48);
    let r3 = (q3 >> 16) | (q3 << 48);
    let r4 = (q4 >> 16) | (q4 << 48);
    let r5 = (q5 >> 16) | (q5 << 48);
    let r6 = (q6 >> 16) | (q6 << 48);
    let r7 = (q7 >> 16) | (q7 << 48);

    q[0] = q7 ^ r7 ^ r0 ^ rotr32(q0 ^ r0);
    q[1] = q0 ^ r0 ^ q7 ^ r7 ^ r1 ^ rotr32(q1 ^ r1);
    q[2] = q1 ^ r1 ^ r2 ^ rotr32(q2 ^ r2);
    q[3] = q2 ^ r2 ^ q7 ^ r7 ^ r3 ^ rotr32(q3 ^ r3);
    q[4] = q3 ^ r3 ^ q7 ^ r7 ^ r4 ^ rotr32(q4 ^ r4);
    q[5] = q4 ^ r4 ^ r5 ^ rotr32(q5 ^ r5);
    q[6] = q5 ^ r5 ^ r6 ^ rotr32(q6 ^ r6);
    q[7] = q6 ^ r6 ^ r7 ^ rotr32(q7 ^ r7);
    return;
}

// inv_mix_columns is the inverse AES MixColumns step.
pub(crate) fn inv_mix_columns(q: &mut [u64; 8]) {
    let q0 = q[0];
    let q1 = q[1];
    let q2 = q[2];
    let q3 = q[3];
    let q4 = q[4];
    let q5 = q[5];
    let q6 = q[6];
    let q7 = q[7];
    let r0 = (q0 >> 16) | (q0 << 48);
    let r1 = (q1 >> 16) | (q1 << 48);
    let r2 = (q2 >> 16) | (q2 << 48);
    let r3 = (q3 >> 16) | (q3 << 48);
    let r4 = (q4 >> 16) | (q4 << 48);
    let r5 = (q5 >> 16) | (q5 << 48);
    let r6 = (q6 >> 16) | (q6 << 48);
    let r7 = (q7 >> 16) | (q7 << 48);

    q[0] = q5 ^ q6 ^ q7 ^ r0 ^ r5 ^ r7 ^ rotr32(q0 ^ q5 ^ q6 ^ r0 ^ r5);
    q[1] = q0 ^ q5 ^ r0 ^ r1 ^ r5 ^ r6 ^ r7 ^ rotr32(q1 ^ q5 ^ q7 ^ r1 ^ r5 ^ r6);
    q[2] = q0 ^ q1 ^ q6 ^ r1 ^ r2 ^ r6 ^ r7 ^ rotr32(q0 ^ q2 ^ q6 ^ r2 ^ r6 ^ r7);
    q[3] = q0
        ^ q1
        ^ q2
        ^ q5
        ^ q6
        ^ r0
        ^ r2
        ^ r3
        ^ r5
        ^ rotr32(q0 ^ q1 ^ q3 ^ q5 ^ q6 ^ q7 ^ r0 ^ r3 ^ r5 ^ r7);
    q[4] = q1
        ^ q2
        ^ q3
        ^ q5
        ^ r1
        ^ r3
        ^ r4
        ^ r5
        ^ r6
        ^ r7
        ^ rotr32(q1 ^ q2 ^ q4 ^ q5 ^ q7 ^ r1 ^ r4 ^ r5 ^ r6);
    q[5] =
        q2 ^ q3 ^ q4 ^ q6 ^ r2 ^ r4 ^ r5 ^ r6 ^ r7 ^ rotr32(q2 ^ q3 ^ q5 ^ q6 ^ r2 ^ r5 ^ r6 ^ r7);
    q[6] = q3 ^ q4 ^ q5 ^ q7 ^ r3 ^ r5 ^ r6 ^ r7 ^ rotr32(q3 ^ q4 ^ q6 ^ q7 ^ r3 ^ r6 ^ r7);
    q[7] = q4 ^ q5 ^ q6 ^ r4 ^ r6 ^ r7 ^ rotr32(q4 ^ q5 ^ q7 ^ r4 ^ r7);
    return;
}

// encrypt runs the full AES forward cipher on the bitsliced state.
fn encrypt(q: &mut [u64; 8], skey: &[u64], num_rounds: usize) {
    add_round_key(q, &skey[0..8]);
    let mut u = 1usize;
    while u < num_rounds {
        sub_bytes(q);
        shift_rows(q);
        mix_columns(q);
        add_round_key(q, &skey[u << 3..(u << 3) + 8]);
        u += 1;
    }
    sub_bytes(q);
    shift_rows(q);
    add_round_key(q, &skey[num_rounds << 3..(num_rounds << 3) + 8]);
    return;
}

// decrypt runs the full AES inverse cipher on the bitsliced state.
fn decrypt(q: &mut [u64; 8], skey: &[u64], num_rounds: usize) {
    add_round_key(q, &skey[num_rounds << 3..(num_rounds << 3) + 8]);
    let mut u = num_rounds - 1;
    while u > 0 {
        inv_shift_rows(q);
        inv_sub_bytes(q);
        add_round_key(q, &skey[u << 3..(u << 3) + 8]);
        inv_mix_columns(q);
        u -= 1;
    }
    inv_shift_rows(q);
    inv_sub_bytes(q);
    add_round_key(q, &skey[0..8]);
    return;
}

// bmul64 multiplies two elements of GF(2^128) in the bit-interleaved layout.
fn bmul64(x: u64, y: u64) -> u64 {
    let x0 = x & 0x1111_1111_1111_1111;
    let x1 = x & 0x2222_2222_2222_2222;
    let x2 = x & 0x4444_4444_4444_4444;
    let x3 = x & 0x8888_8888_8888_8888;
    let y0 = y & 0x1111_1111_1111_1111;
    let y1 = y & 0x2222_2222_2222_2222;
    let y2 = y & 0x4444_4444_4444_4444;
    let y3 = y & 0x8888_8888_8888_8888;
    let mut z0 =
        x0.wrapping_mul(y0) ^ x1.wrapping_mul(y3) ^ x2.wrapping_mul(y2) ^ x3.wrapping_mul(y1);
    let mut z1 =
        x0.wrapping_mul(y1) ^ x1.wrapping_mul(y0) ^ x2.wrapping_mul(y3) ^ x3.wrapping_mul(y2);
    let mut z2 =
        x0.wrapping_mul(y2) ^ x1.wrapping_mul(y1) ^ x2.wrapping_mul(y0) ^ x3.wrapping_mul(y3);
    let mut z3 =
        x0.wrapping_mul(y3) ^ x1.wrapping_mul(y2) ^ x2.wrapping_mul(y1) ^ x3.wrapping_mul(y0);
    z0 &= 0x1111_1111_1111_1111;
    z1 &= 0x2222_2222_2222_2222;
    z2 &= 0x4444_4444_4444_4444;
    z3 &= 0x8888_8888_8888_8888;
    return z0 | z1 | z2 | z3;
}

// rev64 reverses the bit order of a 64-bit word.
fn rev64(x: u64) -> u64 {
    let mut v = x;
    v = ((v & 0x5555_5555_5555_5555) << 1) | ((v >> 1) & 0x5555_5555_5555_5555);
    v = ((v & 0x3333_3333_3333_3333) << 2) | ((v >> 2) & 0x3333_3333_3333_3333);
    v = ((v & 0x0f0f_0f0f_0f0f_0f0f) << 4) | ((v >> 4) & 0x0f0f_0f0f_0f0f_0f0f);
    v = ((v & 0x00ff_00ff_00ff_00ff) << 8) | ((v >> 8) & 0x00ff_00ff_00ff_00ff);
    v = ((v & 0x0000_ffff_0000_ffff) << 16) | ((v >> 16) & 0x0000_ffff_0000_ffff);
    return (v << 32) | (v >> 32);
}

// ghash calculates the GHASH of `data` with the hash key `key`, XORing into the current digest `dst`. `dst` is both an input and an output to support easy implementation of GCM.
pub(crate) fn ghash(dst: &mut [u8], key: &[u8], data: &[u8]) {
    assert!(
        dst.len() == GHASH_BLOCK_SIZE,
        "aes/ct64: invalid GHASH dst size"
    );
    assert!(
        key.len() == GHASH_BLOCK_SIZE,
        "aes/ct64: invalid GHASH key size"
    );

    let mut buf = data;
    let mut l = buf.len();

    let mut y1 = get_u64be(&dst[0..8]);
    let mut y0 = get_u64be(&dst[8..16]);
    let h1 = get_u64be(&key[0..8]);
    let h0 = get_u64be(&key[8..16]);
    let h0r = rev64(h0);
    let h1r = rev64(h1);
    let h2 = h0 ^ h1;
    let h2r = h0r ^ h1r;

    let mut tmp = [0u8; GHASH_BLOCK_SIZE];
    while l > 0 {
        let src: &[u8];
        if l >= GHASH_BLOCK_SIZE {
            src = &buf[0..GHASH_BLOCK_SIZE];
            buf = &buf[GHASH_BLOCK_SIZE..];
            l -= GHASH_BLOCK_SIZE;
        } else {
            let mut i = 0usize;
            while i < l {
                tmp[i] = buf[i];
                i += 1;
            }
            src = &tmp;
            l = 0;
        }
        y1 ^= get_u64be(&src[0..8]);
        y0 ^= get_u64be(&src[8..16]);

        let y0r = rev64(y0);
        let y1r = rev64(y1);
        let y2 = y0 ^ y1;
        let y2r = y0r ^ y1r;

        let z0 = bmul64(y0, h0);
        let z1 = bmul64(y1, h1);
        let mut z2 = bmul64(y2, h2);
        let z0h = bmul64(y0r, h0r);
        let z1h = bmul64(y1r, h1r);
        let mut z2h = bmul64(y2r, h2r);
        z2 ^= z0 ^ z1;
        z2h ^= z0h ^ z1h;
        let z0h = rev64(z0h) >> 1;
        let z1h = rev64(z1h) >> 1;
        z2h = rev64(z2h) >> 1;

        let mut v0 = z0;
        let mut v1 = z0h ^ z2;
        let mut v2 = z1 ^ z2h;
        let mut v3 = z1h;

        v3 = (v3 << 1) | (v2 >> 63);
        v2 = (v2 << 1) | (v1 >> 63);
        v1 = (v1 << 1) | (v0 >> 63);
        v0 <<= 1;

        let v0_1 = v0 >> 1;
        let v0_2 = v0 >> 2;
        let v0_7 = v0 >> 7;
        v2 ^= v0 ^ v0_1 ^ v0_2 ^ v0_7;
        let v0_63 = v0 << 63;
        let v0_62 = v0 << 62;
        let v0_57 = v0 << 57;
        v1 ^= v0_63 ^ v0_62 ^ v0_57;
        v3 ^= v1 ^ (v1 >> 1) ^ (v1 >> 2) ^ (v1 >> 7);
        let v1_63 = v1 << 63;
        let v1_62 = v1 << 62;
        let v1_57 = v1 << 57;
        v2 ^= v1_63 ^ v1_62 ^ v1_57;

        y0 = v2;
        y1 = v3;
        let _ = z0h;
        let _ = z1h;
    }

    put_u64be(&mut dst[0..8], y1);
    put_u64be(&mut dst[8..16], y0);
    return;
}
