use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use crate::writer::*;
use std::vec::Vec;

const DEFLATE_PROGRESS_SIZE: usize = 70_000;
const DEFLATE_PROGRESS_STREAM_SIZE: usize = 300_000;
const DEFLATE_PROGRESS_CHUNK: usize = 65536;
const CODEC_LIMIT_STEPS: [isize; 10] = [1000, 34, 21, 13, 8, 5, 3, 2, 1, 0];

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
}

impl Progress_Proc for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

impl Progress_Log {
    fn new() -> Progress_Log {
        return Progress_Log {
            calls: Vec::new(),
            cancel_at: 0,
        };
    }
    fn clear(&mut self) {
        self.calls.clear();
        return;
    }
}

fn progress_options<'a>(
    log: &'a mut Progress_Log,
    max_output_size: isize,
    max_memory: isize,
    chunk_size: isize,
    progress_interval: isize,
) -> Options<'a> {
    log.clear();
    return Options {
        max_output_size: max_output_size,
        max_memory: max_memory,
        chunk_size: chunk_size,
        buffer: Vec::new(),
        progress: Some(log),
        progress_interval: progress_interval,
    };
}

fn ppmd_progress_expect(
    label: &str,
    calls: &[Progress],
    total_in: i64,
    total_out: i64,
    max_in: i64,
    max_out: i64,
) {
    let mut prev = Progress::default();
    let mut i = 0;
    while i < calls.len() {
        let c = &calls[i];
        assert!(
            c.total_in == total_in && c.total_out == total_out,
            "{} call {}: totals {}, {}, want {}, {}",
            label,
            i,
            c.total_in,
            c.total_out,
            total_in,
            total_out
        );
        assert!(
            c.member.is_empty()
                && c.member_index == -1
                && c.member_count == -1
                && c.archive_in == 0
                && c.archive_total_in == -1,
            "{} call {}: archive fields {:?}",
            label,
            i,
            c
        );
        assert!(
            c.bytes_in >= prev.bytes_in && c.bytes_out >= prev.bytes_out,
            "{} call {}: not monotonic",
            label,
            i
        );
        assert!(
            c.bytes_in <= max_in && (max_out < 0 || c.bytes_out <= max_out),
            "{} call {}: past the end",
            label,
            i
        );
        prev = c.clone();
        i += 1;
    }
    return;
}

fn codec_progress_expect_last(label: &str, calls: &[Progress], bytes_in: i64, bytes_out: i64) {
    assert!(calls.len() > 0, "{}: no calls", label);
    let last = &calls[calls.len() - 1];
    assert!(
        last.bytes_in == bytes_in && last.bytes_out == bytes_out,
        "{}: last call {:?}, want {} in, {} out",
        label,
        last,
        bytes_in,
        bytes_out
    );
    return;
}

fn codec_progress_input_total(kind: Stream_Kind, size: usize) -> i64 {
    if kind == Stream_Kind::One_Byte_No_Seek {
        return -1;
    }
    return size as i64;
}

fn codec_progress_expect_steps(label: &str, calls: &[Progress], step: i64) {
    let mut prev: i64 = 0;
    let mut i = 0;
    while i < calls.len() {
        let c = &calls[i];
        assert!(
            c.bytes_out > prev && c.bytes_out - prev <= step,
            "{} call {}: {} after {}, want at most {} apart",
            label,
            i,
            c.bytes_out,
            prev,
            step
        );
        prev = c.bytes_out;
        i += 1;
    }
    return;
}

fn codec_progress_same(label: &str, first: &mut Vec<Progress>, calls: &[Progress]) {
    if first.is_empty() {
        first.extend_from_slice(calls);
        return;
    }
    assert!(
        calls.len() == first.len(),
        "{}: {} calls, want {}",
        label,
        calls.len(),
        first.len()
    );
    let mut i = 0;
    while i < calls.len() && i < first.len() {
        assert!(
            calls[i].bytes_in == first[i].bytes_in && calls[i].bytes_out == first[i].bytes_out,
            "{} call {}: {:?}, want {:?}",
            label,
            i,
            calls[i],
            first[i]
        );
        i += 1;
    }
    return;
}

