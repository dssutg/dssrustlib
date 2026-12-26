// HKDF is defined in RFC 5869.

use crate::hash;
use crate::hash::Algorithm;
use crate::hmac;

/// extract_and_expand derives output keying material (OKM) via the HKDF-Extract and HKDF-Expand algorithms, with the specified hash function, salt, input keying material (IKM), and optional info. The dst buffer must be less-than-or-equal to 255 HMAC tags.
pub fn extract_and_expand(
    algorithm: Algorithm,
    salt: &[u8],
    ikm: &[u8],
    info: &[u8],
    dst: &mut [u8],
) {
    let h_len = hash::digest_size(algorithm);
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    {
        let prk = &mut tmp[..h_len];
        extract(algorithm, salt, ikm, prk);
        expand(algorithm, prk, info, dst);
    }
    let mut i = 0;
    while i < h_len {
        tmp[i] = 0;
        i += 1;
    }
    return;
}

/// extract derives a pseudorandom key (PRK) via the HKDF-Extract algorithm, with the specified hash function, salt, and input keying material (IKM). It requires that the dst buffer be the HMAC tag size for the specified hash function.
pub fn extract(algorithm: Algorithm, salt: &[u8], ikm: &[u8], dst: &mut [u8]) {
    // PRK = HMAC-Hash(salt, IKM)
    hmac::sum(algorithm, dst, ikm, salt);
    return;
}

/// expand derives output keying material (OKM) via the HKDF-Expand algorithm, with the specified hash function, pseudorandom key (PRK), and optional info. The dst buffer must be less-than-or-equal to 255 HMAC tags.
pub fn expand(algorithm: Algorithm, prk: &[u8], info: &[u8], dst: &mut [u8]) {
    let h_len = hash::digest_size(algorithm);

    // (<= 255*HashLen)
    let dk_len = dst.len();
    if dk_len == 0 {
        return;
    }
    if dk_len > h_len * 255 {
        panic!("crypto/hkdf: derived key too long");
    }

    // The output OKM is calculated as follows:
    // N = ceil(L/HashLen) T = T(1) | T(2) | T(3) | ... | T(N) OKM = first L octets of T
    // where: T(0) = empty string (zero length) T(1) = HMAC-Hash(PRK, T(0) | info | 0x01) T(2) = HMAC-Hash(PRK, T(1) | info | 0x02) T(3) = HMAC-Hash(PRK, T(2) | info | 0x03) ...
    let n = dk_len / h_len;
    let r = dk_len % h_len;

    let mut base = hmac::Context::default();
    hmac::init(&mut base, algorithm, prk);

    let mut prev = [0u8; hash::MAX_DIGEST_SIZE];
    let mut prev_len: usize = 0;
    let mut off: usize = 0;
    let mut i: usize = 1;
    while i <= n {
        {
            let dst_blk = &mut dst[off..off + h_len];
            f(&base, &prev[..prev_len], info, i as u8, dst_blk);
            let mut j = 0;
            while j < h_len {
                prev[j] = dst_blk[j];
                j += 1;
            }
        }
        prev_len = h_len;
        off += h_len;
        i += 1;
    }

    if r > 0 {
        let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
        {
            let blk = &mut tmp[..h_len];
            f(&base, &prev[..prev_len], info, (n + 1) as u8, blk);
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

    let mut j = 0;
    while j < prev.len() {
        prev[j] = 0;
        j += 1;
    }
    hmac::reset(&mut base);
    return;
}

fn f(base: &hmac::Context, prev: &[u8], info: &[u8], i: u8, dst_blk: &mut [u8]) {
    let mut prf = hmac::Context::default();
    hmac::clone(&mut prf, base);
    hmac::update(&mut prf, prev);
    hmac::update(&mut prf, info);
    let counter = [i];
    hmac::update(&mut prf, &counter);
    hmac::r#final(&mut prf, dst_blk);
    return;
}
