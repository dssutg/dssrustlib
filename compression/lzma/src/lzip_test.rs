use crate::common::*;
use crate::context_test_helpers::*;
use crate::errors::*;
use crate::io::*;
use crate::lzip::*;
use crate::stream::*;

const LZIP_VECTOR_SEQ: &[u8] = include_bytes!("../test_data/lzip_vector_seq.lz");
const LZIP_VECTOR_MEMBERS: &[u8] = include_bytes!("../test_data/lzip_vector_members.lz");
const LZIP_VECTOR_EMPTY: &[u8] = include_bytes!("../test_data/lzip_vector_empty.lz");
const LZMA_TEST_TRAILER: [u8; 5] = [b'O', b'd', b'i', b'n', b'!'];

fn lzip_test_seq(from: i32, to: i32) -> Vec<u8> {
    let mut b = String::new();
    let mut i = from;
    while i <= to {
        b.push_str(&format!("{i}\n"));
        i += 1;
    }
    return b.into_bytes();
}

fn lzip_test_unpack(name: &str, packed: &[u8], want: &[u8]) {
    let mut data = Vec::new();
    data.extend_from_slice(packed);
    data.extend_from_slice(&LZMA_TEST_TRAILER);
    for kind in 0..4usize {
        let mut input = data.clone();
        let mut ctx = stream_test_context(kind, &mut input);
        let mut output = Vec::new();
        let err =
            decompress_lzip_from_context(&mut ctx, &mut output, -1, Compress_Options::default());
        assert!(
            err.is_ok(),
            "{name}, kind {kind}: decompress returned {err:?}"
        );
        assert!(
            output == want,
            "{name}, kind {kind}: output differs ({} vs {} bytes)",
            output.len(),
            want.len()
        );
        let mut rest = [0u8; 5];
        let rest_err = ctx.read_slice(&mut rest[..]);
        assert!(
            rest_err.is_ok() && rest == LZMA_TEST_TRAILER,
            "{name}, kind {kind}: trailer {rest:?} {rest_err:?}"
        );
    }

    let read_sizes = [1usize, 7, 4096];
    for read_size in read_sizes {
        let input = data.clone();
        let chunk = 1 + (test_rand_next() as usize % 64);
        let ctx = stream_test_context_trickle(&input, chunk, false);
        let mut r = Reader::default();
        let init_err = reader_init_lzip(
            &mut r,
            ctx,
            -1,
            Compress_Options {
                chunk_size: 1,
                ..Compress_Options::default()
            },
        );
        assert!(
            init_err.is_ok(),
            "{name}: reader_init_lzip returned {init_err:?}"
        );
        if init_err.is_err() {
            continue;
        }
        let mut got = Vec::new();
        let mut buf = [0u8; 4096];
        let read_err: Error;
        loop {
            let read = reader_read(&mut r, &mut buf[..read_size]);
            match read {
                Ok(n) => got.extend_from_slice(&buf[..n]),
                Err(err) => {
                    read_err = err;
                    break;
                }
            }
        }
        assert_eq!(
            read_err,
            io_error(Io_Error::EOF),
            "{name}, reads of {read_size}: reader ended with {read_err:?}"
        );
        assert!(
            got == want,
            "{name}, reads of {read_size}: output differs ({} vs {} bytes)",
            got.len(),
            want.len()
        );
    }

    let mut sink: Vec<u8> = Vec::new();
    let input = data.clone();
    let ctx = Context::init_context_from_slice(&input);
    let writer_err = decompress_lzip_to_writer(&mut sink, ctx, -1, Compress_Options::default());
    assert!(
        writer_err.is_ok(),
        "{name}: decompress_lzip_to_writer returned {writer_err:?}"
    );
    assert!(sink == want, "{name}: writer output differs");
    return;
}

