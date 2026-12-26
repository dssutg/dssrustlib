// Allocator-count assertions are replaced by round-trip/memory-limit checks because Rust owns the encoder's storage and reports no allocation counters.

use crate::common::*;
use crate::compress::*;
use crate::context_test_helpers::*;
use crate::decompress::*;
use crate::errors::*;
use crate::io::*;
use crate::lzma_stream_test::Lzma_Stream_Kind;
use crate::lzma_test::Test_Lcg;
use crate::stream::*;
use std::sync::Arc;

const LZMA_WRITER_STEP: usize = (1 << 17) + 4 * 2048;
const LZMA2_WRITER_STEP: usize = (1 << 21) + 4 * 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write_Pattern {
    Whole,
    Bytes,
    Random,
    Edges,
}

pub struct Append_Writer {
    pub out: Vec<u8>,
    pub fail_at: i64,
}

impl Output_Stream for Append_Writer {
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        if self.fail_at >= 0 && self.out.len() as i64 + data.len() as i64 > self.fail_at {
            let mut room = self.fail_at - self.out.len() as i64;
            if room < 0 {
                room = 0;
            }
            let room_usize = room as usize;
            self.out.extend_from_slice(&data[..room_usize]);
            return Err(Io_Error::Short_Write);
        }
        self.out.extend_from_slice(data);
        return Ok(data.len());
    }
}

pub fn codec_runs_data(size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    let mut x: u32 = 5;
    let mut i: usize = 0;
    while i < size {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        let mut run = 1 + ((x >> 16) as usize) % 600;
        if (x & 0x8000_0000) != 0 {
            run = 1 + ((x >> 20) as usize) % 6;
        }
        let b = (x >> 8) as u8;
        let mut k: usize = 0;
        let lim = if run < size - i { run } else { size - i };
        while k < lim {
            data[i + k] = b;
            k += 1;
        }
        i += run;
    }
    return data;
}

fn codec_pattern_sizes(pattern: Write_Pattern, n: usize) -> usize {
    match pattern {
        Write_Pattern::Whole => return n,
        Write_Pattern::Bytes => return 1,
        Write_Pattern::Random => {
            let r = test_rand_next() % 4;
            if r == 0 {
                return test_rand_next() as usize % 8;
            }
            if r == 1 {
                return test_rand_next() as usize % 300;
            }
            return test_rand_next() as usize % 200_000;
        }
        Write_Pattern::Edges => {
            let edges = [
                65536 + 3,
                1,
                0,
                65536 + 4,
                65535,
                2,
                131072,
                99_981,
                4,
                262_144 + 3,
            ];
            return edges[(test_rand_next() as usize) % edges.len()];
        }
    }
}

fn lzma_writer_sizes(pattern: Write_Pattern, n: usize) -> usize {
    if pattern != Write_Pattern::Edges {
        return codec_pattern_sizes(pattern, n);
    }
    let edges = [
        LZMA_WRITER_STEP - 1,
        LZMA_WRITER_STEP,
        LZMA_WRITER_STEP + 1,
        LZMA2_WRITER_STEP - 1,
        LZMA2_WRITER_STEP + 1,
        1,
        0,
        2048,
        65536,
        300_001,
    ];
    return edges[(test_rand_next() as usize) % edges.len()];
}

pub struct Lzma_Writer_Setup {
    pub kind: Lzma_Stream_Kind,
    pub level: Level,
    pub options: Options,
    pub input_size: i64,
    pub stream: Compress_Options,
}

fn lzma_writer_oneshot(
    setup: &Lzma_Writer_Setup,
    data: &[u8],
    output: &mut Vec<u8>,
) -> (Result<Properties, Error>, Result<(), Error>) {
    match setup.kind {
        Lzma_Stream_Kind::Alone => {
            let e = compress_to_dynamic(output, data, setup.level, Compress_Options::default());
            return (Ok(Properties::default()), e);
        }
        Lzma_Stream_Kind::Raw => {
            let p =
                compress_raw_to_dynamic(output, data, setup.options, Compress_Options::default());
            match p {
                Ok(p) => return (Ok(p), Ok(())),
                Err(e) => return (Err(e), Err(e)),
            }
        }
        Lzma_Stream_Kind::LZMA2 => {
            let p =
                compress_lzma2_to_dynamic(output, data, setup.options, Compress_Options::default());
            match p {
                Ok(p) => return (Ok(p), Ok(())),
                Err(e) => return (Err(e), Err(e)),
            }
        }
    }
}

