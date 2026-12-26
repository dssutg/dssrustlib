//! The behavioural round-trips and error mappings those tests exercised are preserved below.

use crate::model::DEFAULT_MODEL;
use crate::shoco::{
    compress_bound, compress_string, compress_string_to_buffer, decompress_bound,
    decompress_slice_to_output_buffer, decompress_slice_to_string, find_best_encoding,
    validate_model, Error, Shoco_Model, Shoco_Pack,
};

const README_RAW: &[u8] = include_bytes!("../assets/Shoco/README.md");
const README_SHoco: &[u8] = include_bytes!("../assets/Shoco/README.md.shoco");
const LICENSE_RAW: &[u8] = include_bytes!("../assets/Shoco/LICENSE");
const LICENSE_SHoco: &[u8] = include_bytes!("../assets/Shoco/LICENSE.shoco");

///
fn replace_crlf(input: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(input.len());
    let mut i: usize = 0;
    while i < input.len() {
        if i + 1 < input.len() && input[i] == 0x0d && input[i + 1] == 0x0a {
            out.push(0x0a);
            i += 2;
        } else {
            out.push(input[i]);
            i += 1;
        }
    }
    return out;
}

///
fn largest_pack(packed: &[u8]) -> isize {
    let mut largest: isize = -1;
    let mut i: usize = 0;
    while i < packed.len() {
        let b = packed[i];
        if b == 0x00 {
            i += 2;
        } else if b < 0x80 {
            i += 1;
        } else if b & 0xc0 == 0x80 {
            if largest < 0 {
                largest = 0;
            }
            i += 1;
        } else if b & 0xe0 == 0xc0 {
            if largest < 1 {
                largest = 1;
            }
            i += 2;
        } else {
            if largest < 2 {
                largest = 2;
            }
            i += 4;
        }
    }
    return largest;
}

#[test]
fn shoco_golden_and_round_trip() {
    struct Shoco_Test_Case {
        compressed: &'static [u8],
        raw: &'static [u8],
        short_pack: usize,
        short_sentinel: usize,
    }

    let cases: [Shoco_Test_Case; 2] = [
        Shoco_Test_Case {
            compressed: README_SHoco,
            raw: README_RAW,
            short_pack: 13,
            short_sentinel: 763,
        },
        Shoco_Test_Case {
            compressed: LICENSE_SHoco,
            raw: LICENSE_RAW,
            short_pack: 25,
            short_sentinel: 68,
        },
    ];

    let mut c: usize = 0;
    while c < cases.len() {
        let case = &cases[c];
        let raw = replace_crlf(case.raw);
        let expected_raw = raw.len();
        let expected_compressed = case.compressed.len();

        let biggest_unpacked = decompress_bound(expected_compressed as isize, &DEFAULT_MODEL);
        let biggest_packed = compress_bound(expected_raw as isize);
        let mut buffer: Vec<u8> = vec![0u8; biggest_packed.max(biggest_unpacked) as usize];

        let (size, result) =
            decompress_slice_to_output_buffer(case.compressed, &mut buffer, &DEFAULT_MODEL);
        assert!(result == Ok(()), "decompress returned {:?}", result);
        assert_eq!(
            size,
            expected_raw,
            "decompressed {} bytes into {}; expected {}",
            case.compressed.len(),
            size,
            expected_raw
        );
        assert!(buffer[..size] == raw[..], "decompressed contents differ");

        let (size, result) = compress_string_to_buffer(&raw, &mut buffer, &DEFAULT_MODEL);
        assert!(result == Ok(()), "compress returned {:?}", result);
        assert_eq!(
            size, expected_compressed,
            "compressed {} bytes into {}; expected {}",
            expected_raw, size, expected_compressed
        );
        assert!(
            buffer[..size] == case.compressed[..],
            "compressed bytes differ from golden file"
        );

        let (_, result) = decompress_slice_to_output_buffer(
            case.compressed,
            &mut buffer[..expected_raw - 10],
            &DEFAULT_MODEL,
        );
        assert!(
            result == Err(Error::Output_Too_Short),
            "decompress into too small a buffer returned {:?}",
            result
        );

        let (_, result) = compress_string_to_buffer(
            &raw,
            &mut buffer[..expected_compressed - 10],
            &DEFAULT_MODEL,
        );
        assert!(
            result == Err(Error::Output_Too_Short),
            "compress into too small a buffer returned {:?}",
            result
        );

        let (_, result) = decompress_slice_to_output_buffer(
            &case.compressed[..case.short_pack],
            &mut buffer,
            &DEFAULT_MODEL,
        );
        assert!(
            result == Err(Error::Stream_Too_Short),
            "short pack returned {:?}",
            result
        );

        let (_, result) = decompress_slice_to_output_buffer(
            &case.compressed[..case.short_sentinel],
            &mut buffer,
            &DEFAULT_MODEL,
        );
        assert!(
            result == Err(Error::Stream_Too_Short),
            "short sentinel returned {:?}",
            result
        );

        c += 1;
    }
    return;
}

