use crate::common::{
    init_context_from_stream, Error, General_Error, Options, PKZIP_Legacy_Error,
    COMPRESS_INITIAL_RESERVATION, COMPRESS_OUTPUT_ALLOCATE_MAX, REDUCE_DLE,
};
use crate::expand::{expand_from_bytes, expand_from_context};
use crate::test_support::{
    crc32, legacy_members, Reduce_Followers, Reduce_Writer, Trickle_Reader, LEGACY_ZIP,
};

fn reduce_reference_writer_init(w: &mut Reduce_Writer, sets: &[Reduce_Followers]) {
    w.init(sets);
    return;
}

fn reduce_bomb(w: &mut Reduce_Writer, matches: usize) {
    let sets: [Reduce_Followers; 5] = [
        Reduce_Followers {
            value: b'a',
            followers: vec![0x90],
        },
        Reduce_Followers {
            value: REDUCE_DLE,
            followers: vec![0x7F],
        },
        Reduce_Followers {
            value: 0x7F,
            followers: vec![0xFF],
        },
        Reduce_Followers {
            value: 0xFF,
            followers: vec![0x00],
        },
        Reduce_Followers {
            value: 0x00,
            followers: vec![0x90],
        },
    ];
    reduce_reference_writer_init(w, &sets);
    w.put_symbol(b'a' as usize);
    let mut i: usize = 0;
    while i < matches {
        w.put_symbol(REDUCE_DLE as usize);
        w.put_symbol(0x7F);
        w.put_symbol(0xFF);
        w.put_symbol(0x00);
        i += 1;
    }
    return;
}

#[test]
fn reduce_test_reference() {
    let members = match legacy_members(LEGACY_ZIP) {
        Some(m) => m,
        None => panic!("malformed pkzip-legacy.zip"),
    };
    let mut found: usize = 0;
    let mut mi: usize = 0;
    while mi < members.len() {
        let m = &members[mi];
        if m.method < 2 || m.method > 5 {
            mi += 1;
            continue;
        }
        found += 1;
        let factor = m.method as isize - 1;
        let mut mode: usize = 0;
        while mode < 3 {
            let output: Vec<u8>;
            let result: Result<(), Error>;
            if mode == 0 {
                let mut out: Vec<u8> = Vec::new();
                let r = expand_from_bytes(
                    &mut out,
                    m.data,
                    factor,
                    m.unpacked as isize,
                    Options::default(),
                );
                output = out;
                result = r;
            } else {
                let mut tr = Trickle_Reader {
                    data: m.data,
                    position: 0,
                    chunk: if mode == 1 { 1 } else { 65_536 },
                    seekable: mode == 2,
                };
                let mut ctx = init_context_from_stream(&mut tr);
                let r =
                    expand_from_context(&mut ctx, factor, m.unpacked as isize, Options::default());
                output = ctx.output.clone();
                result = r;
            }
            assert!(result.is_ok(), "{} mode {}: {:?}", m.name, mode, result);
            assert_eq!(output.len(), m.unpacked, "{} mode {}: size", m.name, mode);
            assert_eq!(crc32(&output), m.crc, "{} mode {}: crc", m.name, mode);
            mode += 1;
        }
        {
            let mut out: Vec<u8> = Vec::new();
            let result = expand_from_bytes(&mut out, m.data, factor, -1, Options::default());
            assert_eq!(
                result,
                Err(Error::General(General_Error::Incompatible_Options)),
                "{} unsized",
                m.name
            );
            assert_eq!(out.capacity(), 0, "{} unsized reserved", m.name);
        }
        let cuts: [usize; 4] = [1, 100, m.data.len() / 2, m.data.len() - 1];
        let mut ci: usize = 0;
        while ci < cuts.len() {
            let cut = cuts[ci];
            ci += 1;
            if cut == 0 || cut >= m.data.len() {
                continue;
            }
            let mut out: Vec<u8> = Vec::new();
            let result = expand_from_bytes(
                &mut out,
                &m.data[..cut],
                factor,
                m.unpacked as isize,
                Options::default(),
            );
            assert!(
                result.is_err(),
                "{} truncated to {}: {:?}",
                m.name,
                cut,
                result
            );
            assert!(
                out.len() <= m.unpacked,
                "{} truncated wrote {}",
                m.name,
                out.len()
            );
        }
        mi += 1;
    }
    assert!(
        found >= 20,
        "expected at least 20 Reduced members, found {}",
        found
    );
    return;
}