pub fn lzma_writer_pack(
    setup: &Lzma_Writer_Setup,
    w: &mut Append_Writer,
    data: &[u8],
    pattern: Write_Pattern,
) -> Result<Properties, Error> {
    let mut lw: Writer<&mut Append_Writer> = Writer::default();
    let mut props = Properties::default();
    match setup.kind {
        Lzma_Stream_Kind::Alone => {
            let r = writer_init(
                &mut lw,
                w,
                setup.level,
                setup.input_size,
                setup.stream.clone(),
            );
            match r {
                Ok(()) => {}
                Err(e) => {
                    writer_destroy(&mut lw);
                    return Err(e);
                }
            }
        }
        Lzma_Stream_Kind::Raw => {
            match writer_init_raw(
                &mut lw,
                w,
                setup.options,
                setup.input_size,
                setup.stream.clone(),
            ) {
                Ok(p) => props = p,
                Err(e) => {
                    writer_destroy(&mut lw);
                    return Err(e);
                }
            }
        }
        Lzma_Stream_Kind::LZMA2 => {
            match writer_init_lzma2(
                &mut lw,
                w,
                setup.options,
                setup.input_size,
                setup.stream.clone(),
            ) {
                Ok(p) => props = p,
                Err(e) => {
                    writer_destroy(&mut lw);
                    return Err(e);
                }
            }
        }
    }
    let mut pos: usize = 0;
    while pos < data.len() {
        let mut k = lzma_writer_sizes(pattern, data.len() - pos);
        if k > data.len() - pos {
            k = data.len() - pos;
        }
        let res = writer_write(&mut lw, &data[pos..pos + k]);
        match res {
            Ok(n) => {
                if n != k {
                    writer_destroy(&mut lw);
                    return Err(general_error(General_Error::Output_Too_Short));
                }
                pos += k;
            }
            Err(e) => {
                writer_destroy(&mut lw);
                return Err(e);
            }
        }
    }
    let fin = writer_finish(&mut lw);
    writer_destroy(&mut lw);
    match fin {
        Ok(()) => return Ok(props),
        Err(e) => return Err(e),
    }
}

pub fn lzma_writer_check(
    label: &str,
    setup: &Lzma_Writer_Setup,
    data: &[u8],
    pattern: Write_Pattern,
) {
    let mut aw = Append_Writer {
        out: Vec::new(),
        fail_at: -1,
    };
    let res = lzma_writer_pack(setup, &mut aw, data, pattern);
    let props = match res {
        Ok(p) => p,
        Err(e) => panic!(
            "{label}, {:?}, {} bytes, size {}, {:?}: {e:?}",
            setup.kind,
            data.len(),
            setup.input_size,
            pattern
        ),
    };
    let got = aw.out;
    let dict = if setup.kind == Lzma_Stream_Kind::Alone {
        level_options(setup.level).dict_size
    } else {
        setup.options.dict_size
    };
    if setup.input_size >= 0
        || (setup.kind != Lzma_Stream_Kind::Alone && data.len() as u64 >= dict as u64)
    {
        let mut want = Vec::new();
        let oneshot = lzma_writer_oneshot(setup, data, &mut want);
        assert_eq!(oneshot.1, Ok(()), "{label}: oneshot");
        let oneshot_props = match oneshot.0 {
            Ok(p) => p,
            Err(_) => Properties::default(),
        };
        assert_eq!(props, oneshot_props, "{label}: props mismatch");
        assert!(
            got == want,
            "{label}, {:?}, {} bytes, size {}, {:?}: output differs, {} vs {} bytes",
            setup.kind,
            data.len(),
            setup.input_size,
            pattern,
            got.len(),
            want.len()
        );
    }
    let mut out = Vec::new();
    let dec;
    match setup.kind {
        Lzma_Stream_Kind::Alone => {
            dec = decompress_from_bytes(&mut out, &got, -1, Compress_Options::default())
        }
        Lzma_Stream_Kind::Raw => {
            dec = decompress_raw_from_bytes(
                &mut out,
                &got,
                props,
                data.len() as i64,
                Compress_Options::default(),
            )
        }
        Lzma_Stream_Kind::LZMA2 => {
            dec = decompress_lzma2_from_bytes(
                &mut out,
                &got,
                props.dict_size,
                -1,
                Compress_Options::default(),
            )
        }
    }
    assert!(
        dec == Ok(()) && out == data,
        "{label}, {:?}, {} bytes, size {}, {:?}: round trip {dec:?}, {} bytes",
        setup.kind,
        data.len(),
        setup.input_size,
        pattern,
        out.len()
    );
    return;
}

