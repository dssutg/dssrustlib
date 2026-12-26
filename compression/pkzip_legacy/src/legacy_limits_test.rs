use crate::common::{
    init_context_from_slice, init_context_from_stream, Context, Error, General_Error, Options,
    Progress, Progress_Sink,
};
use crate::expand::{expand_from_bytes, expand_from_context};
use crate::explode::{explode_from_bytes, explode_from_context};
use crate::test_support::{
    random_implode_writer, random_reduce_writer, Implode_Writer, Lcg, Reduce_Writer, Shrink_Writer,
    Trickle_Reader,
};
use crate::unshrink::{unshrink_from_bytes, unshrink_from_context};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Legacy_Method {
    Shrink,
    Reduce,
    Implode,
}

const KINDS: [Test_Kind; 4] = [
    Test_Kind::Memory,
    Test_Kind::Bytes_Reader,
    Test_Kind::One_Byte_No_Seek,
    Test_Kind::Odd_Chunks_Seekable,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Test_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

fn input_total(kind: Test_Kind, size: usize) -> i64 {
    if kind == Test_Kind::One_Byte_No_Seek {
        return -1;
    }
    return size as i64;
}

fn method_index(method: Legacy_Method) -> usize {
    match method {
        Legacy_Method::Shrink => return 0,
        Legacy_Method::Reduce => return 1,
        Legacy_Method::Implode => return 2,
    }
}

fn shrink_bomb_size(codes: usize) -> usize {
    let mut size: usize = 1;
    let mut next: usize = crate::common::SHRINK_FIRST_FREE_CODE;
    let mut i: usize = 0;
    while i < codes {
        if next >= crate::common::SHRINK_TABLE_SIZE {
            size += crate::common::SHRINK_TABLE_SIZE - 1 - 255;
            i += 1;
            continue;
        }
        size += next - 255;
        next += 1;
        i += 1;
    }
    return size;
}

fn legacy_test_bomb_size(method: Legacy_Method, units: usize) -> usize {
    match method {
        Legacy_Method::Shrink => return shrink_bomb_size(units / 10),
        Legacy_Method::Reduce => return 1 + units * (127 + 255 + 3),
        Legacy_Method::Implode => return 1 + units * (63 + 255 + 2),
    }
}

fn legacy_test_bomb(method: Legacy_Method, units: usize) -> Vec<u8> {
    match method {
        Legacy_Method::Shrink => {
            let mut w = Shrink_Writer::new();
            w.put(b'a' as isize);
            let mut next: usize = crate::common::SHRINK_FIRST_FREE_CODE;
            let codes = units / 10;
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
            return w.finish();
        }
        Legacy_Method::Reduce => {
            let mut w = Reduce_Writer::new();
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
            w.init(&sets);
            w.put_symbol(b'a' as usize);
            let mut i: usize = 0;
            while i < units {
                w.put_symbol(144);
                w.put_symbol(0x7F);
                w.put_symbol(0xFF);
                w.put_symbol(0x00);
                i += 1;
            }
            return w.finish();
        }
        Legacy_Method::Implode => {
            let mut lengths: [u8; 64] = [7; 64];
            let mut distances: [u8; 64] = [7; 64];
            lengths[63] = 1;
            lengths[0] = 6;
            distances[0] = 1;
            distances[63] = 6;
            let mut w = Implode_Writer::new(
                crate::common::Implode_Options(0),
                None,
                Some(&lengths),
                Some(&distances),
            );
            w.literal(b'a');
            let mut i: usize = 0;
            while i < units {
                w.match_run(1, 63 + 255 + 2);
                i += 1;
            }
            return w.finish();
        }
    }
}

fn legacy_test_generated(method: Legacy_Method, size: usize) -> Vec<u8> {
    match method {
        Legacy_Method::Shrink => {
            let mut g = Lcg { state: 0x5a1d };
            let mut w = Shrink_Writer::new();
            let mut i: usize = 0;
            while i < size {
                let b = (g.next() >> 24) as isize;
                w.put(b);
                i += 1;
            }
            return w.finish();
        }
        Legacy_Method::Reduce => {
            return random_reduce_writer(7, 1, size).finish();
        }
        Legacy_Method::Implode => {
            let mut w = random_implode_writer(7, 0, size);
            return w.finish();
        }
    }
}

fn legacy_test_unpack(
    method: Legacy_Method,
    output: &mut Vec<u8>,
    data: &[u8],
    expected: isize,
    options: Options,
) -> Result<(), Error> {
    match method {
        Legacy_Method::Shrink => return unshrink_from_bytes(output, data, expected, options),
        Legacy_Method::Reduce => return expand_from_bytes(output, data, 1, expected, options),
        Legacy_Method::Implode => {
            return explode_from_bytes(
                output,
                data,
                crate::common::Implode_Options(0),
                expected,
                options,
            )
        }
    }
}

struct Unpack_Result {
    output: Vec<u8>,
    capacity: usize,
    bytes_written: i64,
    err: Result<(), Error>,
}

fn decode_context(
    method: Legacy_Method,
    ctx: &mut Context,
    expected: isize,
    options: Options,
) -> Result<(), Error> {
    match method {
        Legacy_Method::Shrink => return unshrink_from_context(ctx, expected, options),
        Legacy_Method::Reduce => return expand_from_context(ctx, 1, expected, options),
        Legacy_Method::Implode => {
            return explode_from_context(ctx, crate::common::Implode_Options(0), expected, options)
        }
    }
}

fn unpack_in_context(
    kind: Test_Kind,
    method: Legacy_Method,
    data: &[u8],
    expected: isize,
    options: Options,
) -> Unpack_Result {
    match kind {
        Test_Kind::Memory => {
            let mut ctx = init_context_from_slice(data);
            let err = decode_context(method, &mut ctx, expected, options);
            return Unpack_Result {
                capacity: ctx.output.capacity(),
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                err,
            };
        }
        Test_Kind::Bytes_Reader => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 65_536,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decode_context(method, &mut ctx, expected, options);
            return Unpack_Result {
                capacity: ctx.output.capacity(),
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                err,
            };
        }
        Test_Kind::One_Byte_No_Seek => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 1,
                seekable: false,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decode_context(method, &mut ctx, expected, options);
            return Unpack_Result {
                capacity: ctx.output.capacity(),
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                err,
            };
        }
        Test_Kind::Odd_Chunks_Seekable => {
            let mut tr = Trickle_Reader {
                data,
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decode_context(method, &mut ctx, expected, options);
            return Unpack_Result {
                capacity: ctx.output.capacity(),
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                err,
            };
        }
    }
}

