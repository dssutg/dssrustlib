// The external corpus directory is replaced by the local generated fixtures.
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;
use crate::lzma::errors::*;
use crate::lzma::io as lzma_io;
use crate::lzma::io::{Compress_Options, Progress, Progress_Handler};
use crate::stream::*;
use crate::xz_test::*;
use std::sync::Arc;

const XZ_STREAM_MUTATIONS: usize = 60;

fn xz_stream_option_sets() -> [Options; 6] {
    let mut sets = [Options::default(); 6];
    sets[1].check = Some(Check::None);
    sets[2].check = Some(Check::CRC32);
    sets[3].check = Some(Check::SHA256);
    sets[4].filter_count = 1;
    sets[4].filters[0] = Filter {
        id: Filter_ID::Delta,
        start_offset: 0,
        delta_distance: 3,
    };
    sets[5].filter_count = 3;
    sets[5].filters[0] = Filter {
        id: Filter_ID::Delta,
        start_offset: 0,
        delta_distance: 2,
    };
    sets[5].filters[1] = Filter {
        id: Filter_ID::X86,
        start_offset: 0,
        delta_distance: 0,
    };
    sets[5].filters[2] = Filter {
        id: Filter_ID::ARM64,
        start_offset: 4096,
        delta_distance: 0,
    };
    return sets;
}

fn xz_stream_expect_all(packed: &[u8], want: &[u8], label: &str) {
    for streamed in [false, true] {
        for chunk_size in [0i64, 1, 4096] {
            let res = xz_stream_decode(
                packed,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    chunk_size,
                    ..Compress_Options::default()
                },
                streamed,
                0,
            );
            assert!(
                res.1.is_none() && res.0[..] == *want,
                "{label}: push, chunk {chunk_size}, streamed {streamed}: {:?}, {} of {} bytes",
                res.1,
                res.0.len(),
                want.len()
            );
        }
        for read_size in [1i32, 7, 4096, -1] {
            if read_size == 1 && want.len() > 1 << 18 {
                continue;
            }
            let expected = if read_size == 7 {
                want.len() as i64
            } else {
                -1
            };
            let res = xz_stream_decode(
                packed,
                Decode_Flags::default(),
                expected,
                Compress_Options::default(),
                streamed,
                read_size,
            );
            assert!(
                res.1.is_none() && res.0[..] == *want,
                "{label}: pull {read_size}, streamed {streamed}: {:?}, {} of {} bytes",
                res.1,
                res.0.len(),
                want.len()
            );
        }
    }
    return;
}

fn xz_stream_expect_agreement(input: &[u8], options: usize, cut: i64, flip: i64) {
    let want = xz_stream_decode(
        input,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
        false,
        -1,
    );
    for read_size in [0i32, -1] {
        let got = xz_stream_decode(
            input,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
            true,
            read_size,
        );
        assert_eq!(got.1, want.1, "options {options}, cut {cut}, flip {flip}, read {read_size}: streamed {:?}, memory {:?}", got.1, want.1);
        if got.1.is_none() && want.1.is_none() {
            assert!(
                got.0[..] == want.0[..],
                "options {options}, cut {cut}, flip {flip}, read {read_size}: outputs differ"
            );
        }
    }
    return;
}

fn xz_stream_expect_parity(input: &[u8], options: usize, cut: i64, flip: i64) {
    let mut want = Vec::new();
    let want_err = match decompress_from_bytes(
        &mut want,
        input,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
    ) {
        Ok(()) => None,
        Err(e) => Some(e),
    };
    for streamed in [false, true] {
        let read_size = if streamed { 0 } else { -1 };
        let got = xz_stream_decode(
            input,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                chunk_size: if cut >= 0 { 1 } else { 0 },
                ..Compress_Options::default()
            },
            streamed,
            read_size,
        );
        assert_eq!(
            got.1, want_err,
            "options {options}, cut {cut}, flip {flip}, streamed {streamed}: {:?}, want {:?}",
            got.1, want_err
        );
        if got.1.is_none() && want_err.is_none() {
            assert!(
                got.0[..] == want[..],
                "options {options}, cut {cut}, flip {flip}: outputs differ"
            );
        }
    }
    return;
}

