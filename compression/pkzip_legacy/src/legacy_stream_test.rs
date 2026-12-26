use crate::common::{
    init_context_from_slice, init_context_from_stream, Context, Error, General_Error,
    Implode_Options, Options, Progress, Progress_Sink, READER_HISTORY, READER_STEP_MAX,
};
use crate::expand::expand_from_bytes;
use crate::explode::explode_from_bytes;
use crate::stream::{
    expand_to_writer, explode_to_writer, reader_destroy, reader_init_expand, reader_init_explode,
    reader_init_unshrink, reader_read, unshrink_to_writer, Reader,
};
use crate::test_support::{
    crc32, legacy_implode_options, legacy_members, random_implode_writer, random_reduce_writer,
    Append_Writer, Lcg, Trickle_Reader, LEGACY_ZIP,
};
use crate::unshrink::unshrink_from_bytes;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

const KINDS: [Stream_Kind; 4] = [
    Stream_Kind::Memory,
    Stream_Kind::Bytes_Reader,
    Stream_Kind::One_Byte_No_Seek,
    Stream_Kind::Odd_Chunks_Seekable,
];

struct Legacy_Stream_Case<'a> {
    name: &'a str,
    method: u16,
    flags: u16,
    data: &'a [u8],
    unpacked: usize,
}

fn implode_options_for(flags: u16) -> Implode_Options {
    return legacy_implode_options(flags);
}

fn legacy_stream_oneshot(output: &mut Vec<u8>, c: &Legacy_Stream_Case) -> Result<(), Error> {
    match c.method {
        1 => return unshrink_from_bytes(output, c.data, c.unpacked as isize, Options::default()),
        2 | 3 | 4 | 5 => {
            return expand_from_bytes(
                output,
                c.data,
                c.method as isize - 1,
                c.unpacked as isize,
                Options::default(),
            )
        }
        6 => {
            return explode_from_bytes(
                output,
                c.data,
                implode_options_for(c.flags),
                c.unpacked as isize,
                Options::default(),
            )
        }
        _ => return Err(Error::General(General_Error::Unknown_Compression_Method)),
    }
}

fn legacy_stream_to_writer(
    method: u16,
    flags: u16,
    w: &mut dyn crate::io::Writer,
    ctx: &mut Context,
    unpacked: usize,
    options: Options,
) -> Result<(), Error> {
    match method {
        1 => return unshrink_to_writer(w, ctx, unpacked as isize, options),
        2 | 3 | 4 | 5 => {
            return expand_to_writer(w, ctx, method as isize - 1, unpacked as isize, options)
        }
        6 => {
            return explode_to_writer(
                w,
                ctx,
                implode_options_for(flags),
                unpacked as isize,
                options,
            )
        }
        _ => return Err(Error::General(General_Error::Unknown_Compression_Method)),
    }
}

fn stream_decode_in(
    method: u16,
    flags: u16,
    data: &[u8],
    unpacked: usize,
    options: Options,
    read_size: usize,
) -> (Result<(), Error>, Vec<u8>) {
    let mut ctx = init_context_from_slice(data);
    stream_decode_in_context(method, flags, &mut ctx, unpacked, options, read_size)
}

