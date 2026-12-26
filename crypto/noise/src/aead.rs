//! Public AEAD algorithm selector used by the Noise protocol.
//! Noise only selects AES-GCM-256 or ChaCha20-Poly1305. The private implementations live in the inlined `aes` and `chacha20poly1305` modules.

/// Algorithm is the AEAD algorithm identifier associated with a Noise protocol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Algorithm {
    /// Uninitialized/invalid algorithm.
    #[default]
    Invalid,
    /// AES-128-GCM.
    AES_GCM_128,
    /// AES-192-GCM.
    AES_GCM_192,
    /// AES-256-GCM.
    AES_GCM_256,
    /// AEAD_CHACHA20_POLY1305.
    CHACHA20POLY1305,
    /// AEAD_XCHACHA20_POLY1305.
    XCHACHA20POLY1305,
    /// AEGIS-128L with a 128-bit tag.
    AEGIS_128L,
    /// AEGIS-128L with a 256-bit tag.
    AEGIS_128L_256,
    /// AEGIS-256 with a 128-bit tag.
    AEGIS_256,
    /// AEGIS-256 with a 256-bit tag.
    AEGIS_256_256,
    /// Deoxys-II-256.
    DEOXYS_II_256,
}
