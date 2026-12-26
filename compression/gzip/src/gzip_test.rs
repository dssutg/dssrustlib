use crate::compress::{init_context_from_slice, Options, ZLIB_Error};
use crate::gzip::{decompress_gzip_from_bytes, decompress_gzip_from_context};
use crate::{
    load, load_from_bytes, load_from_context, load_from_file, E_General, Error, Header_Flag,
    Header_Flags, Load_Input, OS_Name, E_GZIP, GZIP_MAX_PAYLOAD_SIZE, OS,
};
use std::vec::Vec;

const GZIP_PAYLOAD: [u8; 63] = [
    0x1f, 0x8b, 0x08, 0x1c, 0xcb, 0x3b, 0x3a, 0x5a, 0x02, 0x03, 0x07, 0x00, 0x61, 0x62, 0x03, 0x00,
    0x63, 0x64, 0x65, 0x66, 0x69, 0x6c, 0x65, 0x6e, 0x61, 0x6d, 0x65, 0x00, 0x54, 0x68, 0x69, 0x73,
    0x20, 0x69, 0x73, 0x20, 0x61, 0x20, 0x63, 0x6f, 0x6d, 0x6d, 0x65, 0x6e, 0x74, 0x00, 0x2b, 0x48,
    0xac, 0xcc, 0xc9, 0x4f, 0x4c, 0x01, 0x00, 0x15, 0x6a, 0x2c, 0x42, 0x07, 0x00, 0x00, 0x00,
];

const GZIP_FHCRC: [u8; 64] = [
    0x1f, 0x8b, 0x08, 0x1e, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x07, 0x00, 0x4f, 0x64, 0x03, 0x00,
    0x78, 0x79, 0x7a, 0x6e, 0x61, 0x6d, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x00, 0x48, 0x65, 0x6c, 0x6c,
    0x6f, 0x70, 0x65, 0x21, 0x00, 0x1f, 0x1c, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x2f, 0x48, 0xd5, 0x51,
    0x70, 0xf3, 0x70, 0x0e, 0x72, 0x56, 0x04, 0x00, 0x11, 0x81, 0x1d, 0xe1, 0x0f, 0x00, 0x00, 0x00,
];

#[test]
fn gzip_load_from_bytes_vector() {
    let mut out = Vec::new();
    let result = load_from_bytes(&GZIP_PAYLOAD, &mut out, -1);
    assert!(result.is_ok(), "gzip failed: {:?}", result);
    assert_eq!(out, b"payload");
    let mut out2 = Vec::new();
    let result2 = load(Load_Input::Bytes(&GZIP_PAYLOAD), &mut out2, -1);
    assert!(result2.is_ok());
    assert_eq!(out2, b"payload");
    assert_eq!(GZIP_MAX_PAYLOAD_SIZE, 4294967295);
    return;
}

#[test]
fn gzip_load_from_bytes_fhcrc() {
    let mut out = Vec::new();
    let err = load_from_bytes(&GZIP_FHCRC, &mut out, -1);
    assert!(err.is_ok());
    assert_eq!(out, b"Hellope, FHCRC!");
    assert_eq!(OS_Name(OS::FAT), "FAT");
    assert_eq!(OS_Name(OS::Unix), "Unix");
    assert_eq!(OS_Name(OS::Unknown), "Unknown");
    assert_eq!(OS_Name(OS::_Unknown), "");
    let flags = Header_Flags(0x02);
    assert!(flags.has(Header_Flag::header_crc));
    let mut bad = GZIP_FHCRC;
    bad[4] ^= 0x55;
    let mut out2 = Vec::new();
    assert_eq!(
        load_from_bytes(&bad, &mut out2, -1),
        Err(Error::GZIP(E_GZIP::Header_CRC_Invalid))
    );
    return;
}

#[test]
fn gzip_load_from_context_and_file() {
    let mut ctx = init_context_from_slice(&GZIP_PAYLOAD);
    let result = load_from_context(&mut ctx, -1);
    assert!(result.is_ok(), "{:?}", result);
    assert_eq!(ctx.output_bytes(), &b"payload"[..]);
    crate::destroy_context(&mut ctx);

    let mut ctx2 = init_context_from_slice(&GZIP_PAYLOAD);
    let result2 = load(Load_Input::Context(&mut ctx2), &mut Vec::new(), 8);
    assert_eq!(result2, Err(Error::General(E_General::Size_Mismatch)));
    crate::destroy_context(&mut ctx2);

    let path = std::env::temp_dir().join(format!("dssrustlib-gzip-{}.gz", std::process::id()));
    let path_str = match path.to_str() {
        Some(s) => s,
        None => panic!("invalid temp path"),
    };
    std::fs::write(path_str, &GZIP_PAYLOAD).unwrap();
    let mut out = Vec::new();
    let result3 = load_from_file(path_str, &mut out, -1);
    let _ = std::fs::remove_file(path_str);
    assert!(result3.is_ok(), "{:?}", result3);
    assert_eq!(out, b"payload");
    let mut missing = Vec::new();
    let missing_path = std::env::temp_dir().join(format!(
        "dssrustlib-definitely-missing-gzip-{}.gz",
        std::process::id()
    ));
    let missing_path = match missing_path.to_str() {
        Some(s) => s,
        None => panic!("invalid missing temp path"),
    };
    let result4 = load_from_file(missing_path, &mut missing, -1);
    assert_eq!(result4, Err(Error::General(E_General::File_Not_Found)));
    return;
}

#[test]
fn gzip_errors_and_truncation() {
    let mut bad_crc = GZIP_PAYLOAD;
    let n = bad_crc.len();
    bad_crc[n - 8] ^= 0x55;
    let mut out = Vec::new();
    assert_eq!(
        load_from_bytes(&bad_crc, &mut out, -1),
        Err(Error::GZIP(E_GZIP::Payload_CRC_Invalid))
    );
    let mut bad_len = GZIP_PAYLOAD;
    bad_len[n - 4] ^= 1;
    let mut out2 = Vec::new();
    assert_eq!(
        load_from_bytes(&bad_len, &mut out2, -1),
        Err(Error::GZIP(E_GZIP::Payload_Length_Invalid))
    );
    let mut bad_magic = GZIP_PAYLOAD;
    bad_magic[0] ^= 1;
    let mut out3 = Vec::new();
    assert_eq!(
        load_from_bytes(&bad_magic, &mut out3, -1),
        Err(Error::GZIP(E_GZIP::Invalid_GZIP_Signature))
    );
    let mut cut = Vec::new();
    assert!(
        decompress_gzip_from_bytes(&mut cut, &GZIP_PAYLOAD[..1], -1, Options::default()).is_err()
    );
    let mut ctx = init_context_from_slice(&GZIP_PAYLOAD[..5]);
    let err = decompress_gzip_from_context(&mut ctx, -1, Options::default());
    assert_eq!(err, Err(Error::General(E_General::File_Too_Short)));
    crate::destroy_context(&mut ctx);
    let mut expected_bad = Vec::new();
    assert_eq!(
        load_from_bytes(&GZIP_PAYLOAD, &mut expected_bad, 3),
        Err(Error::General(E_General::Size_Mismatch))
    );
    let _ = ZLIB_Error::None;
    return;
}