fn stream_match_data(size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut i: usize = 0;
    while i < size {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data[i] = (state >> 32) as u8;
        i += 1;
    }
    let mut i: usize = 777;
    while i < size {
        if (i / 1000) % 3 != 0 {
            data[i] = data[i - 777];
        }
        i += 1;
    }
    return data;
}

#[test]
fn lzma_writer_unknown_size() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let sources: [&[u8]; 4] = [&inputs.mixed, &inputs.text, &inputs.random[..100], &[]];
    let kinds = [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ];
    for input in sources {
        for kind in kinds {
            for dict in [4096u32, 1 << 20] {
                let mut options = level_options(Level::Level_4);
                options.dict_size = dict;
                lzma_writer_check(
                    "unknown",
                    &Lzma_Writer_Setup {
                        kind,
                        level: Level::Level_4,
                        options,
                        input_size: -1,
                        stream: Compress_Options::default(),
                    },
                    input,
                    Write_Pattern::Random,
                );
            }
        }
    }
    let mut packed = Vec::new();
    let mut aw = Append_Writer {
        out: Vec::new(),
        fail_at: -1,
    };
    let res = lzma_writer_pack(
        &Lzma_Writer_Setup {
            kind: Lzma_Stream_Kind::Alone,
            level: Level::Level_2,
            options: level_options(Level::Level_2),
            input_size: -1,
            stream: Compress_Options::default(),
        },
        &mut aw,
        &inputs.text,
        Write_Pattern::Whole,
    );
    assert_eq!(res, Ok(Properties::default()));
    packed.extend_from_slice(&aw.out);
    assert!(packed.len() > 13);
    assert!(packed[5..13] == [0xff; 8]);
    return;
}

#[test]
fn lzma_writer_buffer() {
    let runs = codec_runs_data(900_000);
    let mut options = level_options(Level::Level_3);
    options.dict_size = 4096;
    for kind in [Lzma_Stream_Kind::Raw, Lzma_Stream_Kind::LZMA2] {
        let step = if kind == Lzma_Stream_Kind::LZMA2 {
            LZMA2_WRITER_STEP
        } else {
            LZMA_WRITER_STEP
        };
        let need = 4096 + 2048 + 1 + step + 128;
        for size in [need - 1, need, need + 5000, 3 * need] {
            let buffer = vec![0u8; size];
            let setup = Lzma_Writer_Setup {
                kind,
                level: Level::Level_3,
                options,
                input_size: runs.len() as i64,
                stream: Compress_Options {
                    buffer: Some(buffer),
                    ..Compress_Options::default()
                },
            };
            if size < need {
                let mut aw = Append_Writer {
                    out: Vec::new(),
                    fail_at: -1,
                };
                let res = lzma_writer_pack(&setup, &mut aw, &runs, Write_Pattern::Whole);
                assert_eq!(
                    res,
                    Err(general_error(General_Error::Incompatible_Options)),
                    "{kind:?}, buffer {size}: {res:?}"
                );
                continue;
            }
            lzma_writer_check("buffer", &setup, &runs, Write_Pattern::Random);
            lzma_writer_check("buffer", &setup, &runs, Write_Pattern::Edges);
        }
    }
    return;
}

