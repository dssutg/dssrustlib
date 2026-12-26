use crate::compress::{General_Error, Options, ZLIB_Error};
use crate::{
    destroy_context, inflate, inflate_from_byte_array, inflate_from_byte_array_raw,
    inflate_from_context, inflate_raw, init_context_from_slice, Deflate_Error, Error,
};
use std::vec::Vec;

const ZLIB_DEMO: [u8; 245] = [
    120, 156, 101, 144, 77, 110, 131, 48, 16, 133, 215, 204, 41, 158, 44, 69, 73, 32, 148, 182, 75,
    35, 14, 208, 125, 47, 96, 185, 195, 143, 130, 13, 50, 38, 81, 84, 101, 213, 75, 116, 215, 43,
    246, 8, 53, 82, 126, 8, 181, 188, 152, 153, 111, 222, 147, 159, 123, 165, 247, 170, 98, 24,
    213, 88, 162, 198, 244, 157, 243, 16, 186, 115, 44, 75, 227, 5, 77, 115, 72, 137, 222, 117,
    122, 179, 197, 39, 69, 161, 170, 156, 50, 144, 5, 68, 130, 4, 49, 126, 127, 190, 191, 144, 34,
    19, 57, 69, 74, 235, 209, 140, 173, 242, 157, 155, 54, 158, 115, 162, 168, 12, 181, 239, 246,
    108, 17, 188, 174, 242, 224, 20, 13, 199, 198, 235, 250, 194, 166, 129, 86, 3, 99, 157, 172,
    37, 230, 62, 73, 129, 151, 252, 70, 211, 5, 77, 31, 104, 188, 160, 113, 129, 215, 59, 205, 22,
    52, 123, 160, 83, 142, 255, 242, 89, 123, 93, 149, 200, 50, 188, 85, 54, 252, 18, 248, 192,
    238, 228, 235, 198, 86, 224, 118, 224, 176, 113, 166, 112, 67, 106, 227, 159, 122, 215, 88, 95,
    110, 196, 123, 205, 183, 224, 98, 53, 8, 104, 213, 234, 201, 147, 7, 248, 192, 14, 170, 29, 25,
    171, 15, 18, 59, 138, 112, 63, 23, 205, 110, 254, 136, 109, 78, 231, 63, 234, 138, 133, 204,
];
const ZLIB_DOC: [u8; 244] = [
    120, 218, 101, 144, 65, 110, 131, 48, 16, 69, 215, 246, 41, 190, 44, 69, 73, 32, 148, 182, 75,
    75, 28, 32, 251, 46, 217, 88, 238, 0, 86, 192, 32, 219, 36, 170, 170, 172, 122, 137, 238, 122,
    197, 30, 161, 70, 162, 20, 81, 203, 139, 25, 191, 255, 191, 60, 51, 40, 125, 81, 53, 33, 144,
    15, 156, 155, 110, 232, 93, 128, 208, 189, 35, 89, 117, 65, 112, 222, 41, 99, 33, 37, 6, 215,
    235, 195, 17, 239, 156, 197, 170, 118, 170, 131, 44, 32, 82, 164, 72, 240, 253, 245, 249, 129,
    12, 185, 224, 76, 105, 61, 118, 99, 171, 66, 239, 38, 193, 35, 103, 85, 172, 66, 127, 33, 139,
    24, 244, 235, 141, 49, 204, 223, 76, 208, 205, 204, 166, 7, 173, 60, 97, 159, 238, 37, 214, 41,
    105, 129, 167, 5, 102, 27, 152, 173, 97, 178, 129, 73, 129, 231, 5, 230, 27, 152, 175, 225, 52,
    192, 127, 243, 170, 157, 149, 18, 121, 142, 115, 109, 227, 122, 64, 87, 114, 111, 161, 49, 182,
    6, 181, 158, 162, 226, 206, 167, 27, 215, 246, 48, 56, 99, 67, 117, 16, 47, 13, 45, 35, 151,
    98, 231, 75, 1, 173, 90, 61, 101, 146, 71, 136, 244, 170, 218, 145, 176, 123, 45, 173, 56, 113,
    134, 191, 51, 219, 78, 235, 95, 28, 249, 253, 7, 159, 150, 133, 125,
];

#[test]
fn zlib_vectors_and_raw() {
    let mut out = Vec::new();
    let err = inflate(&ZLIB_DEMO, &mut out, false, -1);
    assert!(err.is_ok(), "zlib failed: {:?}", err);
    assert_eq!(out.len(), 438);
    assert_eq!(&out[68..71], &[240, 159, 152]);
    let raw = &ZLIB_DEMO[2..ZLIB_DEMO.len() - 4];
    let mut raw_out = Vec::new();
    let err = inflate_from_byte_array_raw(raw, &mut raw_out, 438);
    assert!(err.is_ok(), "raw failed: {:?}", err);
    assert_eq!(raw_out, out);
    let mut ctx = init_context_from_slice(&ZLIB_DEMO);
    let err = inflate_from_context(&mut ctx, false, 438);
    assert!(err.is_ok(), "context failed: {:?}", err);
    assert_eq!(ctx.output_bytes().len(), 438);
    destroy_context(&mut ctx);
    let mut ctx_raw = init_context_from_slice(raw);
    let err = inflate_raw(&mut ctx_raw, 438);
    assert!(err.is_ok(), "raw context failed: {:?}", err);
    assert_eq!(ctx_raw.output_bytes(), &raw_out[..]);
    destroy_context(&mut ctx_raw);
    let mut doc_out = Vec::new();
    let err = inflate_from_byte_array(&ZLIB_DOC, &mut doc_out, false, 432);
    assert!(err.is_ok(), "doc vector failed: {:?}", err);
    assert_eq!(doc_out.len(), 432);
    return;
}

#[test]
fn zlib_errors() {
    let mut out = Vec::new();
    assert_eq!(
        inflate(&[], &mut out, false, -1),
        Err(Error::General(General_Error::Stream_Too_Short))
    );
    let bad_method = [0x79u8, 0x01];
    assert_eq!(
        inflate(&bad_method, &mut out, false, -1),
        Err(Error::General(General_Error::Unknown_Compression_Method))
    );
    let bad_window = [0x88u8, 0x01];
    assert_eq!(
        inflate(&bad_window, &mut out, false, -1),
        Err(Error::ZLIB(ZLIB_Error::Unsupported_Window_Size))
    );
    let fdict = [0x78u8, 0x20];
    assert_eq!(
        inflate(&fdict, &mut out, false, -1),
        Err(Error::ZLIB(ZLIB_Error::FDICT_Unsupported))
    );
    let malformed = [0x78u8, 0x00];
    assert_eq!(
        inflate(&malformed, &mut out, false, -1),
        Err(Error::ZLIB(ZLIB_Error::Code_Buffer_Malformed))
    );
    let mut bad_checksum = ZLIB_DEMO;
    let n = bad_checksum.len();
    bad_checksum[n - 1] ^= 1;
    assert_eq!(
        inflate(&bad_checksum, &mut out, false, -1),
        Err(Error::General(General_Error::Checksum_Failed))
    );
    assert_eq!(
        inflate(&ZLIB_DEMO, &mut out, false, 100),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    let _ = Deflate_Error::None;
    let opts = Options::default();
    let _ = opts.max_output_size;
    return;
}
