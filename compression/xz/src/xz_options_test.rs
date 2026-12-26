#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;
use crate::lzma::errors::*;
use crate::lzma::io::{Compress_Options, Progress};
use crate::xz_test::*;
use std::sync::Arc;

fn ppmd_progress_expect(
    label: &str,
    calls: &[Progress],
    total_in: i64,
    total_out: i64,
    max_in: i64,
    max_out: i64,
) {
    let mut prev_in: i64 = 0;
    let mut prev_out: i64 = 0;
    let mut i: usize = 0;
    while i < calls.len() {
        let c = &calls[i];
        assert_eq!(
            c.total_in, total_in,
            "{label} call {i}: total_in {}",
            c.total_in
        );
        assert_eq!(
            c.total_out, total_out,
            "{label} call {i}: total_out {}",
            c.total_out
        );
        assert_eq!(c.member, "", "{label} call {i}: member");
        assert_eq!(c.member_index, -1);
        assert_eq!(c.member_count, -1);
        assert_eq!(c.archive_in, 0);
        assert_eq!(c.archive_total_in, -1);
        assert!(
            c.bytes_in >= prev_in && c.bytes_out >= prev_out,
            "{label} call {i}: not monotonic"
        );
        assert!(
            c.bytes_in <= max_in && (max_out < 0 || c.bytes_out <= max_out),
            "{label} call {i}: past end"
        );
        prev_in = c.bytes_in;
        prev_out = c.bytes_out;
        i += 1;
    }
    return;
}

fn codec_progress_expect_last(label: &str, calls: &[Progress], bytes_in: i64, bytes_out: i64) {
    assert!(calls.len() > 0, "{label}: no calls");
    let last = &calls[calls.len() - 1];
    assert_eq!(last.bytes_in, bytes_in, "{label}: last bytes_in");
    assert_eq!(last.bytes_out, bytes_out, "{label}: last bytes_out");
    return;
}

fn codec_progress_expect_spacing(label: &str, calls: &[Progress], interval: i64) {
    let mut prev: i64 = 0;
    let mut i: usize = 0;
    while i < calls.len() {
        let at = calls[i].bytes_in;
        assert!(
            at - prev >= interval,
            "{label} call {i}: {at} after {prev}, want {interval} apart"
        );
        prev = at;
        i += 1;
    }
    return;
}

fn codec_progress_same(label: &str, first: &mut Vec<Progress>, calls: &[Progress]) {
    if first.is_empty() {
        first.extend_from_slice(calls);
        return;
    }
    assert_eq!(
        calls.len(),
        first.len(),
        "{label}: {} calls, want {}",
        calls.len(),
        first.len()
    );
    let mut i: usize = 0;
    while i < calls.len() && i < first.len() {
        assert_eq!(calls[i].bytes_in, first[i].bytes_in, "{label} call {i}");
        assert_eq!(calls[i].bytes_out, first[i].bytes_out, "{label} call {i}");
        i += 1;
    }
    return;
}