fn deflate_progress_pack(
    output: &mut Vec<u8>,
    input: &[u8],
    format: Format,
    level: Deflate_Level,
    options: Options,
) -> Result<(), Error> {
    match format {
        Format::Raw => return compress_raw(output, input, level, options, Strategy::Default),
        Format::Zlib => return compress_zlib(output, input, level, options, Strategy::Default),
        Format::Gzip => return compress_gzip(output, input, level, options, Strategy::Default),
        Format::Raw64 => return compress_raw64(output, input, level, options, Strategy::Default),
    }
}

fn deflate_progress_pack_slice(
    s: &mut Deflate,
    s64: &mut Deflate64,
    output: &mut [u8],
    input: &[u8],
    format: Format,
    level: Deflate_Level,
    options: Options,
) -> (usize, Result<(), Error>) {
    let result = match format {
        Format::Raw => compress_raw_to_slice(s, output, input, level, options, Strategy::Default),
        Format::Zlib => compress_zlib_to_slice(s, output, input, level, options, Strategy::Default),
        Format::Gzip => compress_gzip_to_slice(s, output, input, level, options, Strategy::Default),
        Format::Raw64 => {
            compress_raw64_to_slice(s64, output, input, level, options, Strategy::Default)
        }
    };
    match result {
        Ok(n) => return (n, Ok(())),
        Err(err) => return (0, Err(err)),
    }
}

fn deflate_progress_unpack(
    ctx: &mut Context,
    format: Format,
    expected: isize,
    options: Options,
) -> Result<(), Error> {
    match format {
        Format::Raw => return decompress_raw_from_context(ctx, expected, options),
        Format::Zlib => return decompress_zlib_from_context(ctx, expected, options),
        Format::Gzip => return decompress_gzip_from_context(ctx, expected, options),
        Format::Raw64 => return decompress_raw64_from_context(ctx, expected, options),
    }
}

fn deflate_progress_to_writer(
    w: &mut dyn Stream,
    ctx: &mut Context,
    format: Format,
    expected: isize,
    options: Options,
) -> Result<(), Error> {
    match format {
        Format::Raw => return decompress_raw_to_writer(w, ctx, expected, options),
        Format::Zlib => return decompress_zlib_to_writer(w, ctx, expected, options),
        Format::Gzip => return decompress_gzip_to_writer(w, ctx, expected, options),
        Format::Raw64 => return decompress_raw64_to_writer(w, ctx, expected, options),
    }
}