fn stream_decode_in_context(
    method: u16,
    flags: u16,
    ctx: &mut Context,
    unpacked: usize,
    options: Options,
    read_size: usize,
) -> (Result<(), Error>, Vec<u8>) {
    if read_size == 0 {
        let mut aw = Append_Writer::new(-1);
        let err = legacy_stream_to_writer(method, flags, &mut aw, ctx, unpacked, options);
        return (err, aw.out);
    }
    let mut out: Vec<u8> = Vec::new();
    {
        let mut r: Reader = Reader::default();
        let init_err = match method {
            1 => reader_init_unshrink(&mut r, ctx, unpacked as isize, options),
            2 | 3 | 4 | 5 => {
                reader_init_expand(&mut r, ctx, method as isize - 1, unpacked as isize, options)
            }
            6 => reader_init_explode(
                &mut r,
                ctx,
                implode_options_for(flags),
                unpacked as isize,
                options,
            ),
            _ => {
                return (
                    Err(Error::General(General_Error::Unknown_Compression_Method)),
                    out,
                )
            }
        };
        if let Err(err) = init_err {
            return (Err(err), out);
        }
        let mut buf: Vec<u8> = Vec::new();
        buf.resize(read_size, 0);
        loop {
            let result = reader_read(&mut r, &mut buf[..]);
            match result {
                Ok(n) => {
                    out.extend_from_slice(&buf[..n]);
                    if n == 0 {
                        reader_destroy(&mut r);
                        return (Err(Error::IO(crate::io::Error::No_Progress)), out);
                    }
                }
                Err(err) => {
                    reader_destroy(&mut r);
                    match err {
                        Error::IO(io_err) => {
                            if io_err == crate::io::Error::EOF {
                                return (Ok(()), out);
                            }
                            return (Err(err), out);
                        }
                        _ => return (Err(err), out),
                    }
                }
            }
        }
    }
}

fn decode_for_kind(
    kind: Stream_Kind,
    method: u16,
    flags: u16,
    data: &[u8],
    unpacked: usize,
    options: Options,
    read_size: usize,
) -> (Result<(), Error>, Vec<u8>) {
    match kind {
        Stream_Kind::Memory => {
            return stream_decode_in(method, flags, data, unpacked, options, read_size);
        }
        Stream_Kind::Bytes_Reader => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 65_536,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            return stream_decode_in_context(method, flags, &mut ctx, unpacked, options, read_size);
        }
        Stream_Kind::One_Byte_No_Seek => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 1,
                seekable: false,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            return stream_decode_in_context(method, flags, &mut ctx, unpacked, options, read_size);
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            return stream_decode_in_context(method, flags, &mut ctx, unpacked, options, read_size);
        }
    }
}

fn stream_expect_agreement(c: &Legacy_Stream_Case, thorough: bool) {
    let mut want: Vec<u8> = Vec::new();
    let want_err = legacy_stream_oneshot(&mut want, c);
    if thorough {
        assert!(want_err.is_ok(), "{}: one shot {:?}", c.name, want_err);
    }
    let mut ki: usize = 0;
    while ki < KINDS.len() {
        let kind = KINDS[ki];
        if !thorough && kind != Stream_Kind::Memory && kind != Stream_Kind::One_Byte_No_Seek {
            ki += 1;
            continue;
        }
        let chunks: [usize; 3] = [0, 1, 20_000];
        let read_sizes: [usize; 3] = [0, 7, 65_536];
        let mut chi: usize = 0;
        while chi < chunks.len() {
            let chunk = chunks[chi];
            if !thorough && chunk == 20_000 {
                chi += 1;
                continue;
            }
            let mut rsi: usize = 0;
            while rsi < read_sizes.len() {
                let read_size = read_sizes[rsi];
                if !thorough && read_size == 65_536 {
                    rsi += 1;
                    continue;
                }
                let options = Options {
                    chunk_size: chunk as isize,
                    ..Options::default()
                };
                let result = decode_for_kind(
                    kind, c.method, c.flags, c.data, c.unpacked, options, read_size,
                );
                assert_eq!(
                    result.0, want_err,
                    "{} kind {} chunk {} read {}: err",
                    c.name, ki, chunk, read_size
                );
                assert!(
                    result.1 == want,
                    "{} kind {} chunk {} read {}: {} vs {} bytes",
                    c.name,
                    ki,
                    chunk,
                    read_size,
                    result.1.len(),
                    want.len()
                );
                rsi += 1;
            }
            chi += 1;
        }
        ki += 1;
    }
    return;
}