#[test]
fn lzip_vectors() {
    let seq = lzip_test_seq(1, 2000);
    lzip_test_unpack("lzip -6", LZIP_VECTOR_SEQ, &seq);
    lzip_test_unpack("two members", LZIP_VECTOR_MEMBERS, &seq);
    lzip_test_unpack("empty", LZIP_VECTOR_EMPTY, &[]);

    let mut output = Vec::new();
    assert!(decompress_lzip_from_bytes(
        &mut output,
        LZIP_VECTOR_SEQ,
        seq.len() as i64,
        Compress_Options::default()
    )
    .is_ok());
    assert!(decompress_lzip_from_bytes(
        &mut output,
        LZIP_VECTOR_MEMBERS,
        seq.len() as i64,
        Compress_Options::default()
    )
    .is_ok());
    assert_eq!(
        decompress_lzip_from_bytes(
            &mut output,
            LZIP_VECTOR_SEQ,
            seq.len() as i64 - 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_lzip_from_bytes(
            &mut output,
            LZIP_VECTOR_MEMBERS,
            seq.len() as i64 + 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    return;
}

#[test]
fn lzip_round_trip() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let sources: [&[u8]; 6] = [
        &[],
        &[b'A'],
        &inputs.text,
        &inputs.random,
        &inputs.repeat,
        &inputs.mixed,
    ];
    let levels = [Level::Fastest, Level::Default];
    for i in 0..sources.len() {
        let source = sources[i];
        for level in levels {
            let mut packed = Vec::new();
            let r =
                compress_lzip_to_dynamic(&mut packed, source, level, Compress_Options::default());
            assert_eq!(r, Ok(()));
            lzip_test_unpack(&format!("dynamic {i} at {level:?}"), &packed, source);

            let mut slice = vec![0u8; compress_lzip_bound(source.len() as i64) as usize];
            let wr = compress_lzip_to_slice(&mut slice, source, level, Compress_Options::default())
                .expect("slice");
            assert!(
                slice[..wr] == packed[..],
                "source {i} at {level:?}: slice and dynamic output differ"
            );

            let input_sizes = [-1i64, source.len() as i64];
            for input_size in input_sizes {
                let mut sink: Vec<u8> = Vec::new();
                let mut w: Writer<&mut Vec<u8>> = Writer::default();
                let init = writer_init_lzip(
                    &mut w,
                    &mut sink,
                    level,
                    input_size,
                    Compress_Options::default(),
                );
                assert_eq!(init, Ok(()));
                let mut k: usize = 0;
                while k < source.len() {
                    let mut end = k + 1000;
                    if end > source.len() {
                        end = source.len();
                    }
                    let wr = writer_write(&mut w, &source[k..end]);
                    assert_eq!(wr, Ok(end - k));
                    k = end;
                }
                let fin = writer_finish(&mut w);
                assert_eq!(fin, Ok(()));
                writer_destroy(&mut w);
                lzip_test_unpack(
                    &format!("writer {i} at {level:?}, size {input_size}"),
                    &sink,
                    source,
                );
            }
        }
    }
    return;
}

#[test]
fn lzip_corrupt() {
    let seq = lzip_test_seq(1, 2000);
    let vector = LZIP_VECTOR_SEQ;
    let size = vector.len();
    let cases: [(&str, usize, u8, Error); 6] = [
        ("magic", 0, 0x01, lzip_error(LZIP_Error::Invalid_Magic)),
        (
            "version",
            4,
            0x01,
            lzip_error(LZIP_Error::Unsupported_Version),
        ),
        (
            "dictionary",
            5,
            0x05,
            lzip_error(LZIP_Error::Invalid_Dictionary_Size),
        ),
        (
            "crc",
            size - 20,
            0x01,
            lzip_error(LZIP_Error::Data_CRC_Invalid),
        ),
        (
            "data size",
            size - 16,
            0x01,
            lzip_error(LZIP_Error::Data_Size_Invalid),
        ),
        (
            "member size",
            size - 8,
            0x01,
            lzip_error(LZIP_Error::Member_Size_Invalid),
        ),
    ];
    for case in cases {
        let mut data = vector.to_vec();
        data[case.1] ^= case.2;
        let mut output = Vec::new();
        let err = decompress_lzip_from_bytes(&mut output, &data, -1, Compress_Options::default());
        assert_eq!(
            err,
            Err(case.3),
            "{}: got {err:?}, want {:?}",
            case.0,
            case.3
        );
    }

    let mut output = Vec::new();
    let cuts = [0usize, 3, 6, 11, size - 21, size - 1];
    for cut in cuts {
        let err = decompress_lzip_from_bytes(
            &mut output,
            &vector[..cut],
            -1,
            Compress_Options::default(),
        );
        assert_eq!(
            err,
            Err(general_error(General_Error::Stream_Too_Short)),
            "cut at {cut}: got {err:?}"
        );
    }

    let trailing: [(&str, &[u8], Option<Error>); 10] = [
        ("zero padding", &[0, 0, 0, 0, 0, 0, 0, 0], None),
        ("text", b"\x4fdin!", None),
        (
            "truncated header",
            &[b'L', b'Z'],
            Some(general_error(General_Error::Stream_Too_Short)),
        ),
        ("two magic bytes", &[b'L', b'Z', b'X', b'Y', 1, 2], None),
        (
            "corrupt header",
            &[b'L', b'Z', b'X', b'Y', 1, 2, 3],
            Some(lzip_error(LZIP_Error::Invalid_Magic)),
        ),
        (
            "three of seven",
            &[b'X', b'Z', b'I', b'P', 1, 2, 3],
            Some(lzip_error(LZIP_Error::Invalid_Magic)),
        ),
        ("one of seven", &[b'L', b'x', b'y', b'z', 1, 2, 3], None),
        (
            "bad version",
            &[b'L', b'Z', b'I', b'P', 2, 0x0C],
            Some(lzip_error(LZIP_Error::Unsupported_Version)),
        ),
        ("one magic byte", &[b'L', b'x', b'y', b'z', 1], None),
        (
            "empty member",
            LZIP_VECTOR_EMPTY,
            Some(lzip_error(LZIP_Error::Empty_Member)),
        ),
    ];
    for case in trailing {
        let mut data = vector.to_vec();
        data.extend_from_slice(case.1);
        let err = decompress_lzip_from_bytes(&mut output, &data, -1, Compress_Options::default());
        match case.2 {
            Some(want) => assert_eq!(err, Err(want), "{}: got {err:?}, want {want:?}", case.0),
            None => {
                assert_eq!(err, Ok(()), "{}: got {err:?}", case.0);
                assert!(output == seq, "{}: output differs", case.0);
            }
        }
    }

    let mut leading = Vec::new();
    leading.extend_from_slice(LZIP_VECTOR_EMPTY);
    leading.extend_from_slice(vector);
    let err = decompress_lzip_from_bytes(&mut output, &leading, -1, Compress_Options::default());
    assert_eq!(
        err,
        Err(lzip_error(LZIP_Error::Empty_Member)),
        "leading empty member: got {err:?}"
    );
    return;
}
