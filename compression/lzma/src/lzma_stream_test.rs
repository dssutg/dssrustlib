use crate::common::*;
use crate::compress::*;
use crate::context_test_helpers::*;
use crate::decompress::*;
use crate::errors::*;
use crate::io::*;
use crate::stream::*;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lzma_Stream_Kind {
    Alone,
    Raw,
    LZMA2,
}

pub struct Lzma_Stream_Case {
    pub kind: Lzma_Stream_Kind,
    pub packed: Vec<u8>,
    pub props: Properties,
    pub plain: Vec<u8>,
}

pub fn lzma_stream_case(kind: Lzma_Stream_Kind, plain: &[u8], dict: u32) -> Lzma_Stream_Case {
    let mut options = level_options(Level::Level_5);
    options.dict_size = dict;
    let mut packed = Vec::new();
    let mut props = Properties::default();
    let err;
    match kind {
        Lzma_Stream_Kind::Alone => {
            err = compress_to_dynamic(
                &mut packed,
                plain,
                Level::Level_6,
                Compress_Options::default(),
            );
        }
        Lzma_Stream_Kind::Raw => {
            options.end_marker = true;
            match compress_raw_to_dynamic(&mut packed, plain, options, Compress_Options::default())
            {
                Ok(p) => {
                    props = p;
                    err = Ok(());
                }
                Err(e) => err = Err(e),
            }
        }
        Lzma_Stream_Kind::LZMA2 => {
            match compress_lzma2_to_dynamic(
                &mut packed,
                plain,
                options,
                Compress_Options::default(),
            ) {
                Ok(p) => {
                    props = p;
                    err = Ok(());
                }
                Err(e) => err = Err(e),
            }
        }
    }
    assert_eq!(err, Ok(()), "{kind:?} encode");
    return Lzma_Stream_Case {
        kind,
        packed,
        props,
        plain: plain.to_vec(),
    };
}

pub fn lzma_decode_memory(c: &Lzma_Stream_Case) -> (Result<(), Error>, Vec<u8>) {
    let mut out = Vec::new();
    let err;
    match c.kind {
        Lzma_Stream_Kind::Alone => {
            err = decompress_from_bytes(&mut out, &c.packed, -1, Compress_Options::default());
        }
        Lzma_Stream_Kind::Raw => {
            err = decompress_raw_from_bytes(
                &mut out,
                &c.packed,
                c.props,
                -1,
                Compress_Options::default(),
            );
        }
        Lzma_Stream_Kind::LZMA2 => {
            err = decompress_lzma2_from_bytes(
                &mut out,
                &c.packed,
                c.props.dict_size,
                -1,
                Compress_Options::default(),
            );
        }
    }
    return (err, out);
}

fn lzma_stream_context(data: &[u8], streamed: bool) -> Context {
    if streamed {
        let stream = Slice_Stream {
            data: data.to_vec(),
            position: 0,
        };
        return Context::init_context_from_stream(Box::new(stream));
    }
    return Context::init_context_from_slice(data);
}

pub fn lzma_decode_push(
    c: &Lzma_Stream_Case,
    options: Compress_Options,
    streamed: bool,
) -> (Result<(), Error>, Vec<u8>) {
    let mut sink: Vec<u8> = Vec::new();
    let ctx = lzma_stream_context(&c.packed, streamed);
    let err;
    match c.kind {
        Lzma_Stream_Kind::Alone => {
            err = decompress_to_writer(&mut sink, ctx, -1, options);
        }
        Lzma_Stream_Kind::Raw => {
            err = decompress_raw_to_writer(&mut sink, ctx, c.props, -1, options);
        }
        Lzma_Stream_Kind::LZMA2 => {
            err = decompress_lzma2_to_writer(&mut sink, ctx, c.props.dict_size, -1, options);
        }
    }
    return (err, sink);
}

pub fn lzma_check_push(c: &Lzma_Stream_Case, options: Compress_Options, streamed: bool) {
    let res = lzma_decode_push(c, options, streamed);
    assert!(
        res.0.is_ok() && res.1 == c.plain,
        "{:?} push streamed {streamed}: {:?}, {} bytes",
        c.kind,
        res.0,
        res.1.len()
    );
    return;
}