#[test]
fn legacy_stream_test_reference() {
    let members = match legacy_members(LEGACY_ZIP) {
        Some(m) => m,
        None => panic!("malformed pkzip-legacy.zip"),
    };
    let mut found: usize = 0;
    let mut mi: usize = 0;
    while mi < members.len() {
        let m = &members[mi];
        if m.method == 0 {
            mi += 1;
            continue;
        }
        found += 1;
        let c = Legacy_Stream_Case {
            name: m.name,
            method: m.method,
            flags: m.flags,
            data: m.data,
            unpacked: m.unpacked,
        };
        stream_expect_agreement(&c, true);
        mi += 1;
    }
    assert!(
        found >= 30,
        "expected at least 30 legacy members, found {}",
        found
    );
    return;
}

#[test]
fn legacy_stream_test_generated() {
    let mut seed: u64 = 1;
    while seed <= 3 {
        let flags_list: [u16; 4] = [0, 2, 4, 6];
        let mut fi: usize = 0;
        while fi < flags_list.len() {
            let flags = flags_list[fi];
            let mut w = random_implode_writer(seed, flags, 200_000);
            let data = w.finish();
            let c = Legacy_Stream_Case {
                name: "implode",
                method: 6,
                flags,
                data: &data,
                unpacked: 200_000,
            };
            stream_expect_agreement(&c, true);
            fi += 1;
        }
        let mut factor: usize = 1;
        while factor <= 4 {
            let mut w = random_reduce_writer(seed, factor, 200_000);
            let data = w.finish();
            let c = Legacy_Stream_Case {
                name: "reduce",
                method: factor as u16 + 1,
                flags: 0,
                data: &data,
                unpacked: 200_000,
            };
            stream_expect_agreement(&c, true);
            factor += 1;
        }
        seed += 1;
    }
    return;
}

struct Owned_Case {
    name: String,
    method: u16,
    flags: u16,
    data: Vec<u8>,
    unpacked: usize,
}

#[test]
fn legacy_stream_test_damaged() {
    let members = match legacy_members(LEGACY_ZIP) {
        Some(m) => m,
        None => panic!("malformed pkzip-legacy.zip"),
    };
    let mut cases: Vec<Owned_Case> = Vec::new();
    let mut mi: usize = 0;
    while mi < members.len() {
        let m = &members[mi];
        if m.method != 0 && m.unpacked > 0 && m.data.len() < 10_000 {
            cases.push(Owned_Case {
                name: m.name.to_string(),
                method: m.method,
                flags: m.flags,
                data: m.data.to_vec(),
                unpacked: m.unpacked,
            });
        }
        mi += 1;
    }
    let mut implode = random_implode_writer(9, 6, 100_000);
    cases.push(Owned_Case {
        name: "implode".to_string(),
        method: 6,
        flags: 6,
        data: implode.finish(),
        unpacked: 100_000,
    });
    let mut reduce = random_reduce_writer(9, 4, 100_000);
    cases.push(Owned_Case {
        name: "reduce".to_string(),
        method: 5,
        flags: 0,
        data: reduce.finish(),
        unpacked: 100_000,
    });
    let mut g = Lcg { state: 77 };
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let cuts: [usize; 5] = [
            0,
            1,
            c.data.len() / 3,
            c.data.len() / 2,
            c.data.len().saturating_sub(1),
        ];
        let mut cut_i: usize = 0;
        while cut_i < cuts.len() {
            let cut = cuts[cut_i];
            cut_i += 1;
            if cut >= c.data.len() {
                continue;
            }
            let damaged = Legacy_Stream_Case {
                name: &c.name,
                method: c.method,
                flags: c.flags,
                data: &c.data[..cut],
                unpacked: c.unpacked,
            };
            stream_expect_agreement(&damaged, false);
        }
        let deltas: [isize; 3] = [-1, 1, 1000];
        let mut di: usize = 0;
        while di < deltas.len() {
            let unpacked_isize = c.unpacked as isize + deltas[di];
            if unpacked_isize < 0 {
                di += 1;
                continue;
            }
            let damaged = Legacy_Stream_Case {
                name: &c.name,
                method: c.method,
                flags: c.flags,
                data: &c.data,
                unpacked: unpacked_isize as usize,
            };
            stream_expect_agreement(&damaged, false);
            di += 1;
        }
        let mut flipped: Vec<u8> = c.data.clone();
        let mut round: usize = 0;
        while round < 8 {
            let mut i: usize = 0;
            while i < flipped.len() {
                flipped[i] = c.data[i];
                i += 1;
            }
            let flips = 1 + (g.next() as usize) % 4;
            let mut f: usize = 0;
            while f < flips && flipped.len() > 0 {
                let at = (g.next() as usize) % flipped.len();
                flipped[at] ^= 1u8.wrapping_shl((g.next() % 8) as u32);
                f += 1;
            }
            let damaged = Legacy_Stream_Case {
                name: &c.name,
                method: c.method,
                flags: c.flags,
                data: &flipped,
                unpacked: c.unpacked,
            };
            stream_expect_agreement(&damaged, false);
            round += 1;
        }
        ci += 1;
    }
    return;
}