struct Handcrafted_Case {
    name: &'static str,
    factor: isize,
    sets: &'static [(u8, &'static [u8])],
    symbols: &'static [isize],
    size: isize,
    expected: &'static [u8],
    err: Option<Error>,
}

#[test]
fn reduce_test_handcrafted() {
    let cases: [Handcrafted_Case; 15] = [
        Handcrafted_Case {
            name: "literals",
            factor: 1,
            sets: &[],
            symbols: &[b'A' as isize, b'B' as isize, b'C' as isize],
            size: 3,
            expected: b"ABC",
            err: None,
        },
        Handcrafted_Case {
            name: "followers",
            factor: 1,
            sets: &[(b'A', b"B"), (b'B', b"XC")],
            symbols: &[b'A' as isize, b'B' as isize, b'C' as isize],
            size: 3,
            expected: b"ABC",
            err: None,
        },
        Handcrafted_Case {
            name: "escaped",
            factor: 1,
            sets: &[(b'A', b"B")],
            symbols: &[b'A' as isize, b'Z' as isize],
            size: 2,
            expected: b"AZ",
            err: None,
        },
        Handcrafted_Case {
            name: "dle literal",
            factor: 2,
            sets: &[],
            symbols: &[REDUCE_DLE as isize, 0, b'x' as isize],
            size: 2,
            expected: b"\x90x",
            err: None,
        },
        Handcrafted_Case {
            name: "match",
            factor: 1,
            sets: &[],
            symbols: &[
                b'a' as isize,
                b'b' as isize,
                b'c' as isize,
                REDUCE_DLE as isize,
                1,
                2,
            ],
            size: 7,
            expected: b"abcabca",
            err: None,
        },
        Handcrafted_Case {
            name: "overlap",
            factor: 1,
            sets: &[],
            symbols: &[b'a' as isize, REDUCE_DLE as isize, 7, 0],
            size: 11,
            expected: b"aaaaaaaaaaa",
            err: None,
        },
        Handcrafted_Case {
            name: "factor 4",
            factor: 4,
            sets: &[],
            symbols: &[
                b'x' as isize,
                b'y' as isize,
                b'z' as isize,
                REDUCE_DLE as isize,
                1,
                2,
            ],
            size: 7,
            expected: b"xyzxyzx",
            err: None,
        },
        Handcrafted_Case {
            name: "before start",
            factor: 4,
            sets: &[],
            symbols: &[b'q' as isize, REDUCE_DLE as isize, 0xf1, 0xff],
            size: 5,
            expected: b"q\0\0\0\0",
            err: None,
        },
        Handcrafted_Case {
            name: "unsized end",
            factor: 1,
            sets: &[],
            symbols: &[b'a' as isize, REDUCE_DLE as isize],
            size: -1,
            expected: b"",
            err: Some(Error::General(General_Error::Incompatible_Options)),
        },
        Handcrafted_Case {
            name: "empty",
            factor: 1,
            sets: &[],
            symbols: &[],
            size: 0,
            expected: b"",
            err: None,
        },
        Handcrafted_Case {
            name: "too short",
            factor: 1,
            sets: &[],
            symbols: &[b'A' as isize, b'B' as isize, b'C' as isize],
            size: 10,
            expected: b"",
            err: Some(Error::General(General_Error::Stream_Too_Short)),
        },
        Handcrafted_Case {
            name: "match too long",
            factor: 1,
            sets: &[],
            symbols: &[b'a' as isize, REDUCE_DLE as isize, 7, 0],
            size: 5,
            expected: b"",
            err: Some(Error::General(General_Error::Size_Mismatch)),
        },
        Handcrafted_Case {
            name: "literal too long",
            factor: 1,
            sets: &[],
            symbols: &[b'A' as isize, b'B' as isize, b'C' as isize],
            size: 2,
            expected: b"AB",
            err: None,
        },
        Handcrafted_Case {
            name: "factor 0",
            factor: 0,
            sets: &[],
            symbols: &[b'A' as isize],
            size: 1,
            expected: b"",
            err: Some(Error::General(General_Error::Incompatible_Options)),
        },
        Handcrafted_Case {
            name: "factor 5",
            factor: 5,
            sets: &[],
            symbols: &[b'A' as isize],
            size: 1,
            expected: b"",
            err: Some(Error::General(General_Error::Incompatible_Options)),
        },
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut w = Reduce_Writer::new();
        if c.name != "empty" {
            let mut owned_sets: Vec<Reduce_Followers> = Vec::new();
            let mut si: usize = 0;
            while si < c.sets.len() {
                let set = &c.sets[si];
                owned_sets.push(Reduce_Followers {
                    value: set.0,
                    followers: set.1.to_vec(),
                });
                si += 1;
            }
            reduce_reference_writer_init(&mut w, &owned_sets);
        }
        let mut ki: usize = 0;
        while ki < c.symbols.len() {
            w.put_symbol(c.symbols[ki] as usize);
            ki += 1;
        }
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let result = expand_from_bytes(&mut out, &data, c.factor, c.size, Options::default());
        match c.err {
            Some(err) => {
                assert_eq!(result, Err(err), "{} error", c.name);
                if c.size >= 0 {
                    assert!(
                        out.len() <= c.size as usize,
                        "{} wrote {}",
                        c.name,
                        out.len()
                    );
                }
            }
            None => {
                assert!(result.is_ok(), "{}: {:?}", c.name, result);
                assert_eq!(out, c.expected, "{} output", c.name);
            }
        }
        ci += 1;
    }
    return;
}

