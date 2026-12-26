use crate::common::{
    init_context_from_slice, init_context_from_stream, Context, Error, General_Error, Level,
    Options, PPMd_Error, Properties, Restore_Method, Variant, CHUNK_SIZE,
};
use crate::decoder::{
    decompress_from_bytes, decompress_from_context, decompress_to_writer, reader_destroy,
    reader_init, reader_read, Reader,
};
use crate::encoder::{
    compress_to_dynamic, compress_to_slice, writer_destroy, writer_finish, writer_init,
    writer_write, Writer,
};
use crate::io;
use crate::test_support::*;

const PPMD_STREAM_PROPS: [Properties; 5] = [
    Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    },
    Properties {
        variant: Variant::H,
        order: 32,
        mem_size: 1 << 16,
        restore: Restore_Method::Restart,
    },
    Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    },
    Properties {
        variant: Variant::I,
        order: 16,
        mem_size: 1 << 16,
        restore: Restore_Method::Cut_Off,
    },
    Properties {
        variant: Variant::I,
        order: 4,
        mem_size: 1 << 11,
        restore: Restore_Method::Restart,
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Test_Sink {
    Writer,
    Reader,
    Reader_Stream,
}

const SINKS: [Test_Sink; 3] = [
    Test_Sink::Writer,
    Test_Sink::Reader,
    Test_Sink::Reader_Stream,
];

struct Unpack_State {
    err: Result<(), Error>,
    rest: [u8; 5],
    rest_err: Result<(), io::Error>,
    bytes_written: i64,
    output: Vec<u8>,
}

fn unpack_memory_kind(
    kind: Stream_Kind,
    input: &[u8],
    props: Properties,
    expected: isize,
    options: Options,
) -> Unpack_State {
    let mut result = Unpack_State {
        err: Ok(()),
        rest: [0; 5],
        rest_err: Ok(()),
        bytes_written: 0,
        output: Vec::new(),
    };
    match kind {
        Stream_Kind::Memory => {
            let mut ctx = init_context_from_slice(input);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            result.bytes_written = ctx.bytes_written;
            result.output = ctx.output.clone();
            if err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
            result.err = err;
        }
        Stream_Kind::Bytes_Reader => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 65_536,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            result.bytes_written = ctx.bytes_written;
            result.output = ctx.output.clone();
            if err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
            result.err = err;
        }
        Stream_Kind::One_Byte_No_Seek => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 1,
                seekable: false,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            result.bytes_written = ctx.bytes_written;
            result.output = ctx.output.clone();
            if err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
            result.err = err;
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            result.bytes_written = ctx.bytes_written;
            result.output = ctx.output.clone();
            if err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
            result.err = err;
        }
    }
    return result;
}

fn run_sink(
    sink: Test_Sink,
    ctx: &mut Context,
    props: Properties,
    expected: isize,
    options: Options,
    g: &mut Lcg,
) -> (Result<(), Error>, Vec<u8>, i64) {
    let mut out: Vec<u8> = Vec::new();
    match sink {
        Test_Sink::Writer => {
            let mut aw = Append_Writer::new(-1);
            let err = decompress_to_writer(&mut aw, ctx, props, expected, options);
            out = aw.out;
            return (err, out, ctx.bytes_written);
        }
        Test_Sink::Reader => {
            let mut r: Reader = Reader::default();
            let mut err = reader_init(&mut r, ctx, props, expected, options);
            if err.is_ok() {
                let mut buffer: Vec<u8> = Vec::new();
                buffer.resize(70_000, 0);
                loop {
                    let choice = if (g.next() & 1) == 0 {
                        16
                    } else {
                        buffer.len()
                    };
                    let size = 1 + (g.next() as usize) % choice;
                    let result = reader_read(&mut r, &mut buffer[..size]);
                    match result {
                        Ok(n) => {
                            out.extend_from_slice(&buffer[..n]);
                            if n == 0 {
                                break;
                            }
                        }
                        Err(e) => {
                            match e {
                                Error::IO(io_err) => {
                                    if io_err == io::Error::EOF {
                                        err = Ok(());
                                    } else {
                                        err = Err(e);
                                    }
                                }
                                _ => {
                                    err = Err(e);
                                }
                            }
                            break;
                        }
                    }
                }
            }
            reader_destroy(&mut r);
            drop(r);
            return (err, out, ctx.bytes_written);
        }
        Test_Sink::Reader_Stream => {
            let mut r: Reader = Reader::default();
            let mut err = reader_init(&mut r, ctx, props, expected, options);
            if err.is_ok() {
                let mut buffer: Vec<u8> = Vec::new();
                buffer.resize(70_000, 0);
                loop {
                    let choice = if (g.next() & 1) == 0 {
                        16
                    } else {
                        buffer.len()
                    };
                    let size = 1 + (g.next() as usize) % choice;
                    let result = reader_read(&mut r, &mut buffer[..size]);
                    match result {
                        Ok(n) => {
                            out.extend_from_slice(&buffer[..n]);
                            if n == 0 {
                                break;
                            }
                        }
                        Err(e) => {
                            match e {
                                Error::IO(io_err) => {
                                    if io_err == io::Error::EOF {
                                        err = Ok(());
                                    } else {
                                        err = Err(e);
                                    }
                                }
                                _ => {
                                    err = Err(e);
                                }
                            }
                            break;
                        }
                    }
                }
            }
            reader_destroy(&mut r);
            drop(r);
            return (err, out, ctx.bytes_written);
        }
    }
}

fn unpack_sink_kind(
    sink: Test_Sink,
    kind: Stream_Kind,
    input: &[u8],
    props: Properties,
    expected: isize,
    options: Options,
    g: &mut Lcg,
) -> Unpack_State {
    let mut result = Unpack_State {
        err: Ok(()),
        rest: [0; 5],
        rest_err: Ok(()),
        bytes_written: 0,
        output: Vec::new(),
    };
    match kind {
        Stream_Kind::Memory => {
            let mut ctx = init_context_from_slice(input);
            let run = run_sink(sink, &mut ctx, props, expected, options, g);
            result.err = run.0;
            result.output = run.1;
            result.bytes_written = run.2;
            if result.err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
        }
        Stream_Kind::Bytes_Reader => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 65_536,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let run = run_sink(sink, &mut ctx, props, expected, options, g);
            result.err = run.0;
            result.output = run.1;
            result.bytes_written = run.2;
            if result.err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
        }
        Stream_Kind::One_Byte_No_Seek => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 1,
                seekable: false,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let run = run_sink(sink, &mut ctx, props, expected, options, g);
            result.err = run.0;
            result.output = run.1;
            result.bytes_written = run.2;
            if result.err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let mut tr = Trickle_Reader {
                data: input,
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let run = run_sink(sink, &mut ctx, props, expected, options, g);
            result.err = run.0;
            result.output = run.1;
            result.bytes_written = run.2;
            if result.err.is_ok() {
                result.rest_err = ctx.read_slice(&mut result.rest);
            }
        }
    }
    return result;
}

fn sinks_chunk(output_size: usize, g: &mut Lcg) -> usize {
    let floor = output_size / 512;
    let choice = g.next() % 3;
    if choice == 0 {
        return 0;
    }
    if choice == 1 {
        return usize::max(1 + (g.next() as usize) % 64, floor);
    }
    return usize::max(1 + (g.next() as usize) % (64 * 1024), floor);
}