#[test]
fn test_xz_stream_differential() {
    let inputs = lzma_test_inputs();
    let sources: [&[u8]; 7] = [
        &[],
        &[b'A'],
        &inputs.text,
        &inputs.random,
        &inputs.repeat,
        &inputs.mixed,
        &inputs.chunks,
    ];
    let option_sets = xz_stream_option_sets();
    for source in sources {
        for oi in 0..option_sets.len() {
            let mut packed = Vec::new();
            let res = compress_to_dynamic(
                &mut packed,
                source,
                Level::Level_1,
                option_sets[oi],
                Compress_Options::default(),
            );
            assert_eq!(res, Ok(()), "options {oi}: compress");
            xz_stream_expect_all(
                &packed,
                source,
                &format!("options {oi}, {} bytes", source.len()),
            );
        }
    }
    return;
}

#[test]
fn test_xz_stream_blocks_and_streams() {
    let inputs = lzma_test_inputs();
    let mut big = Vec::new();
    while big.len() < (5 << 20) / 2 {
        big.extend_from_slice(&inputs.mixed);
    }
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &big,
            Level::Level_1,
            Options {
                block_size: 1 << 20,
                check: Some(Check::CRC32),
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    xz_stream_expect_all(&packed, &big, "three blocks");

    let option_sets = xz_stream_option_sets();
    let sources: [&[u8]; 4] = [&inputs.text, &[], &inputs.mixed, &inputs.chunks];
    let mut concat = Vec::new();
    let mut want = Vec::new();
    let mut i: usize = 0;
    while i < sources.len() {
        let mut part = Vec::new();
        assert_eq!(
            compress_to_dynamic(
                &mut part,
                sources[i],
                Level::Level_1,
                option_sets[i + 2],
                Compress_Options::default()
            ),
            Ok(())
        );
        concat.extend_from_slice(&part[..]);
        let mut p: usize = 0;
        while p < 4 * i {
            concat.push(0);
            p += 1;
        }
        want.extend_from_slice(sources[i]);
        i += 1;
    }
    xz_stream_expect_all(&concat, &want, "four streams, padded");
    return;
}

#[test]
fn test_xz_stream_fixtures() {
    let files: [(&[u8], &[u8]); 6] = [
        (EMPTY_XZ, &[]),
        (TEXT_CRC32, TEXT_PLAIN),
        (TEXT_CRC64, TEXT_PLAIN),
        (TEXT_SHA256, TEXT_PLAIN),
        (TEXT_NONE, TEXT_PLAIN),
        (TEXT_DELTA4, TEXT_PLAIN),
    ];
    for f in files {
        let mut want = Vec::new();
        let want_err = match decompress_from_bytes(
            &mut want,
            f.0,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        ) {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        assert_eq!(want_err, None);
        for streamed in [false, true] {
            for read_size in [0i32, 1, 4096, -1] {
                if read_size == 1 && want.len() > 1 << 18 {
                    continue;
                }
                let got = xz_stream_decode(
                    f.0,
                    Decode_Flags::default(),
                    -1,
                    Compress_Options::default(),
                    streamed,
                    read_size,
                );
                assert_eq!(got.1, want_err);
                assert!(got.0 == want);
            }
        }
    }
    let mut concat_want = Vec::new();
    concat_want.extend_from_slice(TEXT_PLAIN);
    concat_want.extend_from_slice(CODE_PLAIN);
    for streamed in [false, true] {
        let got = xz_stream_decode(
            CONCAT_PADDING,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
            streamed,
            4096,
        );
        assert_eq!(got.1, None);
        assert!(got.0 == concat_want);
    }
    return;
}

#[test]
fn test_xz_stream_errors() {
    let inputs = lzma_test_inputs();
    let option_sets = xz_stream_option_sets();
    for oi in 0..option_sets.len() {
        let mut packed = Vec::new();
        assert_eq!(
            compress_to_dynamic(
                &mut packed,
                &inputs.mixed,
                Level::Level_1,
                option_sets[oi],
                Compress_Options::default()
            ),
            Ok(())
        );
        let step = packed.len() / 151;
        let mut n: usize = 0;
        while n < packed.len() {
            xz_stream_expect_parity(&packed[..n], oi, n as i64, -1);
            n += if step > 1 { step } else { 1 };
        }
        let mut n2 = packed.len() - 64;
        while n2 < packed.len() {
            xz_stream_expect_parity(&packed[..n2], oi, n2 as i64, -1);
            n2 += 1;
        }
        let mut mutated = vec![0u8; packed.len()];
        let mut round: usize = 0;
        while round < XZ_STREAM_MUTATIONS {
            mutated.copy_from_slice(&packed[..]);
            let mut at = test_rand_next() as usize % mutated.len();
            if test_rand_next() % 2 == 0 {
                let cap = if mutated.len() < 96 {
                    mutated.len()
                } else {
                    96
                };
                at = mutated.len() - 1 - (test_rand_next() as usize % cap);
            }
            mutated[at] ^= 1 << (test_rand_next() % 8);
            xz_stream_expect_parity(&mutated[..], oi, -1, at as i64);
            round += 1;
        }
        round = 0;
        while round < XZ_STREAM_MUTATIONS {
            mutated.copy_from_slice(&packed[..]);
            let at = test_rand_next() as usize % mutated.len();
            mutated[at] ^= 1 << (test_rand_next() % 8);
            let remain = mutated.len() - at;
            let cut = at + (test_rand_next() as usize % remain);
            xz_stream_expect_agreement(&mutated[..cut], oi, cut as i64, at as i64);
            round += 1;
        }
    }
    return;
}

#[test]
fn test_xz_stream_short_chunk_truncated() {
    let inputs = lzma_test_inputs();
    let mut options = level_options(Level::Level_1);
    options.check = Some(Check::None);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &inputs.mixed,
            Level::Level_1,
            options,
            Compress_Options::default()
        ),
        Ok(())
    );
    let at = HEADER_SIZE + ((packed[HEADER_SIZE] as usize) + 1) * 4;
    assert!(packed[at] >= 0xE0, "first chunk control {:x}", packed[at]);
    packed[at + 3] = 0;
    packed[at + 4] = 15;
    let cuts = [at + 64, at + 1024, packed.len() - 64, packed.len()];
    for cut in cuts {
        xz_stream_expect_agreement(&packed[..cut], 0, cut as i64, at as i64);
        let out = xz_stream_decode(
            &packed[..cut],
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
            true,
            4096,
        );
        assert_eq!(
            out.1,
            Some(general_error(General_Error::Size_Mismatch)),
            "cut {cut}: {:?}",
            out.1
        );
    }
    return;
}

