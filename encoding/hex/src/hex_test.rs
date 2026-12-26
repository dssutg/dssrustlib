//!

use crate::{
    decode, decode_into_buffer, decode_sequence, encode, encode_into_writer, encode_upper,
    encode_upper_into_writer, Decode_Error, Error,
};
use std::io::{self, Write};

const CASES: [(&str, &str); 3] = [("11", "3131"), ("g", "67"), ("Hello", "48656c6c6f")];
const DIGITS: &str = "0123456789abcdefABCDEF";

fn ref_digit(c: u8) -> i32 {
    let bytes = DIGITS.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == c {
            if i < 16 {
                return i as i32;
            }
            return i as i32 - 6;
        }
        i += 1;
    }
    return -1;
}

struct Short_Writer {
    data: Vec<u8>,
    per_call: usize,
    limit: Option<usize>,
}

impl Write for Short_Writer {
    fn write(&mut self, p: &[u8]) -> io::Result<usize> {
        let mut k = p.len();
        if self.per_call < k {
            k = self.per_call;
        }
        match self.limit {
            Some(limit) => {
                if self.data.len() >= limit {
                    return Err(io::Error::new(io::ErrorKind::Other, "EOF"));
                }
                let room = limit - self.data.len();
                if room < k {
                    k = room;
                }
            }
            None => {}
        }
        self.data.extend_from_slice(&p[..k]);
        return Ok(k);
    }

    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

impl Short_Writer {
    fn new(per_call: usize, limit: Option<usize>) -> Short_Writer {
        return Short_Writer {
            data: Vec::new(),
            per_call,
            limit,
        };
    }
}

fn encode_with(w: &mut Short_Writer, src: &[u8], upper: bool) -> io::Result<()> {
    w.data.clear();
    if upper {
        return encode_upper_into_writer(w, src);
    }
    return encode_into_writer(w, src);
}

#[test]
fn hex_encode() {
    let mut i: usize = 0;
    while i < CASES.len() {
        let input = CASES[i].0.as_bytes();
        let expected = CASES[i].1.as_bytes();
        let encoded = encode(input);
        assert!(
            encoded == expected,
            "encode: {:?} -> {:?} (should be: {:?})",
            CASES[i].0,
            encoded,
            CASES[i].1
        );
        i += 1;
    }
}

#[test]
fn hex_decode() {
    let mut i: usize = 0;
    while i < CASES.len() {
        let result = decode(CASES[i].1.as_bytes());
        let decoded = result.0;
        let err = result.1;
        assert!(
            err == Error::None,
            "decode: {} failed: {:?}",
            CASES[i].1,
            err
        );
        assert!(
            decoded == CASES[i].0.as_bytes(),
            "decode: {} -> {:?} (should be: {:?})",
            CASES[i].1,
            decoded,
            CASES[i].0
        );
        i += 1;
    }
}

#[test]
fn hex_decode_into_buffer() {
    let mut i: usize = 0;
    while i < CASES.len() {
        let mut buffer = vec![0u8; CASES[i].1.len() / 2];
        let result = decode_into_buffer(CASES[i].1.as_bytes(), &mut buffer);
        assert!(result.1, "decode: {} not ok", CASES[i].1);
        assert!(
            result.0 == CASES[i].0.as_bytes(),
            "decode: {} -> {:?} (should be: {:?})",
            CASES[i].1,
            result.0,
            CASES[i].0
        );
        i += 1;
    }

    // destination buffer is larger
    i = 0;
    while i < CASES.len() {
        let mut buffer = vec![0u8; CASES[i].1.len() / 2 + 1];
        let result = decode_into_buffer(CASES[i].1.as_bytes(), &mut buffer);
        assert!(result.1, "decode: {} not ok", CASES[i].1);
        assert!(
            result.0 == CASES[i].0.as_bytes(),
            "decode: {} -> {:?} (should be: {:?})",
            CASES[i].1,
            result.0,
            CASES[i].0
        );
        i += 1;
    }

    // destination buffer is too small
    i = 0;
    while i < CASES.len() {
        let mut buffer = vec![0u8; CASES[i].1.len() / 2 - 1];
        let result = decode_into_buffer(CASES[i].1.as_bytes(), &mut buffer);
        assert!(!result.1, "decode_into_buffer: should not be ok");
        i += 1;
    }
}

#[test]
fn hex_decode_sequence() {
    let mut b = decode_sequence("0x23");
    assert!(b.1, "decode_sequence: 0x23 not ok");
    assert_eq!(
        b.0, b'#',
        "decode_sequence: 0x23 -> {} (should be: {})",
        b.0, '#'
    );

    b = decode_sequence("0X3F");
    assert!(b.1, "decode_sequence: 0X3F not ok");
    assert_eq!(
        b.0, b'?',
        "decode_sequence: 0X3F -> {} (should be: {})",
        b.0, '?'
    );

    b = decode_sequence("2a");
    assert!(b.1, "decode_sequence: 2a not ok");
    assert_eq!(
        b.0, b'*',
        "decode_sequence: 2a -> {} (should be: {})",
        b.0, '*'
    );

    let short = decode_sequence("1");
    assert!(!short.1, "decode_sequence: 1 should be too short");

    let long = decode_sequence("123");
    assert!(!long.1, "decode_sequence: 123 should be too long");
}

#[test]
fn test_fix_short_writes() {
    let mut src = [0u8; 300];
    let mut i: usize = 0;
    while i < src.len() {
        src[i] = (i * 7 + 3) as u8;
        i += 1;
    }
    let lower = encode(&src);
    let upper = encode_upper(&src);

    let per_calls = [1usize, 2, 3, 255, 256, 257, 1000];
    let mut pi: usize = 0;
    while pi < per_calls.len() {
        let per_call = per_calls[pi];
        let mut w = Short_Writer::new(per_call, None);
        let err = encode_with(&mut w, &src, false);
        assert!(
            err.is_ok() && w.data == lower,
            "encode_into_writer, {} bytes per write: {:?}",
            per_call,
            err
        );
        let err = encode_with(&mut w, &src, true);
        assert!(
            err.is_ok() && w.data == upper,
            "encode_upper_into_writer, {} bytes per write: {:?}",
            per_call,
            err
        );
        pi += 1;
    }
}

#[test]
fn test_fix_writer_error() {
    let src = [0xabu8, 0xcd, 0xef];
    let lower = b"abcdef";
    let upper = b"ABCDEF";
    let mut limit: usize = 0;
    while limit < lower.len() {
        let mut w = Short_Writer::new(1, Some(limit));
        let err = encode_with(&mut w, &src, false);
        assert!(
            err.is_err() && w.data == lower[..limit],
            "encode_into_writer, limit {}: {:?}, {:?}",
            limit,
            w.data,
            err
        );
        let err = encode_with(&mut w, &src, true);
        assert!(
            err.is_err() && w.data == upper[..limit],
            "encode_upper_into_writer, limit {}: {:?}, {:?}",
            limit,
            w.data,
            err
        );
        limit += 1;
    }
}

#[test]
fn test_fix_decode_errors() {
    let cases: [(&str, Error); 10] = [
        ("", Error::None),
        ("aB", Error::None),
        ("a", Error::Invalid_Length),
        ("abc", Error::Invalid_Length),
        ("zzz", Error::Invalid_Length),
        ("zz", Error::Invalid_Character),
        ("0g", Error::Invalid_Character),
        ("g0", Error::Invalid_Character),
        ("abcz", Error::Invalid_Character),
        ("ab/0", Error::Invalid_Character),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let result = decode(cases[i].0.as_bytes());
        assert_eq!(
            result.1, cases[i].1,
            "decode({:?}): {:?}, want {:?}",
            cases[i].0, result.1, cases[i].1
        );
        if result.1 != Error::None {
            assert!(
                result.0.is_empty(),
                "decode({:?}) failed but returned {:?}",
                cases[i].0,
                result.0
            );
        }
        i += 1;
    }
}

#[test]
fn test_review_encode_every_byte() {
    let mut all = [0u8; 256];
    let mut i: usize = 0;
    while i < all.len() {
        all[i] = i as u8;
        i += 1;
    }
    let mut want_lower = String::new();
    let mut want_upper = String::new();
    i = 0;
    while i < all.len() {
        want_lower.push_str(&format!("{:02x}", all[i]));
        want_upper.push_str(&format!("{:02X}", all[i]));
        i += 1;
    }

    let lower = encode(&all);
    assert_eq!(
        String::from_utf8_lossy(&lower),
        want_lower,
        "lowercase encoding"
    );
    let upper = encode_upper(&all);
    assert_eq!(
        String::from_utf8_lossy(&upper),
        want_upper,
        "uppercase encoding"
    );

    let mut sb = Vec::new();
    let err = encode_into_writer(&mut sb, &all);
    assert!(
        err.is_ok() && sb == want_lower.as_bytes(),
        "encode_into_writer"
    );
    sb.clear();
    let err = encode_upper_into_writer(&mut sb, &all);
    assert!(
        err.is_ok() && sb == want_upper.as_bytes(),
        "encode_upper_into_writer"
    );
}

#[test]
fn test_review_empty_input() {
    assert!(encode(&[]).is_empty(), "encode(nil)");
    assert!(encode_upper(&[]).is_empty(), "encode_upper(nil)");

    let mut sb = Vec::new();
    assert!(
        encode_into_writer(&mut sb, &[]).is_ok(),
        "encode_into_writer(nil)"
    );
    assert!(
        encode_upper_into_writer(&mut sb, &[]).is_ok(),
        "encode_upper_into_writer(nil)"
    );
    assert!(sb.is_empty(), "the writer wrote for empty input");

    let result = decode(&[]);
    assert!(
        result.0.is_empty() && result.1 == Error::None,
        "decode(nil)"
    );
    let mut empty: [u8; 0] = [];
    let decoded = decode_into_buffer(&[], &mut empty);
    assert!(
        decoded.0.is_empty() && decoded.1,
        "decode_into_buffer(nil, nil)"
    );
    let seq = decode_sequence("");
    assert!(!seq.1, "decode_sequence(\"\")");
}

#[test]
fn test_review_decode_every_byte() {
    let mut all = [0u8; 256];
    let mut i: usize = 0;
    while i < all.len() {
        all[i] = i as u8;
        i += 1;
    }
    let lower = encode(&all);
    let upper = encode_upper(&all);
    let mut mixed = vec![0u8; lower.len()];
    i = 0;
    while i < mixed.len() {
        if i % 3 == 0 {
            mixed[i] = lower[i];
        } else {
            mixed[i] = upper[i];
        }
        i += 1;
    }

    let sources: [&[u8]; 3] = [&lower, &upper, &mixed];
    let mut si: usize = 0;
    while si < sources.len() {
        let src = sources[si];
        let result = decode(src);
        assert!(
            result.1 == Error::None && result.0 == all,
            "decode({:?}): {:?}",
            src,
            result.1
        );

        let mut buf = [0u8; 256];
        let got = decode_into_buffer(src, &mut buf);
        assert!(
            got.1 && got.0 == all,
            "decode_into_buffer({:?}): {:?}",
            src,
            got.1
        );
        si += 1;
    }
}

#[test]
fn test_review_decode_invalid_characters() {
    let mut c: usize = 0;
    while c < 256 {
        if ref_digit(c as u8) >= 0 {
            c += 1;
            continue;
        }
        let mut pos: usize = 0;
        while pos < 4 {
            let mut src = [b'4', b'1', b'4', b'2'];
            src[pos] = c as u8;

            let result = decode(&src);
            assert!(
                result.1 == Decode_Error::Invalid_Character && result.0.is_empty(),
                "decode({:?}): {:?}",
                src,
                result.1
            );

            let mut buf = [b'X', b'X'];
            let got = decode_into_buffer(&src, &mut buf);
            let got_ok = got.1;
            let got_len = got.0.len();
            let want_buf: &[u8] = if pos < 2 { b"XX" } else { b"AX" };
            assert!(
                !got_ok && got_len == 0 && buf == want_buf,
                "decode_into_buffer({:?}): {:?}, buffer {:?}",
                src,
                got_ok,
                buf
            );
            pos += 1;
        }
        c += 1;
    }
}

#[test]
fn test_review_decode_into_buffer() {
    let even = b"414243";
    let odd = b"41424";
    let mut buf = [b'X'; 4];

    let got = decode_into_buffer(odd, &mut buf);
    assert!(!got.1 && got.0.is_empty() && buf == *b"XXXX", "odd length");

    let got = decode_into_buffer(even, &mut buf[..2]);
    assert!(
        !got.1 && got.0.is_empty() && buf == *b"XXXX",
        "buffer one byte short"
    );

    let got = decode_into_buffer(even, &mut buf);
    assert!(got.1 && got.0 == b"ABC", "larger buffer");
    assert!(
        got.0.as_ptr() == buf.as_ptr(),
        "the result isn't a slice of the buffer"
    );
    assert!(buf[3] == b'X', "the buffer's tail was written");

    let mut in_place = *b"616263";
    let src = in_place;
    let got = decode_into_buffer(&src, &mut in_place);
    assert!(got.1 && got.0 == b"abc", "in place");
}

#[test]
fn test_review_decode_sequence() {
    let mut hi: usize = 0;
    while hi < 256 {
        let mut lo: usize = 0;
        while lo < 256 {
            let a = ref_digit(hi as u8);
            let b = ref_digit(lo as u8);
            let want_ok = a >= 0 && b >= 0;
            let mut s = [b'0', b'x', hi as u8, lo as u8];
            let prefixes = [b'x', b'X'];
            let mut pi: usize = 0;
            while pi < prefixes.len() {
                s[1] = prefixes[pi];
                let two = [s[2], s[3]];
                let full = s;
                let s_slice: [&[u8]; 2] = [&two, &full];
                let mut si: usize = 0;
                while si < s_slice.len() {
                    let str_arg = match std::str::from_utf8(s_slice[si]) {
                        Ok(v) => v,
                        Err(_) => "",
                    };
                    let got = decode_sequence(str_arg);
                    assert!(
                        got.1 == want_ok && (!got.1 || got.0 as i32 == a * 16 + b),
                        "decode_sequence({:?}): {:x}, {:?}",
                        str_arg,
                        got.0,
                        got.1
                    );
                    si += 1;
                }
                pi += 1;
            }
            lo += 1;
        }
        hi += 1;
    }

    let bad = [
        "0", "0x", "0X", "0x0", "0x123", "123", "x23", "0x0x", " 23", "23 ", "+1",
    ];
    let mut i: usize = 0;
    while i < bad.len() {
        let got = decode_sequence(bad[i]);
        assert!(!got.1, "decode_sequence({:?}) should fail", bad[i]);
        i += 1;
    }
}
