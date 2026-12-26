// PBKDF2 is defined in RFC 2898 / RFC 8018.

use crate::hash;
use crate::hmac;
use crate::Algorithm;

/// derive invokes PBKDF2-HMAC with the specified hash algorithm, password, salt, iteration count, and outputs the derived key to dst.
pub fn derive(hmac_hash: Algorithm, password: &[u8], salt: &[u8], iterations: u32, dst: &mut [u8]) {
    assert!(
        iterations > 0,
        "crypto/pbkdf2: non-zero iterations required"
    );

    let h_len = hash::digest_size(hmac_hash);
    let dk_len = dst.len();

    // 1. If dkLen > (2^32 - 1) * hLen, output "derived key too long" and stop.
    if dk_len == 0 {
        return;
    }
    if dk_len as u64 > (u32::MAX as u64) * (h_len as u64) {
        // This is so beyond anything that is practical or reasonable, so just panic instead of returning an error.
        panic!("crypto/pbkdf2: derived key too long");
    }

    // 2. Let l be the number of hLen-octet blocks in the derived key, rounding up, and let r be the number of octets in the last block.
    let l = dk_len / h_len;
    let r = dk_len % h_len;

    // 3. For each block of the derived key apply the function F defined below to the password P, the salt S, the iteration count c, and the block index to compute the block.
    // 4. Concatenate the blocks and extract the first dkLen octets to produce a derived key DK.
    // 5. Output the derived key DK.

    // Each iteration of F is always `PRF(P, ...)`, so instantiate the PRF, and clone since memcpy is faster than having to re-initialize HMAC repeatedly.
    let mut base = hmac::Context::default();
    hmac::init(&mut base, hmac_hash, password);

    let mut off: usize = 0;
    let mut i: usize = 1;
    while i <= l {
        {
            let dst_blk = &mut dst[off..off + h_len];
            f(&base, salt, iterations, i as u32, dst_blk);
        }
        off += h_len;
        i += 1;
    }

    // Instead of rounding l up, just process the one extra block if and only if r != 0.
    if r > 0 {
        let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
        {
            let blk = &mut tmp[..h_len];
            f(&base, salt, iterations, (l + 1) as u32, blk);
            let mut j = 0;
            while j < r {
                dst[off + j] = blk[j];
                j += 1;
            }
        }
        let mut j = 0;
        while j < h_len {
            tmp[j] = 0;
            j += 1;
        }
    }

    hmac::reset(&mut base);
    return;
}

fn put_u32_be(dst: &mut [u8], v: u32) {
    dst[0] = (v >> 24) as u8;
    dst[1] = (v >> 16) as u8;
    dst[2] = (v >> 8) as u8;
    dst[3] = v as u8;
    return;
}

fn f(base: &hmac::Context, salt: &[u8], c: u32, i: u32, dst_blk: &mut [u8]) {
    let h_len = dst_blk.len();

    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    {
        let u = &mut tmp[..h_len];

        // F(P, S, c, i) = U_1 xor U_2 xor ... xor U_c
        // where
        // U_1 = PRF(P, S || INT(i)), U_2 = PRF(P, U_1), ... U_c = PRF(P, U_{c-1}).
        // Here, INT(i) is a four-octet encoding of the integer i, most significant octet first.

        let mut prf = hmac::Context::default();

        // U_1: PRF(P, S || INT(i))
        hmac::clone(&mut prf, base);
        hmac::update(&mut prf, salt);
        let mut ibe = [0u8; 4];
        put_u32_be(&mut ibe, i);
        hmac::update(&mut prf, &ibe);
        hmac::r#final(&mut prf, u);
        let mut j = 0;
        while j < h_len {
            dst_blk[j] = u[j];
            j += 1;
        }

        // U_2 ... U_c: U_n = PRF(P, U_(n-1))
        let mut n: u32 = 1;
        while n < c {
            hmac::clone(&mut prf, base);
            hmac::update(&mut prf, u);
            hmac::r#final(&mut prf, u);
            j = 0;
            while j < h_len {
                dst_blk[j] ^= u[j];
                j += 1;
            }
            n += 1;
        }
    }
    let mut j = 0;
    while j < hash::MAX_DIGEST_SIZE {
        tmp[j] = 0;
        j += 1;
    }
    return;
}