fn stream_check(
    label: &str,
    kind: Stream_Kind,
    input: &[u8],
    props: Properties,
    expected: isize,
    options: Test_Options,
    g: &mut Lcg,
) {
    let mem_options = build_options(&options, None);
    let want = unpack_memory_kind(kind, input, props, expected, mem_options);
    assert_eq!(
        want.bytes_written,
        want.output.len() as i64,
        "{:?} {:?} memory bytes_written",
        label,
        kind
    );
    let mut si: usize = 0;
    while si < SINKS.len() {
        let sink = SINKS[si];
        let mut opts = options;
        if opts.chunk_size == 0 {
            opts.chunk_size = sinks_chunk(want.output.len(), g) as isize;
        }
        let sink_options = build_options(&opts, None);
        let got = unpack_sink_kind(sink, kind, input, props, expected, sink_options, g);
        assert_eq!(
            got.err, want.err,
            "{:?} {:?} {:?} chunk {}: {:?}, memory {:?}",
            label, kind, sink, opts.chunk_size, got.err, want.err
        );
        assert!(
            got.output == want.output,
            "{:?} {:?} {:?} chunk {}: output differs {} vs {}",
            label,
            kind,
            sink,
            opts.chunk_size,
            got.output.len(),
            want.output.len()
        );
        assert_eq!(
            got.bytes_written,
            got.output.len() as i64,
            "{:?} {:?} {:?} bytes_written",
            label,
            kind,
            sink
        );
        if got.err.is_ok() {
            assert!(
                got.rest == want.rest && got.rest_err == want.rest_err,
                "{:?} {:?} {:?} rest differs",
                label,
                kind,
                sink
            );
        }
        si += 1;
    }
    return;
}

#[test]
fn ppmd_stream_round_trip() {
    let inputs = ppmd_inputs();
    let mut g = Lcg { state: 0x5ee2 };
    let text = lcg_text(&mut g, 3_000);
    let mixed_short = &inputs.mixed[..3_000];
    let mut di: usize = 0;
    while di < 2 {
        let data: &[u8] = if di == 0 { &text } else { mixed_short };
        let mut pi: usize = 0;
        while pi < PPMD_STREAM_PROPS.len() {
            let props = PPMD_STREAM_PROPS[pi];
            let input: &[u8] = if props.mem_size >= 1 << 20 {
                data
            } else {
                &data[..usize::min(data.len(), 12_000)]
            };
            let mut em: usize = 0;
            while em < 2 {
                let end_marker = em == 1;
                let mut packed: Vec<u8> = Vec::new();
                let err =
                    compress_to_dynamic(&mut packed, input, props, end_marker, Options::default());
                assert_eq!(err, Ok(()));
                packed.extend_from_slice(&PPMD_TEST_TRAILER);
                let mut ki: usize = 0;
                while ki < KINDS.len() {
                    let kind = KINDS[ki];
                    let chunk: isize = if (ki & 1) == 0 { 777 } else { 0 };
                    let opts = Test_Options {
                        chunk_size: chunk,
                        ..Test_Options::default()
                    };
                    stream_check(
                        "round trip",
                        kind,
                        &packed,
                        props,
                        input.len() as isize,
                        opts,
                        &mut g,
                    );
                    if end_marker {
                        let opts2 = Test_Options {
                            chunk_size: if chunk > 0 { 0 } else { 777 },
                            ..Test_Options::default()
                        };
                        stream_check(
                            "round trip unsized",
                            kind,
                            &packed,
                            props,
                            -1,
                            opts2,
                            &mut g,
                        );
                    }
                    ki += 1;
                }
                if props.order == 6 {
                    let opts3 = Test_Options {
                        chunk_size: 1,
                        ..Test_Options::default()
                    };
                    stream_check(
                        "round trip, chunk 1",
                        Stream_Kind::Memory,
                        &packed,
                        props,
                        input.len() as isize,
                        opts3,
                        &mut g,
                    );
                }
                em += 1;
            }
            pi += 1;
        }
        di += 1;
    }
    return;
}

#[test]
fn ppmd_stream_vectors() {
    let inputs = ppmd_inputs();
    let mut g = Lcg { state: 0x5ee5 };
    let zip5 = PPMD_VECTOR_ZIP5;
    let zip9 = PPMD_VECTOR_ZIP9;
    struct Vector<'a> {
        name: &'a str,
        packed: &'a [u8],
        props: Properties,
        expected: isize,
    }
    let vectors: [Vector; 6] = [
        Vector {
            name: "7z",
            packed: PPMD_VECTOR_7Z,
            props: props_7z(),
            expected: inputs.text.len() as isize,
        },
        Vector {
            name: "zip mx5",
            packed: &zip5[2..],
            props: props_zip5(),
            expected: inputs.text.len() as isize,
        },
        Vector {
            name: "zip mx5 unsized",
            packed: &zip5[2..],
            props: props_zip5(),
            expected: -1,
        },
        Vector {
            name: "zip mx9 unsized",
            packed: &zip9[2..],
            props: props_zip9(),
            expected: -1,
        },
        Vector {
            name: "restart unsized",
            packed: PPMD_VECTOR_I_RESTART,
            props: Properties {
                variant: Variant::I,
                order: 16,
                mem_size: 1 << 16,
                restore: Restore_Method::Restart,
            },
            expected: -1,
        },
        Vector {
            name: "cut off",
            packed: PPMD_VECTOR_I_CUT_OFF,
            props: Properties {
                variant: Variant::I,
                order: 16,
                mem_size: 1 << 16,
                restore: Restore_Method::Cut_Off,
            },
            expected: inputs.text.len() as isize,
        },
    ];
    let mut vi: usize = 0;
    while vi < vectors.len() {
        let v = &vectors[vi];
        let mut packed: Vec<u8> = v.packed.to_vec();
        packed.extend_from_slice(&PPMD_TEST_TRAILER);
        let mut ki: usize = 0;
        while ki < KINDS.len() {
            let chunks: [isize; 3] = [0, 1, 4096];
            let mut ci: usize = 0;
            while ci < chunks.len() {
                let opts = Test_Options {
                    chunk_size: chunks[ci],
                    ..Test_Options::default()
                };
                stream_check(
                    v.name, KINDS[ki], &packed, v.props, v.expected, opts, &mut g,
                );
                ci += 1;
            }
            ki += 1;
        }
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let err = decompress_to_writer(&mut aw, &mut ctx, v.props, v.expected, Options::default());
        assert_eq!(err, Ok(()), "{} writer", v.name);
        assert!(aw.out == inputs.text, "{} writer output differs", v.name);
        assert!(
            ctx.window() == PPMD_TEST_TRAILER,
            "{} input after stream",
            v.name
        );
        assert_eq!(ctx.bytes_written, inputs.text.len() as i64);
        vi += 1;
    }
    return;
}