#[test]
fn deflate_progress_encode() {
    let mut state: u64 = 0xdef1;
    let text = lcg_text(&mut state, DEFLATE_PROGRESS_SIZE);
    let blocks = (text.len() + DEFLATE_BLOCK_MAX as usize - 1) / DEFLATE_BLOCK_MAX as usize;
    let mut log = Progress_Log::new();
    let mut s = Deflate::default();
    let mut s64 = Deflate64::default();
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        for level in [
            Deflate_Level::Stored,
            Deflate_Level::Level_1,
            Deflate_Level::Level_6,
            Deflate_Level::Level_10,
        ] {
            let label = format!("deflate {:?} {:?} memory encode", format, level);
            let mut packed = Vec::new();
            assert!(
                deflate_progress_pack(&mut packed, &text, format, level, Options::default())
                    .is_ok()
            );
            let mut got = Vec::new();
            {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                assert!(deflate_progress_pack(&mut got, &text, format, level, options).is_ok());
            }
            assert_eq!(got, packed, "{}: output differs", label);
            assert_eq!(
                log.calls.len(),
                blocks,
                "{}: {} calls, want {}",
                label,
                log.calls.len(),
                blocks
            );
            ppmd_progress_expect(
                &label,
                &log.calls,
                text.len() as i64,
                -1,
                text.len() as i64,
                packed.len() as i64,
            );
            let mut i = 0;
            while i < log.calls.len() - 1 {
                assert_eq!(
                    log.calls[i].bytes_in,
                    (i + 1) as i64 * DEFLATE_BLOCK_MAX as i64,
                    "{} call {}: {} bytes in",
                    label,
                    i,
                    log.calls[i].bytes_in
                );
                i += 1;
            }
            codec_progress_expect_last(&label, &log.calls, text.len() as i64, packed.len() as i64);
            {
                let options = progress_options(&mut log, 0, 0, 0, 0);
                assert!(deflate_progress_pack(&mut got, &text, format, level, options).is_ok());
            }
            assert_eq!(
                log.calls.len(),
                1,
                "{} default interval: {} calls",
                label,
                log.calls.len()
            );
            let mut slice = vec![0u8; packed.len()];
            {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                let (n, err) = deflate_progress_pack_slice(
                    &mut s, &mut s64, &mut slice, &text, format, level, options,
                );
                assert!(
                    err.is_ok() && n == packed.len() && slice[..n] == packed[..],
                    "{} slice: {:?}, {}",
                    label,
                    err,
                    n
                );
            }
            assert_eq!(
                log.calls.len(),
                blocks,
                "{} slice: {} calls, want {}",
                label,
                log.calls.len(),
                blocks
            );
            log.cancel_at = 2;
            {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                assert_eq!(
                    deflate_progress_pack(&mut got, &text, format, level, options),
                    Err(Error::General(General_Error::Canceled))
                );
            }
            assert_eq!(got.len(), 0);
            assert_eq!(log.calls.len(), 2);
            {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                let (_n, err) = deflate_progress_pack_slice(
                    &mut s, &mut s64, &mut slice, &text, format, level, options,
                );
                assert_eq!(err, Err(Error::General(General_Error::Canceled)));
            }
            log.cancel_at = 0;
        }
        let mut got = Vec::new();
        let mut buffer = vec![0u8; 1 << 20];
        {
            let options = progress_options(&mut log, 0, 0, 0, -1);
            assert_eq!(
                deflate_progress_pack(&mut got, &text, format, Deflate_Level::Level_1, options),
                Err(Error::General(General_Error::Incompatible_Options))
            );
        }
        {
            let options = progress_options(&mut log, -1, 0, 0, 0);
            assert_eq!(
                deflate_progress_pack(&mut got, &text, format, Deflate_Level::Level_1, options),
                Err(Error::General(General_Error::Incompatible_Options))
            );
        }
        {
            let options = progress_options(&mut log, 0, 1000, 0, 0);
            assert_eq!(
                deflate_progress_pack(&mut got, &text, format, Deflate_Level::Level_1, options),
                Err(Error::General(General_Error::Memory_Limit_Exceeded))
            );
        }
        {
            let options = progress_options(&mut log, 0, 0, 0, -1);
            let (_n, err) = deflate_progress_pack_slice(
                &mut s,
                &mut s64,
                &mut buffer,
                &text,
                format,
                Deflate_Level::Level_1,
                options,
            );
            assert_eq!(
                err,
                Err(Error::General(General_Error::Incompatible_Options))
            );
        }
        {
            let options = progress_options(&mut log, 0, -1, 0, 0);
            let (_n, err) = deflate_progress_pack_slice(
                &mut s,
                &mut s64,
                &mut buffer,
                &text,
                format,
                Deflate_Level::Level_1,
                options,
            );
            assert_eq!(
                err,
                Err(Error::General(General_Error::Incompatible_Options))
            );
        }
    }
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        let label = format!("deflate {:?} writer encode", format);
        let mut packed = Vec::new();
        assert!(deflate_progress_pack(
            &mut packed,
            &text,
            format,
            Deflate_Level::Level_6,
            Options::default()
        )
        .is_ok());
        let mut got = Vec::new();
        let result = {
            let options = progress_options(&mut log, 0, 0, 0, 0);
            deflate_progress_writer_pack(&text, format, options, &mut got)
        };
        assert!(result.is_ok(), "{}: {:?}", label, result);
        assert_eq!(got, packed, "{}: output differs", label);
        assert_eq!(
            log.calls.len(),
            blocks,
            "{}: {} calls, want {}",
            label,
            log.calls.len(),
            blocks
        );
        ppmd_progress_expect(
            &label,
            &log.calls,
            -1,
            -1,
            text.len() as i64,
            packed.len() as i64,
        );
        let mut i = 0;
        while i < log.calls.len() - 1 {
            assert_eq!(
                log.calls[i].bytes_in,
                (i + 1) as i64 * DEFLATE_BLOCK_MAX as i64,
                "{} call {}: {} bytes in",
                label,
                i,
                log.calls[i].bytes_in
            );
            i += 1;
        }
        codec_progress_expect_last(&label, &log.calls, text.len() as i64, packed.len() as i64);
        got.clear();
        log.cancel_at = 2;
        let result = {
            let options = progress_options(&mut log, 0, 0, 0, 0);
            deflate_progress_writer_pack(&text, format, options, &mut got)
        };
        assert_eq!(result, Err(Error::General(General_Error::Canceled)));
        assert_eq!(log.calls.len(), 2);
        if log.calls.len() == 2 {
            assert_eq!(got.len() as i64, log.calls[1].bytes_out);
        }
        log.cancel_at = 0;
        let mut sink = Vec::new();
        let mut aw = Append_Writer {
            out: &mut sink,
            fail_at: -1,
        };
        let options = progress_options(&mut log, 0, 0, 0, -1);
        let init = writer_init(
            &mut aw,
            format,
            Deflate_Level::Level_1,
            options,
            Strategy::Default,
        );
        assert!(is_general_error(&init, General_Error::Incompatible_Options));
    }
    return;
}