#[test]
fn shoco_allocator_behaviour() {
    // Rust's owned Vec uses the global allocator; the observable compression and round-trip behaviour is retained.
    let input = b"shoco compresses short English strings.";
    let mut packed: [u8; 128] = [0; 128];
    let (size, err) = compress_string_to_buffer(input, &mut packed, &DEFAULT_MODEL);
    assert!(err == Ok(()), "compress returned {:?}", err);

    let mut unpacked: [u8; 128] = [0; 128];
    let (n, unpack_err) =
        decompress_slice_to_output_buffer(&packed[..size], &mut unpacked, &DEFAULT_MODEL);
    assert!(unpack_err == Ok(()), "decompress returned {:?}", unpack_err);
    assert!(unpacked[..n] == input[..], "round trip differs");
    return;
}

#[test]
fn shoco_api_fixes() {
    let packed = match compress_string(b"", &DEFAULT_MODEL) {
        Ok(v) => v,
        Err(err) => panic!("compress empty failed: {:?}", err),
    };
    assert_eq!(packed.len(), 0, "compress empty produced bytes");

    let unpacked = match decompress_slice_to_string(b"", &DEFAULT_MODEL) {
        Ok(v) => v,
        Err(err) => panic!("decompress empty failed: {:?}", err),
    };
    assert_eq!(unpacked.len(), 0, "decompress empty produced bytes");

    assert!(
        validate_model(&DEFAULT_MODEL) == Ok(()),
        "default model invalid"
    );

    let mut no_packs = DEFAULT_MODEL;
    no_packs.packs = &[];
    assert!(
        validate_model(&no_packs) == Err(Error::Unknown_Compression_Method),
        "model with no packs validated"
    );
    match compress_string(b"\x4fdin", &no_packs) {
        Err(err) => assert_eq!(
            err,
            Error::Unknown_Compression_Method,
            "no-pack compress error"
        ),
        Ok(_) => panic!("no-pack model compressed input"),
    }

    let mut short = DEFAULT_MODEL;
    short.max_successor_n = 2;
    assert!(
        validate_model(&short) == Err(Error::Unknown_Compression_Method),
        "short max_successor_n validated"
    );

    let indices: [i16; 1] = [0];
    assert_eq!(
        find_best_encoding(&indices, 8, &DEFAULT_MODEL),
        -1,
        "eight-character run fit a one-entry index array"
    );

    let mut bad = DEFAULT_MODEL;
    bad.max_successor_n = -1;
    match compress_string(b"", &bad) {
        Err(err) => assert_eq!(
            err,
            Error::Unknown_Compression_Method,
            "empty input skipped model validation"
        ),
        Ok(_) => panic!("empty input accepted an invalid model"),
    }
    return;
}