#[test]
fn ppmd_stream_truncated() {
    let inputs = ppmd_inputs();
    let mut g = Lcg { state: 0x5ee6 };
    let input = inputs.text[..3000].to_vec();
    let props_list: [Properties; 2] = [
        Properties {
            variant: Variant::H,
            order: 8,
            mem_size: 1 << 16,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::I,
            order: 16,
            mem_size: 1 << 16,
            restore: Restore_Method::Cut_Off,
        },
    ];
    let mut pi: usize = 0;
    while pi < props_list.len() {
        let props = props_list[pi];
        let mut packed: Vec<u8> = Vec::new();
        assert_eq!(
            compress_to_dynamic(&mut packed, &input, props, true, Options::default()),
            Ok(())
        );
        let mut n: usize = 0;
        while n <= packed.len() {
            if n > 32 && n + 32 < packed.len() && (n % 16) != 0 {
                n += 1;
                continue;
            }
            let kind = if n % 7 != 0 {
                Stream_Kind::Memory
            } else {
                KINDS[(g.next() as usize) % KINDS.len()]
            };
            stream_check(
                "truncated",
                kind,
                &packed[..n],
                props,
                input.len() as isize,
                Test_Options::default(),
                &mut g,
            );
            let opts = Test_Options {
                max_output_size: (2 * input.len()) as isize,
                ..Test_Options::default()
            };
            stream_check(
                "truncated unsized",
                kind,
                &packed[..n],
                props,
                -1,
                opts,
                &mut g,
            );
            n += 1;
        }
        let mut mutated: Vec<u8> = packed.clone();
        let mut round: usize = 0;
        while round < 12 {
            mutated.copy_from_slice(&packed);
            let at = (g.next() as usize) % mutated.len();
            mutated[at] ^= (1 + g.next() % 255) as u8;
            let kind = KINDS[(g.next() as usize) % KINDS.len()];
            stream_check(
                "corrupt",
                kind,
                &mutated,
                props,
                input.len() as isize,
                Test_Options::default(),
                &mut g,
            );
            let opts = Test_Options {
                max_output_size: (2 * input.len()) as isize,
                ..Test_Options::default()
            };
            stream_check("corrupt unsized", kind, &mutated, props, -1, opts, &mut g);
            round += 1;
        }
        pi += 1;
    }
    return;
}

#[test]
fn ppmd_stream_options() {
    let inputs = ppmd_inputs();
    let input = inputs.mixed[..20_000].to_vec();
    let props = Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let mut packed: Vec<u8> = Vec::new();
    assert_eq!(
        compress_to_dynamic(&mut packed, &input, props, true, Options::default()),
        Ok(())
    );
    let mut g = Lcg { state: 0x5ee7 };
    let limits: [isize; 5] = [
        1,
        1000,
        input.len() as isize - 1,
        input.len() as isize,
        input.len() as isize + 1,
    ];
    let mut li: usize = 0;
    while li < limits.len() {
        let mut ki: usize = 0;
        while ki < KINDS.len() {
            let opts = Test_Options {
                max_output_size: limits[li],
                ..Test_Options::default()
            };
            stream_check(
                "max_output_size",
                KINDS[ki],
                &packed,
                props,
                -1,
                opts,
                &mut g,
            );
            ki += 1;
        }
        li += 1;
    }
    let opts = Test_Options {
        max_output_size: input.len() as isize - 1,
        ..Test_Options::default()
    };
    stream_check(
        "expected over the limit",
        Stream_Kind::Memory,
        &packed,
        props,
        input.len() as isize,
        opts,
        &mut g,
    );

    struct Bad {
        name: &'static str,
        options: Test_Options,
    }
    let bad: [Bad; 4] = [
        Bad {
            name: "max_output_size",
            options: Test_Options {
                max_output_size: -1,
                ..Test_Options::default()
            },
        },
        Bad {
            name: "max_memory",
            options: Test_Options {
                max_memory: -1,
                ..Test_Options::default()
            },
        },
        Bad {
            name: "chunk_size",
            options: Test_Options {
                chunk_size: -1,
                ..Test_Options::default()
            },
        },
        Bad {
            name: "progress_interval",
            options: Test_Options {
                progress_interval: -1,
                ..Test_Options::default()
            },
        },
    ];
    let mut bi: usize = 0;
    while bi < bad.len() {
        let opts = build_options(&bad[bi].options, None);
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let werr = decompress_to_writer(&mut aw, &mut ctx, props, -1, opts);
        assert_eq!(
            werr,
            Err(Error::General(General_Error::Incompatible_Options)),
            "writer {}",
            bad[bi].name
        );
        let opts2 = build_options(&bad[bi].options, None);
        let mut ctx2 = init_context_from_slice(&packed);
        let mut r: Reader = Reader::default();
        let rerr = reader_init(&mut r, &mut ctx2, props, -1, opts2);
        assert_eq!(
            rerr,
            Err(Error::General(General_Error::Incompatible_Options)),
            "reader {}",
            bad[bi].name
        );
        let mut buf = [0u8; 16];
        let read = reader_read(&mut r, &mut buf);
        assert_eq!(
            read,
            Err(Error::General(General_Error::Incompatible_Options)),
            "reader read {}",
            bad[bi].name
        );
        reader_destroy(&mut r);
        bi += 1;
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let mut opts = Options::default();
        opts.buffer = Some(Vec::new());
        let err = decompress_to_writer(&mut aw, &mut ctx, props, -1, opts);
        assert_eq!(
            err,
            Err(Error::General(General_Error::Incompatible_Options))
        );
    }

    struct Mem_Case {
        max_memory: isize,
        chunk_size: isize,
        use_buffer: bool,
        want: Result<(), Error>,
    }
    let memory_cases: [Mem_Case; 6] = [
        Mem_Case {
            max_memory: props.mem_size as isize + CHUNK_SIZE as isize - 1,
            chunk_size: 0,
            use_buffer: false,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Mem_Case {
            max_memory: props.mem_size as isize + CHUNK_SIZE as isize,
            chunk_size: 0,
            use_buffer: false,
            want: Ok(()),
        },
        Mem_Case {
            max_memory: props.mem_size as isize + 99,
            chunk_size: 100,
            use_buffer: false,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Mem_Case {
            max_memory: props.mem_size as isize + 100,
            chunk_size: 100,
            use_buffer: false,
            want: Ok(()),
        },
        Mem_Case {
            max_memory: props.mem_size as isize,
            chunk_size: 0,
            use_buffer: true,
            want: Ok(()),
        },
        Mem_Case {
            max_memory: props.mem_size as isize - 1,
            chunk_size: 0,
            use_buffer: true,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
    ];
    let mut mi: usize = 0;
    while mi < memory_cases.len() {
        let c = &memory_cases[mi];
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let base = Test_Options {
            max_memory: c.max_memory,
            chunk_size: c.chunk_size,
            ..Test_Options::default()
        };
        let opts = if c.use_buffer {
            let mut buffer: Vec<u8> = Vec::new();
            buffer.resize(100, 0);
            build_options_buffer(&base, buffer, None)
        } else {
            build_options(&base, None)
        };
        let err = decompress_to_writer(&mut aw, &mut ctx, props, -1, opts);
        assert_eq!(err, c.want, "memory case {}", mi);
        if c.want.is_ok() {
            assert!(aw.out == input, "memory case {} output differs", mi);
        }
        mi += 1;
    }
    let limits_reader: [isize; 2] = [props.mem_size as isize - 1, props.mem_size as isize];
    let mut ri: usize = 0;
    while ri < limits_reader.len() {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader = Reader::default();
        let opts = build_options(
            &Test_Options {
                max_memory: limits_reader[ri],
                ..Test_Options::default()
            },
            None,
        );
        let err = reader_init(&mut r, &mut ctx, props, -1, opts);
        let want = if limits_reader[ri] < props.mem_size as isize {
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        } else {
            Ok(())
        };
        assert_eq!(err, want, "reader max_memory {}", limits_reader[ri]);
        reader_destroy(&mut r);
        ri += 1;
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(1000);
        let opts = build_options(
            &Test_Options {
                chunk_size: 300,
                ..Test_Options::default()
            },
            None,
        );
        let err = decompress_to_writer(&mut aw, &mut ctx, props, -1, opts);
        assert_eq!(err, Err(Error::IO(io::Error::Short_Write)));
        assert!(
            aw.out.len() == 1000 && aw.out == input[..1000],
            "failing writer bytes {}",
            aw.out.len()
        );
    }
    {
        let freeze = Properties {
            variant: Variant::I,
            order: 8,
            mem_size: 1 << 20,
            restore: Restore_Method::Freeze,
        };
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let err = decompress_to_writer(&mut aw, &mut ctx, freeze, -1, Options::default());
        assert_eq!(
            err,
            Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method))
        );
    }
    return;
}

#[test]
fn ppmd_reader_stream() {
    let inputs = ppmd_inputs();
    let props = Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let mut packed: Vec<u8> = Vec::new();
    assert_eq!(
        compress_to_dynamic(&mut packed, &inputs.text, props, true, Options::default()),
        Ok(())
    );
    let mut ctx = init_context_from_slice(&packed);
    let mut r: Reader = Reader::default();
    assert_eq!(
        reader_init(&mut r, &mut ctx, props, -1, Options::default()),
        Ok(())
    );
    let mut output: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 1000];
    loop {
        let result = reader_read(&mut r, &mut chunk);
        match result {
            Ok(n) => {
                output.extend_from_slice(&chunk[..n]);
            }
            Err(e) => {
                assert_eq!(e, Error::IO(io::Error::EOF), "stream read error");
                break;
            }
        }
    }
    assert!(
        output == inputs.text,
        "stream read output {} vs {}",
        output.len(),
        inputs.text.len()
    );
    let mut after = [0u8; 10];
    assert_eq!(
        reader_read(&mut r, &mut after),
        Err(Error::IO(io::Error::EOF)),
        "read after end"
    );
    let mut empty: [u8; 0] = [];
    assert_eq!(
        reader_read(&mut r, &mut empty),
        Ok(0),
        "empty read after end"
    );
    reader_destroy(&mut r);
    assert!(r.decoder.model_i.is_none());
    drop(r);
    assert_eq!(ctx.bytes_written, inputs.text.len() as i64);
    assert!(ctx.window_len() == 0);
    return;
}

