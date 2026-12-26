use crate::chacha20_impl;

// quarter_round is the ChaCha quarter round on four state words.
fn quarter_round(a: u32, b: u32, c: u32, d: u32) -> (u32, u32, u32, u32) {
    let mut a = a;
    let mut b = b;
    let mut c = c;
    let mut d = d;

    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(16);

    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(12);

    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(8);

    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(7);

    return (a, b, c, d);
}

// stream_blocks generates `nr_blocks` blocks of keystream into `dst`, XORing `src` when present.
pub(crate) fn stream_blocks(
    ctx: &mut chacha20_impl::Context,
    dst: &mut [u8],
    src: Option<&[u8]>,
    nr_blocks: usize,
) {
    // Enforce the maximum consumed keystream per IV.
    chacha20_impl::check_counter_limit(ctx, nr_blocks);

    let x = &mut ctx._s;

    // Filippo Valsorda made an observation that only one of the column rounds depends on the counter (s12), so it is worth precomputing and reusing across multiple blocks.
    let p1r = quarter_round(chacha20_impl::SIGMA_1, x[5], x[9], x[13]);
    let p1 = p1r.0;
    let p5 = p1r.1;
    let p9 = p1r.2;
    let p13 = p1r.3;
    let p2r = quarter_round(chacha20_impl::SIGMA_2, x[6], x[10], x[14]);
    let p2 = p2r.0;
    let p6 = p2r.1;
    let p10 = p2r.2;
    let p14 = p2r.3;
    let p3r = quarter_round(chacha20_impl::SIGMA_3, x[7], x[11], x[15]);
    let p3 = p3r.0;
    let p7 = p3r.1;
    let p11 = p3r.2;
    let p15 = p3r.3;

    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut n = 0usize;
    while n < nr_blocks {
        // First column round that depends on the counter.
        let p0r = quarter_round(chacha20_impl::SIGMA_0, x[4], x[8], x[12]);
        let p0 = p0r.0;
        let p4 = p0r.1;
        let p8 = p0r.2;
        let p12 = p0r.3;

        // First diagonal round.
        let x0r = quarter_round(p0, p5, p10, p15);
        let mut x0 = x0r.0;
        let mut x5 = x0r.1;
        let mut x10 = x0r.2;
        let mut x15 = x0r.3;
        let x1r = quarter_round(p1, p6, p11, p12);
        let mut x1 = x1r.0;
        let mut x6 = x1r.1;
        let mut x11 = x1r.2;
        let mut x12 = x1r.3;
        let x2r = quarter_round(p2, p7, p8, p13);
        let mut x2 = x2r.0;
        let mut x7 = x2r.1;
        let mut x8 = x2r.2;
        let mut x13 = x2r.3;
        let x3r = quarter_round(p3, p4, p9, p14);
        let mut x3 = x3r.0;
        let mut x4 = x3r.1;
        let mut x9 = x3r.2;
        let mut x14 = x3r.3;

        let mut i = chacha20_impl::ROUNDS - 2;
        while i > 0 {
            let a = quarter_round(x0, x4, x8, x12);
            x0 = a.0;
            x4 = a.1;
            x8 = a.2;
            x12 = a.3;
            let a = quarter_round(x1, x5, x9, x13);
            x1 = a.0;
            x5 = a.1;
            x9 = a.2;
            x13 = a.3;
            let a = quarter_round(x2, x6, x10, x14);
            x2 = a.0;
            x6 = a.1;
            x10 = a.2;
            x14 = a.3;
            let a = quarter_round(x3, x7, x11, x15);
            x3 = a.0;
            x7 = a.1;
            x11 = a.2;
            x15 = a.3;

            let a = quarter_round(x0, x5, x10, x15);
            x0 = a.0;
            x5 = a.1;
            x10 = a.2;
            x15 = a.3;
            let a = quarter_round(x1, x6, x11, x12);
            x1 = a.0;
            x6 = a.1;
            x11 = a.2;
            x12 = a.3;
            let a = quarter_round(x2, x7, x8, x13);
            x2 = a.0;
            x7 = a.1;
            x8 = a.2;
            x13 = a.3;
            let a = quarter_round(x3, x4, x9, x14);
            x3 = a.0;
            x4 = a.1;
            x9 = a.2;
            x14 = a.3;
            i -= 2;
        }

        x0 = x0.wrapping_add(chacha20_impl::SIGMA_0);
        x1 = x1.wrapping_add(chacha20_impl::SIGMA_1);
        x2 = x2.wrapping_add(chacha20_impl::SIGMA_2);
        x3 = x3.wrapping_add(chacha20_impl::SIGMA_3);
        x4 = x4.wrapping_add(x[4]);
        x5 = x5.wrapping_add(x[5]);
        x6 = x6.wrapping_add(x[6]);
        x7 = x7.wrapping_add(x[7]);
        x8 = x8.wrapping_add(x[8]);
        x9 = x9.wrapping_add(x[9]);
        x10 = x10.wrapping_add(x[10]);
        x11 = x11.wrapping_add(x[11]);
        x12 = x12.wrapping_add(x[12]);
        x13 = x13.wrapping_add(x[13]);
        x14 = x14.wrapping_add(x[14]);
        x15 = x15.wrapping_add(x[15]);

        let words = [
            x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15,
        ];
        match src {
            Some(s) => {
                let mut i = 0usize;
                while i < chacha20_impl::BLOCK_SIZE {
                    let w = i / 4;
                    let b = i % 4;
                    let ks = ((words[w] >> (b * 8)) & 0xff) as u8;
                    dst[dst_off + i] = ks ^ s[src_off + i];
                    i += 1;
                }
            }
            None => {
                let mut i = 0usize;
                while i < chacha20_impl::BLOCK_SIZE {
                    let w = i / 4;
                    let b = i % 4;
                    let ks = ((words[w] >> (b * 8)) & 0xff) as u8;
                    dst[dst_off + i] = ks;
                    i += 1;
                }
            }
        }
        dst_off += chacha20_impl::BLOCK_SIZE;
        if src.is_some() {
            src_off += chacha20_impl::BLOCK_SIZE;
        }

        // Increment the counter. Overflow checking is done upon entry into the routine, so a 64-bit increment safely covers both cases.
        let new_ctr = (((x[13] as u64) << 32) | (x[12] as u64)).wrapping_add(1);
        x[12] = new_ctr as u32;
        x[13] = (new_ctr >> 32) as u32;
        n += 1;
    }
    return;
}

