use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use std::vec::Vec;

const INFLATE_TEST_SIZE: usize = 1 << 20;

fn clone_options(options: &Options) -> Options<'static> {
    let mut copy = Options::default();
    copy.max_output_size = options.max_output_size;
    copy.max_memory = options.max_memory;
    copy.chunk_size = options.chunk_size;
    copy.progress_interval = options.progress_interval;
    copy.buffer = options.buffer.clone();
    return copy;
}

fn unpack_to_context(
    format: Format,
    kind: Stream_Kind,
    input: &[u8],
    expected: isize,
    options: Options,
) -> (Result<(), Error>, Vec<u8>, [u8; 5], IoError, i64) {
    let mut ctx = stream_test_context(kind, input);
    let result = match format {
        Format::Raw => decompress_raw_from_context(&mut ctx, expected, options),
        Format::Zlib => decompress_zlib_from_context(&mut ctx, expected, options),
        Format::Gzip => decompress_gzip_from_context(&mut ctx, expected, options),
        Format::Raw64 => decompress_raw64_from_context(&mut ctx, expected, options),
    };
    let mut rest = [0u8; 5];
    let mut rest_err = IoError::None;
    if result.is_ok() {
        rest_err = read_slice(&mut ctx, &mut rest);
    }
    let out = match ctx.output.take() {
        Some(buffer) => buffer,
        None => Vec::new(),
    };
    let bytes_written = ctx.bytes_written;
    destroy_context(&mut ctx);
    return (result, out, rest, rest_err, bytes_written);
}

#[test]
fn inflate_expected_size_is_exact() {
    let data = vec![0u8; INFLATE_TEST_SIZE];
    for format in [Format::Raw, Format::Zlib, Format::Gzip] {
        let mut packed = Vec::new();
        assert!(deflate_test_pack(format, &data, &mut packed, Deflate_Level::Level_6).is_ok());
        for kind in STREAM_KINDS {
            for expected in [data.len() as isize, 100] {
                let (err, out, _rest, _rest_err, _bw) =
                    unpack_to_context(format, kind, &packed, expected, Options::default());
                if expected == data.len() as isize {
                    assert!(err.is_ok(), "{:?} {:?}: {:?}", format, kind, err);
                    assert_eq!(out.len(), data.len());
                    assert_eq!(out, data);
                    if kind == Stream_Kind::Memory {
                        assert_eq!(out.capacity(), data.len(), "{:?} {:?}", format, kind);
                    }
                } else {
                    assert_eq!(
                        err,
                        Err(Error::General(General_Error::Size_Mismatch)),
                        "{:?} {:?}",
                        format,
                        kind
                    );
                    assert!(
                        out.capacity() <= expected as usize,
                        "{:?} {:?} cap {}",
                        format,
                        kind,
                        out.capacity()
                    );
                }
            }
        }
    }
    return;
}

#[test]
fn inflate_max_output_size() {
    let data = vec![0u8; INFLATE_TEST_SIZE];
    for format in [Format::Raw, Format::Zlib, Format::Gzip] {
        let mut packed = Vec::new();
        assert!(deflate_test_pack(format, &data, &mut packed, Deflate_Level::Level_6).is_ok());
        for limit in [64 * 1024usize, data.len()] {
            let mut options = Options::default();
            options.max_output_size = limit as isize;
            let (err, out, _, _, _) =
                unpack_to_context(format, Stream_Kind::Memory, &packed, -1, options);
            if limit == data.len() {
                assert!(err.is_ok(), "{:?}: {:?}", format, err);
                assert_eq!(out.len(), data.len());
            } else {
                assert_eq!(
                    err,
                    Err(Error::General(General_Error::Output_Too_Short)),
                    "{:?}: {:?}",
                    format,
                    err
                );
                assert!(
                    out.capacity() <= limit,
                    "{:?} cap {} limit {}",
                    format,
                    out.capacity(),
                    limit
                );
            }
        }
        let mut options = Options::default();
        options.max_output_size = data.len() as isize;
        let (err, out, _, _, _) = unpack_to_context(
            format,
            Stream_Kind::Memory,
            &packed,
            (2 * data.len()) as isize,
            options,
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Output_Too_Short)),
            "{:?}: {:?}",
            format,
            err
        );
        assert_eq!(out.capacity(), 0, "{:?}", format);
    }
    return;
}