#[test]
fn reduce_test_length_extension() {
    let mut w = Reduce_Writer::new();
    let sets: [Reduce_Followers; 0] = [];
    reduce_reference_writer_init(&mut w, &sets);
    w.put_symbol(b'a' as usize);
    w.put_symbol(REDUCE_DLE as usize);
    w.put_symbol(127);
    w.put_symbol(10);
    w.put_symbol(0);
    let data = w.finish();
    let mut out: Vec<u8> = Vec::new();
    let size: isize = 1 + 127 + 10 + 3;
    let err = expand_from_bytes(&mut out, &data, 1, size, Options::default());
    assert_eq!(err, Ok(()));
    assert_eq!(out.len(), size as usize);
    let mut i: usize = 0;
    while i < out.len() {
        assert_eq!(out[i], b'a');
        i += 1;
    }
    return;
}

#[test]
fn reduce_test_reuse() {
    let mut w = Reduce_Writer::new();
    let sets: [Reduce_Followers; 0] = [];
    reduce_reference_writer_init(&mut w, &sets);
    let symbols: [usize; 4] = [b'q' as usize, REDUCE_DLE as usize, 0xf1, 0xff];
    let mut i: usize = 0;
    while i < symbols.len() {
        w.put_symbol(symbols[i]);
        i += 1;
    }
    let data = w.finish();
    let mut output: Vec<u8> = Vec::with_capacity(64);
    output.extend_from_slice(b"PREFIX");
    let buffer_ptr = output.as_ptr();
    let err = expand_from_bytes(&mut output, &data, 4, 5, Options::default());
    assert_eq!(err, Ok(()));
    assert_eq!(output, b"q\0\0\0\0");
    assert_eq!(output.as_ptr(), buffer_ptr, "reuse kept buffer");

    let err = expand_from_bytes(&mut output, &[], 4, 0, Options::default());
    assert_eq!(err, Ok(()));
    assert_eq!(output.len(), 0);
    assert_eq!(output.as_ptr(), buffer_ptr, "empty reuse kept buffer");
    return;
}

#[test]
fn reduce_test_malformed() {
    {
        let mut w = Reduce_Writer::new();
        w.put_bits(33, 6);
        let mut i: usize = 0;
        while i < 33 {
            w.put_bits(b'A' as u64, 8);
            i += 1;
        }
        i = 0;
        while i < 255 {
            w.put_bits(0, 6);
            i += 1;
        }
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(&mut out, &data, 1, 100, Options::default());
        assert_eq!(
            err,
            Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Follower_Set
            ))
        );
    }
    {
        let mut w = Reduce_Writer::new();
        let sets: [Reduce_Followers; 1] = [Reduce_Followers {
            value: b'A',
            followers: b"BCD".to_vec(),
        }];
        reduce_reference_writer_init(&mut w, &sets);
        w.put_symbol(b'A' as usize);
        w.put_bits(0, 1);
        w.put_bits(3, 2);
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(&mut out, &data, 1, 100, Options::default());
        assert_eq!(
            err,
            Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Follower_Index
            ))
        );
        assert_eq!(out, b"A");
    }
    {
        let header = [0u8; 100];
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(&mut out, &header, 1, 100, Options::default());
        assert_eq!(err, Err(Error::General(General_Error::Stream_Too_Short)));
    }
    {
        let mut w = Reduce_Writer::new();
        w.put_bits(32, 6);
        let mut i: usize = 0;
        while i < 10 {
            w.put_bits(b'A' as u64, 8);
            i += 1;
        }
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(&mut out, &data, 1, 100, Options::default());
        assert_eq!(err, Err(Error::General(General_Error::Stream_Too_Short)));
    }
    return;
}

