//! WinZip AES and traditional ZipCrypto stream ciphers.

use crate::common::Flags;
use crate::crypto::{self, Aes_Ctr, Hmac_Sha1, AES_CTR_IV};
use crate::error::{Error, General_Error};

/// Cipher kind for a member section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cipher_Kind {
    /// Unencrypted.
    None,
    /// Traditional PKWARE ZipCrypto.
    ZipCrypto,
    /// WinZip AES AE-1/AE-2.
    AES,
}

/// Cipher state attached to a member's data section.
pub(crate) struct Cipher {
    pub kind: Cipher_Kind,
    pub keyed: bool,
    pub done: bool,
    pub result: Option<Error>,
    pub keys: [u32; 3],
    ctr: Option<Aes_Ctr>,
    mac: Option<Hmac_Sha1>,
    pub tag: i64,
}

impl Default for Cipher {
    fn default() -> Cipher {
        return Cipher {
            kind: Cipher_Kind::None,
            keyed: false,
            done: false,
            result: None,
            keys: [0; 3],
            ctr: None,
            mac: None,
            tag: 0,
        };
    }
}

fn zipcrypto_crc(crc: u32, byte: u8) -> u32 {
    let seed = !crc;
    let value = crypto::crc32_byte(seed, byte);
    return !value;
}

fn zipcrypto_update(keys: &mut [u32; 3], byte: u8) {
    keys[0] = zipcrypto_crc(keys[0], byte);
    keys[1] = (keys[1].wrapping_add(keys[0] & 0xff))
        .wrapping_mul(134775813)
        .wrapping_add(1);
    keys[2] = zipcrypto_crc(keys[2], (keys[1] >> 24) as u8);
    return;
}

fn zipcrypto_decrypt(keys: &mut [u32; 3], data: &mut [u8]) {
    let mut i: usize = 0;
    while i < data.len() {
        let t = ((keys[2] | 2) & 0xffff) as u32;
        let plain = data[i] ^ (((t.wrapping_mul(t ^ 1)) >> 8) as u8);
        data[i] = plain;
        zipcrypto_update(keys, plain);
        i += 1;
    }
    return;
}

impl Cipher {
    /// Initializes ZipCrypto from password and the 12-byte encryption header.
    pub fn init_zipcrypto(
        &mut self,
        password: &str,
        header: &mut [u8; 12],
        crc32: u32,
        dos_time: u16,
        flags: Flags,
    ) -> Result<(), Error> {
        self.keys = [0x12345678, 0x23456789, 0x34567890];
        let bytes = password.as_bytes();
        let mut i: usize = 0;
        while i < bytes.len() {
            zipcrypto_update(&mut self.keys, bytes[i]);
            i += 1;
        }
        zipcrypto_decrypt(&mut self.keys, header);
        let mut check = (crc32 >> 24) as u8;
        if flags.contains(Flags::Data_Descriptor) {
            check = (dos_time >> 8) as u8;
        }
        if header[11] != check {
            self.keys = [0, 0, 0];
            return Err(Error::General(General_Error::Wrong_Password));
        }
        self.kind = Cipher_Kind::ZipCrypto;
        self.keyed = true;
        return Ok(());
    }

    /// Initializes WinZip AES with the derived key material.
    pub fn init_aes(&mut self, keys: &[u8], key_size: usize) {
        let ctr = Aes_Ctr::new(&keys[..key_size], &AES_CTR_IV);
        let mac = Hmac_Sha1::new(&keys[key_size..2 * key_size]);
        self.ctr = Some(ctr);
        self.mac = Some(mac);
        self.kind = Cipher_Kind::AES;
        self.keyed = true;
        return;
    }

    /// Decrypts one ciphertext chunk in place, updating authentication state.
    pub fn decrypt(&mut self, data: &mut [u8]) {
        match self.kind {
            Cipher_Kind::None => {}
            Cipher_Kind::ZipCrypto => {
                zipcrypto_decrypt(&mut self.keys, data);
            }
            Cipher_Kind::AES => {
                if let Some(mac) = self.mac.as_mut() {
                    mac.update(data);
                }
                if let Some(ctr) = self.ctr.as_mut() {
                    ctr.apply(data);
                }
            }
        }
        return;
    }

    /// Encrypts one plaintext chunk in place, updating authentication state.
    pub fn encrypt(&mut self, data: &mut [u8]) {
        if self.kind == Cipher_Kind::AES {
            if let Some(ctr) = self.ctr.as_mut() {
                ctr.apply(data);
            }
            if let Some(mac) = self.mac.as_mut() {
                mac.update(data);
            }
        }
        return;
    }

    /// Updates the AES MAC over unread ciphertext bytes.
    pub fn mac_update(&mut self, data: &[u8]) {
        if self.kind == Cipher_Kind::AES {
            if let Some(mac) = self.mac.as_mut() {
                mac.update(data);
            }
        }
        return;
    }

    /// Finalizes the AES MAC and compares it against `tag`.
    pub fn finish_aes(&mut self, tag: &[u8; 10]) -> Result<(), Error> {
        if self.kind != Cipher_Kind::AES || self.done {
            if self.kind != Cipher_Kind::AES {
                return Ok(());
            }
            match self.result {
                Some(err) => return Err(err),
                None => return Ok(()),
            }
        }
        self.done = true;
        let sum = match self.mac.as_mut() {
            Some(mac) => mac.finish(),
            None => [0u8; 20],
        };
        if !crypto::compare_constant_time(&sum[..10], tag) {
            self.result = Some(Error::General(General_Error::Authentication_Failed));
            return Err(Error::General(General_Error::Authentication_Failed));
        }
        return Ok(());
    }

    /// Finalizes the AES MAC and writes the full 20-byte digest into `out`.
    pub fn finish_aes_mac(&mut self, out: &mut [u8; 20]) -> Result<(), Error> {
        if self.kind != Cipher_Kind::AES {
            *out = [0u8; 20];
            return Ok(());
        }
        match self.mac.as_mut() {
            Some(mac) => {
                let sum = mac.finish();
                out.copy_from_slice(&sum);
            }
            None => {
                *out = [0u8; 20];
            }
        }
        return Ok(());
    }

    /// Releases key material.
    pub fn destroy(&mut self) {
        self.keys = [0, 0, 0];
        if let Some(ctr) = self.ctr.as_mut() {
            ctr.destroy();
        }
        self.ctr = None;
        self.mac = None;
        return;
    }
}

/// Derives WinZip AES key material into `dst`.
pub fn derive_aes_keys(password: &[u8], salt: &[u8], dst: &mut [u8]) {
    crypto::aes_derive_keys(password, salt, dst);
    return;
}