fn deflate_progress_writer_pack(
    input: &[u8],
    format: Format,
    options: Options,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    let mut aw = Append_Writer {
        out: output,
        fail_at: -1,
    };
    let mut dw = match writer_init(
        &mut aw,
        format,
        Deflate_Level::Level_6,
        options,
        Strategy::Default,
    ) {
        Ok(w) => w,
        Err(err) => return Err(err),
    };
    let mut pos = 0;
    while pos < input.len() {
        let end = if pos + 3000 < input.len() {
            pos + 3000
        } else {
            input.len()
        };
        match writer_write(&mut dw, &input[pos..end]) {
            Ok(_) => {}
            Err(err) => {
                writer_destroy(&mut dw);
                return Err(err);
            }
        }
        pos = end;
    }
    let result = writer_finish(&mut dw);
    writer_destroy(&mut dw);
    return result;
}

#[test]
fn deflate_progress_decode() {
    let mut state: u64 = 0xdef2;
    let text = lcg_text(&mut state, DEFLATE_PROGRESS_SIZE);
    let blocks = (text.len() + DEFLATE_BLOCK_MAX as usize - 1) / DEFLATE_BLOCK_MAX as usize;
    let mut log = Progress_Log::new();
    let mut first: Vec<Progress> = Vec::new();
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        let mut packed = Vec::new();
        assert!(deflate_progress_pack(
            &mut packed,
            &text,
            format,
            Deflate_Level::Level_6,
            Options::default()
        )
        .is_ok());
        first.clear();
        for kind in STREAM_KINDS {
            let mut ctx = stream_test_context(kind, &packed);
            let result = {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                deflate_progress_unpack(&mut ctx, format, text.len() as isize, options)
            };
            let label = format!("inflate {:?} memory decode {:?}", format, kind);
            assert!(
                result.is_ok() && ctx.output_bytes() == &text[..],
                "{}: {:?}",
                label,
                result
            );
            assert_eq!(
                log.calls.len(),
                blocks,
                "{}: {} calls, want {}",
                label,
                log.calls.len(),
                blocks
            );
            ppmd_progress_expect(
                &label,
                &log.calls,
                codec_progress_input_total(kind, packed.len()),
                text.len() as i64,
                packed.len() as i64,
                text.len() as i64,
            );
            codec_progress_expect_last(&label, &log.calls, packed.len() as i64, text.len() as i64);
            codec_progress_same(&label, &mut first, &log.calls);
            destroy_context(&mut ctx);
        }
        {
            let label = format!("inflate {:?} memory decode", format);
            let mut ctx = init_context_from_slice(&packed);
            let result = {
                let options = progress_options(&mut log, 0, 0, 0, 0);
                deflate_progress_unpack(&mut ctx, format, text.len() as isize, options)
            };
            assert!(result.is_ok());
            assert_eq!(
                log.calls.len(),
                0,
                "{} default interval: {} calls",
                label,
                log.calls.len()
            );
            destroy_context(&mut ctx);
        }
        {
            let mut ctx = init_context_from_slice(&packed);
            log.cancel_at = 2;
            let result = {
                let options = progress_options(&mut log, 0, 0, 0, 1);
                deflate_progress_unpack(&mut ctx, format, text.len() as isize, options)
            };
            assert_eq!(result, Err(Error::General(General_Error::Canceled)));
            assert_eq!(log.calls.len(), 2);
            if log.calls.len() == 2 {
                assert_eq!(ctx.output_bytes().len() as i64, log.calls[1].bytes_out);
                assert_eq!(&ctx.output_bytes()[..], &text[..ctx.output_bytes().len()]);
            }
            log.cancel_at = 0;
            destroy_context(&mut ctx);
        }
        {
            let mut ctx = init_context_from_slice(&packed);
            let options = progress_options(&mut log, 0, 0, 0, -1);
            assert_eq!(
                deflate_progress_unpack(&mut ctx, format, text.len() as isize, options),
                Err(Error::General(General_Error::Incompatible_Options))
            );
            destroy_context(&mut ctx);
        }
    }
    return;
}