#[test]
fn lzma_writer_failures() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let data = &inputs.mixed;
    let options = level_options(Level::Level_2);
    for kind in [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ] {
        let setup = Lzma_Writer_Setup {
            kind,
            level: Level::Level_2,
            options,
            input_size: data.len() as i64,
            stream: Compress_Options::default(),
        };
        let mut want = Vec::new();
        let _ = lzma_writer_oneshot(&setup, data, &mut want);
        let fails = [0i64, 1, 13, want.len() as i64 / 2, want.len() as i64 - 1];
        for fail_at in fails {
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at,
            };
            let res = lzma_writer_pack(&setup, &mut aw, data, Write_Pattern::Random);
            assert_eq!(
                res,
                Err(io_error(Io_Error::Short_Write)),
                "{kind:?}, fail at {fail_at}: {res:?}"
            );
            assert!(
                aw.out == want[..fail_at as usize],
                "{kind:?}, fail at {fail_at}: {} bytes",
                aw.out.len()
            );
        }
        let bad_streams = [
            Compress_Options {
                max_memory: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                chunk_size: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                max_output_size: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                progress_interval: -1,
                ..Compress_Options::default()
            },
            Compress_Options {
                buffer: Some(vec![0u8; 1000]),
                ..Compress_Options::default()
            },
        ];
        for stream in bad_streams {
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let bad = Lzma_Writer_Setup {
                kind,
                level: Level::Level_2,
                options,
                input_size: data.len() as i64,
                stream,
            };
            let res = lzma_writer_pack(&bad, &mut aw, data, Write_Pattern::Whole);
            assert_eq!(
                res,
                Err(general_error(General_Error::Incompatible_Options)),
                "{kind:?}, bad stream: {res:?}"
            );
            assert_eq!(
                aw.out.len(),
                0,
                "{kind:?}: {} bytes written by failed init",
                aw.out.len()
            );
        }
        if kind != Lzma_Stream_Kind::Alone {
            let bad_options = [
                Options {
                    lc: 9,
                    ..Options::default()
                },
                Options {
                    lp: 5,
                    ..Options::default()
                },
                Options {
                    pb: 5,
                    ..Options::default()
                },
                Options {
                    lc: 3,
                    lp: 2,
                    ..Options::default()
                },
            ];
            for bad_options_item in bad_options {
                if kind == Lzma_Stream_Kind::Raw && bad_options_item.lc + bad_options_item.lp == 5 {
                    continue;
                }
                let mut aw = Append_Writer {
                    out: Vec::new(),
                    fail_at: -1,
                };
                let bad = Lzma_Writer_Setup {
                    kind,
                    level: Level::Level_2,
                    options: bad_options_item,
                    input_size: data.len() as i64,
                    stream: Compress_Options::default(),
                };
                let res = lzma_writer_pack(&bad, &mut aw, data, Write_Pattern::Whole);
                assert_eq!(
                    res,
                    Err(lzma_error(LZMA_Error::Invalid_Properties)),
                    "{kind:?}, {bad_options_item:?}: {res:?}"
                );
            }
        }
        {
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let mut lw: Writer<&mut Append_Writer> = Writer::default();
            let init = writer_init(
                &mut lw,
                &mut aw,
                Level::Level_2,
                100,
                Compress_Options::default(),
            );
            assert_eq!(init, Ok(()));
            let res = writer_write(&mut lw, &data[..101]);
            assert!(
                res == Err(general_error(General_Error::Size_Mismatch)),
                "{kind:?}: too much data gave {res:?}"
            );
            assert_eq!(
                writer_finish(&mut lw),
                Err(general_error(General_Error::Size_Mismatch))
            );
            let res = writer_write(&mut lw, &data[..1]);
            assert!(
                res == Err(general_error(General_Error::Size_Mismatch)),
                "{kind:?}: write after error gave {res:?}"
            );
            writer_destroy(&mut lw);

            let mut lw2: Writer<&mut Append_Writer> = Writer::default();
            let init = writer_init(
                &mut lw2,
                &mut aw,
                Level::Level_2,
                100,
                Compress_Options::default(),
            );
            assert_eq!(init, Ok(()));
            let _ = writer_write(&mut lw2, &data[..99]);
            assert_eq!(
                writer_finish(&mut lw2),
                Err(general_error(General_Error::Size_Mismatch))
            );
            writer_destroy(&mut lw2);

            let mut lw3: Writer<&mut Append_Writer> = Writer::default();
            let init = writer_init(
                &mut lw3,
                &mut aw,
                Level::Level_2,
                100,
                Compress_Options::default(),
            );
            assert_eq!(init, Ok(()));
            assert_eq!(writer_write(&mut lw3, &data[..60]), Ok(60));
            assert_eq!(writer_write(&mut lw3, &data[60..100]), Ok(40));
            assert_eq!(writer_finish(&mut lw3), Ok(()));
            assert_eq!(writer_finish(&mut lw3), Ok(()));
            let res = writer_write(&mut lw3, &data[..1]);
            assert!(
                res == Err(io_error(Io_Error::Closed)),
                "{kind:?}: write after finish gave {res:?}"
            );
            writer_destroy(&mut lw3);
        }
    }
    return;
}