// hchacha20 derives the 32-byte XChaCha20 subkey from key and 16-byte IV prefix.
pub(crate) fn hchacha20(dst: &mut [u8], key: &[u8], iv: &[u8]) {
    let mut x0 = chacha20_impl::SIGMA_0;
    let mut x1 = chacha20_impl::SIGMA_1;
    let mut x2 = chacha20_impl::SIGMA_2;
    let mut x3 = chacha20_impl::SIGMA_3;
    let mut x4 = chacha20_impl::get_u32le(&key[0..4]);
    let mut x5 = chacha20_impl::get_u32le(&key[4..8]);
    let mut x6 = chacha20_impl::get_u32le(&key[8..12]);
    let mut x7 = chacha20_impl::get_u32le(&key[12..16]);
    let mut x8 = chacha20_impl::get_u32le(&key[16..20]);
    let mut x9 = chacha20_impl::get_u32le(&key[20..24]);
    let mut x10 = chacha20_impl::get_u32le(&key[24..28]);
    let mut x11 = chacha20_impl::get_u32le(&key[28..32]);
    let mut x12 = chacha20_impl::get_u32le(&iv[0..4]);
    let mut x13 = chacha20_impl::get_u32le(&iv[4..8]);
    let mut x14 = chacha20_impl::get_u32le(&iv[8..12]);
    let mut x15 = chacha20_impl::get_u32le(&iv[12..16]);

    let mut i = chacha20_impl::ROUNDS;
    while i > 0 {
        let a = quarter_round(x0, x4, x8, x12);
        x0 = a.0;
        x4 = a.1;
        x8 = a.2;
        x12 = a.3;
        let a = quarter_round(x1, x5, x9, x13);
        x1 = a.0;
        x5 = a.1;
        x9 = a.2;
        x13 = a.3;
        let a = quarter_round(x2, x6, x10, x14);
        x2 = a.0;
        x6 = a.1;
        x10 = a.2;
        x14 = a.3;
        let a = quarter_round(x3, x7, x11, x15);
        x3 = a.0;
        x7 = a.1;
        x11 = a.2;
        x15 = a.3;

        let a = quarter_round(x0, x5, x10, x15);
        x0 = a.0;
        x5 = a.1;
        x10 = a.2;
        x15 = a.3;
        let a = quarter_round(x1, x6, x11, x12);
        x1 = a.0;
        x6 = a.1;
        x11 = a.2;
        x12 = a.3;
        let a = quarter_round(x2, x7, x8, x13);
        x2 = a.0;
        x7 = a.1;
        x8 = a.2;
        x13 = a.3;
        let a = quarter_round(x3, x4, x9, x14);
        x3 = a.0;
        x4 = a.1;
        x9 = a.2;
        x14 = a.3;
        i -= 2;
    }

    chacha20_impl::put_u32le(&mut dst[0..4], x0);
    chacha20_impl::put_u32le(&mut dst[4..8], x1);
    chacha20_impl::put_u32le(&mut dst[8..12], x2);
    chacha20_impl::put_u32le(&mut dst[12..16], x3);
    chacha20_impl::put_u32le(&mut dst[16..20], x12);
    chacha20_impl::put_u32le(&mut dst[20..24], x13);
    chacha20_impl::put_u32le(&mut dst[24..28], x14);
    chacha20_impl::put_u32le(&mut dst[28..32], x15);
    return;
}
