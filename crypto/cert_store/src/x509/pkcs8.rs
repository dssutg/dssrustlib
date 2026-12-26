//!

use crate::x509::asn1;
use crate::x509::x509_types::*;

const DER_INT_ZERO: &[u8] = &[0x00];
const DER_INT_ONE: &[u8] = &[0x01];

/// Private_Key holds raw key material to serialize as a PKCS#8 PrivateKeyInfo.
#[derive(Clone, Debug, Default)]
pub struct Private_Key {
    /// algorithm selects the key type.
    pub algorithm: Public_Key_Algorithm,
    /// private is the ECDSA scalar or Ed25519 seed.
    pub private: Vec<u8>,
    /// public is the optional uncompressed ECDSA public point.
    pub public: Vec<u8>,
    /// rsa_n is the RSA modulus magnitude.
    pub rsa_n: Vec<u8>,
    /// rsa_e is the RSA public exponent magnitude.
    pub rsa_e: Vec<u8>,
    /// rsa_d is the RSA private exponent magnitude.
    pub rsa_d: Vec<u8>,
    /// rsa_p is the first prime factor magnitude.
    pub rsa_p: Vec<u8>,
    /// rsa_q is the second prime factor magnitude.
    pub rsa_q: Vec<u8>,
    /// rsa_dp is d mod (p-1) magnitude.
    pub rsa_dp: Vec<u8>,
    /// rsa_dq is d mod (q-1) magnitude.
    pub rsa_dq: Vec<u8>,
    /// rsa_iq is q^-1 mod p magnitude.
    pub rsa_iq: Vec<u8>,
}

fn zero_vec(v: &mut Vec<u8>) {
    let mut i = 0usize;
    while i < v.len() {
        v[i] = 0;
        i += 1;
    }
    return;
}

/// private_key_clear wipes the secret material `key` references and resets it.
pub fn private_key_clear(key: &mut Private_Key) {
    zero_vec(&mut key.private);
    zero_vec(&mut key.rsa_d);
    zero_vec(&mut key.rsa_p);
    zero_vec(&mut key.rsa_q);
    zero_vec(&mut key.rsa_dp);
    zero_vec(&mut key.rsa_dq);
    zero_vec(&mut key.rsa_iq);
    *key = Private_Key::default();
    return;
}

/// marshal_pkcs8 serializes `key` as a DER PKCS#8 PrivateKeyInfo.
pub fn marshal_pkcs8(key: &Private_Key) -> Result<Vec<u8>, Error> {
    let root;
    match key.algorithm {
        Public_Key_Algorithm::ECDSA_P256
        | Public_Key_Algorithm::ECDSA_P384
        | Public_Key_Algorithm::ECDSA_P521 => {
            let curve_oid: &[u8];
            match key.algorithm {
                Public_Key_Algorithm::ECDSA_P256 => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::ECDSA_P384 => curve_oid = OID_CURVE_P384,
                Public_Key_Algorithm::ECDSA_P521 => curve_oid = OID_CURVE_P521,
                Public_Key_Algorithm::Unknown => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::RSA => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::Ed25519 => curve_oid = OID_CURVE_P256,
            }
            let mut ec_fields: Vec<asn1::Value> = Vec::with_capacity(3);
            ec_fields.push(asn1::integer_raw(DER_INT_ONE));
            ec_fields.push(asn1::octet_string(&key.private));
            if !key.public.is_empty() {
                ec_fields.push(asn1::context_explicit(
                    1,
                    &[asn1::bit_string_octets(&key.public)],
                ));
            }
            let ec_seq = asn1::sequence(&ec_fields);
            let alg = asn1::sequence(&[
                asn1::object_identifier(OID_KEY_EC),
                asn1::object_identifier(curve_oid),
            ]);
            root = asn1::sequence(&[
                asn1::integer_raw(DER_INT_ZERO),
                alg,
                asn1::octet_string_wrap(&[ec_seq]),
            ]);
        }
        Public_Key_Algorithm::Ed25519 => {
            let inner = asn1::octet_string(&key.private);
            let alg = asn1::sequence(&[asn1::object_identifier(OID_ED25519)]);
            root = asn1::sequence(&[
                asn1::integer_raw(DER_INT_ZERO),
                alg,
                asn1::octet_string_wrap(&[inner]),
            ]);
        }
        Public_Key_Algorithm::RSA => {
            let rsa_seq = asn1::sequence(&[
                asn1::integer_raw(DER_INT_ZERO),
                asn1::integer_unsigned(&key.rsa_n),
                asn1::integer_unsigned(&key.rsa_e),
                asn1::integer_unsigned(&key.rsa_d),
                asn1::integer_unsigned(&key.rsa_p),
                asn1::integer_unsigned(&key.rsa_q),
                asn1::integer_unsigned(&key.rsa_dp),
                asn1::integer_unsigned(&key.rsa_dq),
                asn1::integer_unsigned(&key.rsa_iq),
            ]);
            let alg = asn1::sequence(&[asn1::object_identifier(OID_KEY_RSA), asn1::null()]);
            root = asn1::sequence(&[
                asn1::integer_raw(DER_INT_ZERO),
                alg,
                asn1::octet_string_wrap(&[rsa_seq]),
            ]);
        }
        Public_Key_Algorithm::Unknown => return Err(Error::Unsupported_Algorithm),
    }
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}