#[test]
fn test_xz_stream_limits() {
    let data = TEXT_CRC64;
    let size = TEXT_PLAIN.len() as i64;
    for streamed in [false, true] {
        for read_size in [0i32, 4096] {
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    max_output_size: size,
                    ..Compress_Options::default()
                },
                streamed,
                read_size,
            );
            assert_eq!(out.1, None);
            assert_eq!(out.0.len() as i64, size);
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    max_output_size: size - 1,
                    ..Compress_Options::default()
                },
                streamed,
                read_size,
            );
            assert_eq!(out.1, Some(general_error(General_Error::Output_Too_Short)));
            assert!(out.0.len() as i64 <= size - 1);
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                size + 1,
                Compress_Options::default(),
                streamed,
                read_size,
            );
            assert_eq!(out.1, Some(general_error(General_Error::Size_Mismatch)));
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                size - 1,
                Compress_Options::default(),
                streamed,
                read_size,
            );
            assert_eq!(out.1, Some(general_error(General_Error::Size_Mismatch)));
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                size + 1,
                Compress_Options {
                    max_output_size: size,
                    ..Compress_Options::default()
                },
                streamed,
                read_size,
            );
            assert_eq!(out.1, Some(general_error(General_Error::Output_Too_Short)));
            let out = xz_stream_decode(
                data,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    max_output_size: -1,
                    ..Compress_Options::default()
                },
                streamed,
                read_size,
            );
            assert_eq!(
                out.1,
                Some(general_error(General_Error::Incompatible_Options))
            );
        }
    }
    let footer = &TEXT_CRC64[TEXT_CRC64.len() - 12..];
    let backward = get_u32_le(&footer[4..8]) as usize;
    let index_size = (backward + 1) * 4;
    let check_at = TEXT_CRC64.len() - 12 - index_size - 8;
    let mut data = TEXT_CRC64.to_vec();
    data[check_at] ^= 0x01;
    let out = xz_stream_decode(
        &data,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
        true,
        4096,
    );
    assert_eq!(out.1, Some(xz_error(XZ_Error::Block_Checksum_Failed)));
    assert_eq!(out.0.len() as i64, size);
    let out = xz_stream_decode(
        &data,
        Decode_Flags::Ignore_Check,
        -1,
        Compress_Options::default(),
        true,
        4096,
    );
    assert_eq!(out.1, None);
    assert_eq!(out.0.len() as i64, size);
    return;
}

