//! Private inlined copy of the LZMA/LZMA2/LZIP crate modules used by xz.
//! The complete LZMA module set is retained for fidelity; xz uses the LZMA2 encode/decode subset, so unused helpers are allowed here.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code)]

pub mod common;
pub mod compress;
pub mod decompress;
pub mod encoder;
pub mod errors;
pub mod io;
pub mod lzip;
pub mod stream;