#[test]
fn test_xz_decode_options() {
    let interval: i64 = 10_000;
    let mut g = Test_Lcg { state: 0x787a4f50 };
    let text = g.text(30 * interval as usize);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &text,
            Level::Level_1,
            Options {
                block_size: 100_000,
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    let log = Arc::new(Test_Progress_Log::new());
    let mut first: Vec<Progress> = Vec::new();
    for kind in stream_kinds() {
        for expected in [-1i64, text.len() as i64] {
            let mut ctx = stream_test_context(&kind, &packed);
            let mut output = Vec::new();
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = decompress_from_context(
                &mut ctx,
                &mut output,
                Decode_Flags::default(),
                expected,
                opts,
            );
            assert_eq!(err, Ok(()), "expected {expected}");
            assert!(output == text);
            assert_eq!(log.call_count() as i64, 30);
            let calls = log.calls();
            ppmd_progress_expect(
                "xz progress",
                &calls,
                packed.len() as i64,
                expected,
                packed.len() as i64,
                text.len() as i64,
            );
            let mut ci: usize = 0;
            while ci < calls.len() {
                assert_eq!(calls[ci].bytes_out, (ci as i64 + 1) * interval);
                ci += 1;
            }
            codec_progress_same("xz progress", &mut first, &calls);
        }
    }
    let mut output = Vec::new();
    let opts = progress_options(&log, Compress_Options::default());
    assert_eq!(
        decompress_from_bytes(&mut output, &packed, Decode_Flags::default(), -1, opts),
        Ok(())
    );
    assert_eq!(log.call_count(), 0);
    log.set_cancel_at(2);
    let opts = progress_options(
        &log,
        Compress_Options {
            progress_interval: interval,
            ..Compress_Options::default()
        },
    );
    let err = decompress_from_bytes(&mut output, &packed, Decode_Flags::default(), -1, opts);
    assert_eq!(err, Err(general_error(General_Error::Canceled)));
    assert_eq!(log.call_count(), 2);
    let mut ctx = stream_test_context(&Stream_Kind::One_Byte_No_Seek, &packed);
    let opts = progress_options(
        &log,
        Compress_Options {
            progress_interval: interval,
            ..Compress_Options::default()
        },
    );
    let err = decompress_from_context(&mut ctx, &mut output, Decode_Flags::default(), -1, opts);
    assert_eq!(err, Err(general_error(General_Error::Canceled)));
    assert_eq!(log.call_count(), 2);
    log.set_cancel_at(0);

    for kind in stream_kinds() {
        for expected in [-1i64, text.len() as i64] {
            for limit in [text.len() as i64 - 1, text.len() as i64] {
                let mut ctx = stream_test_context(&kind, &packed);
                let mut out = Vec::new();
                let err = decompress_from_context(
                    &mut ctx,
                    &mut out,
                    Decode_Flags::default(),
                    expected,
                    Compress_Options {
                        max_output_size: limit,
                        ..Compress_Options::default()
                    },
                );
                if limit < text.len() as i64 {
                    assert_eq!(err, Err(general_error(General_Error::Output_Too_Short)));
                    assert!(out.len() as i64 <= limit);
                } else {
                    assert_eq!(err, Ok(()));
                    assert!(out == text);
                }
            }
        }
        let bad_options = [
            Compress_Options {
                max_output_size: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                max_memory: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                chunk_size: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                progress_interval: -1,
                ..Compress_Options::default()
            },
        ];
        for bad in bad_options {
            let mut ctx = stream_test_context(&kind, &packed);
            let mut out = Vec::new();
            let err = decompress_from_context(&mut ctx, &mut out, Decode_Flags::default(), -1, bad);
            assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
        }
        let buffered = match kind {
            Stream_Kind::Memory => 0i64,
            Stream_Kind::Bytes_Reader => packed.len() as i64,
            Stream_Kind::One_Byte_No_Seek => packed.len() as i64,
            Stream_Kind::Odd_Chunks_Seekable => packed.len() as i64,
        };
        let need = ((1984 + (0x300i64 << 4)) * 2) as i64;
        for memory in [buffered + need - 1, buffered + need] {
            let mut ctx = stream_test_context(&kind, &packed);
            let mut out = Vec::new();
            let err = decompress_from_context(
                &mut ctx,
                &mut out,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    max_memory: memory,
                    ..Compress_Options::default()
                },
            );
            if memory < buffered + need {
                assert_eq!(
                    err,
                    Err(general_error(General_Error::Memory_Limit_Exceeded)),
                    "memory {memory}"
                );
            } else {
                assert_eq!(err, Ok(()), "memory {memory}");
                assert!(out == text);
            }
        }
    }
    return;
}

fn xz_test_encode(
    output: &mut Vec<u8>,
    input: &[u8],
    xz_options: Options,
    to_slice: bool,
    options: Compress_Options,
) -> Result<(), Error> {
    if !to_slice {
        return compress_to_dynamic(output, input, Level::Level_1, xz_options, options);
    }
    let bound = compress_bound(input.len() as i64, Level::Level_1, xz_options);
    let mut buffer = vec![0u8; bound as usize];
    let res = compress_to_slice(&mut buffer, input, Level::Level_1, xz_options, options);
    output.clear();
    match res {
        Ok(n) => {
            output.extend_from_slice(&buffer[..n]);
            return Ok(());
        }
        Err(e) => return Err(e),
    }
}