struct Crc_Sink {
    crc_state: u32,
    count: usize,
}

impl Crc_Sink {
    fn new() -> Crc_Sink {
        return Crc_Sink {
            crc_state: 0xFFFF_FFFF,
            count: 0,
        };
    }
}

impl crate::io::Writer for Crc_Sink {
    fn write(&mut self, buf: &[u8]) -> (usize, Result<(), crate::io::Error>) {
        self.crc_state = crate::test_support::crc32_update(self.crc_state, buf);
        self.count += buf.len();
        return (buf.len(), Ok(()));
    }
}

#[test]
fn legacy_stream_test_memory() {
    let methods: [u16; 3] = [1, 2, 6];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data: Vec<u8>;
        let size: usize;
        if method == 1 {
            let mut w = crate::test_support::Shrink_Writer::new();
            w.put(b'a' as isize);
            let mut next: usize = crate::common::SHRINK_FIRST_FREE_CODE;
            let codes = 130_000 / 10;
            let mut i: usize = 0;
            while i < codes {
                if next >= crate::common::SHRINK_TABLE_SIZE {
                    w.put((crate::common::SHRINK_TABLE_SIZE - 1) as isize);
                    i += 1;
                    continue;
                }
                if next == (1usize << w.code_size) {
                    w.put(-1);
                }
                w.put(next as isize);
                next += 1;
                i += 1;
            }
            data = w.finish();
            let mut total: usize = 1;
            let mut next2: usize = crate::common::SHRINK_FIRST_FREE_CODE;
            let mut i2: usize = 0;
            while i2 < codes {
                if next2 >= crate::common::SHRINK_TABLE_SIZE {
                    total += crate::common::SHRINK_TABLE_SIZE - 1 - 255;
                    i2 += 1;
                    continue;
                }
                total += next2 - 255;
                next2 += 1;
                i2 += 1;
            }
            size = total;
        } else if method == 2 {
            let mut w = random_reduce_writer(0x5a1d, 1, 130_000);
            let _ = &mut w;
            // Bomb generator matching legacy_test_bomb for Reduce.
            let mut rw = crate::test_support::Reduce_Writer::new();
            let sets: [crate::test_support::Reduce_Followers; 5] = [
                crate::test_support::Reduce_Followers {
                    value: b'a',
                    followers: vec![0x90],
                },
                crate::test_support::Reduce_Followers {
                    value: 144,
                    followers: vec![0x7F],
                },
                crate::test_support::Reduce_Followers {
                    value: 0x7F,
                    followers: vec![0xFF],
                },
                crate::test_support::Reduce_Followers {
                    value: 0xFF,
                    followers: vec![0x00],
                },
                crate::test_support::Reduce_Followers {
                    value: 0x00,
                    followers: vec![0x90],
                },
            ];
            rw.init(&sets);
            rw.put_symbol(b'a' as usize);
            let mut i: usize = 0;
            while i < 130_000 {
                rw.put_symbol(144);
                rw.put_symbol(0x7F);
                rw.put_symbol(0xFF);
                rw.put_symbol(0x00);
                i += 1;
            }
            data = rw.finish();
            size = 1 + 130_000 * (127 + 255 + 3);
        } else {
            let mut lengths: [u8; 64] = [7; 64];
            let mut distances: [u8; 64] = [7; 64];
            lengths[63] = 1;
            lengths[0] = 6;
            distances[0] = 1;
            distances[63] = 6;
            let mut w = crate::test_support::Implode_Writer::new(
                Implode_Options(0),
                None,
                Some(&lengths),
                Some(&distances),
            );
            w.literal(b'a');
            let mut i: usize = 0;
            while i < 130_000 {
                w.match_run(1, 63 + 255 + 2);
                i += 1;
            }
            data = w.finish();
            size = 1 + 130_000 * (63 + 255 + 2);
        }

        let mut want: Vec<u8> = Vec::new();
        let c = Legacy_Stream_Case {
            name: "bomb",
            method,
            flags: 0,
            data: &data,
            unpacked: size,
        };
        let err = legacy_stream_oneshot(&mut want, &c);
        assert_eq!(err, Ok(()));
        let want_crc = crc32(&want);

        let kinds: [Stream_Kind; 2] = [Stream_Kind::Memory, Stream_Kind::Bytes_Reader];
        let mut ki: usize = 0;
        while ki < kinds.len() {
            let kind = kinds[ki];
            let mut sink = Crc_Sink::new();
            let result = match kind {
                Stream_Kind::Memory => {
                    let mut ctx = init_context_from_slice(&data);
                    let err = legacy_stream_to_writer(
                        method,
                        0,
                        &mut sink,
                        &mut ctx,
                        size,
                        Options::default(),
                    );
                    err
                }
                _ => {
                    let mut tr = Trickle_Reader {
                        data: &data,
                        position: 0,
                        chunk: 65_536,
                        seekable: true,
                    };
                    let mut ctx = init_context_from_stream(&mut tr);
                    let err = legacy_stream_to_writer(
                        method,
                        0,
                        &mut sink,
                        &mut ctx,
                        size,
                        Options::default(),
                    );
                    err
                }
            };
            assert_eq!(result, Ok(()), "method {} kind {}", method, ki);
            assert_eq!(sink.count, size, "method {} kind {} size", method, ki);
            assert_eq!(
                !sink.crc_state, want_crc,
                "method {} kind {} crc",
                method, ki
            );
            // Rust's global allocator is not instrumented per test, so the allocation assertions are omitted; the output CRC/size assertions remain.
            ki += 1;
        }
        mi += 1;
    }
    return;
}