#[test]
fn lzma_writer_as_stream() {
    let data = stream_match_data(200_000);
    let options = level_options(Level::Level_4);
    for kind in [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ] {
        let setup = Lzma_Writer_Setup {
            kind,
            level: Level::Level_4,
            options,
            input_size: data.len() as i64,
            stream: Compress_Options::default(),
        };
        let mut want = Vec::new();
        let _ = lzma_writer_oneshot(&setup, &data, &mut want);
        let mut aw = Append_Writer {
            out: Vec::new(),
            fail_at: -1,
        };
        let mut lw: Writer<&mut Append_Writer> = Writer::default();
        match kind {
            Lzma_Stream_Kind::Alone => {
                assert_eq!(
                    writer_init(
                        &mut lw,
                        &mut aw,
                        Level::Level_4,
                        data.len() as i64,
                        Compress_Options::default()
                    ),
                    Ok(())
                );
            }
            Lzma_Stream_Kind::Raw => {
                assert!(writer_init_raw(
                    &mut lw,
                    &mut aw,
                    options,
                    data.len() as i64,
                    Compress_Options::default()
                )
                .is_ok());
            }
            Lzma_Stream_Kind::LZMA2 => {
                assert!(writer_init_lzma2(
                    &mut lw,
                    &mut aw,
                    options,
                    data.len() as i64,
                    Compress_Options::default()
                )
                .is_ok());
            }
        }
        {
            let mut stream = writer_to_stream(&mut lw);
            let mut pos: usize = 0;
            while pos < data.len() {
                let mut k = 1 + (test_rand_next() as usize % 50_000);
                if k > data.len() - pos {
                    k = data.len() - pos;
                }
                assert_eq!(stream.write(&data[pos..pos + k]), Ok(k));
                pos += k;
            }
            assert_eq!(stream.close(), Ok(()));
            stream.destroy();
        }
        assert!(
            aw.out == want,
            "{kind:?}: {} vs {} bytes",
            aw.out.len(),
            want.len()
        );
    }
    return;
}

#[test]
fn lzma2_append_zero_decoder() {
    let text = b"\x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin!";
    let mut packed = Vec::new();
    let mut options = level_options(Level::Level_1);
    options.end_marker = true;
    let props = compress_lzma2_to_dynamic(&mut packed, text, options, Compress_Options::default())
        .expect("pack");
    let mut dec = LZMA2_Decoder::default();
    lzma2_decoder_init(&mut dec);
    let mut output = Vec::new();
    let res = decompress_lzma2_append(
        &mut dec,
        &mut output,
        &packed,
        props.dict_size,
        -1,
        Compress_Options::default(),
    );
    assert!(
        res == Ok(packed.len()) && output == text,
        "zero decoder: {res:?}"
    );
    lzma2_decoder_destroy(&mut dec);
    return;
}

const SLIM_TEST_WRITER: bool = true;

#[test]
fn lzma_writer_identity() {
    let match_data = stream_match_data(200_000);
    let mut g = Test_Lcg { state: 0x57524954 };
    let random = g.bytes(150_000);
    let runs = codec_runs_data(700_000);
    let text = g.text(300_000);
    let mut five = vec![0u8; 5];
    for i in 0..5 {
        five[i] = text[i];
    }
    let inputs: Vec<&[u8]> = vec![
        &match_data[..],
        &random[..],
        &runs[..],
        &text[..],
        &[],
        &[7u8][..],
        &five[..],
        &runs[..LZMA_WRITER_STEP],
        &runs[..LZMA_WRITER_STEP + 1],
    ];
    let patterns = [
        Write_Pattern::Whole,
        Write_Pattern::Bytes,
        Write_Pattern::Random,
        Write_Pattern::Edges,
    ];
    let kinds = [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ];
    let levels = [Level::Level_0, Level::Level_3, Level::Level_5];
    for ii in 0..inputs.len() {
        let input = inputs[ii];
        for ki in 0..kinds.len() {
            let kind = kinds[ki];
            for lj in 0..levels.len() {
                let level = levels[lj];
                if SLIM_TEST_WRITER && lj != (ii + ki) % 3 {
                    continue;
                }
                let mut options = level_options(level);
                options.dict_size = if level == Level::Level_0 {
                    4096
                } else {
                    64 << 10
                };
                for pi in 0..patterns.len() {
                    let pattern = patterns[pi];
                    if pattern == Write_Pattern::Bytes && input.len() > 200_000 {
                        continue;
                    }
                    if SLIM_TEST_WRITER && pi != (ii + ki + lj) % patterns.len() {
                        continue;
                    }
                    lzma_writer_check(
                        "identity",
                        &Lzma_Writer_Setup {
                            kind,
                            level,
                            options,
                            input_size: input.len() as i64,
                            stream: Compress_Options::default(),
                        },
                        input,
                        pattern,
                    );
                }
            }
        }
    }
    let mut big = Vec::new();
    while big.len() < 5 << 20 {
        big.extend_from_slice(&text);
        big.extend_from_slice(&random);
        big.extend_from_slice(&runs);
    }
    for kind in kinds {
        let mut options = level_options(Level::Level_1);
        options.dict_size = 4096;
        if !SLIM_TEST_WRITER || kind != Lzma_Stream_Kind::Raw {
            lzma_writer_check(
                "big",
                &Lzma_Writer_Setup {
                    kind,
                    level: Level::Level_1,
                    options,
                    input_size: big.len() as i64,
                    stream: Compress_Options::default(),
                },
                &big,
                Write_Pattern::Random,
            );
        }
        if !SLIM_TEST_WRITER || kind == Lzma_Stream_Kind::Raw {
            lzma_writer_check(
                "big",
                &Lzma_Writer_Setup {
                    kind,
                    level: Level::Level_1,
                    options,
                    input_size: -1,
                    stream: Compress_Options::default(),
                },
                &big,
                Write_Pattern::Edges,
            );
        }
    }
    return;
}