pub fn lzma_check_pull(
    c: &Lzma_Stream_Case,
    options: Compress_Options,
    streamed: bool,
    read_size: i32,
) {
    let ctx = lzma_stream_context(&c.packed, streamed);
    let mut r = Reader::default();
    let init;
    match c.kind {
        Lzma_Stream_Kind::Alone => init = reader_init(&mut r, ctx, -1, options),
        Lzma_Stream_Kind::Raw => init = reader_init_raw(&mut r, ctx, c.props, -1, options),
        Lzma_Stream_Kind::LZMA2 => {
            init = reader_init_lzma2(&mut r, ctx, c.props.dict_size, -1, options)
        }
    }
    assert!(init.is_ok(), "{:?} pull init: {init:?}", c.kind);
    if init.is_err() {
        reader_destroy(&mut r);
        return;
    }
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    let mut stream = reader_to_stream(&mut r);
    loop {
        let size;
        if read_size > 0 {
            size = read_size as usize;
        } else {
            size = 1 + (test_rand_next() as usize % buf.len());
        }
        let res = stream.read(&mut buf[..size]);
        match res {
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(err) => {
                if err == io_error(Io_Error::EOF) {
                    break;
                }
                panic!("{:?} pull read {read_size}: {err:?}", c.kind);
            }
        }
    }
    stream.destroy();
    assert!(
        out == c.plain,
        "{:?} pull read {read_size} streamed {streamed}: {} bytes out",
        c.kind,
        out.len()
    );
    return;
}

#[test]
fn test_lzma_stream_differential() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let sources: [&[u8]; 7] = [
        &[],
        &[b'A'],
        &inputs.text,
        &inputs.random,
        &inputs.repeat,
        &inputs.mixed,
        &inputs.chunks,
    ];
    let dicts = [4096u32, 1 << 16, 1 << 20];
    let kinds = [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ];
    for source in sources {
        for dict in dicts {
            for kind in kinds {
                let c = lzma_stream_case(kind, source, dict);
                let chunk_sizes = [0i64, 1, 4096];
                for chunk_size in chunk_sizes {
                    let options = Compress_Options {
                        chunk_size,
                        ..Compress_Options::default()
                    };
                    for streamed in [false, true] {
                        lzma_check_push(&c, options.clone(), streamed);
                        for read_size in [1i32, 7, 4096, -1] {
                            lzma_check_pull(&c, options.clone(), streamed, read_size);
                        }
                    }
                }
            }
        }
    }
    return;
}

#[test]
fn test_lzma_stream_window_bounded() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let mut big = Vec::new();
    while big.len() < inputs.mixed.len() * 12 {
        big.extend_from_slice(&inputs.mixed);
    }
    let c = lzma_stream_case(Lzma_Stream_Kind::LZMA2, &big, 4096);
    let ctx = Context::init_context_from_slice(&c.packed);
    let mut r = Reader::default();
    let init = reader_init_lzma2(
        &mut r,
        ctx,
        4096,
        -1,
        Compress_Options {
            chunk_size: 1024,
            ..Compress_Options::default()
        },
    );
    assert_eq!(init, Ok(()));
    let mut out = Vec::new();
    let mut largest = 0usize;
    let mut buf = [0u8; 3000];
    loop {
        let res = reader_read(&mut r, &mut buf);
        match res {
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(err) => {
                if err == io_error(Io_Error::EOF) {
                    break;
                }
                panic!("read err {err:?}");
            }
        }
        let cap = r.window.capacity();
        if cap > largest {
            largest = cap;
        }
    }
    reader_destroy(&mut r);
    assert!(out == big, "window-bounded decode differs");
    assert!(largest <= 4096 + 1024, "window grew to {largest}");
    return;
}

#[test]
fn test_lzma_stream_memory_limit() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let c = lzma_stream_case(Lzma_Stream_Kind::LZMA2, &inputs.text, 1 << 20);
    let mut sink: Vec<u8> = Vec::new();
    let ctx = Context::init_context_from_slice(&c.packed);
    let err = decompress_lzma2_to_writer(
        &mut sink,
        ctx,
        1 << 30,
        -1,
        Compress_Options {
            max_memory: 1 << 20,
            ..Compress_Options::default()
        },
    );
    assert_eq!(
        err,
        Err(general_error(General_Error::Memory_Limit_Exceeded))
    );
    assert_eq!(sink.len(), 0);

    let ctx = Context::init_context_from_slice(&c.packed);
    let err = decompress_lzma2_to_writer(
        &mut sink,
        ctx,
        1 << 30,
        inputs.text.len() as i64,
        Compress_Options {
            max_memory: 1 << 20,
            ..Compress_Options::default()
        },
    );
    assert_eq!(err, Ok(()));
    assert!(sink == inputs.text, "known size, huge dict");

    let mut alone = Vec::new();
    compress_to_dynamic(
        &mut alone,
        &inputs.text,
        Level::Level_6,
        Compress_Options::default(),
    )
    .expect("compress");
    alone[1] = 0xFF;
    alone[2] = 0xFF;
    alone[3] = 0xFF;
    alone[4] = 0xFF;
    sink.clear();
    let ctx = Context::init_context_from_slice(&alone);
    let err = decompress_to_writer(
        &mut sink,
        ctx,
        -1,
        Compress_Options {
            max_memory: 1 << 20,
            ..Compress_Options::default()
        },
    );
    assert_eq!(err, Ok(()));
    assert!(
        sink == inputs.text,
        ".lzma with a 4 GiB dict and a known size"
    );

    let small = vec![0u8; 1000];
    let ctx = Context::init_context_from_slice(&c.packed);
    let mut r = Reader::default();
    let err = reader_init_lzma2(
        &mut r,
        ctx,
        1 << 20,
        -1,
        Compress_Options {
            buffer: Some(small),
            ..Compress_Options::default()
        },
    );
    assert_eq!(
        err,
        Err(general_error(General_Error::Memory_Limit_Exceeded))
    );
    reader_destroy(&mut r);

    let window = vec![0u8; (1 << 20) + 4096];
    sink.clear();
    let ctx = Context::init_context_from_slice(&c.packed);
    let err = decompress_lzma2_to_writer(
        &mut sink,
        ctx,
        1 << 20,
        -1,
        Compress_Options {
            buffer: Some(window),
            ..Compress_Options::default()
        },
    );
    assert_eq!(err, Ok(()));
    assert!(sink == inputs.text, "caller's buffer");
    return;
}

