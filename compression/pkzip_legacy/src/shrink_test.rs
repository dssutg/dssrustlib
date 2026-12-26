use crate::common::{
    init_context_from_stream, Error, General_Error, Options, PKZIP_Legacy_Error,
    COMPRESS_INITIAL_RESERVATION, COMPRESS_OUTPUT_ALLOCATE_MAX, SHRINK_CONTROL_CODE,
    SHRINK_FIRST_FREE_CODE, SHRINK_TABLE_SIZE,
};
use crate::test_support::{crc32, legacy_members, Shrink_Writer, Trickle_Reader, LEGACY_ZIP};
use crate::unshrink::{unshrink_from_bytes, unshrink_from_context};

const SHRINK_INCREASE: isize = -1;
const SHRINK_CLEAR: isize = -2;

fn shrink_bomb(w: &mut Shrink_Writer, codes: usize) {
    w.put('a' as isize);
    let mut next: usize = SHRINK_FIRST_FREE_CODE;
    let mut i: usize = 0;
    while i < codes {
        if next >= SHRINK_TABLE_SIZE {
            w.put((SHRINK_TABLE_SIZE - 1) as isize);
            i += 1;
            continue;
        }
        if next == (1usize << w.code_size) {
            w.put(SHRINK_INCREASE);
        }
        w.put(next as isize);
        next += 1;
        i += 1;
    }
    return;
}

fn shrink_bomb_size(codes: usize) -> usize {
    let mut size: usize = 1;
    let mut next: usize = SHRINK_FIRST_FREE_CODE;
    let mut i: usize = 0;
    while i < codes {
        if next >= SHRINK_TABLE_SIZE {
            size += SHRINK_TABLE_SIZE - 1 - 255;
            i += 1;
            continue;
        }
        size += next - 255;
        next += 1;
        i += 1;
    }
    return size;
}

