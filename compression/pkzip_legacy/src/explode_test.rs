use crate::common::{
    init_context_from_stream, Error, General_Error, Implode_Option, Implode_Options, Options,
    PKZIP_Legacy_Error, COMPRESS_INITIAL_RESERVATION, COMPRESS_OUTPUT_ALLOCATE_MAX,
};
use crate::explode::{explode_from_bytes, explode_from_context};
use crate::test_support::{
    crc32, legacy_implode_options, legacy_members, Implode_Writer, Trickle_Reader, LEGACY_ZIP,
};

fn implode_bomb(w: &mut Implode_Writer, matches: usize) {
    let mut lengths: [u8; 64] = [7; 64];
    let mut distances: [u8; 64] = [7; 64];
    lengths[63] = 1;
    lengths[0] = 6;
    distances[0] = 1;
    distances[63] = 6;
    *w = Implode_Writer::new(Implode_Options(0), None, Some(&lengths), Some(&distances));
    w.literal(b'a');
    let mut i: usize = 0;
    while i < matches {
        w.match_run(1, 63 + 255 + 2);
        i += 1;
    }
    return;
}

#[test]
fn implode_test_reference() {
    let members = match legacy_members(LEGACY_ZIP) {
        Some(m) => m,
        None => panic!("malformed pkzip-legacy.zip"),
    };
    let mut found: usize = 0;
    let mut mi: usize = 0;
    while mi < members.len() {
        let m = &members[mi];
        if m.method != 6 {
            mi += 1;
            continue;
        }
        found += 1;
        let options = legacy_implode_options(m.flags);
        let mut mode: usize = 0;
        while mode < 3 {
            let output: Vec<u8>;
            let result: Result<(), Error>;
            if mode == 0 {
                let mut out: Vec<u8> = Vec::new();
                let r = explode_from_bytes(
                    &mut out,
                    m.data,
                    options,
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
                let r = explode_from_context(
                    &mut ctx,
                    options,
                    m.unpacked as isize,
                    Options::default(),
                );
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
            let result = explode_from_bytes(&mut out, m.data, options, -1, Options::default());
            assert_eq!(
                result,
                Err(Error::General(General_Error::Incompatible_Options)),
                "{} unsized",
                m.name
            );
            assert_eq!(out.capacity(), 0, "{} unsized reserved", m.name);
        }
        let cuts: [usize; 4] = [1, 50, m.data.len() / 2, m.data.len() - 1];
        let mut ci: usize = 0;
        while ci < cuts.len() {
            let cut = cuts[ci];
            ci += 1;
            if cut == 0 || cut >= m.data.len() {
                continue;
            }
            let mut out: Vec<u8> = Vec::new();
            let result = explode_from_bytes(
                &mut out,
                &m.data[..cut],
                options,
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
        found >= 9,
        "expected at least 9 Imploded members, found {}",
        found
    );
    return;
}

#[test]
fn implode_test_handcrafted() {
    let all_options: [Implode_Options; 4] = [
        Implode_Options(0),
        Implode_Options::Large_Window,
        Implode_Options::Literal_Tree,
        Implode_Options::Large_Window.union(Implode_Options::Literal_Tree),
    ];
    let mut oi: usize = 0;
    while oi < all_options.len() {
        let options = all_options[oi];
        let window: usize = if options.contains(Implode_Option::Large_Window) {
            8192
        } else {
            4096
        };
        let mut w = Implode_Writer::new(options, None, None, None);
        w.literal(b'a');
        w.literal(b'b');
        w.literal(b'c');
        w.match_run(3, 4);
        w.match_run(1, 70);
        w.match_run(window, 5);
        w.literal(b'z');
        let data = w.finish();
        let mut expected: Vec<u8> = Vec::new();
        expected.extend_from_slice(b"abcabca");
        let mut ri: usize = 0;
        while ri < 70 {
            expected.push(b'a');
            ri += 1;
        }
        expected.push(0);
        expected.push(0);
        expected.push(0);
        expected.push(0);
        expected.push(0);
        expected.push(b'z');

        let mut mode: usize = 0;
        while mode < 2 {
            let output: Vec<u8>;
            let result: Result<(), Error>;
            if mode == 0 {
                let mut out: Vec<u8> = Vec::new();
                let r = explode_from_bytes(
                    &mut out,
                    &data,
                    options,
                    expected.len() as isize,
                    Options::default(),
                );
                output = out;
                result = r;
            } else {
                let mut tr = Trickle_Reader {
                    data: &data,
                    position: 0,
                    chunk: 1,
                    seekable: false,
                };
                let mut ctx = init_context_from_stream(&mut tr);
                let r = explode_from_context(
                    &mut ctx,
                    options,
                    expected.len() as isize,
                    Options::default(),
                );
                output = ctx.output.clone();
                result = r;
            }
            assert!(result.is_ok(), "{:?} mode {}: {:?}", options, mode, result);
            assert_eq!(output, expected, "{:?} mode {} output", options, mode);
            mode += 1;
        }
        {
            let mut out: Vec<u8> = b"PREFIX".to_vec();
            let r = explode_from_bytes(
                &mut out,
                &data,
                options,
                expected.len() as isize,
                Options::default(),
            );
            assert!(r.is_ok(), "{:?} reused: {:?}", options, r);
            assert_eq!(out, expected, "{:?} reused output", options);
        }
        {
            let mut out: Vec<u8> = Vec::new();
            let r = explode_from_bytes(
                &mut out,
                &data,
                options,
                expected.len() as isize + 1,
                Options::default(),
            );
            assert_eq!(
                r,
                Err(Error::General(General_Error::Stream_Too_Short)),
                "{:?} too short",
                options
            );
        }
        {
            let mut out: Vec<u8> = Vec::new();
            let r = explode_from_bytes(&mut out, &data, options, 10, Options::default());
            assert_eq!(
                r,
                Err(Error::General(General_Error::Size_Mismatch)),
                "{:?} match too long",
                options
            );
            assert!(
                out.len() <= 10,
                "{:?} match too long wrote {}",
                options,
                out.len()
            );
        }
        oi += 1;
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let err = explode_from_bytes(&mut out, &[], Implode_Options(0), 0, Options::default());
        assert_eq!(err, Ok(()));
        assert_eq!(out.len(), 0);
    }
    return;
}

struct Malformed_Case {
    name: &'static str,
    tree: &'static [u8],
    err: Error,
}

#[test]
fn implode_test_malformed() {
    let cases: [Malformed_Case; 6] = [
        Malformed_Case {
            name: "too many symbols",
            tree: &[4, 0xf5, 0xf5, 0xf5, 0xf5, 0xf5],
            err: Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree),
        },
        Malformed_Case {
            name: "too few symbols",
            tree: &[2, 0xf5, 0xf5, 0xf5],
            err: Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree),
        },
        Malformed_Case {
            name: "oversubscribed",
            tree: &[3, 0xf0, 0xf0, 0xf0, 0xf0],
            err: Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree),
        },
        Malformed_Case {
            name: "incomplete",
            tree: &[3, 0xf6, 0xf6, 0xf6, 0xf6],
            err: Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree),
        },
        Malformed_Case {
            name: "truncated",
            tree: &[3, 0xf5, 0xf5],
            err: Error::General(General_Error::Stream_Too_Short),
        },
        Malformed_Case {
            name: "empty",
            tree: &[],
            err: Error::General(General_Error::Stream_Too_Short),
        },
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut out: Vec<u8> = Vec::new();
        let err = explode_from_bytes(
            &mut out,
            c.tree,
            Implode_Options(0),
            100,
            Options::default(),
        );
        assert_eq!(err, Err(c.err), "{}", c.name);
        ci += 1;
    }
    {
        let sevens: [u8; 64] = [7; 64];
        let mut w = Implode_Writer::new(Implode_Options(0), None, None, Some(&sevens));
        w.literal(b'a');
        w.put_raw_bits(0, 1);
        w.put_raw_bits(0, 6);
        w.put_raw_bits(0xFFFF, 16);
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let err = explode_from_bytes(&mut out, &data, Implode_Options(0), 100, Options::default());
        assert_eq!(
            err,
            Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree))
        );
        assert_eq!(out.len(), 0);
    }
    return;
}

