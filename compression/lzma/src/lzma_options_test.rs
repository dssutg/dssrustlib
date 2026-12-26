#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::context_test_helpers::*;
use crate::decompress::*;
use crate::errors::*;
use crate::io::*;
use crate::lzma_test::{lzma_test_decode_bytes, lzma_test_decode_out, Test_Lcg};
use std::sync::Arc;

fn lzma_test_pack(
    output: &mut Vec<u8>,
    input: &[u8],
    format: Lzma_Test_Format,
) -> (Result<Properties, Error>, Result<(), Error>) {
    let mut o = level_options(Level::Level_1);
    o.end_marker = true;
    match format {
        Lzma_Test_Format::Lzma => {
            let e = compress_to_dynamic(output, input, Level::Level_1, Compress_Options::default());
            return (Ok(Properties::default()), e);
        }
        Lzma_Test_Format::Raw => {
            let p = compress_raw_to_dynamic(output, input, o, Compress_Options::default());
            match p {
                Ok(p) => return (Ok(p), Ok(())),
                Err(e) => return (Err(e), Err(e)),
            }
        }
        Lzma_Test_Format::Lzma2 => {
            let p = compress_lzma2_to_dynamic(output, input, o, Compress_Options::default());
            match p {
                Ok(p) => return (Ok(p), Ok(())),
                Err(e) => return (Err(e), Err(e)),
            }
        }
    }
}

fn lzma_test_probs_memory(format: Lzma_Test_Format) -> i64 {
    let lc_lp: usize;
    if format == Lzma_Test_Format::Lzma2 {
        lc_lp = LZMA2_LCLP_MAX as usize;
    } else {
        lc_lp = 3;
    }
    return ((1984 + (0x300usize << lc_lp)) * 2) as i64;
}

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
        assert_eq!(c.total_in, total_in, "{label} call {i}: total_in");
        assert_eq!(c.total_out, total_out, "{label} call {i}: total_out");
        assert_eq!(c.member, "");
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
        assert_eq!(calls[i].bytes_in, first[i].bytes_in);
        assert_eq!(calls[i].bytes_out, first[i].bytes_out);
        i += 1;
    }
    return;
}

fn codec_progress_input_total(kind: usize, size: usize) -> i64 {
    if kind == 2 {
        return -1;
    }
    return size as i64;
}