#[test]
fn deflate_progress_stream_decode() {
    let mut state: u64 = 0xdef3;
    let text = lcg_text(&mut state, DEFLATE_PROGRESS_STREAM_SIZE);
    let mut log = Progress_Log::new();
    let mut first: Vec<Progress> = Vec::new();
    let step: i64 = (DEFLATE_PROGRESS_CHUNK
        + DEFLATE64_WINDOW_SIZE as usize
        + DEFLATE64_MATCH_MAX as usize
        + INFLATE_COPY_MARGIN as usize) as i64;
    for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
        let mut packed = Vec::new();
        assert!(deflate_progress_pack(
            &mut packed,
            &text,
            format,
            Deflate_Level::Level_6,
            Options::default()
        )
        .is_ok());
        let mut source = Vec::new();
        let mut want = Vec::new();
        let copies = if format == Format::Gzip { 2 } else { 1 };
        let mut c = 0;
        while c < copies {
            source.extend_from_slice(&packed);
            want.extend_from_slice(&text);
            c += 1;
        }
        first.clear();
        for kind in STREAM_KINDS {
            let mut ctx = stream_test_context(kind, &source);
            let mut output = Vec::new();
            let mut aw = Append_Writer {
                out: &mut output,
                fail_at: -1,
            };
            let result = {
                let options = progress_options(&mut log, 0, 0, DEFLATE_PROGRESS_CHUNK as isize, 0);
                deflate_progress_to_writer(&mut aw, &mut ctx, format, -1, options)
            };
            let label = format!("inflate {:?} writer decode {:?}", format, kind);
            assert!(result.is_ok() && output == want, "{}: {:?}", label, result);
            assert!(
                log.calls.len() as i64 >= want.len() as i64 / step,
                "{}: {} calls",
                label,
                log.calls.len()
            );
            ppmd_progress_expect(
                &label,
                &log.calls,
                codec_progress_input_total(kind, source.len()),
                -1,
                source.len() as i64,
                want.len() as i64,
            );
            codec_progress_expect_steps(&label, &log.calls, step);
            codec_progress_expect_last(&label, &log.calls, source.len() as i64, want.len() as i64);
            codec_progress_same(&label, &mut first, &log.calls);
            destroy_context(&mut ctx);
        }
        {
            let label = format!("inflate {:?} writer decode", format);
            let mut output = Vec::new();
            let mut ctx = init_context_from_slice(&packed);
            let mut aw = Append_Writer {
                out: &mut output,
                fail_at: -1,
            };
            log.cancel_at = 2;
            let result = {
                let options = progress_options(&mut log, 0, 0, DEFLATE_PROGRESS_CHUNK as isize, 0);
                deflate_progress_to_writer(&mut aw, &mut ctx, format, text.len() as isize, options)
            };
            assert_eq!(result, Err(Error::General(General_Error::Canceled)));
            assert_eq!(log.calls.len(), 2);
            if log.calls.len() == 2 {
                assert_eq!(output.len() as i64, log.calls[1].bytes_out);
                assert_eq!(
                    log.calls[1].total_out,
                    text.len() as i64,
                    "{} total_out",
                    label
                );
            }
            log.cancel_at = 0;
            destroy_context(&mut ctx);
        }
        {
            let mut output = Vec::new();
            let mut ctx = init_context_from_slice(&packed);
            let mut aw = Append_Writer {
                out: &mut output,
                fail_at: -1,
            };
            let options = progress_options(&mut log, 0, 0, 0, -1);
            assert_eq!(
                deflate_progress_to_writer(&mut aw, &mut ctx, format, -1, options),
                Err(Error::General(General_Error::Incompatible_Options))
            );
            destroy_context(&mut ctx);
        }
        {
            let label = format!("inflate {:?} reader", format);
            let mut ctx = init_context_from_slice(&packed);
            let options = progress_options(&mut log, 0, 0, 0, 0);
            let mut r = reader_init(&mut ctx, format, -1, options).unwrap();
            let mut total = 0usize;
            let mut buffer = [0u8; 3000];
            loop {
                let (n, err) = reader_read(&mut r, &mut buffer);
                total += n;
                match err {
                    None => {}
                    Some(value) => match value {
                        Error::Io(io_err) => {
                            if io_err == IoError::EOF {
                                break;
                            }
                            panic!("{}: {:?}", label, Error::Io(io_err));
                        }
                        Error::General(_) => panic!("{}: {:?}", label, value),
                        Error::Deflate(_) => panic!("{}: {:?}", label, value),
                        Error::ZLIB(_) => panic!("{}: {:?}", label, value),
                        Error::GZIP(_) => panic!("{}: {:?}", label, value),
                    },
                }
            }
            assert_eq!(total, text.len());
            reader_destroy(&mut r);
            drop(r);
            destroy_context(&mut ctx);
            assert_eq!(log.calls.len(), (text.len() + 2999) / 3000);
            ppmd_progress_expect(
                &label,
                &log.calls,
                packed.len() as i64,
                -1,
                packed.len() as i64,
                text.len() as i64,
            );
            let mut i = 0;
            while i < log.calls.len() {
                let want_out = if (i as i64 + 1) * 3000 < text.len() as i64 {
                    (i as i64 + 1) * 3000
                } else {
                    text.len() as i64
                };
                assert_eq!(
                    log.calls[i].bytes_out, want_out,
                    "{} call {} bytes_out",
                    label, i
                );
                i += 1;
            }
            codec_progress_expect_last(&label, &log.calls, packed.len() as i64, text.len() as i64);

            let mut ctx = init_context_from_slice(&packed);
            log.cancel_at = 2;
            let options = progress_options(&mut log, 0, 0, 0, 0);
            let mut r = reader_init(&mut ctx, format, -1, options).unwrap();
            let mut buffer = [0u8; 3000];
            let r1 = reader_read(&mut r, &mut buffer);
            let r2 = reader_read(&mut r, &mut buffer);
            let r3 = reader_read(&mut r, &mut buffer);
            assert!(r1.0 == 3000 && r1.1.is_none(), "{}: {:?}", label, r1);
            assert!(r2.0 == 3000 && r2.1.is_none(), "{}: {:?}", label, r2);
            assert!(
                r3.0 == 0 && r3.1 == Some(Error::General(General_Error::Canceled)),
                "{}: {:?}",
                label,
                r3
            );
            reader_destroy(&mut r);
            drop(r);
            destroy_context(&mut ctx);
            log.cancel_at = 0;

            let mut ctx = init_context_from_slice(&packed);
            let options = progress_options(&mut log, 0, 0, 0, -1);
            let result = reader_init(&mut ctx, format, -1, options);
            assert!(is_general_error(
                &result,
                General_Error::Incompatible_Options
            ));
            destroy_context(&mut ctx);
        }
    }
    return;
}