#[test]
fn inflate_gzip_size_hint() {
    let data = vec![0u8; INFLATE_TEST_SIZE];
    let mut packed = Vec::new();
    assert!(compress_gzip(
        &mut packed,
        &data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let mut output = Vec::new();
    assert!(decompress_gzip(&mut output, &packed, -1, Options::default()).is_ok());
    assert_eq!(output.len(), data.len());
    assert_eq!(output.capacity(), data.len());
    let size = packed.len() - 4;
    packed[size] = 100;
    packed[size + 1] = 0;
    packed[size + 2] = 0;
    packed[size + 3] = 0;
    let mut output = Vec::new();
    assert_eq!(
        decompress_gzip(&mut output, &packed, -1, Options::default()),
        Err(Error::GZIP(GZIP_Error::Payload_Length_Invalid))
    );
    let mut output = Vec::new();
    let mut options = Options::default();
    options.max_output_size = 64 * 1024;
    assert_eq!(
        decompress_gzip(&mut output, &packed, -1, options),
        Err(Error::General(General_Error::Output_Too_Short))
    );
    assert!(output.capacity() <= 64 * 1024);
    return;
}

#[test]
fn inflate_growth_overshoot() {
    let data = vec![0u8; 8 << 20];
    let mut packed = Vec::new();
    assert!(compress_raw(
        &mut packed,
        &data,
        Deflate_Level::Level_1,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let mut output = Vec::new();
    assert!(decompress_raw(&mut output, &packed, -1, Options::default()).is_ok());
    assert_eq!(output.len(), data.len());
    assert!(output.capacity() - output.len() <= 16 << 20);
    return;
}

#[test]
fn inflate_stored_block_limit() {
    let data = vec![0u8; 1000];
    let mut packed = Vec::new();
    assert!(compress_raw(
        &mut packed,
        &data,
        Deflate_Level::Stored,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    for kind in STREAM_KINDS {
        let (err, out, _, _, _) =
            unpack_to_context(Format::Raw, kind, &packed, 10, Options::default());
        assert_eq!(
            err,
            Err(Error::General(General_Error::Size_Mismatch)),
            "{:?}: {:?}",
            kind,
            err
        );
        assert!(out.capacity() <= 10);
    }
    return;
}

#[test]
fn inflate_empty_block_floods() {
    const FLOOD_SIZE: usize = 256 * 1024;
    let floods = [0usize, 1, 2];
    for flood in floods {
        let mut packed = Vec::new();
        {
            let mut w = Fixed_Writer::new(&mut packed);
            while w.out.len() < FLOOD_SIZE {
                empty_block(&mut w, flood == 0, flood == 2, false);
            }
            empty_block(&mut w, flood == 0, flood == 2, true);
            if w.count > 0 {
                w.out.push((w.bits & 0xff) as u8);
            }
        }
        let mut output = Vec::new();
        let err = decompress_raw(&mut output, &packed, -1, Options::default());
        assert!(err.is_ok(), "{}: {:?}", flood, err);
        assert_eq!(output.len(), 0);
    }
    return;
}

fn empty_block(w: &mut Fixed_Writer, stored: bool, huffman: bool, last: bool) {
    fixed_put(w, if last { 1 } else { 0 }, 1);
    if stored {
        fixed_put(w, 0, 2);
        if w.count > 0 {
            fixed_put(w, 0, 8 - w.count);
        }
        fixed_put(w, 0, 16);
        fixed_put(w, 0xffff, 16);
    } else if huffman {
        fixed_put(w, 2, 2);
        fixed_put(w, 0, 5);
        fixed_put(w, 0, 5);
        fixed_put(w, 18 - 4, 4);
        let order = [
            16usize, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
        ];
        let precode: [u32; 19] = [2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let mut i = 0;
        while i < 18 {
            fixed_put(w, precode[order[i]], 3);
            i += 1;
        }
        fixed_put_code(w, 0, 1);
        fixed_put(w, 138 - 11, 7);
        fixed_put_code(w, 0, 1);
        fixed_put(w, 118 - 11, 7);
        fixed_put_code(w, 0b11, 2);
        fixed_put_code(w, 0b10, 2);
        fixed_put_code(w, 0, 1);
    } else {
        fixed_put(w, 1, 2);
        fixed_put_code(w, 0, 7);
    }
    return;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sink {
    Writer,
    Reader,
    Reader_Stream,
}

const SINKS: [Sink; 3] = [Sink::Writer, Sink::Reader, Sink::Reader_Stream];

#[test]
fn inflate_sinks_round_trip() {
    let all_data = stream_match_data();
    let data = &all_data[..30_000];
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        for level in [
            Deflate_Level::Stored,
            Deflate_Level::Level_1,
            Deflate_Level::Level_6,
        ] {
            let mut packed = Vec::new();
            assert!(sinks_pack(format, data, &mut packed, level).is_ok());
            packed.extend_from_slice(&DEFLATE_TEST_TRAILER);
            for kind in STREAM_KINDS {
                for chunk in [0isize, 300, 32 * 1024, 1 << 20] {
                    let mut options = Options::default();
                    options.chunk_size = chunk;
                    sinks_check("round trip", format, kind, &packed, -1, options);
                }
            }
        }
    }
    return;
}

#[test]
fn inflate_reader_random_reads() {
    let data = stream_match_data();
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        let mut packed = Vec::new();
        assert!(sinks_pack(format, &data, &mut packed, Deflate_Level::Level_6).is_ok());
        let mut round = 0;
        let mut state: u64 = 0x12345678;
        while round < 4 {
            let kind = STREAM_KINDS[round % STREAM_KINDS.len()];
            let mut ctx = stream_test_context(kind, &packed);
            let mut options = Options::default();
            options.chunk_size = 1 + (lcg_next(&mut state) % 100_000) as isize;
            let mut r = reader_init(&mut ctx, format, -1, options).unwrap();
            let mut out = Vec::new();
            let mut buffer = vec![0u8; 100_000];
            loop {
                let mut size = 1 + (lcg_next(&mut state) as usize % buffer.len());
                if lcg_next(&mut state) % 2 == 0 {
                    size = 1 + (lcg_next(&mut state) as usize % 16);
                }
                let (n, err) = reader_read(&mut r, &mut buffer[..size]);
                out.extend_from_slice(&buffer[..n]);
                match err {
                    None => {
                        assert!(n > 0, "{:?} {:?}: empty read without error", format, kind);
                    }
                    Some(err) => {
                        assert_eq!(
                            err,
                            Error::Io(IoError::EOF),
                            "{:?} {:?}: {:?}",
                            format,
                            kind,
                            err
                        );
                        break;
                    }
                }
            }
            assert_eq!(out, data, "{:?} {:?}", format, kind);
            let (n, err) = reader_read(&mut r, &mut buffer);
            assert_eq!(n, 0);
            assert_eq!(err, Some(Error::Io(IoError::EOF)));
            let (n, err) = reader_read(&mut r, &mut []);
            assert_eq!(n, 0);
            assert_eq!(err, None);
            reader_destroy(&mut r);
            destroy_context(&mut ctx);
            round += 1;
        }
    }
    return;
}

#[test]
fn inflate_reader_as_stream() {
    let data = stream_match_data();
    let mut packed = Vec::new();
    assert!(compress_gzip(
        &mut packed,
        &data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let mut ctx = init_context_from_slice(&packed);
    let mut r = reader_init(&mut ctx, Format::Gzip, -1, Options::default()).unwrap();
    let mut stream = reader_to_stream(&mut r);
    let mut output = vec![0u8; data.len()];
    let mut got = 0;
    while got < output.len() {
        let (n, err) = Stream::read(&mut stream, &mut output[got..]);
        assert_eq!(err, IoError::None);
        got += n;
    }
    assert_eq!(output, data);
    let mut extra = [0u8; 1];
    let (n, err) = Stream::read(&mut stream, &mut extra);
    assert_eq!(n, 0);
    assert_eq!(err, IoError::EOF);
    stream.destroy();
    drop(stream);
    destroy_context(&mut ctx);

    let mut bad = packed.clone();
    let n = bad.len();
    bad[n - 8] ^= 0x55;
    let mut ctx = init_context_from_slice(&bad);
    let mut r = reader_init(&mut ctx, Format::Gzip, -1, Options::default()).unwrap();
    let mut stream = reader_to_stream(&mut r);
    let mut output2 = vec![0u8; data.len()];
    let mut got = 0;
    while got < output2.len() {
        let (n, err) = Stream::read(&mut stream, &mut output2[got..]);
        assert_eq!(err, IoError::None);
        got += n;
    }
    let mut extra = [0u8; 1];
    let (n, err) = Stream::read(&mut stream, &mut extra);
    assert_eq!(n, 0);
    assert_eq!(err, IoError::Unknown);
    stream.destroy();
    drop(stream);
    assert_eq!(r.err, Some(Error::GZIP(GZIP_Error::Payload_CRC_Invalid)));
    return;
}

#[test]
fn inflate_truncated_prefix() {
    let all_data = stream_match_data();
    let data = &all_data[..20_000];
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        let slack = 2 + if format == Format::Raw64 { 65538 } else { 258 };
        for level in [
            Deflate_Level::Stored,
            Deflate_Level::Level_1,
            Deflate_Level::Level_6,
        ] {
            let mut packed = Vec::new();
            assert!(sinks_pack(format, data, &mut packed, level).is_ok());
            let cuts = 6usize;
            let mut step = 0;
            while step < cuts + 8 {
                let cut = if step < cuts {
                    packed.len() * step / cuts
                } else {
                    packed.len() - 1 - (step - cuts)
                };
                for kind in STREAM_KINDS {
                    if kind == Stream_Kind::One_Byte_No_Seek && step % 16 != 3 {
                        continue;
                    }
                    let (result, want, _rest, _rest_err, _bw) =
                        unpack_to_context(format, kind, &packed[..cut], -1, Options::default());
                    let want_err = match result {
                        Ok(()) => None,
                        Err(err) => Some(err),
                    };
                    assert!(
                        want_err.is_some(),
                        "{:?} {:?} {:?} cut {} of {}: no error",
                        format,
                        level,
                        kind,
                        cut,
                        packed.len()
                    );
                    assert!(want.len() <= data.len());
                    assert_eq!(&want[..], &data[..want.len()]);
                    if cut >= packed.len() / 2 {
                        assert!(
                            want.len() >= data.len() / 4,
                            "{:?} {:?} {:?} cut {}: only {}",
                            format,
                            level,
                            kind,
                            cut,
                            want.len()
                        );
                    }
                    for sink in SINKS {
                        let mut got = Vec::new();
                        let mut options = Options::default();
                        options.chunk_size = 4097;
                        let (err, _, _) =
                            sinks_unpack(sink, format, kind, &packed[..cut], &mut got, -1, options);
                        assert_eq!(
                            err,
                            want_err,
                            "{:?} {:?} {:?} {:?} cut {} of {}",
                            format,
                            level,
                            kind,
                            sink,
                            cut,
                            packed.len()
                        );
                        assert!(got.len() <= data.len() && got[..] == data[..got.len()]);
                        let diff = if got.len() > want.len() {
                            got.len() - want.len()
                        } else {
                            want.len() - got.len()
                        };
                        assert!(diff <= slack, "diff {} slack {}", diff, slack);
                    }
                }
                step += 1;
            }
        }
    }
    return;
}

#[test]
fn inflate_sinks_options() {
    let data = stream_match_data();
    let mut packed = Vec::new();
    assert!(compress_raw(
        &mut packed,
        &data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    {
        let buffer = vec![0u8; 40_000];
        let mut options = Options::default();
        options.buffer = buffer.clone();
        sinks_check(
            "caller buffer",
            Format::Raw,
            Stream_Kind::Memory,
            &packed,
            -1,
            options,
        );
        let mut options = Options::default();
        options.buffer = buffer.clone();
        sinks_check(
            "caller buffer",
            Format::Raw,
            Stream_Kind::Odd_Chunks_Seekable,
            &packed,
            -1,
            options,
        );

        let mut ctx = init_context_from_slice(&packed);
        let mut out = Vec::new();
        let mut aw = Append_Writer {
            out: &mut out,
            fail_at: -1,
        };
        let mut options = Options::default();
        options.buffer = buffer[..32 * 1024 + 306].to_vec();
        let err = decompress_raw_to_writer(&mut aw, &mut ctx, -1, options);
        assert_eq!(
            err,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        assert_eq!(out.len(), 0);
        destroy_context(&mut ctx);

        let mut ctx = init_context_from_slice(&packed);
        let mut options = Options::default();
        options.buffer = buffer.clone();
        let mut r = reader_init(&mut ctx, Format::Raw, data.len() as isize, options).unwrap();
        assert_eq!(r.window.len(), buffer.len());
        reader_destroy(&mut r);
    }
    for memory in [
        32 * 1024 + 306isize,
        32 * 1024 + 306 + 4096,
        40_000,
        1 << 20,
    ] {
        let mut ctx = init_context_from_slice(&packed);
        let mut out = Vec::new();
        let mut aw = Append_Writer {
            out: &mut out,
            fail_at: -1,
        };
        let mut options = Options::default();
        options.max_memory = memory;
        let err = decompress_raw_to_writer(&mut aw, &mut ctx, -1, options);
        if memory == 32 * 1024 + 306 {
            assert_eq!(
                err,
                Err(Error::General(General_Error::Memory_Limit_Exceeded))
            );
        } else {
            assert!(err.is_ok(), "max_memory {}: {:?}", memory, err);
            assert_eq!(out, data);
        }
        destroy_context(&mut ctx);

        let mut ctx = init_context_from_slice(&packed);
        let mut options = Options::default();
        options.max_memory = memory;
        let r = reader_init(&mut ctx, Format::Raw, -1, options);
        match r {
            Ok(mut reader) => {
                assert!(
                    reader.window.len() <= memory as usize,
                    "max_memory {}: window {}",
                    memory,
                    reader.window.len()
                );
                reader_destroy(&mut reader);
            }
            Err(err) => assert_eq!(err, Error::General(General_Error::Memory_Limit_Exceeded)),
        }
        destroy_context(&mut ctx);
    }
    for expected in [
        1isize,
        1000,
        data.len() as isize - 1,
        data.len() as isize,
        data.len() as isize + 1,
    ] {
        for kind in STREAM_KINDS {
            sinks_check(
                "expected size",
                Format::Raw,
                kind,
                &packed,
                expected,
                Options::default(),
            );
        }
        let mut ctx = init_context_from_slice(&packed);
        let r = reader_init(&mut ctx, Format::Raw, expected, Options::default());
        match r {
            Ok(mut reader) => {
                assert!(reader.window.len() <= max_isize(expected, 300_000) as usize);
                reader_destroy(&mut reader);
            }
            Err(_) => {
                assert!(expected > data.len() as isize || expected < data.len() as isize);
            }
        }
        destroy_context(&mut ctx);
    }
    for limit in [
        -1isize,
        1,
        70_000,
        data.len() as isize - 1,
        data.len() as isize,
    ] {
        let mut options = Options::default();
        options.max_output_size = limit;
        sinks_check(
            "max_output_size",
            Format::Raw,
            Stream_Kind::Memory,
            &packed,
            -1,
            options,
        );
        let mut options = Options::default();
        options.max_output_size = limit;
        options.chunk_size = 5000;
        sinks_check(
            "max_output_size",
            Format::Raw,
            Stream_Kind::Bytes_Reader,
            &packed,
            -1,
            options,
        );
    }
    let mut options = Options::default();
    options.max_output_size = data.len() as isize;
    sinks_check(
        "expected over max_output_size",
        Format::Raw,
        Stream_Kind::Memory,
        &packed,
        2 * data.len() as isize,
        options,
    );
    let mut options = Options::default();
    options.max_output_size = data.len() as isize;
    sinks_check(
        "expected over max_output_size",
        Format::Gzip,
        Stream_Kind::Memory,
        &packed,
        2 * data.len() as isize,
        options,
    );
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut out = Vec::new();
        let mut aw = Append_Writer {
            out: &mut out,
            fail_at: 1,
        };
        let mut options = Options::default();
        options.max_memory = -1;
        assert_eq!(
            decompress_raw_to_writer(&mut aw, &mut ctx, -1, options),
            Err(Error::General(General_Error::Incompatible_Options))
        );
        let mut options = Options::default();
        options.chunk_size = -1;
        assert_eq!(
            decompress_raw_to_writer(&mut aw, &mut ctx, -1, options),
            Err(Error::General(General_Error::Incompatible_Options))
        );
    }
    return;
}

fn max_isize(a: isize, b: isize) -> isize {
    if a > b {
        return a;
    }
    return b;
}

#[test]
fn inflate_writer_errors() {
    let data = stream_match_data();
    let mut packed = Vec::new();
    assert!(compress_zlib(
        &mut packed,
        &data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    for fail_at in [0isize, 1, 100_000, data.len() as isize - 1] {
        let mut ctx = init_context_from_slice(&packed);
        let mut out = Vec::new();
        let mut aw = Append_Writer {
            out: &mut out,
            fail_at: fail_at as i64,
        };
        let mut options = Options::default();
        options.chunk_size = 4096;
        let err = decompress_zlib_to_writer(&mut aw, &mut ctx, -1, options);
        assert_eq!(
            err,
            Err(Error::Io(IoError::Short_Write)),
            "fail at {}",
            fail_at
        );
        assert_eq!(&out[..], &data[..fail_at as usize]);
        destroy_context(&mut ctx);
    }
    return;
}

#[test]
fn inflate_sinks_empty_and_tiny() {
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        for size in [0usize, 1, 2, 257, 32 * 1024, 32 * 1024 + 1, 64 * 1024 + 7] {
            let mut data = vec![0u8; size];
            let mut i = 0;
            while i < size {
                data[i] = (i * 31 + i / 7) as u8;
                i += 1;
            }
            for level in [Deflate_Level::Stored, Deflate_Level::Level_6] {
                let mut packed = Vec::new();
                assert!(sinks_pack(format, &data, &mut packed, level).is_ok());
                for kind in STREAM_KINDS {
                    let mut options = Options::default();
                    options.chunk_size = max_isize(1 + 2, (size / 256) as isize);
                    sinks_check("tiny", format, kind, &packed, -1, options);
                    sinks_check(
                        "tiny",
                        format,
                        kind,
                        &packed,
                        size as isize,
                        Options::default(),
                    );
                }
            }
        }
    }
    return;
}

#[test]
fn inflate_sinks_fuzz() {
    let mut state: u64 = 0x1234_5678_9abc_def0;
    let iterations = 12;
    let mut iter = 0;
    while iter < iterations {
        let data_kind = (lcg_next(&mut state) % 4) as usize;
        let size = (lcg_next(&mut state) % 150_000) as usize;
        let mut data = Vec::new();
        d64_test_data(data_kind, size, &mut data);
        let format_index = (lcg_next(&mut state) % 4) as usize;
        let format = [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64][format_index];
        let level = deflate_level_from_i32((lcg_next(&mut state) % 11) as i32);
        let mut packed = Vec::new();
        assert!(sinks_pack(format, &data, &mut packed, level).is_ok());
        if lcg_next(&mut state) % 3 == 0 && format == Format::Gzip {
            let mut second = Vec::new();
            assert!(sinks_pack(format, &data[..data.len() / 3], &mut second, level).is_ok());
            packed.extend_from_slice(&second);
        }
        let mut kind = STREAM_KINDS[(lcg_next(&mut state) % 4) as usize];
        if kind == Stream_Kind::One_Byte_No_Seek && packed.len() > 20_000 {
            kind = Stream_Kind::Bytes_Reader;
        }
        sinks_check("fuzz", format, kind, &packed, -1, Options::default());
        let mut m = 0;
        while m < 4 {
            let mut mutated = packed.clone();
            d64_mutate(&mut mutated);
            let mut expected: isize = -1;
            if lcg_next(&mut state) % 4 == 0 {
                expected = (lcg_next(&mut state) % (data.len() as u32 + 2)) as isize;
            }
            sinks_check(
                "fuzz mutated",
                format,
                kind,
                &mutated,
                expected,
                Options::default(),
            );
            m += 1;
        }
        iter += 1;
    }
    return;
}

#[test]
fn compress_context_zlib_fixed() {
    let data = stream_match_data();
    let stored_tail: &[u8] = b"Hellope, stored block!";
    let mut expected = data.clone();
    expected.extend_from_slice(stored_tail);
    for tail in [&[][..], stored_tail] {
        let mut packed = Vec::new();
        fixed_zlib_pack(&data, &mut packed, tail);
        assert!(
            packed.len() < data.len(),
            "fixed packing didn't compress: {} -> {}",
            data.len(),
            packed.len()
        );
        packed.extend_from_slice(&DEFLATE_TEST_TRAILER);
        let want = &expected[..data.len() + tail.len()];
        for kind in STREAM_KINDS {
            let mut ctx = stream_test_context(kind, &packed);
            let err = decompress_zlib_from_context(&mut ctx, -1, Options::default());
            assert!(err.is_ok(), "{:?}: {:?}", kind, err);
            assert_eq!(ctx.output_bytes(), want, "{:?}", kind);
            let mut rest = [0u8; 5];
            assert_eq!(read_slice(&mut ctx, &mut rest), IoError::None);
            assert_eq!(rest, DEFLATE_TEST_TRAILER);
            destroy_context(&mut ctx);
        }
    }
    return;
}

#[test]
fn compress_zlib_stored() {
    let data = stream_test_data();
    let mut packed = Vec::new();
    packed.push(0x78);
    packed.push(0x01);
    let mut offset = 0;
    while offset < data.len() {
        let end = if offset + 65535 < data.len() {
            offset + 65535
        } else {
            data.len()
        };
        let block = &data[offset..end];
        let final_block = offset + block.len() == data.len();
        packed.push(if final_block { 1 } else { 0 });
        let n = block.len() as u16;
        packed.push((n & 0xff) as u8);
        packed.push((n >> 8) as u8);
        packed.push(((!n) & 0xff) as u8);
        packed.push(((!n) >> 8) as u8);
        packed.extend_from_slice(block);
        offset += block.len();
    }
    let adler = crate::checksum::adler32(&data, 1);
    packed.push(((adler >> 24) & 0xff) as u8);
    packed.push(((adler >> 16) & 0xff) as u8);
    packed.push(((adler >> 8) & 0xff) as u8);
    packed.push((adler & 0xff) as u8);
    for kind in STREAM_KINDS {
        let mut ctx = stream_test_context(kind, &packed);
        let err = decompress_zlib_from_context(&mut ctx, -1, Options::default());
        assert!(err.is_ok(), "{:?}: {:?}", kind, err);
        assert_eq!(ctx.output_bytes(), &data[..], "{:?}", kind);
        destroy_context(&mut ctx);
    }
    return;
}

// ---- helpers shared with sinks tests ----

pub fn sinks_pack(
    format: Format,
    input: &[u8],
    output: &mut Vec<u8>,
    level: Deflate_Level,
) -> Result<(), Error> {
    match format {
        Format::Raw => {
            return compress_raw(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Zlib => {
            return compress_zlib(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Gzip => {
            return compress_gzip(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Raw64 => {
            return compress_raw64(output, input, level, Options::default(), Strategy::Default)
        }
    }
}

fn sinks_unpack(
    sink: Sink,
    format: Format,
    kind: Stream_Kind,
    input: &[u8],
    output: &mut Vec<u8>,
    expected: isize,
    options: Options,
) -> (Option<Error>, [u8; 5], i64) {
    let mut ctx = stream_test_context(kind, input);
    let mut rest = [0u8; 5];
    let mut err: Option<Error> = None;
    match sink {
        Sink::Writer => {
            let mut aw = Append_Writer {
                out: output,
                fail_at: -1,
            };
            let result = match format {
                Format::Raw => decompress_raw_to_writer(&mut aw, &mut ctx, expected, options),
                Format::Zlib => decompress_zlib_to_writer(&mut aw, &mut ctx, expected, options),
                Format::Gzip => decompress_gzip_to_writer(&mut aw, &mut ctx, expected, options),
                Format::Raw64 => decompress_raw64_to_writer(&mut aw, &mut ctx, expected, options),
            };
            match result {
                Ok(()) => {}
                Err(e) => err = Some(e),
            }
        }
        Sink::Reader | Sink::Reader_Stream => {
            let mut r = match reader_init(&mut ctx, format, expected, options) {
                Ok(r) => r,
                Err(e) => {
                    err = Some(e);
                    let bw = ctx.bytes_written;
                    destroy_context(&mut ctx);
                    return (err, rest, bw);
                }
            };
            let mut buffer = vec![0u8; 70_000];
            loop {
                let n: usize;
                if sink == Sink::Reader {
                    let res = reader_read(&mut r, &mut buffer);
                    n = res.0;
                    match res.1 {
                        None => {}
                        Some(value) => match value {
                            Error::Io(io_err) => {
                                if io_err == IoError::EOF {
                                    break;
                                }
                                err = Some(Error::Io(io_err));
                                break;
                            }
                            Error::General(_) => {
                                err = Some(value);
                                break;
                            }
                            Error::Deflate(_) => {
                                err = Some(value);
                                break;
                            }
                            Error::ZLIB(_) => {
                                err = Some(value);
                                break;
                            }
                            Error::GZIP(_) => {
                                err = Some(value);
                                break;
                            }
                        },
                    }
                } else {
                    let mut stream = reader_to_stream(&mut r);
                    let res = Stream::read(&mut stream, &mut buffer);
                    n = res.0;
                    if res.1 == IoError::EOF {
                        break;
                    }
                    if res.1 != IoError::None {
                        match r.err {
                            Some(e) => err = Some(e),
                            None => err = Some(Error::Io(res.1)),
                        }
                        break;
                    }
                }
                output.extend_from_slice(&buffer[..n]);
            }
            reader_destroy(&mut r);
        }
    }
    let bytes_written = ctx.bytes_written;
    if err.is_none() {
        let rest_err = read_slice(&mut ctx, &mut rest);
        if rest_err != IoError::None
            && rest_err != IoError::EOF
            && rest_err != IoError::Short_Buffer
        {
            err = Some(Error::Io(rest_err));
        }
    }
    destroy_context(&mut ctx);
    return (err, rest, bytes_written);
}

pub fn sinks_check(
    label: &str,
    format: Format,
    kind: Stream_Kind,
    input: &[u8],
    expected: isize,
    options: Options,
) -> Option<Error> {
    let (memory_result, want, want_rest, want_rest_err, want_bw) =
        unpack_to_context(format, kind, input, expected, clone_options(&options));
    let memory_err = match memory_result {
        Ok(()) => None,
        Err(err) => Some(err),
    };
    let _ = want_bw;
    let mut opts = clone_options(&options);
    if opts.chunk_size == 0 && opts.buffer.is_empty() {
        opts.chunk_size = if expected > 0 && expected < 1000 {
            1
        } else {
            4096
        };
    }
    for sink in SINKS {
        let mut got = Vec::new();
        let (err, rest, bytes_written) = sinks_unpack(
            sink,
            format,
            kind,
            input,
            &mut got,
            expected,
            clone_options(&opts),
        );
        // Reader sink stops on done rather than EOF; our helper returns no error.
        assert_eq!(
            err, memory_err,
            "{}, {:?}, {:?}, {:?}: {:?}, memory gave {:?}",
            label, format, kind, sink, err, memory_err
        );
        if err.is_none() {
            assert_eq!(
                got, want,
                "{}, {:?}, {:?}, {:?}: output differs",
                label, format, kind, sink
            );
            assert_eq!(
                bytes_written,
                got.len() as i64,
                "{}, {:?}, {:?}, {:?}: bytes_written",
                label,
                format,
                kind,
                sink
            );
            assert_eq!(
                rest, want_rest,
                "{}, {:?}, {:?}, {:?}: rest",
                label, format, kind, sink
            );
            let want_rest_ok = want_rest_err == IoError::None
                || want_rest_err == IoError::EOF
                || want_rest_err == IoError::Short_Buffer;
            let got_rest_ok = true;
            assert_eq!(got_rest_ok, want_rest_ok);
        }
    }
    return memory_err;
}