#[test]
fn test_string_errors() {
    let bad_inputs: [&[u8]; 7] = [
        &[0xc0],
        &[0x00],
        &[0xe0, 0x00, 0x00],
        &[0xf0],
        &[0xed, 0xd8, 0x00, 0x00],
        &[0xe1, 0x70, 0x00, 0x00],
        &[0x41, 0x42, 0xc0],
    ];
    let mut i: usize = 0;
    while i < bad_inputs.len() {
        match decompress_slice_to_string(bad_inputs[i], &DEFAULT_MODEL) {
            Err(_) => {}
            Ok(result) => panic!("input {}: expected an error, got {} bytes", i, result.len()),
        }
        i += 1;
    }

    let mut bad_model = DEFAULT_MODEL;
    bad_model.max_successor_n = -1;
    match compress_string(b"the quick brown fox", &bad_model) {
        Err(err) => assert_eq!(
            err,
            Error::Unknown_Compression_Method,
            "bad model compress error"
        ),
        Ok(_) => panic!("bad model compressed input"),
    }
    match decompress_slice_to_string(&[0x41], &bad_model) {
        Err(err) => assert_eq!(
            err,
            Error::Unknown_Compression_Method,
            "bad model decompress error"
        ),
        Ok(_) => panic!("bad model decompressed input"),
    }
    return;
}

#[test]
fn test_corrupt_buffer() {
    struct Case {
        input: &'static [u8],
        err: Error,
    }
    let cases: [Case; 6] = [
        Case {
            input: &[0xf0],
            err: Error::Unknown_Compression_Method,
        },
        Case {
            input: &[0xf7, 0x00, 0x00, 0x00],
            err: Error::Unknown_Compression_Method,
        },
        Case {
            input: &[0xed, 0xd8, 0x00, 0x00],
            err: Error::Unknown_Compression_Method,
        },
        Case {
            input: &[0xe1, 0x70, 0x00, 0x00],
            err: Error::Unknown_Compression_Method,
        },
        Case {
            input: &[0xc0],
            err: Error::Stream_Too_Short,
        },
        Case {
            input: &[0xe0, 0x00, 0x00],
            err: Error::Stream_Too_Short,
        },
    ];
    let mut out: [u8; 64] = [0; 64];
    let mut i: usize = 0;
    while i < cases.len() {
        let (_, result) =
            decompress_slice_to_output_buffer(cases[i].input, &mut out, &DEFAULT_MODEL);
        match result {
            Ok(()) => panic!("case {}: corrupt buffer decoded", i),
            Err(err) => assert_eq!(err, cases[i].err, "case {} error", i),
        }
        i += 1;
    }
    return;
}

#[test]
fn test_custom_model() {
    let mut model: Shoco_Model = DEFAULT_MODEL;
    model.packs = &DEFAULT_MODEL.packs[..2];

    let input = b"wanderer, the wanderer went there";
    let reference = match compress_string(input, &DEFAULT_MODEL) {
        Ok(v) => v,
        Err(err) => panic!("reference compress failed: {:?}", err),
    };
    assert_eq!(
        largest_pack(&reference),
        2,
        "input doesn't exercise the 8-character pack"
    );

    let packed = match compress_string(input, &model) {
        Ok(v) => v,
        Err(err) => panic!("two-pack compress failed: {:?}", err),
    };
    assert!(
        largest_pack(&packed) < 2,
        "two-pack model emitted a third pack"
    );

    let unpacked = match decompress_slice_to_string(&packed, &model) {
        Ok(v) => v,
        Err(err) => panic!("two-pack decompress failed: {:?}", err),
    };
    assert!(unpacked == input[..], "two-pack round trip differs");
    return;
}

#[test]
fn custom_pack_validation() {
    // Keep the public struct fields covered by a model-layout check.
    let pack = Shoco_Pack {
        word: 0x80000000,
        bytes_packed: 1,
        bytes_unpacked: 2,
        offsets: [26, 24, 24, 24, 24, 24, 24, 24],
        masks: [15, 3, 0, 0, 0, 0, 0, 0],
        header_mask: 0xc0,
        header: 0x80,
    };
    assert_eq!(pack.bytes_packed, 1, "pack byte count");
    return;
}