fn ppmd_writer_pack(
    input: &[u8],
    props: Properties,
    end_marker: bool,
    options: Test_Options,
    output: &mut Vec<u8>,
    split_max: usize,
    as_stream: bool,
    g: &mut Lcg,
) -> Result<(), Error> {
    let mut aw = Append_Writer::new(-1);
    let mut pw: Writer = Writer::default();
    let base = options;
    let opts = build_options(&base, None);
    match writer_init(&mut pw, &mut aw, props, end_marker, opts) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut pos: usize = 0;
    while pos < input.len() {
        let size = usize::min(input.len() - pos, 1 + (g.next() as usize) % split_max);
        let n = writer_write(&mut pw, &input[pos..pos + size]);
        match n {
            Ok(written) => {
                pos += written;
            }
            Err(err) => {
                writer_destroy(&mut pw);
                return Err(err);
            }
        }
    }
    if as_stream {}
    let finish = writer_finish(&mut pw);
    let ret = match finish {
        Ok(()) => Ok(()),
        Err(err) => Err(err),
    };
    writer_destroy(&mut pw);
    drop(pw);
    output.extend_from_slice(&aw.out);
    return ret;
}

#[test]
fn ppmd_writer_identity() {
    let inputs = ppmd_inputs();
    let mut g = Lcg { state: 0x5ee3 };
    let text = lcg_text(&mut g, 10_000);
    let mixed_short = inputs.mixed[..10_000].to_vec();
    struct Writer_Case {
        options: Test_Options,
        split: usize,
        as_stream: bool,
        buffer: Option<Vec<u8>>,
    }
    let cases: [Writer_Case; 5] = [
        Writer_Case {
            options: Test_Options::default(),
            split: 1 << 20,
            as_stream: false,
            buffer: None,
        },
        Writer_Case {
            options: Test_Options::default(),
            split: 16,
            as_stream: true,
            buffer: None,
        },
        Writer_Case {
            options: Test_Options {
                chunk_size: 1,
                ..Test_Options::default()
            },
            split: 5000,
            as_stream: false,
            buffer: None,
        },
        Writer_Case {
            options: Test_Options::default(),
            split: 300,
            as_stream: true,
            buffer: Some(vec![0; 7]),
        },
        Writer_Case {
            options: Test_Options::default(),
            split: 70_000,
            as_stream: false,
            buffer: Some(vec![0; 1]),
        },
    ];
    let mut inputs_list: Vec<Vec<u8>> = Vec::new();
    inputs_list.push(text);
    inputs_list.push(mixed_short);
    inputs_list.push(Vec::new());
    inputs_list.push(vec![b'x']);
    let mut ii: usize = 0;
    while ii < inputs_list.len() {
        let input = &inputs_list[ii];
        let mut pi: usize = 0;
        while pi < PPMD_STREAM_PROPS.len() {
            let props = PPMD_STREAM_PROPS[pi];
            let mut em: usize = 0;
            while em < 2 {
                let end_marker = em == 1;
                let mut want: Vec<u8> = Vec::new();
                assert_eq!(
                    compress_to_dynamic(&mut want, input, props, end_marker, Options::default()),
                    Ok(())
                );
                let mut ci: usize = 0;
                while ci < cases.len() {
                    let c = &cases[ci];
                    let mut got: Vec<u8> = Vec::new();
                    let opts = c.options;
                    let mut aw = Append_Writer::new(-1);
                    let mut pw: Writer = Writer::default();
                    let options = match &c.buffer {
                        Some(buffer) => build_options_buffer(&opts, buffer.clone(), None),
                        None => build_options(&opts, None),
                    };
                    assert_eq!(
                        writer_init(&mut pw, &mut aw, props, end_marker, options),
                        Ok(())
                    );
                    let mut pos: usize = 0;
                    while pos < input.len() {
                        let size = usize::min(input.len() - pos, 1 + (g.next() as usize) % c.split);
                        match writer_write(&mut pw, &input[pos..pos + size]) {
                            Ok(n) => pos += n,
                            Err(err) => panic!("writer write {:?}", err),
                        }
                    }
                    assert_eq!(
                        writer_finish(&mut pw),
                        Ok(()),
                        "writer finish case {} input {} props {} end {} stream {}",
                        ci,
                        ii,
                        pi,
                        end_marker,
                        c.as_stream
                    );
                    writer_destroy(&mut pw);
                    drop(pw);
                    got.extend_from_slice(&aw.out);
                    assert!(
                        got == want,
                        "{} end {} {} bytes case {}: {} vs {}",
                        ii,
                        end_marker,
                        input.len(),
                        ci,
                        got.len(),
                        want.len()
                    );
                    ci += 1;
                }
                em += 1;
            }
            pi += 1;
        }
        ii += 1;
    }
    let _ = opts_none;
    return;
}