#[test]
fn implode_test_output_limit() {
    let mut w = Implode_Writer::new(Implode_Options(0), None, None, None);
    implode_bomb(&mut w, 3000);
    let data = w.finish();
    let size = 1 + 3000 * (63 + 255 + 2);
    let mut full: Vec<u8> = Vec::new();
    let err = explode_from_bytes(
        &mut full,
        &data,
        Implode_Options(0),
        size as isize,
        Options::default(),
    );
    assert_eq!(err, Ok(()));
    assert!(full.len() > 100 * data.len(), "bomb expansion");

    {
        let mut out: Vec<u8> = Vec::new();
        let opts = Options {
            max_output_size: full.len() as isize - 1,
            ..Options::default()
        };
        let limit_err = explode_from_bytes(
            &mut out,
            &data,
            Implode_Options(0),
            full.len() as isize,
            opts,
        );
        assert_eq!(
            limit_err,
            Err(Error::General(General_Error::Output_Too_Short))
        );
        assert_eq!(out.capacity(), 0);
    }
    let limits: [usize; 4] = [100, 320, 4096, full.len() - 1];
    let mut li: usize = 0;
    while li < limits.len() {
        let limit = limits[li];
        let mut out: Vec<u8> = Vec::new();
        let limit_err = explode_from_bytes(
            &mut out,
            &data,
            Implode_Options(0),
            limit as isize,
            Options::default(),
        );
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
        let exact_err = explode_from_bytes(
            &mut out,
            &data,
            Implode_Options(0),
            full.len() as isize,
            Options::default(),
        );
        assert_eq!(exact_err, Ok(()));
        assert_eq!(out, full);
    }
    return;
}

#[test]
fn implode_test_reservation() {
    let mut w = Implode_Writer::new(Implode_Options(0), None, None, None);
    w.literal(b'A');
    let data = w.finish();
    {
        let mut out: Vec<u8> = Vec::new();
        let err = explode_from_bytes(
            &mut out,
            &data,
            Implode_Options(0),
            (COMPRESS_OUTPUT_ALLOCATE_MAX + 1) as isize,
            Options::default(),
        );
        assert_eq!(err, Err(Error::General(General_Error::Output_Too_Short)));
        assert_eq!(out.capacity(), 0);
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let err = explode_from_bytes(
            &mut out,
            &data,
            Implode_Options(0),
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
        let err = explode_from_context(
            &mut ctx,
            Implode_Options(0),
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
fn implode_test_large_output() {
    let mut w = Implode_Writer::new(Implode_Options(0), None, None, None);
    implode_bomb(&mut w, 100_000);
    let data = w.finish();
    let mut out: Vec<u8> = Vec::new();
    let size = 1 + 100_000 * (63 + 255 + 2);
    let err = explode_from_bytes(
        &mut out,
        &data,
        Implode_Options(0),
        size as isize,
        Options::default(),
    );
    assert_eq!(err, Ok(()));
    assert_eq!(out.len(), size);
    return;
}