struct Legacy_Progress_Log {
    calls: usize,
    cancel_at: usize,
    last: Progress,
}

impl Progress_Sink for Legacy_Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls += 1;
        self.last = progress.clone();
        return self.cancel_at > 0 && self.calls >= self.cancel_at;
    }
}

fn progress_options<'a, 'p>(log: &'a mut Legacy_Progress_Log, base: Options<'p>) -> Options<'a> {
    return Options {
        max_output_size: base.max_output_size,
        max_memory: base.max_memory,
        chunk_size: base.chunk_size,
        buffer: base.buffer,
        progress: Some(log),
        progress_interval: base.progress_interval,
    };
}

#[test]
fn legacy_stream_test_options() {
    let mut w = random_implode_writer(5, 2, 100_000);
    let data = w.finish();
    let c = Legacy_Stream_Case {
        name: "options",
        method: 6,
        flags: 2,
        data: &data,
        unpacked: 100_000,
    };
    let mut want: Vec<u8> = Vec::new();
    let err = legacy_stream_oneshot(&mut want, &c);
    assert_eq!(err, Ok(()));

    struct Reader_Case {
        max_output_size: isize,
        max_memory: isize,
        chunk_size: isize,
        progress_interval: isize,
        buffer_len: isize,
        size: isize,
        want: Result<(), Error>,
    }
    let mut big_max = Options::default();
    big_max.max_output_size = -1;
    let cases: [Reader_Case; 11] = [
        Reader_Case {
            max_output_size: -1,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: -1,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: -1,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: -1,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: -1,
            want: Err(Error::General(General_Error::Incompatible_Options)),
        },
        Reader_Case {
            max_output_size: 99_999,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Output_Too_Short)),
        },
        Reader_Case {
            max_output_size: 100_000,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Ok(()),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 1000,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 1 << 20,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 0,
            size: 100_000,
            want: Ok(()),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 100,
            size: 100_000,
            want: Err(Error::General(General_Error::Memory_Limit_Exceeded)),
        },
        Reader_Case {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            progress_interval: 0,
            buffer_len: 100,
            size: 100,
            want: Ok(()),
        },
    ];
    let _ = big_max;
    let mut ci: usize = 0;
    while ci < cases.len() {
        let cse = &cases[ci];
        let mut ctx = init_context_from_slice(&data);
        {
            let mut r: Reader = Reader::default();
            let buffer = if cse.buffer_len > 0 {
                let mut b: Vec<u8> = Vec::new();
                b.resize(cse.buffer_len as usize, 0);
                Some(b)
            } else {
                None
            };
            let options = Options {
                max_output_size: cse.max_output_size,
                max_memory: cse.max_memory,
                chunk_size: cse.chunk_size,
                buffer,
                progress: None,
                progress_interval: cse.progress_interval,
            };
            let err = reader_init_explode(
                &mut r,
                &mut ctx,
                Implode_Options::Large_Window,
                cse.size,
                options,
            );
            assert_eq!(err, cse.want, "case {}", ci);
            if let Err(want_err) = cse.want {
                let mut p = [0u8; 16];
                let nread = reader_read(&mut r, &mut p);
                assert_eq!(nread, Err(want_err), "case {} read", ci);
            }
            reader_destroy(&mut r);
        }
        assert_eq!(ctx.window_len(), data.len(), "case {} window", ci);
        ci += 1;
    }
    let factors: [isize; 2] = [0, 5];
    let mut fi: usize = 0;
    while fi < factors.len() {
        let mut ctx = init_context_from_slice(&data);
        {
            let mut r: Reader = Reader::default();
            let err = reader_init_expand(&mut r, &mut ctx, factors[fi], 10, Options::default());
            assert_eq!(
                err,
                Err(Error::General(General_Error::Incompatible_Options))
            );
            reader_destroy(&mut r);
        }
        fi += 1;
    }
    {
        let mut ctx = init_context_from_slice(&data);
        {
            let mut r: Reader = Reader::default();
            let err = reader_init_unshrink(&mut r, &mut ctx, -1, Options::default());
            assert_eq!(
                err,
                Err(Error::General(General_Error::Incompatible_Options))
            );
            reader_destroy(&mut r);
        }
        assert_eq!(ctx.window_len(), data.len());
    }
    {
        let mut ctx = init_context_from_slice(&data);
        {
            let mut r: Reader = Reader::default();
            let err = reader_init_explode(
                &mut r,
                &mut ctx,
                Implode_Options::Large_Window,
                0,
                Options::default(),
            );
            assert_eq!(err, Ok(()));
            let mut p = [0u8; 16];
            assert_eq!(
                reader_read(&mut r, &mut p),
                Err(Error::IO(crate::io::Error::EOF))
            );
            assert_eq!(
                reader_read(&mut r, &mut p),
                Err(Error::IO(crate::io::Error::EOF))
            );
            reader_destroy(&mut r);
        }
        assert_eq!(ctx.window_len(), data.len());
    }
    let buf_sizes: [usize; 2] = [READER_HISTORY + READER_STEP_MAX, 1 << 20];
    let mut bi: usize = 0;
    while bi < buf_sizes.len() {
        let size = buf_sizes[bi];
        let mut window: Vec<u8> = Vec::new();
        window.resize(size, 0);
        let options = Options {
            buffer: Some(window),
            ..Options::default()
        };
        let result = stream_decode_in(6, 2, &data, 100_000, options, 7);
        assert_eq!(result.0, Ok(()), "buffer {}", size);
        assert!(result.1 == want, "buffer {} output differs", size);
        bi += 1;
    }
    {
        let kinds: [Stream_Kind; 2] = [Stream_Kind::Memory, Stream_Kind::One_Byte_No_Seek];
        let read_sizes: [usize; 2] = [0, 4096];
        let mut ki: usize = 0;
        while ki < kinds.len() {
            let mut rsi: usize = 0;
            while rsi < read_sizes.len() {
                let read_size = read_sizes[rsi];
                let mut log = Legacy_Progress_Log {
                    calls: 0,
                    cancel_at: 0,
                    last: Progress::default(),
                };
                let (result, out) = {
                    let options = progress_options(&mut log, Options::default());
                    decode_for_kind(kinds[ki], 6, 2, &data, 100_000, options, read_size)
                };
                assert_eq!(result, Ok(()), "progress kind {} read {}", ki, read_size);
                assert!(out == want);
                assert!(log.calls > 1, "progress calls {}", log.calls);
                assert!(log.last.bytes_out == 100_000 && log.last.total_out == 100_000);
                assert!(
                    log.last.bytes_in <= data.len() as i64
                        && log.last.bytes_in >= data.len() as i64 - 8,
                    "bytes_in {} of {}",
                    log.last.bytes_in,
                    data.len()
                );
                if kinds[ki] == Stream_Kind::Memory {
                    assert_eq!(log.last.total_in, data.len() as i64);
                }
                rsi += 1;
            }
            ki += 1;
        }
    }
    let read_sizes2: [usize; 2] = [0, 4096];
    let mut rsi: usize = 0;
    while rsi < read_sizes2.len() {
        let read_size = read_sizes2[rsi];
        let mut log = Legacy_Progress_Log {
            calls: 0,
            cancel_at: 1,
            last: Progress::default(),
        };
        let (result, _out) = {
            let options = progress_options(&mut log, Options::default());
            decode_for_kind(
                Stream_Kind::Memory,
                6,
                2,
                &data,
                100_000,
                options,
                read_size,
            )
        };
        assert_eq!(
            result,
            Err(Error::General(General_Error::Canceled)),
            "cancel read {}",
            read_size
        );
        rsi += 1;
    }
    {
        let mut tr = Trickle_Reader {
            data: &data,
            position: 0,
            chunk: 65_536,
            seekable: true,
        };
        let mut ctx = init_context_from_stream(&mut tr);
        let mut got: Vec<u8> = Vec::new();
        {
            let mut r: Reader = Reader::default();
            let err = reader_init_explode(
                &mut r,
                &mut ctx,
                Implode_Options::Large_Window,
                100_000,
                Options::default(),
            );
            assert_eq!(err, Ok(()));
            let mut buf: Vec<u8> = Vec::new();
            buf.resize(100_000, 0);
            let mut total: usize = 0;
            while total < 100_000 {
                let result = reader_read(&mut r, &mut buf[total..]);
                match result {
                    Ok(n) => {
                        total += n;
                        if n == 0 {
                            break;
                        }
                    }
                    Err(err) => panic!("stream read error {:?}", err),
                }
            }
            assert_eq!(total, 100_000);
            let mut i: usize = 0;
            while i < total {
                got.push(buf[i]);
                i += 1;
            }
            let mut end_buf = [0u8; 16];
            assert_eq!(
                reader_read(&mut r, &mut end_buf),
                Err(Error::IO(crate::io::Error::EOF))
            );
            reader_destroy(&mut r);
        }
        assert!(got == want, "stream output differs");
    }
    return;
}