#[test]
fn lzma_decode_options() {
    let interval: i64 = 10_000;
    let mut g = Test_Lcg { state: 0x4c5a4f50 };
    let text = g.text(30 * interval as usize);
    let log = Arc::new(Test_Progress_Log::new());
    let mut first: Vec<Progress> = Vec::new();
    let formats = [
        Lzma_Test_Format::Lzma,
        Lzma_Test_Format::Raw,
        Lzma_Test_Format::Lzma2,
    ];
    for format in formats {
        let mut packed = Vec::new();
        let pack = lzma_test_pack(&mut packed, &text, format);
        assert_eq!(pack.1, Ok(()));
        let props = match pack.0 {
            Ok(p) => p,
            Err(_) => Properties::default(),
        };
        first.clear();
        let mut kind: usize = 0;
        while kind < 4 {
            let mut input = packed.clone();
            let mut ctx = stream_test_context(kind, &mut input);
            let mut output = Vec::new();
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = lzma_test_decode_out(
                &mut ctx,
                &mut output,
                format,
                props,
                text.len() as i64,
                opts,
            );
            assert!(
                err == Ok(()) && output == text,
                "format {format:?} kind {kind}: {err:?}"
            );
            assert_eq!(
                log.call_count() as i64,
                30,
                "format {format:?} kind {kind}: {} calls",
                log.call_count()
            );
            let calls = log.calls();
            ppmd_progress_expect(
                "lzma",
                &calls,
                codec_progress_input_total(kind, packed.len()),
                text.len() as i64,
                packed.len() as i64,
                text.len() as i64,
            );
            let mut ci: usize = 0;
            while ci < calls.len() {
                assert_eq!(calls[ci].bytes_out, (ci as i64 + 1) * interval);
                ci += 1;
            }
            codec_progress_same("lzma", &mut first, &calls);
            kind += 1;
        }
        let mut output = Vec::new();
        let opts = progress_options(&log, Compress_Options::default());
        assert_eq!(
            lzma_test_decode_bytes(&mut output, &packed, format, props, -1, opts),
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
        let err = lzma_test_decode_bytes(&mut output, &packed, format, props, -1, opts);
        assert!(err == Err(general_error(General_Error::Canceled)) && log.call_count() == 2);
        assert!(output.len() <= text.len() && output[..] == text[..output.len()]);
        let mut input = packed.clone();
        let mut ctx = stream_test_context(2, &mut input);
        let opts = progress_options(
            &log,
            Compress_Options {
                progress_interval: interval,
                ..Compress_Options::default()
            },
        );
        let err = lzma_test_decode_out(&mut ctx, &mut output, format, props, -1, opts);
        assert!(err == Err(general_error(General_Error::Canceled)) && log.call_count() == 2);
        log.set_cancel_at(0);

        let mut kind: usize = 0;
        while kind < 4 {
            for expected in [-1i64, text.len() as i64] {
                for limit in [text.len() as i64 - 1, text.len() as i64] {
                    let mut input = packed.clone();
                    let mut ctx = stream_test_context(kind, &mut input);
                    let mut out = Vec::new();
                    let err = lzma_test_decode_out(
                        &mut ctx,
                        &mut out,
                        format,
                        props,
                        expected,
                        Compress_Options {
                            max_output_size: limit,
                            ..Compress_Options::default()
                        },
                    );
                    if limit < text.len() as i64 {
                        assert!(
                            err == Err(general_error(General_Error::Output_Too_Short))
                                && out.len() as i64 <= limit,
                            "format {format:?} kind {kind} limit {limit}: {err:?}"
                        );
                    } else {
                        assert!(err == Ok(()) && out == text);
                    }
                }
            }
            kind += 1;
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
            let mut output2 = Vec::new();
            let err = lzma_test_decode_bytes(&mut output2, &packed, format, props, -1, bad.clone());
            assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
            let mut input = packed.clone();
            let mut ctx = stream_test_context(1, &mut input);
            let err = lzma_test_decode_out(&mut ctx, &mut output2, format, props, -1, bad);
            assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
        }
        let need = lzma_test_probs_memory(format);
        let mut output3 = Vec::new();
        let err = lzma_test_decode_bytes(
            &mut output3,
            &packed,
            format,
            props,
            -1,
            Compress_Options {
                max_memory: need - 1,
                ..Compress_Options::default()
            },
        );
        assert_eq!(
            err,
            Err(general_error(General_Error::Memory_Limit_Exceeded)),
            "format {format:?} need {need}"
        );
        assert_eq!(
            lzma_test_decode_bytes(
                &mut output3,
                &packed,
                format,
                props,
                -1,
                Compress_Options {
                    max_memory: need,
                    ..Compress_Options::default()
                }
            ),
            Ok(())
        );
        assert!(output3 == text);
    }
    return;
}

#[test]
fn lzma2_append_options() {
    let interval: i64 = 10_000;
    let mut g = Test_Lcg { state: 0x4c5a4f53 };
    let text = g.text(30 * interval as usize);
    let mut packed = Vec::new();
    let pack = lzma_test_pack(&mut packed, &text, Lzma_Test_Format::Lzma2);
    assert_eq!(pack.1, Ok(()));
    let props = match pack.0 {
        Ok(p) => p,
        Err(_) => Properties::default(),
    };
    let log = Arc::new(Test_Progress_Log::new());
    let mut dec = LZMA2_Decoder::default();
    lzma2_decoder_init(&mut dec);
    let mut output = vec![b'a', b'b', b'c'];
    let opts = progress_options(
        &log,
        Compress_Options {
            progress_interval: interval,
            ..Compress_Options::default()
        },
    );
    let res = decompress_lzma2_append(
        &mut dec,
        &mut output,
        &packed,
        props.dict_size,
        text.len() as i64,
        opts,
    );
    assert_eq!(res, Ok(packed.len()));
    assert!(output[..3] == b"abc"[..] && output[3..] == text[..]);
    assert_eq!(log.call_count() as i64, 30);
    let calls = log.calls();
    ppmd_progress_expect(
        "lzma2 append",
        &calls,
        packed.len() as i64,
        3 + text.len() as i64,
        packed.len() as i64,
        3 + text.len() as i64,
    );
    let mut ci: usize = 0;
    while ci < calls.len() {
        assert_eq!(calls[ci].bytes_out, (ci as i64 + 1) * interval);
        ci += 1;
    }
    output.truncate(3);
    log.set_cancel_at(2);
    let opts = progress_options(
        &log,
        Compress_Options {
            progress_interval: interval,
            ..Compress_Options::default()
        },
    );
    let err = decompress_lzma2_append(&mut dec, &mut output, &packed, props.dict_size, -1, opts);
    assert!(err == Err(general_error(General_Error::Canceled)) && log.call_count() == 2);
    log.set_cancel_at(0);
    for expected in [-1i64, text.len() as i64] {
        output.truncate(3);
        let res = decompress_lzma2_append(
            &mut dec,
            &mut output,
            &packed,
            props.dict_size,
            expected,
            Compress_Options {
                max_output_size: 3 + text.len() as i64 - 1,
                ..Compress_Options::default()
            },
        );
        assert_eq!(res, Err(general_error(General_Error::Output_Too_Short)));
        assert!(output.len() < 3 + text.len());
        output.truncate(3);
        let res = decompress_lzma2_append(
            &mut dec,
            &mut output,
            &packed,
            props.dict_size,
            expected,
            Compress_Options {
                max_output_size: 3 + text.len() as i64,
                ..Compress_Options::default()
            },
        );
        assert_eq!(res, Ok(packed.len()));
        assert!(output[3..] == text[..]);
    }
    let res = decompress_lzma2_append(
        &mut dec,
        &mut output,
        &packed,
        props.dict_size,
        -1,
        Compress_Options {
            max_output_size: 2,
            ..Compress_Options::default()
        },
    );
    assert_eq!(res, Err(general_error(General_Error::Output_Too_Short)));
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
        output.truncate(3);
        let res = decompress_lzma2_append(&mut dec, &mut output, &packed, props.dict_size, -1, bad);
        assert_eq!(res, Err(general_error(General_Error::Incompatible_Options)));
    }
    let mut fresh = LZMA2_Decoder::default();
    lzma2_decoder_init(&mut fresh);
    output.clear();
    let need = lzma_test_probs_memory(Lzma_Test_Format::Lzma2);
    let res = decompress_lzma2_append(
        &mut fresh,
        &mut output,
        &packed,
        props.dict_size,
        -1,
        Compress_Options {
            max_memory: need - 1,
            ..Compress_Options::default()
        },
    );
    assert_eq!(
        res,
        Err(general_error(General_Error::Memory_Limit_Exceeded))
    );
    let res = decompress_lzma2_append(
        &mut fresh,
        &mut output,
        &packed,
        props.dict_size,
        -1,
        Compress_Options {
            max_memory: need,
            ..Compress_Options::default()
        },
    );
    assert_eq!(res, Ok(packed.len()));
    assert!(output == text);
    lzma2_decoder_destroy(&mut fresh);
    lzma2_decoder_destroy(&mut dec);
    return;
}

