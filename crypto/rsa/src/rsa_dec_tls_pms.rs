use crate::rsa::Private_Key;
use crate::rsa_modpow_priv::private_modpow;
use crate::subtle;

/// unsafe_decrypt_tls_pms decrypts a TLS RSA-Encrypted Premaster Secret Message, unconditionally moves the decrypted plaintext to data[..48], and returns 1 if and only if the operation was successful.
/// WARNING: This routine must only be used for server-side TLS 1.2 Client Key Exchange; TLS 1.3 removed this key exchange scheme.
pub fn unsafe_decrypt_tls_pms(priv_key: &Private_Key, data: &mut [u8]) -> u32 {
    let len = data.len();
    if len < 59 || len != priv_key._pub_key._n.v_len {
        return 0;
    }
    let mut x = private_modpow(data, priv_key);

    x &= subtle::eq_byte(data[0], 0x00) as u32;
    x &= subtle::eq_byte(data[1], 0x02) as u32;
    let mut u: usize = 2;
    while u < (len - 49) {
        x &= subtle::neq_byte(data[u], 0) as u32;
        u += 1;
    }
    x &= subtle::eq_byte(data[len - 49], 0x00) as u32;
    data.copy_within(len - 48.., 0);

    return x;
}