#[test]
fn test_xz_stream_index_vli_at_end() {
    let mut empty = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut empty,
            &[],
            Level::Default,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    let cases: [(&[u8], Error); 5] = [
        (&[0x00], general_error(General_Error::Stream_Too_Short)),
        (
            &[0x00, 0x80],
            general_error(General_Error::Stream_Too_Short),
        ),
        (&[0x00, 0x80, 0x00], xz_error(XZ_Error::Invalid_Index)),
        (
            &[0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80],
            xz_error(XZ_Error::Invalid_Index),
        ),
        (&[0x00, 0x01], xz_error(XZ_Error::Index_Mismatch)),
    ];
    for c in cases {
        let mut input = Vec::new();
        input.extend_from_slice(&empty[..HEADER_SIZE]);
        input.extend_from_slice(c.0);
        let mut out = Vec::new();
        let got = decompress_from_bytes(
            &mut out,
            &input,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        let got_err = match got {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        assert_eq!(got_err, Some(c.1), "{:02x?} one-shot", c.0);
        for streamed in [false, true] {
            let got = xz_stream_decode(
                &input,
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
                streamed,
                4096,
            );
            assert_eq!(got.1, Some(c.1), "{:02x?} stream {streamed}", c.0);
        }
    }
    return;
}

#[test]
fn test_xz_stream_window_bounded() {
    let inputs = lzma_test_inputs();
    let mut big = Vec::new();
    while big.len() < 3 << 20 {
        big.extend_from_slice(&inputs.mixed);
    }
    let mut level = level_options(Level::Level_1);
    level.lzma2.dict_size = 64 * 1024;
    level.block_size = 1 << 20;
    level.check = Some(Check::SHA256);
    level.filter_count = 1;
    level.filters[0] = Filter {
        id: Filter_ID::Delta,
        start_offset: 0,
        delta_distance: 4,
    };
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &big,
            Level::Level_1,
            level,
            Compress_Options::default()
        ),
        Ok(())
    );
    let s = Slice_Stream {
        data: packed.clone(),
        position: 0,
    };
    let ctx = lzma_io::Context::init_context_from_stream(Box::new(s));
    let mut r = Reader::default();
    assert_eq!(
        reader_init(
            &mut r,
            ctx,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                chunk_size: 4096,
                ..Compress_Options::default()
            }
        ),
        Ok(())
    );
    let mut largest = 0usize;
    let mut produced = 0usize;
    let mut same = true;
    let mut buf = [0u8; 5000];
    loop {
        let res = reader_read(&mut r, &mut buf[..]);
        match res {
            Ok(n) => {
                if buf[..n] != big[produced..produced + n] {
                    same = false;
                }
                produced += n;
                if r.in_block {
                    let cap = r.lzma.window.capacity();
                    if cap > largest {
                        largest = cap;
                    }
                }
            }
            Err(err) => {
                if err == Io_Error::EOF {
                    break;
                }
                panic!("unexpected read error {err:?}");
            }
        }
    }
    reader_destroy(&mut r);
    assert!(same && produced == big.len(), "bounded decode differs");
    assert!(largest <= 64 * 1024 + 16 * 1024, "window grew to {largest}");
    return;
}

struct Cancel_Progress;

impl Progress_Handler for Cancel_Progress {
    fn progress(&self, progress: &Progress) -> bool {
        return progress.bytes_in >= 50_000;
    }
}