fn progress_expect(
    label: &str,
    calls: &[Progress],
    total_in: i64,
    total_out: i64,
    max_in: i64,
    max_out: i64,
) {
    let mut prev = Progress::default();
    let mut i: usize = 0;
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
            "{} call {}: archive fields",
            label,
            i
        );
        assert!(
            c.bytes_in >= prev.bytes_in && c.bytes_out >= prev.bytes_out,
            "{} call {}: not monotonic",
            label,
            i
        );
        assert!(
            c.bytes_in <= max_in && (max_out < 0 || c.bytes_out <= max_out),
            "{} call {}: past end",
            label,
            i
        );
        prev = c.clone();
        i += 1;
    }
    return;
}

fn progress_spacing(label: &str, calls: &[Progress], interval: i64) {
    let mut prev: i64 = 0;
    let mut i: usize = 0;
    while i < calls.len() {
        let at = calls[i].bytes_out;
        assert!(
            at - prev >= interval,
            "{} call {}: {} after {}, want {} apart",
            label,
            i,
            at,
            prev,
            interval
        );
        prev = at;
        i += 1;
    }
    return;
}

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
}

impl Progress_Sink for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

fn progress_options<'a, 'p>(log: &'a mut Progress_Log, base: Options<'p>) -> Options<'a> {
    log.calls.clear();
    return Options {
        max_output_size: base.max_output_size,
        max_memory: base.max_memory,
        chunk_size: base.chunk_size,
        buffer: None,
        progress: Some(log),
        progress_interval: base.progress_interval,
    };
}