#[test]
fn reduce_test_output_limit() {
    let mut w = Reduce_Writer::new();
    reduce_bomb(&mut w, 3000);
    let data = w.finish();
    let size = 1 + 3000 * (127 + 255 + 3);
    let mut full: Vec<u8> = Vec::new();
    let err = expand_from_bytes(&mut full, &data, 1, size as isize, Options::default());
    assert_eq!(err, Ok(()));
    assert!(full.len() > 300 * data.len(), "bomb expansion");

    {
        let mut out: Vec<u8> = Vec::new();
        let opts = Options {
            max_output_size: full.len() as isize - 1,
            ..Options::default()
        };
        let limit_err = expand_from_bytes(&mut out, &data, 1, full.len() as isize, opts);
        assert_eq!(
            limit_err,
            Err(Error::General(General_Error::Output_Too_Short))
        );
        assert_eq!(out.capacity(), 0);
    }
    let limits: [usize; 4] = [100, 385, 4096, full.len() - 1];
    let mut li: usize = 0;
    while li < limits.len() {
        let limit = limits[li];
        let mut out: Vec<u8> = Vec::new();
        let limit_err = expand_from_bytes(&mut out, &data, 1, limit as isize, Options::default());
        assert_eq!(
            limit_err,
            Err(Error::General(General_Error::Size_Mismatch)),
            "limit {}",
            limit
        );
        assert!(out.len() <= limit, "limit {} wrote {}", limit, out.len());
        li += 1;
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let exact_err =
            expand_from_bytes(&mut out, &data, 1, full.len() as isize, Options::default());
        assert_eq!(exact_err, Ok(()));
        assert_eq!(out, full);
    }
    return;
}

#[test]
fn reduce_test_reservation() {
    let mut w = Reduce_Writer::new();
    let sets: [Reduce_Followers; 0] = [];
    reduce_reference_writer_init(&mut w, &sets);
    w.put_symbol(b'A' as usize);
    let data = w.finish();
    {
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(
            &mut out,
            &data,
            1,
            (COMPRESS_OUTPUT_ALLOCATE_MAX + 1) as isize,
            Options::default(),
        );
        assert_eq!(err, Err(Error::General(General_Error::Output_Too_Short)));
        assert_eq!(out.capacity(), 0);
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let err = expand_from_bytes(
            &mut out,
            &data,
            1,
            COMPRESS_OUTPUT_ALLOCATE_MAX as isize,
            Options::default(),
        );
        assert_eq!(err, Err(Error::General(General_Error::Stream_Too_Short)));
        assert!(out.capacity() <= 1 << 20, "reserved {}", out.capacity());
    }
    {
        let mut tr = Trickle_Reader {
            data: &data,
            position: 0,
            chunk: 1,
            seekable: false,
        };
        let mut ctx = init_context_from_stream(&mut tr);
        let err = expand_from_context(
            &mut ctx,
            1,
            COMPRESS_OUTPUT_ALLOCATE_MAX as isize,
            Options::default(),
        );
        assert_eq!(err, Err(Error::General(General_Error::Stream_Too_Short)));
        assert!(
            ctx.output.capacity() <= COMPRESS_INITIAL_RESERVATION,
            "reserved {}",
            ctx.output.capacity()
        );
    }
    return;
}

#[test]
fn reduce_test_large_output() {
    let mut w = Reduce_Writer::new();
    reduce_bomb(&mut w, 100_000);
    let data = w.finish();
    let mut out: Vec<u8> = Vec::new();
    let size = 1 + 100_000 * (127 + 255 + 3);
    let err = expand_from_bytes(&mut out, &data, 1, size as isize, Options::default());
    assert_eq!(err, Ok(()));
    assert_eq!(out.len(), size);
    return;
}