#[test]
fn shrink_test_reference() {
    let members = match legacy_members(LEGACY_ZIP) {
        Some(m) => m,
        None => panic!("malformed pkzip-legacy.zip"),
    };
    let mut found: usize = 0;
    let mut mi: usize = 0;
    while mi < members.len() {
        let m = &members[mi];
        if m.method != 1 {
            mi += 1;
            continue;
        }
        found += 1;
        let mut mode: usize = 0;
        while mode < 4 {
            let output: Vec<u8>;
            let result: Result<(), Error>;
            if mode == 0 {
                let mut out: Vec<u8> = Vec::new();
                let r =
                    unshrink_from_bytes(&mut out, m.data, m.unpacked as isize, Options::default());
                output = out;
                result = r;
            } else if mode == 1 {
                let mut out: Vec<u8> = Vec::new();
                let opts = Options {
                    max_output_size: m.unpacked as isize,
                    ..Options::default()
                };
                let r = unshrink_from_bytes(&mut out, m.data, m.unpacked as isize, opts);
                output = out;
                result = r;
            } else {
                let mut tr = Trickle_Reader {
                    data: m.data,
                    position: 0,
                    chunk: if mode == 2 { 1 } else { 65_536 },
                    seekable: mode == 3,
                };
                let mut ctx = init_context_from_stream(&mut tr);
                let r = unshrink_from_context(&mut ctx, m.unpacked as isize, Options::default());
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
            let result = unshrink_from_bytes(&mut out, m.data, -1, Options::default());
            assert_eq!(
                result,
                Err(Error::General(General_Error::Incompatible_Options)),
                "{} unsized",
                m.name
            );
            assert_eq!(out.capacity(), 0, "{} unsized reserved", m.name);
        }
        let cuts: [usize; 3] = [1, m.data.len() / 2, m.data.len() - 1];
        let mut ci: usize = 0;
        while ci < cuts.len() {
            let cut = cuts[ci];
            ci += 1;
            if cut == 0 || cut >= m.data.len() {
                continue;
            }
            let mut out: Vec<u8> = Vec::new();
            let result = unshrink_from_bytes(
                &mut out,
                &m.data[..cut],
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
        found >= 5,
        "expected at least 5 Shrunk members, found {}",
        found
    );
    return;
}

struct Handcrafted_Case {
    name: &'static str,
    codes: &'static [isize],
    expected: &'static str,
    err: Option<Error>,
}

#[test]
fn shrink_test_handcrafted() {
    let cases: [Handcrafted_Case; 16] = [
        Handcrafted_Case {
            name: "empty",
            codes: &[],
            expected: "",
            err: None,
        },
        Handcrafted_Case {
            name: "literal",
            codes: &['A' as isize],
            expected: "A",
            err: None,
        },
        Handcrafted_Case {
            name: "literals",
            codes: &['A' as isize, 'B' as isize, 'C' as isize],
            expected: "ABC",
            err: None,
        },
        Handcrafted_Case {
            name: "kwkwk",
            codes: &['a' as isize, 257],
            expected: "aaa",
            err: None,
        },
        Handcrafted_Case {
            name: "stops at size",
            codes: &['A' as isize, 'B' as isize, 'C' as isize],
            expected: "AB",
            err: None,
        },
        Handcrafted_Case {
            name: "kwkwk chain",
            codes: &['a' as isize, 257, 258],
            expected: "aaaaaa",
            err: None,
        },
        Handcrafted_Case {
            name: "reuse",
            codes: &['a' as isize, 'b' as isize, 257, 258],
            expected: "ababba",
            err: None,
        },
        Handcrafted_Case {
            name: "increase",
            codes: &['A' as isize, SHRINK_INCREASE, 'B' as isize],
            expected: "AB",
            err: None,
        },
        Handcrafted_Case {
            name: "leading control",
            codes: &[SHRINK_INCREASE, 'A' as isize],
            expected: "A",
            err: None,
        },
        Handcrafted_Case {
            name: "clear",
            codes: &['a' as isize, 'b' as isize, SHRINK_CLEAR, 'c' as isize, 257],
            expected: "abcbc",
            err: None,
        },
        Handcrafted_Case {
            name: "max code size",
            codes: &[
                'A' as isize,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                'B' as isize,
            ],
            expected: "AB",
            err: None,
        },
        Handcrafted_Case {
            name: "first code high",
            codes: &[300],
            expected: "",
            err: Some(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_First_Code)),
        },
        Handcrafted_Case {
            name: "code too large",
            codes: &[
                'A' as isize,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
                SHRINK_INCREASE,
            ],
            expected: "",
            err: Some(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Code_Size_Too_Large)),
        },
        Handcrafted_Case {
            name: "unused code",
            codes: &['a' as isize, 300],
            expected: "",
            err: Some(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code)),
        },
        Handcrafted_Case {
            name: "kwkwk skip",
            codes: &['a' as isize, 258],
            expected: "",
            err: Some(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code)),
        },
        Handcrafted_Case {
            name: "self reference",
            codes: &['a' as isize, 257, SHRINK_CLEAR, 'b' as isize, 257],
            expected: "",
            err: Some(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code)),
        },
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut w = Shrink_Writer::new();
        let mut ki: usize = 0;
        while ki < c.codes.len() {
            w.put(c.codes[ki]);
            ki += 1;
        }
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let size = if c.err.is_none() {
            c.expected.len()
        } else {
            100
        };
        let result = unshrink_from_bytes(&mut out, &data, size as isize, Options::default());
        match &c.err {
            Some(err) => {
                assert_eq!(result, Err(*err), "{}: error", c.name);
            }
            None => {
                assert!(result.is_ok(), "{}: {:?}", c.name, result);
                assert_eq!(out, c.expected.as_bytes(), "{} output", c.name);
            }
        }
        ci += 1;
    }
    return;
}