fn options_progress_interval(interval: isize) -> Options<'static> {
    return Options {
        progress_interval: interval,
        ..Options::default()
    };
}

#[test]
fn legacy_test_exact_size() {
    let methods: [Legacy_Method; 3] = [
        Legacy_Method::Shrink,
        Legacy_Method::Reduce,
        Legacy_Method::Implode,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data = legacy_test_bomb(method, 1000);
        let size = legacy_test_bomb_size(method, 1000);
        let mut full: Vec<u8> = Vec::new();
        let err = legacy_test_unpack(method, &mut full, &data, size as isize, Options::default());
        assert_eq!(err, Ok(()));
        let mut ki: usize = 0;
        while ki < KINDS.len() {
            let kind = KINDS[ki];
            let result = unpack_in_context(kind, method, &data, size as isize, Options::default());
            assert!(
                result.err.is_ok(),
                "method {} kind {}: {:?}",
                method_index(method),
                ki,
                result.err
            );
            assert!(
                result.output == full,
                "method {} kind {}: output differs",
                method_index(method),
                ki
            );
            assert_eq!(
                result.bytes_written,
                result.output.len() as i64,
                "bytes_written"
            );
            if kind != Test_Kind::One_Byte_No_Seek {
                assert_eq!(
                    result.capacity,
                    full.len(),
                    "method {} kind {}: capacity",
                    method_index(method),
                    ki
                );
            }
            ki += 1;
        }
        mi += 1;
    }
    return;
}