#[test]
fn lzma_writer_memory() {
    let mut g = Test_Lcg { state: 0x4d454d };
    let text = g.text(200_000);
    let mut data = Vec::new();
    while data.len() < 6 << 20 {
        let marker = data.len() as u8;
        let marker2 = (data.len() >> 8) as u8;
        let marker3 = (data.len() >> 16) as u8;
        data.extend_from_slice(&text);
        data.push(marker);
        data.push(marker2);
        data.push(marker3);
    }
    let mut options = level_options(Level::Level_1);
    options.dict_size = 64 << 10;
    for kind in [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ] {
        let setup = Lzma_Writer_Setup {
            kind,
            level: Level::Level_1,
            options,
            input_size: 3 << 20,
            stream: Compress_Options::default(),
        };
        let mut lo: i64 = 1;
        let mut hi: i64 = 64 << 20;
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let mut sink = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let mut probe = Lzma_Writer_Setup {
                kind: setup.kind,
                level: setup.level,
                options: setup.options,
                input_size: -1,
                stream: Compress_Options {
                    max_memory: mid,
                    ..Compress_Options::default()
                },
            };
            let res = lzma_writer_pack(&probe, &mut sink, &[], Write_Pattern::Whole);
            match res {
                Ok(_) => hi = mid,
                Err(err) => {
                    assert_eq!(err, general_error(General_Error::Memory_Limit_Exceeded));
                    lo = mid;
                }
            }
            let _ = &mut probe;
        }
        for size in [3 << 20, data.len()] {
            let mut sink = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let mut lw: Writer<&mut Append_Writer> = Writer::default();
            let stream_opts = Compress_Options {
                max_memory: hi,
                ..Compress_Options::default()
            };
            let err;
            match kind {
                Lzma_Stream_Kind::Alone => {
                    err = writer_init(&mut lw, &mut sink, Level::Level_1, size as i64, stream_opts);
                }
                Lzma_Stream_Kind::Raw => {
                    match writer_init_raw(&mut lw, &mut sink, options, size as i64, stream_opts) {
                        Ok(_) => err = Ok(()),
                        Err(e) => err = Err(e),
                    }
                }
                Lzma_Stream_Kind::LZMA2 => {
                    match writer_init_lzma2(&mut lw, &mut sink, options, size as i64, stream_opts) {
                        Ok(_) => err = Ok(()),
                        Err(e) => err = Err(e),
                    }
                }
            }
            assert_eq!(err, Ok(()), "{kind:?} init");
            let mut pos: usize = 0;
            let mut write_err: Result<(), Error> = Ok(());
            while pos < size && write_err.is_ok() {
                let mut k = 1 + (test_rand_next() as usize % 100_000);
                if k > size - pos {
                    k = size - pos;
                }
                match writer_write(&mut lw, &data[pos..pos + k]) {
                    Ok(_) => pos += k,
                    Err(e) => write_err = Err(e),
                }
            }
            if write_err.is_ok() {
                write_err = writer_finish(&mut lw);
            }
            assert_eq!(write_err, Ok(()), "{kind:?}, {size} bytes: {write_err:?}");
            writer_destroy(&mut lw);
        }
    }
    let mut sink = Append_Writer {
        out: Vec::new(),
        fail_at: -1,
    };
    let mut lw: Writer<&mut Append_Writer> = Writer::default();
    assert_eq!(
        writer_init(
            &mut lw,
            &mut sink,
            Level::Level_6,
            -1,
            Compress_Options {
                max_memory: 1 << 20,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Memory_Limit_Exceeded))
    );
    writer_destroy(&mut lw);
    return;
}