#[test]
fn test_xz_encode_limits() {
    let interval: i64 = 100_000;
    let mut g = Test_Lcg { state: 0x787a4f51 };
    let text = g.text(1 << 20);
    let log = Arc::new(Test_Progress_Log::new());
    let mut first: Vec<Progress> = Vec::new();
    let filtered_default = Options {
        block_size: 300_000,
        filter_count: 1,
        filters: [
            Filter {
                id: Filter_ID::X86,
                start_offset: 0,
                delta_distance: 0,
            },
            Filter::default(),
            Filter::default(),
        ],
        ..Options::default()
    };
    let options_list = [
        Options {
            block_size: 300_000,
            ..Options::default()
        },
        filtered_default,
    ];
    for oi in 0..options_list.len() {
        let xz_options = options_list[oi];
        let mut want = Vec::new();
        assert_eq!(
            compress_to_dynamic(
                &mut want,
                &text,
                Level::Level_1,
                xz_options,
                Compress_Options::default()
            ),
            Ok(())
        );
        first.clear();
        for to_slice in [false, true] {
            let label = format!(
                "xz encode, {} filters, slice {to_slice}",
                xz_options.filter_count
            );
            let mut got = Vec::new();
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = xz_test_encode(&mut got, &text, xz_options, to_slice, opts);
            assert!(err == Ok(()) && got == want, "{label}: {err:?}");
            assert!(log.call_count() >= 4, "{label}: {} calls", log.call_count());
            let calls = log.calls();
            ppmd_progress_expect(
                &label,
                &calls,
                text.len() as i64,
                -1,
                text.len() as i64,
                want.len() as i64,
            );
            if calls.len() > 1 {
                codec_progress_expect_spacing(&label, &calls[..calls.len() - 1], interval);
            }
            codec_progress_expect_last(&label, &calls, text.len() as i64, want.len() as i64);
            codec_progress_same(&label, &mut first, &calls);

            log.set_cancel_at(2);
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = xz_test_encode(&mut got, &text, xz_options, to_slice, opts);
            assert!(
                err == Err(general_error(General_Error::Canceled))
                    && log.call_count() == 2
                    && got.is_empty(),
                "{label} cancel: {err:?}, {} calls, {} bytes",
                log.call_count(),
                got.len()
            );
            log.set_cancel_at(0);

            let err = xz_test_encode(
                &mut got,
                &text,
                xz_options,
                to_slice,
                Compress_Options {
                    max_output_size: want.len() as i64 - 1,
                    ..Compress_Options::default()
                },
            );
            assert!(
                err == Err(general_error(General_Error::Output_Too_Short)) && got.is_empty(),
                "{label} limit: {err:?}, {} bytes",
                got.len()
            );
            let err = xz_test_encode(
                &mut got,
                &text,
                xz_options,
                to_slice,
                Compress_Options {
                    max_output_size: want.len() as i64,
                    ..Compress_Options::default()
                },
            );
            assert!(err == Ok(()) && got == want, "{label} at limit: {err:?}");

            let bad_options = [
                Compress_Options {
                    max_output_size: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    max_memory: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    chunk_size: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    progress_interval: -1,
                    ..Compress_Options::default()
                },
            ];
            for bad in bad_options {
                let err = xz_test_encode(&mut got, &text, xz_options, to_slice, bad.clone());
                assert_eq!(
                    err,
                    Err(general_error(General_Error::Incompatible_Options)),
                    "{label} {bad:?}"
                );
            }
            let err = xz_test_encode(
                &mut got,
                &text,
                xz_options,
                to_slice,
                Compress_Options {
                    max_memory: 1,
                    ..Compress_Options::default()
                },
            );
            assert_eq!(
                err,
                Err(general_error(General_Error::Memory_Limit_Exceeded)),
                "{label} memory 1"
            );
            if xz_options.filter_count > 0 {
                let err = xz_test_encode(
                    &mut got,
                    &text,
                    xz_options,
                    to_slice,
                    Compress_Options {
                        max_memory: xz_options.block_size - 1,
                        ..Compress_Options::default()
                    },
                );
                assert_eq!(
                    err,
                    Err(general_error(General_Error::Memory_Limit_Exceeded)),
                    "{label} scratch memory"
                );
            }
        }
    }
    return;
}