fn lzma_test_encode(
    output: &mut Vec<u8>,
    input: &[u8],
    format: Lzma_Test_Format,
    to_slice: bool,
    options: Compress_Options,
) -> Result<(), Error> {
    let o = level_options(Level::Level_1);
    if !to_slice {
        match format {
            Lzma_Test_Format::Lzma => {
                return compress_to_dynamic(output, input, Level::Level_1, options.clone())
            }
            Lzma_Test_Format::Raw => {
                match compress_raw_to_dynamic(output, input, o, options.clone()) {
                    Ok(_) => return Ok(()),
                    Err(e) => return Err(e),
                }
            }
            Lzma_Test_Format::Lzma2 => {
                match compress_lzma2_to_dynamic(output, input, o, options.clone()) {
                    Ok(_) => return Ok(()),
                    Err(e) => return Err(e),
                }
            }
        }
    }
    let mut buffer = vec![0u8; compress_bound(input.len() as i64) as usize];
    let res;
    match format {
        Lzma_Test_Format::Lzma => {
            res = compress_to_slice(&mut buffer, input, Level::Level_1, options)
        }
        Lzma_Test_Format::Raw => match compress_raw_to_slice(&mut buffer, input, o, options) {
            Ok(pair) => res = Ok(pair.0),
            Err(e) => res = Err(e),
        },
        Lzma_Test_Format::Lzma2 => match compress_lzma2_to_slice(&mut buffer, input, o, options) {
            Ok(pair) => res = Ok(pair.0),
            Err(e) => res = Err(e),
        },
    }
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
fn lzma_encode_options() {
    let interval: i64 = 100_000;
    let mut g = Test_Lcg { state: 0x4c5a4f51 };
    let text = g.text(1 << 20);
    let log = Arc::new(Test_Progress_Log::new());
    let mut first: Vec<Progress> = Vec::new();
    let formats = [
        Lzma_Test_Format::Lzma,
        Lzma_Test_Format::Raw,
        Lzma_Test_Format::Lzma2,
    ];
    for format in formats {
        let mut want = Vec::new();
        assert_eq!(
            lzma_test_encode(&mut want, &text, format, false, Compress_Options::default()),
            Ok(())
        );
        first.clear();
        for to_slice in [false, true] {
            let label = format!("lzma {format:?} encode, slice {to_slice}");
            let mut got = Vec::new();
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = lzma_test_encode(&mut got, &text, format, to_slice, opts);
            assert!(err == Ok(()) && got == want, "{label}: {err:?}");
            assert!(log.call_count() >= 2, "{label}: {} calls", log.call_count());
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
            let err = lzma_test_encode(&mut got, &text, format, to_slice, opts);
            assert!(
                err == Err(general_error(General_Error::Canceled))
                    && log.call_count() == 2
                    && got.is_empty(),
                "{label} cancel: {err:?}, {} calls, {} bytes",
                log.call_count(),
                got.len()
            );
            log.set_cancel_at(0);

            let err = lzma_test_encode(
                &mut got,
                &text,
                format,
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
            let err = lzma_test_encode(
                &mut got,
                &text,
                format,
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
                let err = lzma_test_encode(&mut got, &text, format, to_slice, bad);
                assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
            }
            let err = lzma_test_encode(
                &mut got,
                &text,
                format,
                to_slice,
                Compress_Options {
                    max_memory: 1 << 16,
                    ..Compress_Options::default()
                },
            );
            assert_eq!(
                err,
                Err(general_error(General_Error::Memory_Limit_Exceeded))
            );
        }
    }
    let o = level_options(Level::Level_1);
    let mut want = Vec::new();
    assert_eq!(
        compress_lzma2_to_dynamic(&mut want, &text, o, Compress_Options::default()).is_ok(),
        true
    );
    let mut got = vec![b'a', b'b', b'c'];
    let opts = progress_options(
        &log,
        Compress_Options {
            progress_interval: interval,
            ..Compress_Options::default()
        },
    );
    let res = compress_lzma2_append(&mut got, &text, o, opts);
    assert_eq!(res.is_ok(), true);
    assert!(got[..3] == b"abc"[..] && got[3..] == want[..]);
    let calls = log.calls();
    ppmd_progress_expect(
        "lzma2 append encode",
        &calls,
        text.len() as i64,
        -1,
        text.len() as i64,
        3 + want.len() as i64,
    );
    codec_progress_expect_last(
        "lzma2 append encode",
        &calls,
        text.len() as i64,
        3 + want.len() as i64,
    );
    got.truncate(3);
    let res = compress_lzma2_append(
        &mut got,
        &text,
        o,
        Compress_Options {
            max_output_size: 3 + want.len() as i64 - 1,
            ..Compress_Options::default()
        },
    );
    assert_eq!(res, Err(general_error(General_Error::Output_Too_Short)));
    assert!(got == b"abc");
    got.clear();
    got.extend_from_slice(b"abc");
    let res = compress_lzma2_append(
        &mut got,
        &text,
        o,
        Compress_Options {
            max_output_size: 3 + want.len() as i64,
            ..Compress_Options::default()
        },
    );
    assert_eq!(res.is_ok(), true);
    assert!(got[3..] == want[..]);
    let res = compress_lzma2_append(
        &mut got,
        &text,
        o,
        Compress_Options {
            max_output_size: 2,
            ..Compress_Options::default()
        },
    );
    assert_eq!(res, Err(general_error(General_Error::Output_Too_Short)));
    return;
}