#[test]
fn test_xz_writer_round_trip() {
    let inputs = lzma_test_inputs();
    let mut big = Vec::new();
    while big.len() < 3 << 20 {
        big.extend_from_slice(&inputs.mixed);
    }
    let sources: [&[u8]; 4] = [&[], &[b'A'], &inputs.random, &inputs.mixed];
    let option_sets = xz_stream_option_sets();
    for oi in 0..option_sets.len() {
        for source in sources {
            for block_size in [0i64, 16 * 1024, 4096 + 1, -1] {
                for write_size in [0i32, 1000, -1] {
                    let mut opts = option_sets[oi];
                    opts.block_size = block_size;
                    let label = format!(
                        "options {oi}, {} bytes, block {block_size}, write {write_size}",
                        source.len()
                    );
                    xz_writer_expect_round_trip(source, opts, write_size, &label);
                }
            }
        }
    }
    xz_writer_expect_round_trip(&big, Options::default(), -1, "big");
    return;
}

fn xz_writer_expect_round_trip(source: &[u8], options: Options, write_size: i32, label: &str) {
    let mut sink: Vec<u8> = Vec::new();
    let mut xw: Writer<&mut Vec<u8>> = Writer::default();
    let init = writer_init(
        &mut xw,
        &mut sink,
        Level::Level_1,
        options,
        Compress_Options::default(),
    );
    assert_eq!(init, Ok(()), "{label}: init");
    let mut n: usize = 0;
    while n < source.len() {
        let mut size = source.len() - n;
        if write_size > 0 {
            if (write_size as usize) < size {
                size = write_size as usize;
            }
        } else if write_size < 0 {
            let r = 1 + (test_rand_next() as usize % 70_000);
            if r < size {
                size = r;
            }
        }
        let res = writer_write(&mut xw, &source[n..n + size]);
        assert_eq!(res, Ok(size), "{label}: write at {n}");
        n += size;
    }
    assert_eq!(writer_finish(&mut xw), Ok(()), "{label}: finish");
    let mut block = options.block_size;
    if block == 0 {
        let d = level_options(Level::Level_1).lzma2.dict_size as i64;
        block = 3 * d;
        if block < BLOCK_SIZE_MIN as i64 {
            block = BLOCK_SIZE_MIN as i64;
        }
    }
    let mut blocks = 0i64;
    if !source.is_empty() {
        if block < 0 {
            blocks = 1;
        } else {
            blocks = (source.len() as i64 + block - 1) / block;
        }
    }
    assert_eq!(
        xw.records.len() as i64,
        blocks,
        "{label}: {} blocks, want {blocks}",
        xw.records.len()
    );
    writer_destroy(&mut xw);
    let packed = sink;
    if !source.is_empty() {
        assert_eq!(
            packed[HEADER_SIZE + 1] & 0xC0,
            0,
            "{label}: block header has sizes"
        );
    }
    let mut want = Vec::new();
    let one_err = decompress_from_bytes(
        &mut want,
        &packed,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
    );
    assert!(
        one_err == Ok(()) && want[..] == *source,
        "{label}: one-shot {one_err:?}, {} of {} bytes",
        want.len(),
        source.len()
    );
    let out = xz_stream_decode(
        &packed,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
        true,
        -1,
    );
    assert!(
        out.1.is_none() && out.0[..] == *source,
        "{label}: stream {:?}, {} of {} bytes",
        out.1,
        out.0.len(),
        source.len()
    );
    return;
}