#[test]
fn legacy_test_max_output_size() {
    let methods: [Legacy_Method; 3] = [
        Legacy_Method::Shrink,
        Legacy_Method::Reduce,
        Legacy_Method::Implode,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data = legacy_test_bomb(method, 1000);
        let size = legacy_test_bomb_size(method, 1000);
        let mut full: Vec<u8> = Vec::new();
        let err = legacy_test_unpack(method, &mut full, &data, size as isize, Options::default());
        assert_eq!(err, Ok(()));
        struct Case {
            expected: isize,
            limit: isize,
            want: Result<(), Error>,
        }
        let cases: [Case; 5] = [
            Case {
                expected: size as isize,
                limit: size as isize,
                want: Ok(()),
            },
            Case {
                expected: size as isize,
                limit: (size / 2) as isize,
                want: Err(Error::General(General_Error::Output_Too_Short)),
            },
            Case {
                expected: size as isize,
                limit: size as isize - 1,
                want: Err(Error::General(General_Error::Output_Too_Short)),
            },
            Case {
                expected: -1,
                limit: size as isize,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                expected: size as isize,
                limit: -1,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
        ];
        let mut ci: usize = 0;
        while ci < cases.len() {
            let c = &cases[ci];
            let mut out: Vec<u8> = Vec::new();
            let mut options = Options::default();
            options.max_output_size = c.limit;
            let err = legacy_test_unpack(method, &mut out, &data, c.expected, options);
            assert_eq!(err, c.want, "method {} case {}", method_index(method), ci);
            let cap_limit: usize = if c.limit > 0 { c.limit as usize } else { 0 };
            assert!(
                out.capacity() <= cap_limit,
                "method {} case {}: capacity {}",
                method_index(method),
                ci,
                out.capacity()
            );
            ci += 1;
        }
        mi += 1;
    }
    return;
}

#[test]
fn legacy_test_oneshot_options() {
    let methods: [Legacy_Method; 3] = [
        Legacy_Method::Shrink,
        Legacy_Method::Reduce,
        Legacy_Method::Implode,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data = legacy_test_bomb(method, 1000);
        let size = legacy_test_bomb_size(method, 1000);
        struct Case {
            max_output_size: isize,
            max_memory: isize,
            chunk_size: isize,
            progress_interval: isize,
            size: isize,
            want: Result<(), Error>,
        }
        let memory_want = if method == Legacy_Method::Shrink {
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        } else {
            Ok(())
        };
        let cases: [Case; 9] = [
            Case {
                max_output_size: -1,
                max_memory: 0,
                chunk_size: 0,
                progress_interval: 0,
                size: size as isize,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                max_output_size: 0,
                max_memory: -1,
                chunk_size: 0,
                progress_interval: 0,
                size: size as isize,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                max_output_size: 0,
                max_memory: 0,
                chunk_size: -1,
                progress_interval: 0,
                size: size as isize,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                max_output_size: 0,
                max_memory: 0,
                chunk_size: 0,
                progress_interval: -1,
                size: size as isize,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                max_output_size: 0,
                max_memory: 0,
                chunk_size: 0,
                progress_interval: -1,
                size: 0,
                want: Err(Error::General(General_Error::Incompatible_Options)),
            },
            Case {
                max_output_size: size as isize,
                max_memory: 0,
                chunk_size: 0,
                progress_interval: 0,
                size: size as isize,
                want: Ok(()),
            },
            Case {
                max_output_size: 0,
                max_memory: 1000,
                chunk_size: 0,
                progress_interval: 0,
                size: size as isize,
                want: memory_want,
            },
            Case {
                max_output_size: 0,
                max_memory: 1000,
                chunk_size: 0,
                progress_interval: 0,
                size: 0,
                want: Ok(()),
            },
            Case {
                max_output_size: 0,
                max_memory: 1 << 20,
                chunk_size: 0,
                progress_interval: 0,
                size: size as isize,
                want: Ok(()),
            },
        ];
        let kinds: [Test_Kind; 2] = [Test_Kind::Memory, Test_Kind::One_Byte_No_Seek];
        let mut ci: usize = 0;
        while ci < cases.len() {
            let mut ki: usize = 0;
            while ki < kinds.len() {
                let options = Options {
                    max_output_size: cases[ci].max_output_size,
                    max_memory: cases[ci].max_memory,
                    chunk_size: cases[ci].chunk_size,
                    progress_interval: cases[ci].progress_interval,
                    ..Options::default()
                };
                let result = unpack_in_context(kinds[ki], method, &data, cases[ci].size, options);
                assert_eq!(
                    result.err,
                    cases[ci].want,
                    "method {} kind {} case {}",
                    method_index(method),
                    ki,
                    ci
                );
                match &result.err {
                    Err(_) => assert_eq!(
                        result.capacity,
                        0,
                        "method {} kind {} case {} capacity",
                        method_index(method),
                        ki,
                        ci
                    ),
                    Ok(()) => assert_eq!(
                        result.output.len(),
                        cases[ci].size as usize,
                        "method {} kind {} case {} size",
                        method_index(method),
                        ki,
                        ci
                    ),
                }
                ki += 1;
            }
            ci += 1;
        }
        mi += 1;
    }
    return;
}

#[test]
fn legacy_test_oneshot_progress() {
    const INTERVAL: isize = 50_000;
    const SIZE: usize = 300_000;
    let methods: [Legacy_Method; 3] = [
        Legacy_Method::Shrink,
        Legacy_Method::Reduce,
        Legacy_Method::Implode,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data = legacy_test_generated(method, SIZE);
        let mut want: Vec<u8> = Vec::new();
        let err = legacy_test_unpack(method, &mut want, &data, SIZE as isize, Options::default());
        assert_eq!(err, Ok(()));
        let mut log = Progress_Log {
            calls: Vec::new(),
            cancel_at: 0,
        };
        {
            let mut out: Vec<u8> = Vec::new();
            let options = progress_options(&mut log, options_progress_interval(INTERVAL));
            let err = legacy_test_unpack(method, &mut out, &data, SIZE as isize, options);
            assert!(
                err.is_ok() && out == want,
                "method {} one-shot: {:?}",
                method_index(method),
                err
            );
            assert!(
                log.calls.len() >= SIZE / INTERVAL as usize - 1,
                "method {} calls {}",
                method_index(method),
                log.calls.len()
            );
            progress_expect(
                "one-shot",
                &log.calls,
                data.len() as i64,
                SIZE as i64,
                data.len() as i64,
                SIZE as i64,
            );
            progress_spacing("one-shot", &log.calls, INTERVAL as i64);
        }
        let first: Vec<Progress> = log.calls.clone();
        let mut ki: usize = 0;
        while ki < KINDS.len() {
            let kind = KINDS[ki];
            let result = unpack_in_context(
                kind,
                method,
                &data,
                SIZE as isize,
                progress_options(&mut log, options_progress_interval(INTERVAL)),
            );
            assert!(
                result.err.is_ok() && result.output == want,
                "method {} kind {}: {:?}",
                method_index(method),
                ki,
                result.err
            );
            progress_expect(
                "one-shot kind",
                &log.calls,
                input_total(kind, data.len()),
                SIZE as i64,
                data.len() as i64,
                SIZE as i64,
            );
            assert_eq!(
                log.calls.len(),
                first.len(),
                "method {} kind {} call count",
                method_index(method),
                ki
            );
            let mut j: usize = 0;
            while j < first.len() && j < log.calls.len() {
                assert!(
                    log.calls[j].bytes_in == first[j].bytes_in
                        && log.calls[j].bytes_out == first[j].bytes_out,
                    "method {} kind {} call {}",
                    method_index(method),
                    ki,
                    j
                );
                j += 1;
            }
            ki += 1;
        }
        {
            let mut out: Vec<u8> = Vec::new();
            let options = progress_options(&mut log, Options::default());
            let err = legacy_test_unpack(method, &mut out, &data, SIZE as isize, options);
            assert_eq!(err, Ok(()));
            assert_eq!(
                log.calls.len(),
                0,
                "method {} default interval calls",
                method_index(method)
            );
        }
        let cancel_kinds: [Test_Kind; 2] = [Test_Kind::Memory, Test_Kind::One_Byte_No_Seek];
        let mut cki: usize = 0;
        while cki < cancel_kinds.len() {
            log.cancel_at = 2;
            let options = progress_options(&mut log, options_progress_interval(INTERVAL));
            let result =
                unpack_in_context(cancel_kinds[cki], method, &data, SIZE as isize, options);
            log.cancel_at = 0;
            assert_eq!(
                result.err,
                Err(Error::General(General_Error::Canceled)),
                "method {} kind {} cancel",
                method_index(method),
                cki
            );
            assert_eq!(
                log.calls.len(),
                2,
                "method {} kind {} cancel calls",
                method_index(method),
                cki
            );
            if log.calls.len() == 2 {
                assert_eq!(
                    result.output.len() as i64,
                    log.calls[1].bytes_out,
                    "method {} cancel bytes",
                    method_index(method)
                );
                assert!(
                    result.output == want[..result.output.len()],
                    "method {} cancel output",
                    method_index(method)
                );
            }
            cki += 1;
        }
        mi += 1;
    }
    return;
}

#[test]
fn legacy_test_growth_overshoot() {
    let methods: [Legacy_Method; 3] = [
        Legacy_Method::Shrink,
        Legacy_Method::Reduce,
        Legacy_Method::Implode,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let data = legacy_test_bomb(method, 130_000);
        let size = legacy_test_bomb_size(method, 130_000);
        let mut out: Vec<u8> = Vec::new();
        let err = legacy_test_unpack(method, &mut out, &data, size as isize, Options::default());
        assert_eq!(err, Ok(()));
        assert!(
            out.len() >= 40_000_000,
            "method {} only {} bytes",
            method_index(method),
            out.len()
        );
        assert!(
            out.capacity() - out.len() <= 16 << 20,
            "method {} capacity {} for {} bytes",
            method_index(method),
            out.capacity(),
            out.len()
        );
        mi += 1;
    }
    return;
}