#[test]
fn shrink_test_control_errors() {
    {
        let mut w = Shrink_Writer::new();
        w.put('A' as isize);
        w.put(SHRINK_CONTROL_CODE as isize);
        w.put(3);
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let result = unshrink_from_bytes(&mut out, &data, 100, Options::default());
        assert_eq!(
            result,
            Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Control_Code
            ))
        );
    }
    {
        let mut w = Shrink_Writer::new();
        w.put('A' as isize);
        w.put('B' as isize);
        w.put('C' as isize);
        w.put(SHRINK_CONTROL_CODE as isize);
        let data = w.finish();
        let mut out: Vec<u8> = Vec::new();
        let result = unshrink_from_bytes(&mut out, &data, 100, Options::default());
        assert_eq!(result, Err(Error::General(General_Error::Stream_Too_Short)));
    }
    return;
}

#[test]
fn shrink_test_output_limit() {
    let mut w = Shrink_Writer::new();
    shrink_bomb(&mut w, 3000);
    let data = w.finish();
    let mut full: Vec<u8> = Vec::new();
    let size = shrink_bomb_size(3000);
    let result = unshrink_from_bytes(&mut full, &data, size as isize, Options::default());
    assert!(result.is_ok(), "bomb {:?}", result);
    assert!(full.len() > 500 * data.len(), "bomb expansion");

    {
        let mut out: Vec<u8> = Vec::new();
        let opts = Options {
            max_output_size: full.len() as isize - 1,
            ..Options::default()
        };
        let err = unshrink_from_bytes(&mut out, &data, full.len() as isize, opts);
        assert_eq!(err, Err(Error::General(General_Error::Output_Too_Short)));
        assert_eq!(out.capacity(), 0);
    }
    let limits: [usize; 4] = [2, 100, 4096, full.len() - 1];
    let mut li: usize = 0;
    while li < limits.len() {
        let limit = limits[li];
        let mut out: Vec<u8> = Vec::new();
        let err = unshrink_from_bytes(&mut out, &data, limit as isize, Options::default());
        assert_eq!(
            err,
            Err(Error::General(General_Error::Size_Mismatch)),
            "limit {}",
            limit
        );
        assert!(out.len() <= limit, "limit {} wrote {}", limit, out.len());
        li += 1;
    }
    {
        let mut out: Vec<u8> = b"prefix".to_vec();
        let err = unshrink_from_bytes(&mut out, &data, 11, Options::default());
        assert_eq!(err, Err(Error::General(General_Error::Size_Mismatch)));
        assert!(out.len() <= 11);
        assert_eq!(&out[..], &full[..out.len()]);
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let err = unshrink_from_bytes(&mut out, &data, full.len() as isize, Options::default());
        assert_eq!(err, Ok(()));
        assert_eq!(out, full);
    }
    return;
}

#[test]
fn shrink_test_reservation() {
    let data: [u8; 2] = [b'A', 0];
    {
        let mut out: Vec<u8> = Vec::new();
        let err = unshrink_from_bytes(
            &mut out,
            &data,
            (COMPRESS_OUTPUT_ALLOCATE_MAX + 1) as isize,
            Options::default(),
        );
        assert_eq!(err, Err(Error::General(General_Error::Output_Too_Short)));
        assert_eq!(out.capacity(), 0);
    }
    {
        let mut out: Vec<u8> = Vec::new();
        let err = unshrink_from_bytes(
            &mut out,
            &data,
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
        let err = unshrink_from_context(
            &mut ctx,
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
fn shrink_test_clear_flood() {
    let mut w = Shrink_Writer::new();
    let mut i: usize = SHRINK_FIRST_FREE_CODE;
    while i <= SHRINK_TABLE_SIZE {
        w.put('a' as isize);
        i += 1;
    }
    let mut k: usize = 0;
    while k < 200_000 {
        w.put('b' as isize);
        w.put(SHRINK_CLEAR);
        k += 1;
    }
    let data = w.finish();
    let mut out: Vec<u8> = Vec::new();
    let size = SHRINK_TABLE_SIZE - SHRINK_FIRST_FREE_CODE + 1 + 200_000;
    let err = unshrink_from_bytes(&mut out, &data, size as isize, Options::default());
    assert_eq!(err, Ok(()));
    return;
}