#[test]
fn test_xz_writer_errors() {
    let mut bad_filter = Options {
        filter_count: 1,
        ..Options::default()
    };
    bad_filter.filters[0] = Filter {
        id: Filter_ID::LZMA2,
        start_offset: 0,
        delta_distance: 0,
    };
    let checks: [(&str, Options, Compress_Options, Error); 5] = [
        (
            "count4",
            Options {
                filter_count: 4,
                ..Options::default()
            },
            Compress_Options::default(),
            xz_error(XZ_Error::Invalid_Filter_Chain),
        ),
        (
            "lzma2",
            bad_filter,
            Compress_Options::default(),
            xz_error(XZ_Error::Invalid_Filter_Chain),
        ),
        (
            "check",
            Options {
                check: Some(Check::Invalid),
                ..Options::default()
            },
            Compress_Options::default(),
            general_error(General_Error::Incompatible_Options),
        ),
        (
            "chunk",
            Options::default(),
            Compress_Options {
                chunk_size: -1,
                ..Compress_Options::default()
            },
            general_error(General_Error::Incompatible_Options),
        ),
        (
            "mem",
            Options::default(),
            Compress_Options {
                max_memory: 1024,
                ..Compress_Options::default()
            },
            general_error(General_Error::Memory_Limit_Exceeded),
        ),
    ];
    for check in checks {
        let mut sink_check: Vec<u8> = Vec::new();
        let mut xw_check: Writer<&mut Vec<u8>> = Writer::default();
        let err = writer_init(
            &mut xw_check,
            &mut sink_check,
            Level::Level_1,
            check.1,
            check.2,
        );
        assert_eq!(err, Err(check.3), "{}", check.0);
        writer_destroy(&mut xw_check);
        assert_eq!(sink_check.len(), 0, "{}", check.0);
    }
    {
        let mut sink2: Vec<u8> = Vec::new();
        let mut xw2: Writer<&mut Vec<u8>> = Writer::default();
        assert_eq!(
            writer_init(
                &mut xw2,
                &mut sink2,
                Level::Level_1,
                Options::default(),
                Compress_Options::default()
            ),
            Ok(())
        );
        assert_eq!(writer_write(&mut xw2, b"abc"), Ok(3));
        assert_eq!(writer_finish(&mut xw2), Ok(()));
        assert_eq!(writer_finish(&mut xw2), Ok(()));
        let res = writer_write(&mut xw2, b"d");
        assert_eq!(res, Err(io_error(Io_Error::Closed)));
        writer_destroy(&mut xw2);
        let out = xz_stream_decode(
            &sink2,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
            true,
            0,
        );
        assert_eq!(out.1, None);
        assert!(out.0 == b"abc");
    }

    let inputs = lzma_test_inputs();
    for limit in [0i64, 5, 12, 13, 40, 200] {
        let mut aw = Append_Writer {
            out: Vec::new(),
            fail_at: limit,
        };
        let mut xw3: Writer<&mut Append_Writer> = Writer::default();
        let err = writer_init(
            &mut xw3,
            &mut aw,
            Level::Level_1,
            Options::default(),
            Compress_Options::default(),
        );
        let mut final_err = err;
        if final_err.is_ok() {
            final_err = match writer_write(&mut xw3, &inputs.mixed[..]) {
                Ok(_) => writer_finish(&mut xw3),
                Err(e) => Err(e),
            };
            let again = writer_finish(&mut xw3);
            match &final_err {
                Ok(()) => assert_eq!(again, Ok(())),
                Err(e) => assert_eq!(again, Err(*e), "limit {limit}: error not kept"),
            }
            writer_destroy(&mut xw3);
        }
        match final_err {
            Err(e) => assert_eq!(e, io_error(Io_Error::Short_Write), "limit {limit}: {e:?}"),
            Ok(()) => panic!("limit {limit}: no error"),
        }
    }

    {
        let mut sink3: Vec<u8> = Vec::new();
        let mut xw4: Writer<&mut Vec<u8>> = Writer::default();
        let handler: Arc<dyn Progress_Handler> = Arc::new(Cancel_Progress);
        let mut opts = Compress_Options {
            progress_interval: 1,
            ..Compress_Options::default()
        };
        opts.progress = Some(handler);
        assert_eq!(
            writer_init(
                &mut xw4,
                &mut sink3,
                Level::Level_1,
                Options::default(),
                opts
            ),
            Ok(())
        );
        let mut err = writer_write(&mut xw4, &inputs.mixed[..]);
        while err.is_ok() {
            err = writer_write(&mut xw4, &inputs.mixed[..]);
        }
        assert_eq!(err, Err(general_error(General_Error::Canceled)));
        writer_destroy(&mut xw4);
    }
    return;
}

