use crate::crypto_util;
use crate::hash;
use crate::Algorithm;

/// mgf1_xor XORs the MGF1 mask generated from seed into data in place.
pub(crate) fn mgf1_xor(data: &mut [u8], hash_algo: Algorithm, seed: &[u8]) {
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    let mut counter = [0u8; 4];
    let blen = data.len();
    let hlen = hash::digest_size(hash_algo);
    let mut u: usize = 0;
    let mut c: u32 = 0;
    while u < blen {
        let mut ctx = hash::empty_context();
        hash::init(&mut ctx, hash_algo);
        hash::update(&mut ctx, seed);
        crypto_util::write_u32_be(&mut counter, c);
        hash::update(&mut ctx, &counter);
        hash::finalize(&mut ctx, &mut tmp[..hlen]);
        let mut v: usize = 0;
        while v < hlen {
            if u + v >= blen {
                break;
            }
            data[u + v] ^= tmp[v];
            v += 1;
        }
        u += hlen;
        c = c.wrapping_add(1);
    }
    return;
}