#[test]
fn ppmd_writer_lifecycle() {
    let inputs = ppmd_inputs();
    let props = Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let mut want: Vec<u8> = Vec::new();
    assert_eq!(
        compress_to_dynamic(&mut want, &inputs.mixed, props, false, Options::default()),
        Ok(())
    );
    {
        let mut aw = Append_Writer::new(-1);
        let mut pw: Writer = Writer::default();
        assert_eq!(
            writer_init(&mut pw, &mut aw, props, false, Options::default()),
            Ok(())
        );
        match writer_write(&mut pw, &inputs.mixed) {
            Ok(n) => assert_eq!(n, inputs.mixed.len()),
            Err(err) => panic!("stream write {:?}", err),
        }
        assert_eq!(writer_finish(&mut pw), Ok(()));
        assert_eq!(writer_finish(&mut pw), Ok(()));
        let again = writer_write(&mut pw, &[1]);
        assert_eq!(again, Err(Error::IO(io::Error::Closed)));
        writer_destroy(&mut pw);
        drop(pw);
        assert!(aw.out == want);
    }
    {
        let mut got: Vec<u8> = Vec::new();
        let mut aw = Append_Writer::new(100);
        let mut pw: Writer = Writer::default();
        let opts = build_options(
            &Test_Options {
                chunk_size: 64,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(writer_init(&mut pw, &mut aw, props, false, opts), Ok(()));
        let mut err: Result<usize, Error> = Ok(0);
        let mut i: usize = 0;
        while i < inputs.mixed.len() {
            let end = usize::min(i + 1000, inputs.mixed.len());
            err = writer_write(&mut pw, &inputs.mixed[i..end]);
            match &err {
                Err(_) => break,
                Ok(_) => {}
            }
            i += 1000;
        }
        assert_eq!(err, Err(Error::IO(io::Error::Short_Write)));
        assert_eq!(
            writer_write(&mut pw, &[1]),
            Err(Error::IO(io::Error::Short_Write))
        );
        assert_eq!(
            writer_finish(&mut pw),
            Err(Error::IO(io::Error::Short_Write))
        );
        writer_destroy(&mut pw);
        drop(pw);
        got.extend_from_slice(&aw.out);
        assert!(
            got.len() == 100 && got == want[..100],
            "failing writer: {} bytes",
            got.len()
        );
    }
    struct Init_Case {
        props: Properties,
        plan: u8,
        want: Result<(), Error>,
    }
    let init_cases: [Init_Case; 11] = [
        Init_Case {
            props,
            plan: 1,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Init_Case {
            props,
            plan: 2,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Init_Case {
            props,
            plan: 3,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Init_Case {
            props,
            plan: 4,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Init_Case {
            props,
            plan: 5,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Init_Case {
            props,
            plan: 6,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Init_Case {
            props,
            plan: 7,
            want: Ok(()),
        },
        Init_Case {
            props,
            plan: 8,
            want: Ok(()),
        },
        Init_Case {
            props,
            plan: 9,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Init_Case {
            props: Properties {
                variant: Variant::I,
                order: 8,
                mem_size: 1 << 20,
                restore: Restore_Method::Freeze,
            },
            plan: 0,
            want: Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method)),
        },
        Init_Case {
            props: Properties {
                variant: Variant::H,
                order: 1,
                mem_size: 1 << 20,
                restore: Restore_Method::Restart,
            },
            plan: 0,
            want: Err(Error::PPMd(PPMd_Error::Invalid_Properties)),
        },
    ];
    let mut ci: usize = 0;
    while ci < init_cases.len() {
        let c = &init_cases[ci];
        let mut aw = Append_Writer::new(-1);
        let mut pw: Writer = Writer::default();
        let options = match c.plan {
            1 => build_options(
                &Test_Options {
                    max_output_size: -1,
                    ..Test_Options::default()
                },
                None,
            ),
            2 => build_options(
                &Test_Options {
                    max_memory: -1,
                    ..Test_Options::default()
                },
                None,
            ),
            3 => build_options(
                &Test_Options {
                    chunk_size: -1,
                    ..Test_Options::default()
                },
                None,
            ),
            4 => build_options(
                &Test_Options {
                    progress_interval: -1,
                    ..Test_Options::default()
                },
                None,
            ),
            5 => build_options_buffer(&Test_Options::default(), Vec::new(), None),
            6 => build_options(
                &Test_Options {
                    max_memory: props.mem_size as isize + CHUNK_SIZE as isize - 1,
                    ..Test_Options::default()
                },
                None,
            ),
            7 => build_options(
                &Test_Options {
                    max_memory: props.mem_size as isize + CHUNK_SIZE as isize,
                    ..Test_Options::default()
                },
                None,
            ),
            8 => build_options_buffer(
                &Test_Options {
                    max_memory: props.mem_size as isize,
                    ..Test_Options::default()
                },
                vec![0; 10],
                None,
            ),
            9 => build_options_buffer(
                &Test_Options {
                    max_memory: props.mem_size as isize - 1,
                    ..Test_Options::default()
                },
                vec![0; 10],
                None,
            ),
            _ => build_options(&Test_Options::default(), None),
        };
        let result = writer_init(&mut pw, &mut aw, c.props, false, options);
        assert_eq!(result, c.want, "init case {}", ci);
        if let Err(err) = c.want {
            let write_err = writer_write(&mut pw, &[1]);
            assert_eq!(write_err, Err(err), "write after failed init {}", ci);
        }
        writer_destroy(&mut pw);
        ci += 1;
    }
    return;
}

fn progress_expect(
    label: &str,
    calls: &[crate::common::Progress],
    total_in: i64,
    total_out: i64,
    max_in: i64,
    max_out: i64,
) {
    let mut prev = crate::common::Progress::default();
    let mut i: usize = 0;
    while i < calls.len() {
        let c = &calls[i];
        assert!(
            c.total_in == total_in && c.total_out == total_out,
            "{} call {}: totals {}, {} want {}, {}",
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
            "{} call {} archive",
            label,
            i
        );
        assert!(
            c.bytes_in >= prev.bytes_in && c.bytes_out >= prev.bytes_out,
            "{} call {} monotonic",
            label,
            i
        );
        assert!(
            c.bytes_in <= max_in && (max_out < 0 || c.bytes_out <= max_out),
            "{} call {} past end",
            label,
            i
        );
        prev = c.clone();
        i += 1;
    }
    return;
}

#[test]
fn ppmd_progress() {
    let mut g = Lcg { state: 0x5ee4 };
    let text = lcg_text(&mut g, 50_000);
    let props = Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let mut packed: Vec<u8> = Vec::new();
    assert_eq!(
        compress_to_dynamic(&mut packed, &text, props, true, Options::default()),
        Ok(())
    );
    let mut log = Ppmd_Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };

    {
        let mut output: Vec<u8> = Vec::new();
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 4096,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            decompress_from_bytes(&mut output, &packed, props, text.len() as isize, opts),
            Ok(())
        );
        assert!(output == text);
        assert_eq!(log.calls.len(), text.len() / 4096);
        progress_expect(
            "memory decode",
            &log.calls,
            packed.len() as i64,
            text.len() as i64,
            packed.len() as i64,
            -1,
        );
        let mut i: usize = 0;
        while i < log.calls.len() {
            assert_eq!(log.calls[i].bytes_out, (i as i64 + 1) * 4096);
            i += 1;
        }
        log.calls.clear();
        let opts = build_options(&Test_Options::default(), Some(&mut log));
        assert_eq!(
            decompress_from_bytes(&mut output, &packed, props, -1, opts),
            Ok(())
        );
        assert_eq!(log.calls.len(), 0);
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 1,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            decompress_from_bytes(&mut output, &packed, props, -1, opts),
            Ok(())
        );
        assert_eq!(log.calls.len(), text.len());
        progress_expect(
            "memory decode unsized",
            &log.calls,
            packed.len() as i64,
            -1,
            packed.len() as i64,
            -1,
        );
        log.cancel_at = 3;
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 4096,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            decompress_from_bytes(&mut output, &packed, props, text.len() as isize, opts),
            Err(Error::General(General_Error::Canceled))
        );
        assert_eq!(output.len(), 3 * 4096);
        assert!(output == text[..3 * 4096]);
        log.cancel_at = 0;
    }
    {
        let mut output: Vec<u8> = Vec::new();
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                chunk_size: 5000,
                progress_interval: 4096,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            decompress_to_writer(&mut aw, &mut ctx, props, text.len() as isize, opts),
            Ok(())
        );
        output.extend_from_slice(&aw.out);
        assert!(output == text);
        assert_eq!(log.calls.len(), (text.len() + 4999) / 5000);
        progress_expect(
            "writer decode",
            &log.calls,
            packed.len() as i64,
            text.len() as i64,
            packed.len() as i64,
            -1,
        );
        let mut i: usize = 0;
        while i < log.calls.len() {
            assert_eq!(
                log.calls[i].bytes_out,
                usize::min((i + 1) * 5000, text.len()) as i64
            );
            i += 1;
        }
        output.clear();
        let mut ctx2 = init_context_from_slice(&packed);
        let mut aw2 = Append_Writer::new(-1);
        log.cancel_at = 2;
        log.calls.clear();
        let opts2 = build_options(
            &Test_Options {
                chunk_size: 5000,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            decompress_to_writer(&mut aw2, &mut ctx2, props, text.len() as isize, opts2),
            Err(Error::General(General_Error::Canceled))
        );
        assert_eq!(aw2.out.len(), 10_000);
        log.cancel_at = 0;
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader = Reader::default();
        log.calls.clear();
        let opts = build_options(&Test_Options::default(), Some(&mut log));
        assert_eq!(reader_init(&mut r, &mut ctx, props, -1, opts), Ok(()));
        let mut buffer = [0u8; 3000];
        let mut total: usize = 0;
        loop {
            let result = reader_read(&mut r, &mut buffer);
            match result {
                Ok(n) => total += n,
                Err(e) => {
                    assert_eq!(e, Error::IO(io::Error::EOF));
                    break;
                }
            }
        }
        assert_eq!(total, text.len());
        reader_destroy(&mut r);
        drop(r);
        assert_eq!(log.calls.len(), (text.len() + 2999) / 3000);
        progress_expect(
            "reader",
            &log.calls,
            packed.len() as i64,
            -1,
            packed.len() as i64,
            -1,
        );
        let mut i: usize = 0;
        while i < log.calls.len() {
            assert_eq!(
                log.calls[i].bytes_out,
                usize::min((i + 1) * 3000, text.len()) as i64
            );
            i += 1;
        }

        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader = Reader::default();
        log.cancel_at = 2;
        log.calls.clear();
        let opts = build_options(&Test_Options::default(), Some(&mut log));
        assert_eq!(reader_init(&mut r, &mut ctx, props, -1, opts), Ok(()));
        let r1 = reader_read(&mut r, &mut buffer);
        let r2 = reader_read(&mut r, &mut buffer);
        let r3 = reader_read(&mut r, &mut buffer);
        reader_destroy(&mut r);
        drop(r);
        log.cancel_at = 0;
        assert!(
            r1 == Ok(3000) && r2 == Ok(3000) && r3 == Err(Error::General(General_Error::Canceled)),
            "reader cancel {:?} {:?} {:?}",
            r1,
            r2,
            r3
        );
    }
    {
        let mut got: Vec<u8> = Vec::new();
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 7000,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Ok(())
        );
        assert!(got == packed);
        assert_eq!(log.calls.len(), (text.len() + 6999) / 7000);
        progress_expect(
            "memory encode",
            &log.calls,
            text.len() as i64,
            -1,
            text.len() as i64,
            packed.len() as i64,
        );
        let mut i: usize = 0;
        while i < log.calls.len() {
            assert_eq!(
                log.calls[i].bytes_in,
                usize::min((i + 1) * 7000, text.len()) as i64
            );
            i += 1;
        }
        let mut slice: Vec<u8> = Vec::new();
        slice.resize(packed.len(), 0);
        log.calls.clear();
        let opts = build_options(&Test_Options::default(), Some(&mut log));
        let slice_result = compress_to_slice(&mut slice, &text, props, true, opts);
        assert!(
            slice_result == Ok(packed.len()) && slice == packed,
            "slice encode {:?}",
            slice_result
        );
        assert_eq!(log.calls.len(), 1);
        log.cancel_at = 2;
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 7000,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Err(Error::General(General_Error::Canceled))
        );
        assert_eq!(got.len(), 0);
        log.calls.clear();
        let opts = build_options(
            &Test_Options {
                progress_interval: 7000,
                ..Test_Options::default()
            },
            Some(&mut log),
        );
        let slice_result = compress_to_slice(&mut slice, &text, props, true, opts);
        assert_eq!(slice_result, Err(Error::General(General_Error::Canceled)));
        log.cancel_at = 0;
        let opts = build_options(
            &Test_Options {
                progress_interval: -1,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Err(Error::General(General_Error::Incompatible_Options))
        );
        let opts = build_options(
            &Test_Options {
                max_memory: props.mem_size as isize - 1,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
        let opts = build_options(
            &Test_Options {
                max_output_size: packed.len() as isize - 1,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Err(Error::General(General_Error::Output_Too_Short))
        );
        let opts = build_options(
            &Test_Options {
                max_output_size: packed.len() as isize,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(
            compress_to_dynamic(&mut got, &text, props, true, opts),
            Ok(())
        );
        let opts = build_options(
            &Test_Options {
                max_output_size: packed.len() as isize - 1,
                ..Test_Options::default()
            },
            None,
        );
        assert_eq!(
            compress_to_slice(&mut slice, &text, props, true, opts),
            Err(Error::General(General_Error::Output_Too_Short))
        );
    }
    {
        let opts = Test_Options {
            chunk_size: 1000,
            ..Test_Options::default()
        };
        let mut lg = Ppmd_Progress_Log {
            calls: Vec::new(),
            cancel_at: 0,
        };
        let mut aw = Append_Writer::new(-1);
        let mut pw: Writer = Writer::default();
        let base = build_options(&opts, Some(&mut lg));
        assert_eq!(writer_init(&mut pw, &mut aw, props, true, base), Ok(()));
        let mut pos: usize = 0;
        while pos < text.len() {
            let size = usize::min(text.len() - pos, 1 + (g.next() as usize) % 3000);
            match writer_write(&mut pw, &text[pos..pos + size]) {
                Ok(n) => pos += n,
                Err(err) => panic!("writer write {:?}", err),
            }
        }
        assert_eq!(writer_finish(&mut pw), Ok(()));
        assert!(aw.out == packed);
        let flushes = (packed.len() + 999) / 1000;
        assert!(
            lg.calls.len() == flushes || lg.calls.len() + 1 == flushes,
            "writer encode {} calls for {} bytes",
            lg.calls.len(),
            packed.len()
        );
        progress_expect(
            "writer encode",
            &lg.calls,
            -1,
            -1,
            text.len() as i64,
            packed.len() as i64,
        );
        let last = &lg.calls[lg.calls.len() - 1];
        assert_eq!(last.bytes_in, text.len() as i64);
        assert_eq!(last.bytes_out, packed.len() as i64);
        let mut i: usize = 0;
        while i + 1 < lg.calls.len() {
            assert_eq!(lg.calls[i].bytes_out % 1000, 0);
            i += 1;
        }
    }
    return;
}

#[test]
fn ppmd_stream_fuzz() {
    const FUZZ_ITERS: usize = 4;
    let mut g = Lcg { state: 0x1234abcd };
    let text = lcg_text(&mut g, 40_000);
    let mut iter: usize = 0;
    while iter < FUZZ_ITERS {
        let mut props = Properties::default();
        props.variant = if (g.next() & 1) == 0 {
            Variant::H
        } else {
            Variant::I
        };
        let max_order = if props.variant == Variant::H { 23 } else { 15 };
        props.order = (2 + (g.next() as usize) % max_order) as u8;
        props.mem_size = 1u32 << (11 + (g.next() as usize) % 10);
        props.restore = Restore_Method::Restart;
        if props.variant == Variant::I
            && (g.next() & 1) == 0
            && props.mem_size >= crate::common::CUT_OFF_MEM_SIZE_MIN
        {
            props.restore = Restore_Method::Cut_Off;
        }
        let mut input: Vec<u8> = Vec::new();
        while input.len() < 30_000 && (g.next() & 3) != 0 {
            match g.next() % 3 {
                0 => {
                    let start = (g.next() as usize) % text.len();
                    let len = (g.next() as usize) % (text.len() - start + 1);
                    input.extend_from_slice(&text[start..start + len]);
                }
                1 => {
                    let count = (g.next() as usize) % 3000;
                    let mut i: usize = 0;
                    while i < count {
                        input.push(g.next() as u8);
                        i += 1;
                    }
                }
                _ => {
                    let b = g.next() as u8;
                    let count = (g.next() as usize) % 5000;
                    let mut i: usize = 0;
                    while i < count {
                        input.push(b);
                        i += 1;
                    }
                }
            }
        }
        let end_marker = (g.next() & 1) == 0;
        let mut packed: Vec<u8> = Vec::new();
        assert_eq!(
            compress_to_dynamic(&mut packed, &input, props, end_marker, Options::default()),
            Ok(())
        );

        let split_options = Test_Options {
            chunk_size: if (g.next() & 1) == 0 {
                1 + (g.next() as usize % 5000) as isize
            } else {
                0
            },
            ..Test_Options::default()
        };
        let mut written: Vec<u8> = Vec::new();
        let split_max = 1 + (g.next() as usize) % 20_000;
        let as_stream = (g.next() & 1) == 0;
        let err = ppmd_writer_pack(
            &input,
            props,
            end_marker,
            split_options,
            &mut written,
            split_max,
            as_stream,
            &mut g,
        );
        assert!(
            err.is_ok() && written == packed,
            "fuzz writer {:?} end {} {} bytes: {:?}",
            props,
            end_marker,
            input.len(),
            err
        );

        let mut packed_trailer = packed.clone();
        packed_trailer.extend_from_slice(&PPMD_TEST_TRAILER);
        let kind = KINDS[(g.next() as usize) % KINDS.len()];
        let opt = Test_Options {
            max_output_size: (2 * input.len() + 1000) as isize,
            ..Test_Options::default()
        };
        stream_check(
            "fuzz",
            kind,
            &packed_trailer,
            props,
            input.len() as isize,
            opt,
            &mut g,
        );
        if end_marker {
            stream_check(
                "fuzz unsized",
                kind,
                &packed_trailer,
                props,
                -1,
                opt,
                &mut g,
            );
        }

        let mut mutated: Vec<u8> = packed_trailer.clone();
        match g.next() % 3 {
            0 => {
                let len = (g.next() as usize) % (mutated.len() + 1);
                mutated.truncate(len);
            }
            _ => {
                let flips = 1 + (g.next() as usize) % 3;
                let mut f: usize = 0;
                while f < flips && mutated.len() > 0 {
                    let at = (g.next() as usize) % mutated.len();
                    mutated[at] ^= (1 + g.next() % 255) as u8;
                    f += 1;
                }
            }
        }
        let expected: isize;
        match g.next() % 3 {
            0 => expected = input.len() as isize,
            1 => expected = ((g.next() as usize) % (input.len() + 2)) as isize,
            _ => expected = -1,
        }
        stream_check("fuzz mutated", kind, &mutated, props, expected, opt, &mut g);
        iter += 1;
    }
    return;
}

#[test]
fn ppmd_reader_progress_final_fill() {
    let mut g = Lcg { state: 0xf17a };
    let chunks: [usize; 2] = [1000, 4096];
    let mut ci: usize = 0;
    while ci < chunks.len() {
        let chunk = chunks[ci];
        let step = chunk;
        let mut sizes: [usize; 12] = [0; 12];
        let mut k: usize = 1;
        while k <= 4 {
            let base = step * k;
            sizes[3 * (k - 1)] = base - 1;
            sizes[3 * (k - 1) + 1] = base;
            sizes[3 * (k - 1) + 2] = base + 1;
            k += 1;
        }
        let mut si: usize = 0;
        while si < sizes.len() {
            let size = sizes[si];
            let text = lcg_text(&mut g, size);
            let mut packed: Vec<u8> = Vec::new();
            let props = Properties {
                variant: Variant::H,
                order: 6,
                mem_size: 1 << 20,
                restore: Restore_Method::Restart,
            };
            assert_eq!(
                compress_to_dynamic(&mut packed, &text, props, true, Options::default()),
                Ok(())
            );
            let mut pull: usize = 0;
            while pull < 2 {
                let mut log = Ppmd_Progress_Log {
                    calls: Vec::new(),
                    cancel_at: 0,
                };
                let mut output: Vec<u8> = Vec::new();
                let opts = build_options(
                    &Test_Options {
                        chunk_size: chunk as isize,
                        ..Test_Options::default()
                    },
                    Some(&mut log),
                );
                let err;
                if pull == 0 {
                    let mut ctx = init_context_from_slice(&packed);
                    let mut aw = Append_Writer::new(-1);
                    err = decompress_to_writer(&mut aw, &mut ctx, props, -1, opts);
                    output = aw.out;
                } else {
                    let mut ctx = init_context_from_slice(&packed);
                    let mut r: Reader = Reader::default();
                    let init = reader_init(&mut r, &mut ctx, props, -1, opts);
                    let mut buffer: Vec<u8> = Vec::new();
                    buffer.resize(step.max(1024), 0);
                    let mut result = init;
                    let mut idle: usize = 0;
                    while result.is_ok() && idle < 4 {
                        let read = reader_read(&mut r, &mut buffer);
                        match read {
                            Ok(n) => {
                                output.extend_from_slice(&buffer[..n]);
                                if n == 0 {
                                    idle += 1;
                                } else {
                                    idle = 0;
                                }
                            }
                            Err(e) => {
                                if e == Error::IO(io::Error::EOF) {
                                    result = Ok(());
                                } else {
                                    result = Err(e);
                                }
                                break;
                            }
                        }
                    }
                    err = result;
                    reader_destroy(&mut r);
                }
                assert!(
                    err.is_ok() && output == text,
                    "chunk {} size {} pull {}: {:?}",
                    chunk,
                    size,
                    pull,
                    err
                );
                assert!(log.calls.len() > 0, "no progress calls");
                let last = &log.calls[log.calls.len() - 1];
                assert!(
                    last.bytes_in == packed.len() as i64 && last.bytes_out == text.len() as i64,
                    "chunk {} size {} pull {}: last {:?}",
                    chunk,
                    size,
                    pull,
                    last
                );
                pull += 1;
            }
            si += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn ppmd_decoder_input_errors() {
    let mut g = Lcg { state: 0x1e77 };
    let text = lcg_text(&mut g, 8_000);
    let props = Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let mut packed: Vec<u8> = Vec::new();
    assert_eq!(
        compress_to_dynamic(&mut packed, &text, props, true, Options::default()),
        Ok(())
    );
    let first = packed.len();
    let cuts: [usize; 4] = [0, 1, first / 3, 2 * first / 3];
    let fails: [Option<io::Error>; 3] = [
        Some(io::Error::Permission_Denied),
        None,
        Some(io::Error::EOF),
    ];
    let mut ci: usize = 0;
    while ci < cuts.len() {
        let cut = cuts[ci];
        let mut fi: usize = 0;
        while fi < fails.len() {
            let fail = fails[fi];
            let want: Result<(), Error>;
            match fail {
                Some(err) => {
                    if err == io::Error::Permission_Denied {
                        want = Err(Error::IO(err));
                    } else if cut == 0 || cut == first || cut == first + 1 {
                        fi += 1;
                        continue;
                    } else {
                        want = Err(Error::General(General_Error::Stream_Too_Short));
                    }
                }
                None => {
                    want = Err(Error::IO(io::Error::No_Progress));
                }
            }
            let mut mode: usize = 0;
            while mode < 3 {
                let input: Vec<u8> = packed[..cut].to_vec();
                let err;
                if mode == 0 {
                    let mut tr = Stall_Reader {
                        data: &input,
                        position: 0,
                        fail,
                        chunk: 1000,
                        hiccups: 3,
                        pending: 0,
                    };
                    let mut ctx = init_context_from_stream(&mut tr);
                    let mut output: Vec<u8> = Vec::new();
                    err = decompress_from_context(&mut ctx, props, -1, Options::default());
                    output.clear();
                } else if mode == 1 {
                    let mut tr = Stall_Reader {
                        data: &input,
                        position: 0,
                        fail,
                        chunk: 1000,
                        hiccups: 3,
                        pending: 0,
                    };
                    let mut ctx = init_context_from_stream(&mut tr);
                    let mut output: Vec<u8> = Vec::new();
                    let mut aw = Append_Writer::new(-1);
                    let e = decompress_to_writer(&mut aw, &mut ctx, props, -1, Options::default());
                    output.extend_from_slice(&aw.out);
                    err = e;
                } else {
                    let mut tr = Stall_Reader {
                        data: &input,
                        position: 0,
                        fail,
                        chunk: 1000,
                        hiccups: 3,
                        pending: 0,
                    };
                    let mut ctx = init_context_from_stream(&mut tr);
                    let mut output: Vec<u8> = Vec::new();
                    let mut r: Reader = Reader::default();
                    let init = reader_init(&mut r, &mut ctx, props, -1, Options::default());
                    let mut result = init;
                    let mut buffer = [0u8; 4096];
                    while result.is_ok() {
                        let read = reader_read(&mut r, &mut buffer);
                        match read {
                            Ok(n) => {
                                output.extend_from_slice(&buffer[..n]);
                                if n == 0 {
                                    break;
                                }
                            }
                            Err(e) => {
                                if e == Error::IO(io::Error::EOF) {
                                    result = Ok(());
                                } else {
                                    result = Err(e);
                                }
                                break;
                            }
                        }
                    }
                    err = result;
                    reader_destroy(&mut r);
                }
                assert_eq!(err, want, "cut {} fail {} mode {}", cut, fi, mode);
                mode += 1;
            }
            fi += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn ppmd_declared_size_paths() {
    let mut g = Lcg { state: 0xdec1 };
    let data = lcg_text(&mut g, 10_000);
    let codecs: [Variant; 2] = [Variant::H, Variant::I];
    let mut ci: usize = 0;
    while ci < codecs.len() {
        let variant = codecs[ci];
        let props = crate::common::level_properties(variant, Level::Default, data.len() as isize);
        let mut packed: Vec<u8> = Vec::new();
        assert_eq!(
            compress_to_dynamic(&mut packed, &data, props, true, Options::default()),
            Ok(())
        );
        let mut path: usize = 0;
        while path < 7 {
            // 0 Bytes, 1 ContextMemory, 2 ContextStream, 3 WriterMemory, 4 WriterStream, 5 ReaderMemory, 6 ReaderStream.
            let deltas: [isize; 3] = [-1, 0, 1];
            let mut di: usize = 0;
            while di < deltas.len() {
                let expected = data.len() as isize + deltas[di];
                let want: Result<(), Error> = if deltas[di] == 0 {
                    Ok(())
                } else {
                    Err(Error::General(General_Error::Size_Mismatch))
                };
                let (err, output) = decode_declared_path(path, &packed, props, expected);
                assert_eq!(err, want, "ci {} path {} delta {}", ci, path, deltas[di]);
                if want.is_ok() {
                    assert!(output == data, "output differs");
                }
                di += 1;
            }
            let (err, output) = decode_declared_path(path, &packed, props, -1);
            assert!(
                err.is_ok() && output == data,
                "ci {} path {} unsized: {:?}",
                ci,
                path,
                err
            );
            path += 1;
        }
        ci += 1;
    }
    return;
}

fn decode_declared_path(
    path: usize,
    packed: &[u8],
    props: Properties,
    expected: isize,
) -> (Result<(), Error>, Vec<u8>) {
    if path == 0 {
        let mut out: Vec<u8> = Vec::new();
        let err = decompress_from_bytes(&mut out, packed, props, expected, Options::default());
        return (err, out);
    }
    let streamed = path == 2 || path == 4 || path == 6;
    if streamed {
        let mut tr = Trickle_Reader {
            data: packed,
            position: 0,
            chunk: 4096,
            seekable: true,
        };
        let mut ctx = init_context_from_stream(&mut tr);
        return decode_declared_in_context(path, &mut ctx, props, expected);
    }
    let mut ctx = init_context_from_slice(packed);
    return decode_declared_in_context(path, &mut ctx, props, expected);
}

fn decode_declared_in_context(
    path: usize,
    ctx: &mut Context,
    props: Properties,
    expected: isize,
) -> (Result<(), Error>, Vec<u8>) {
    let mut out: Vec<u8> = Vec::new();
    if path == 1 {
        let err = decompress_from_context(ctx, props, expected, Options::default());
        out = ctx.output.clone();
        return (err, out);
    }
    if path == 3 || path == 4 {
        let mut aw = Append_Writer::new(-1);
        let err = decompress_to_writer(&mut aw, ctx, props, expected, Options::default());
        out = aw.out;
        return (err, out);
    }
    let mut r: Reader = Reader::default();
    let init = reader_init(&mut r, ctx, props, expected, Options::default());
    let mut result = init;
    let mut buf = [0u8; 4099];
    if result.is_ok() {
        loop {
            let read = reader_read(&mut r, &mut buf);
            match read {
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(e) => {
                    if e == Error::IO(io::Error::EOF) {
                        result = Ok(());
                    } else {
                        result = Err(e);
                    }
                    break;
                }
            }
        }
    }
    reader_destroy(&mut r);
    return (result, out);
}