#[test]
fn test_xz_options_buffer() {
    let text = b"\x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin!";
    let mut sink: Vec<u8> = Vec::new();
    let mut xw: Writer<&mut Vec<u8>> = Writer::default();
    let err = writer_init(
        &mut xw,
        &mut sink,
        Level::Default,
        Options::default(),
        Compress_Options {
            buffer: Some(vec![0u8; 16]),
            ..Compress_Options::default()
        },
    );
    assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
    writer_destroy(&mut xw);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            text,
            Level::Default,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    for buffer_size in [16usize, 1 << 20] {
        let buffer = vec![0u8; buffer_size];
        let ctx = lzma_io::Context::init_context_from_slice(&packed);
        let mut r = Reader::default();
        let init = reader_init(
            &mut r,
            ctx,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                buffer: Some(buffer),
                ..Compress_Options::default()
            },
        );
        assert_eq!(init, Ok(()));
        let mut out = vec![0u8; 256];
        let mut n: usize = 0;
        let final_err: Error;
        loop {
            let res = reader_read(&mut r, &mut out[n..]);
            match res {
                Ok(k) => n += k,
                Err(err) => {
                    final_err = err;
                    break;
                }
            }
        }
        reader_destroy(&mut r);
        if buffer_size == 16 {
            assert_eq!(
                final_err,
                general_error(General_Error::Memory_Limit_Exceeded),
                "tiny buffer"
            );
        } else {
            assert_eq!(final_err, io_error(Io_Error::EOF), "1 MiB buffer");
            assert!(out[..n] == text[..]);
        }
    }
    return;
}

#[test]
fn test_xz_stream_concatenation_and_index() {
    let mut empty = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut empty,
            &[],
            Level::Default,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    let mut one = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut one,
            b"x",
            Level::Level_1,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    struct Case {
        parts: &'static [&'static str],
        pad: usize,
        tail: &'static [u8],
        err: Option<Error>,
        size: i64,
    }
    let cases = [
        Case {
            parts: &["one", "one"],
            pad: 0,
            tail: &[],
            err: None,
            size: 2,
        },
        Case {
            parts: &["one", "empty", "one"],
            pad: 8,
            tail: &[],
            err: None,
            size: 2,
        },
        Case {
            parts: &["one"],
            pad: 1024,
            tail: &[],
            err: None,
            size: 1,
        },
        Case {
            parts: &["one"],
            pad: 3,
            tail: &[],
            err: Some(xz_error(XZ_Error::Invalid_Padding)),
            size: -1,
        },
        Case {
            parts: &["one", "one"],
            pad: 5,
            tail: &[],
            err: Some(xz_error(XZ_Error::Invalid_Padding)),
            size: -1,
        },
        Case {
            parts: &["one"],
            pad: 4,
            tail: &[0x01],
            err: Some(xz_error(XZ_Error::Data_After_End)),
            size: -1,
        },
        Case {
            parts: &["one"],
            pad: 0,
            tail: &[0x5D, 0x00, 0x00, 0x80, 0x00],
            err: Some(xz_error(XZ_Error::Data_After_End)),
            size: -1,
        },
        Case {
            parts: &["one"],
            pad: 4,
            tail: &[0xFD, b'7', b'z'],
            err: Some(general_error(General_Error::Stream_Too_Short)),
            size: -1,
        },
    ];
    for ci in 0..cases.len() {
        let c = &cases[ci];
        let mut input = Vec::new();
        for part in c.parts {
            if *part == "one" {
                input.extend_from_slice(&one[..]);
            } else {
                input.extend_from_slice(&empty[..]);
            }
            let mut k: usize = 0;
            while k < c.pad {
                input.push(0);
                k += 1;
            }
        }
        input.extend_from_slice(c.tail);
        let mut out = Vec::new();
        let res = decompress_from_bytes(
            &mut out,
            &input,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        let got = match res {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        assert_eq!(got, c.err, "case {ci}: {:?}, want {:?}", got, c.err);
        if c.size >= 0 {
            assert_eq!(out.len() as i64, c.size, "case {ci}: {} bytes", out.len());
        }
    }
    let mut many = Vec::new();
    let mut k: usize = 0;
    while k < 10_000 {
        many.extend_from_slice(&empty[..]);
        k += 1;
    }
    let mut z: usize = 0;
    while z < 1 << 20 {
        many.push(0);
        z += 1;
    }
    many.extend_from_slice(&one[..]);
    let mut out = Vec::new();
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            &many,
            Decode_Flags::default(),
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(out.len(), 1);
    return;
}