#[test]
fn lzma_writer_shrink() {
    let mut g = Test_Lcg { state: 0x5348524b };
    let text = g.text(100_000);
    let mut data = Vec::new();
    let target = if SLIM_TEST_WRITER { 1 << 18 } else { 3 << 19 };
    while data.len() < target {
        let marker = data.len() as u8;
        let marker2 = (data.len() >> 8) as u8;
        let marker3 = (data.len() >> 16) as u8;
        data.extend_from_slice(&text);
        data.push(marker);
        data.push(marker2);
        data.push(marker3);
    }
    for kind in [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ] {
        for use_buffer in [false, true] {
            let level = if !use_buffer {
                Level::Level_9
            } else {
                Level::Level_6
            };
            let options = level_options(level);
            let mut setup = Lzma_Writer_Setup {
                kind,
                level,
                options,
                input_size: -1,
                stream: Compress_Options {
                    max_memory: 8 << 20,
                    ..Compress_Options::default()
                },
            };
            if use_buffer {
                setup.stream = Compress_Options {
                    buffer: Some(vec![0u8; 3 << 20]),
                    ..Compress_Options::default()
                };
            }
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let props = match lzma_writer_pack(&setup, &mut aw, &data, Write_Pattern::Random) {
                Ok(p) => p,
                Err(e) => panic!("{kind:?}, buffer {use_buffer}: {e:?}"),
            };
            let got = aw.out;
            let mut props = props;
            if kind == Lzma_Stream_Kind::Alone && got.len() >= HEADER_SIZE {
                props.dict_size = (got[1] as u32)
                    | ((got[2] as u32) << 8)
                    | ((got[3] as u32) << 16)
                    | ((got[4] as u32) << 24);
            }
            let prop = lzma2_dict_prop(props.dict_size);
            let series = lzma2_dict_size(prop).expect("series");
            assert!(
                props.dict_size >= DICT_SIZE_MIN
                    && props.dict_size < options.dict_size
                    && series == props.dict_size,
                "{kind:?}, buffer {use_buffer}: dictionary {}, level {}",
                props.dict_size,
                options.dict_size
            );
            let mut out = Vec::new();
            let dec;
            match kind {
                Lzma_Stream_Kind::Alone => {
                    dec = decompress_from_bytes(&mut out, &got, -1, Compress_Options::default())
                }
                Lzma_Stream_Kind::Raw => {
                    dec = decompress_raw_from_bytes(
                        &mut out,
                        &got,
                        props,
                        data.len() as i64,
                        Compress_Options::default(),
                    )
                }
                Lzma_Stream_Kind::LZMA2 => {
                    dec = decompress_lzma2_from_bytes(
                        &mut out,
                        &got,
                        props.dict_size,
                        -1,
                        Compress_Options::default(),
                    )
                }
            }
            assert!(
                dec == Ok(()) && out == data,
                "{kind:?}, buffer {use_buffer}: round trip {dec:?}, {} bytes",
                out.len()
            );
        }
    }
    return;
}