#[test]
fn deflate_output_limit() {
    let mut state: u64 = 0xdef4;
    let text = lcg_text(&mut state, 8_000);
    let random = lcg_bytes(&mut state, 6_000);
    let mut mixed = vec![0u8; 9_000];
    mixed[..4_000].copy_from_slice(&random[..4_000]);
    mixed[4_000..].copy_from_slice(&text[..5_000]);
    let mut s = Deflate::default();
    let mut s64 = Deflate64::default();
    let all_levels = [
        Deflate_Level::Stored,
        Deflate_Level::Level_1,
        Deflate_Level::Level_6,
        Deflate_Level::Level_10,
    ];
    let some_levels = [Deflate_Level::Level_1, Deflate_Level::Level_6];
    let inputs: [&[u8]; 5] = [&text, &random, &mixed, &text[..20], &[]];
    let mut i = 0;
    while i < inputs.len() {
        for format in [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64] {
            let levels: &[Deflate_Level] = if format == Format::Raw || format == Format::Raw64 {
                &all_levels
            } else {
                &some_levels
            };
            let mut j = 0;
            while j < levels.len() {
                let label = format!("deflate {:?} input {}, level {:?}", format, i, levels[j]);
                codec_limit_deflate(&label, &mut s, &mut s64, inputs[i], format, levels[j]);
                j += 1;
            }
        }
        i += 1;
    }
    let mut got = Vec::new();
    {
        let mut options = Options::default();
        options.max_output_size = text.len() as isize - 1;
        assert!(compress_raw(
            &mut got,
            &text,
            Deflate_Level::Level_6,
            options,
            Strategy::Default
        )
        .is_ok());
    }
    {
        let mut options = Options::default();
        options.max_output_size = random.len() as isize - 1;
        assert_eq!(
            compress_raw(
                &mut got,
                &random,
                Deflate_Level::Level_6,
                options,
                Strategy::Default
            ),
            Err(Error::General(General_Error::Output_Too_Short))
        );
    }
    assert_eq!(got.len(), 0);
    {
        let mut options = Options::default();
        options.max_output_size = 100;
        options.max_memory = deflate_state_memory(false) + 1000;
        assert_eq!(
            compress_raw(
                &mut got,
                &text,
                Deflate_Level::Level_6,
                options,
                Strategy::Default
            ),
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
    }
    {
        let mut options = Options::default();
        options.max_memory = deflate_state_memory(false) - 1;
        assert_eq!(
            compress_raw(
                &mut got,
                &text,
                Deflate_Level::Level_6,
                options,
                Strategy::Default
            ),
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
    }
    let mut buffer = vec![0u8; 100];
    {
        let mut options = Options::default();
        options.max_memory = 1000;
        let (_n, err) = deflate_progress_pack_slice(
            &mut s,
            &mut s64,
            &mut buffer,
            &text,
            Format::Raw,
            Deflate_Level::Level_6,
            options,
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
    }
    return;
}

fn codec_limit_fill(buffer: &mut [u8]) {
    let mut i = 0;
    while i < buffer.len() {
        buffer[i] = 0xa5;
        i += 1;
    }
    return;
}

fn codec_limit_check(
    label: &str,
    packed: &[u8],
    buffer: &[u8],
    limit: usize,
    written: usize,
    err: Option<Error>,
) {
    let n = packed.len();
    if limit < n {
        assert!(
            written == 0 && err == Some(Error::General(General_Error::Output_Too_Short)),
            "{}, limit {} of {}: {:?}, {}",
            label,
            limit,
            n,
            err,
            written
        );
    } else {
        assert!(
            err.is_none() && written == n && &buffer[..written] == packed,
            "{}, limit {} of {}: {:?}, {}",
            label,
            limit,
            n,
            err,
            written
        );
    }
    let start = if limit < buffer.len() {
        limit
    } else {
        buffer.len()
    };
    let mut i = start;
    while i < buffer.len() {
        assert!(
            buffer[i] == 0xa5,
            "{}, limit {} of {}: wrote past the limit",
            label,
            limit,
            n
        );
        i += 1;
    }
    return;
}

fn codec_limit_deflate(
    label: &str,
    s: &mut Deflate,
    s64: &mut Deflate64,
    input: &[u8],
    format: Format,
    level: Deflate_Level,
) {
    let mut packed = Vec::new();
    assert!(deflate_progress_pack(&mut packed, input, format, level, Options::default()).is_ok());
    let n = packed.len();
    let mut buffer = vec![0u8; n + 64];
    for step in CODEC_LIMIT_STEPS {
        let limit = n as isize - step;
        if limit < 1 {
            continue;
        }
        codec_limit_fill(&mut buffer);
        let mut options = Options::default();
        options.max_output_size = limit;
        let (written, result) =
            deflate_progress_pack_slice(s, s64, &mut buffer, input, format, level, options);
        let err = match result {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        codec_limit_check(label, &packed, &buffer, limit as usize, written, err);
    }
    {
        let (written, result) = deflate_progress_pack_slice(
            s,
            s64,
            &mut buffer[..n],
            input,
            format,
            level,
            Options::default(),
        );
        let err = match result {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        codec_limit_check(label, &packed, &buffer[..n], n, written, err);
    }
    {
        let (written, result) = deflate_progress_pack_slice(
            s,
            s64,
            &mut buffer[..n - 1],
            input,
            format,
            level,
            Options::default(),
        );
        let err = match result {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        codec_limit_check(label, &packed, &buffer[..n - 1], n - 1, written, err);
    }
    let mut log = Progress_Log::new();
    codec_limit_fill(&mut buffer);
    {
        let options = progress_options(&mut log, n as isize, 0, 0, 4096);
        let (written, result) =
            deflate_progress_pack_slice(s, s64, &mut buffer, input, format, level, options);
        let err = match result {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        codec_limit_check(label, &packed, &buffer, n, written, err);
    }
    codec_progress_expect_last(label, &log.calls, input.len() as i64, n as i64);
    let mut got = Vec::new();
    {
        let mut options = Options::default();
        options.max_output_size = n as isize;
        let err = deflate_progress_pack(&mut got, input, format, level, options);
        assert!(
            err.is_ok() && got == packed,
            "{}: dynamic at the limit: {:?}",
            label,
            err
        );
    }
    {
        let mut options = Options::default();
        options.max_output_size = n as isize - 1;
        let err = deflate_progress_pack(&mut got, input, format, level, options);
        assert_eq!(
            err,
            Err(Error::General(General_Error::Output_Too_Short)),
            "{}: dynamic below the limit",
            label
        );
        assert_eq!(got.len(), 0);
    }
    return;
}