#[test]
fn test_lzma_stream_errors() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let kinds = [
        Lzma_Stream_Kind::Alone,
        Lzma_Stream_Kind::Raw,
        Lzma_Stream_Kind::LZMA2,
    ];
    for kind in kinds {
        let c = lzma_stream_case(kind, &inputs.mixed, 1 << 16);
        let step = if c.packed.len() / 97 > 1 {
            c.packed.len() / 97
        } else {
            1
        };
        let mut n: usize = 0;
        while n < c.packed.len() {
            let cut = Lzma_Stream_Case {
                kind: c.kind,
                packed: c.packed[..n].to_vec(),
                props: c.props,
                plain: c.plain.clone(),
            };
            let mem = lzma_decode_memory(&cut);
            let push = lzma_decode_push(
                &cut,
                Compress_Options {
                    chunk_size: 1,
                    ..Compress_Options::default()
                },
                n % 2 == 0,
            );
            assert_eq!(
                mem.0.is_ok(),
                push.0.is_ok(),
                "{kind:?} cut at {n}: memory {:?}, stream {:?}",
                mem.0,
                push.0
            );
            n += step;
        }
        let mut mutated = c.packed.clone();
        let mut i: usize = 0;
        while i < 200 {
            mutated.copy_from_slice(&c.packed);
            let at = test_rand_next() as usize % mutated.len();
            mutated[at] ^= 1 << (test_rand_next() % 8);
            let m = Lzma_Stream_Case {
                kind: c.kind,
                packed: mutated.clone(),
                props: c.props,
                plain: c.plain.clone(),
            };
            let mem = lzma_decode_memory(&m);
            let push = lzma_decode_push(
                &m,
                Compress_Options {
                    chunk_size: 1,
                    ..Compress_Options::default()
                },
                i % 2 == 0,
            );
            assert_eq!(
                mem.0.is_ok(),
                push.0.is_ok(),
                "{kind:?} flip at {at}: memory {:?}, stream {:?}",
                mem.0,
                push.0
            );
            if mem.0.is_ok() && push.0.is_ok() {
                assert!(mem.1 == push.1, "{kind:?} flip at {at}: outputs differ");
            }
            i += 1;
        }
    }
    return;
}

#[test]
fn test_lzma_stream_progress() {
    let inputs = crate::lzma_test::lzma_test_inputs();
    let c = lzma_stream_case(Lzma_Stream_Kind::LZMA2, &inputs.mixed, 4096);
    for cancel in [0usize, 3] {
        let log = Arc::new(Test_Progress_Log::new());
        log.set_cancel_at(cancel);
        let options = progress_options(
            &log,
            Compress_Options {
                chunk_size: 4096,
                ..Compress_Options::default()
            },
        );
        let res = lzma_decode_push(&c, options, false);
        if cancel == 0 {
            assert_eq!(res.0, Ok(()));
            let calls = log.calls();
            assert!(calls.len() > 3, "{} calls", calls.len());
            let last = &calls[calls.len() - 1];
            assert_eq!(last.bytes_out, inputs.mixed.len() as i64);
            assert_eq!(last.bytes_in, c.packed.len() as i64);
        } else {
            assert_eq!(res.0, Err(general_error(General_Error::Canceled)));
            assert_eq!(log.call_count(), cancel);
        }
    }
    return;
}