#[test]
fn lzma_writer_progress() {
    let runs = codec_runs_data(5_000_000);
    let mut options = level_options(Level::Level_1);
    options.dict_size = 64 << 10;
    for kind in [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ] {
        for cancel in [0usize, 2] {
            let log = Arc::new(Test_Progress_Log::new());
            log.set_cancel_at(cancel);
            let opts = progress_options(&log, Compress_Options::default());
            let setup = Lzma_Writer_Setup {
                kind,
                level: Level::Level_1,
                options,
                input_size: runs.len() as i64,
                stream: opts,
            };
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let mut lw: Writer<&mut Append_Writer> = Writer::default();
            match kind {
                Lzma_Stream_Kind::Alone => assert_eq!(
                    writer_init(
                        &mut lw,
                        &mut aw,
                        Level::Level_1,
                        runs.len() as i64,
                        setup.stream
                    ),
                    Ok(())
                ),
                Lzma_Stream_Kind::Raw => assert!(writer_init_raw(
                    &mut lw,
                    &mut aw,
                    options,
                    runs.len() as i64,
                    setup.stream
                )
                .is_ok()),
                Lzma_Stream_Kind::LZMA2 => assert!(writer_init_lzma2(
                    &mut lw,
                    &mut aw,
                    options,
                    runs.len() as i64,
                    setup.stream
                )
                .is_ok()),
            }
            let mut err: Result<(), Error> = Ok(());
            let mut pos: usize = 0;
            while pos < runs.len() && err.is_ok() {
                let mut k = 1 + (test_rand_next() as usize % 300_000);
                if k > runs.len() - pos {
                    k = runs.len() - pos;
                }
                match writer_write(&mut lw, &runs[pos..pos + k]) {
                    Ok(_) => pos += k,
                    Err(e) => err = Err(e),
                }
            }
            if err.is_ok() {
                err = writer_finish(&mut lw);
            }
            if cancel == 0 {
                assert_eq!(err, Ok(()), "{kind:?}: finish");
                assert!(log.call_count() > 2, "{kind:?}: {} calls", log.call_count());
                let calls = log.calls();
                let last = &calls[calls.len() - 1];
                assert_eq!(last.bytes_in, runs.len() as i64);
                let last_out = last.bytes_out;
                writer_destroy(&mut lw);
                assert_eq!(last_out, aw.out.len() as i64);
            } else {
                assert_eq!(
                    err,
                    Err(general_error(General_Error::Canceled)),
                    "{kind:?}: {err:?}"
                );
                assert_eq!(log.call_count(), cancel);
                assert_eq!(
                    writer_finish(&mut lw),
                    Err(general_error(General_Error::Canceled))
                );
                writer_destroy(&mut lw);
            }
        }
    }
    return;
}

#[test]
fn lzma_writer_fuzz() {
    let mut g = Test_Lcg { state: 0x46757a7a };
    let dicts = [4096u32, 5000, 64 << 10];
    let finders = [
        Match_Finder_Kind::HC4,
        Match_Finder_Kind::HC5,
        Match_Finder_Kind::BT2,
        Match_Finder_Kind::BT3,
        Match_Finder_Kind::BT4,
        Match_Finder_Kind::BT5,
    ];
    let kinds = [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ];
    let levels = [
        Level::Level_0,
        Level::Level_1,
        Level::Level_2,
        Level::Level_3,
        Level::Level_4,
        Level::Level_5,
    ];
    let patterns = [
        Write_Pattern::Whole,
        Write_Pattern::Bytes,
        Write_Pattern::Random,
        Write_Pattern::Edges,
    ];
    let rounds: usize = 12;
    let mut round: usize = 0;
    while round < rounds {
        let size = (g.next() as usize) % 30_000;
        let mut data;
        match g.next() % 4 {
            0 => data = g.text(size),
            1 => data = g.bytes(size),
            2 => data = g.repeat(size),
            _ => {
                data = g.text(size / 2);
                let more = g.bytes(size - data.len());
                data.extend_from_slice(&more[..]);
            }
        }
        let level = levels[(g.next() as usize) % levels.len()];
        let mut options = level_options(level);
        options.lc = (g.next() % 5) as u8;
        options.lp = (g.next() % (5 - options.lc as u32)) as u8;
        options.pb = (g.next() % 5) as u8;
        options.dict_size = dicts[(g.next() as usize) % dicts.len()];
        options.match_finder = finders[(g.next() as usize) % finders.len()];
        options.nice_len = 5 + (g.next() % 269);
        options.fast = g.next() % 3 == 0;
        options.depth = g.next() % 64;
        options.end_marker = g.next() % 2 == 0;
        let kind = kinds[(g.next() as usize) % kinds.len()];
        let input_size;
        if g.next() % 4 != 0 {
            input_size = data.len() as i64;
        } else {
            input_size = -1;
        }
        let mut pattern = patterns[(g.next() as usize) % patterns.len()];
        if pattern == Write_Pattern::Bytes && data.len() > 50_000 {
            pattern = Write_Pattern::Random;
        }
        let setup = Lzma_Writer_Setup {
            kind,
            level,
            options,
            input_size,
            stream: Compress_Options::default(),
        };
        lzma_writer_check("fuzz", &setup, &data, pattern);
        round += 1;
    }
    return;
}
