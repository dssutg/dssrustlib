//! Writer tests use `std::io::Write`; a writer failure maps to `Error::Unexpected_EOF`.

use crate::{
    decode, decode_into, decode_into_buf, decoded_len, encode, encode_into, encode_into_buf,
    encoded_len, Decode_Error, Decode_Options, Encode_Options, Error, DEC_TABLE, DEC_URL_TABLE,
    ENC_TABLE, ENC_URL_TABLE,
};
use std::io::{self, Write};

const PADDING: u8 = b'=';

fn index_symbol(symbols: &str, c: u8) -> i8 {
    let bytes = symbols.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == c {
            return i as i8;
        }
        i += 1;
    }
    return -1;
}

fn trim_right_eq(input: &[u8]) -> &[u8] {
    let mut end = input.len();
    while end > 0 && input[end - 1] == PADDING {
        end -= 1;
    }
    return &input[..end];
}

fn transform_reference(encoded: &[u8], url: bool, raw: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(encoded.len());
    let mut i: usize = 0;
    while i < encoded.len() {
        let mut b = encoded[i];
        if url {
            if b == b'+' {
                b = b'-';
            } else if b == b'/' {
                b = b'_';
            }
        }
        out.push(b);
        i += 1;
    }
    if raw {
        let trimmed = trim_right_eq(&out);
        let mut res: Vec<u8> = Vec::with_capacity(trimmed.len());
        res.extend_from_slice(trimmed);
        return res;
    }
    return out;
}

struct Write_Counter {
    calls: usize,
    data: Vec<u8>,
}

impl Write for Write_Counter {
    fn write(&mut self, p: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        self.data.extend_from_slice(p);
        return Ok(p.len());
    }

    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

struct Fail_Writer;

impl Write for Fail_Writer {
    fn write(&mut self, _p: &[u8]) -> io::Result<usize> {
        return Err(io::Error::other("fail"));
    }

    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

#[test]
fn test_encoding() {
    let tests: [(&[u8], &[u8]); 7] = [
        (b"", b""),
        (b"f", b"Zg=="),
        (b"fo", b"Zm8="),
        (b"foo", b"Zm9v"),
        (b"foob", b"Zm9vYg=="),
        (b"fooba", b"Zm9vYmE="),
        (b"foobar", b"Zm9vYmFy"),
    ];
    let mut i: usize = 0;
    while i < tests.len() {
        let v = encode(tests[i].0, &ENC_TABLE, Encode_Options::EMPTY);
        assert!(
            v == tests[i].1,
            "encode({:?}) = {:?}, want {:?}",
            tests[i].0,
            v,
            tests[i].1
        );
        i += 1;
    }
}

#[test]
fn test_decoding() {
    let tests: [(&[u8], &[u8]); 7] = [
        (b"", b""),
        (b"f", b"Zg=="),
        (b"fo", b"Zm8="),
        (b"foo", b"Zm9v"),
        (b"foob", b"Zm9vYg=="),
        (b"fooba", b"Zm9vYmE="),
        (b"foobar", b"Zm9vYmFy"),
    ];
    let mut i: usize = 0;
    while i < tests.len() {
        let result = decode(tests[i].1, &DEC_TABLE, Decode_Options::EMPTY);
        assert_eq!(
            result.1,
            Decode_Error::None,
            "decode {:?} error",
            tests[i].1
        );
        assert!(
            result.0 == tests[i].0,
            "decode {:?} = {:?}, want {:?}",
            tests[i].1,
            result.0,
            tests[i].0
        );
        i += 1;
    }
}

#[test]
fn test_decoding_failure() {
    let result = decode(b"!#$%", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(result.0.is_empty());
    assert_eq!(result.1, Decode_Error::Invalid_Character);
}

#[test]
fn test_roundtrip() {
    let mut values = [0u8; 1024];
    let mut i: usize = 0;
    while i < values.len() {
        values[i] = i as u8;
        i += 1;
    }

    let encoded = encode(&values, &ENC_TABLE, Encode_Options::EMPTY);
    let result = decode(&encoded, &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::None);
    let decoded = result.0;

    i = 0;
    while i < decoded.len() {
        assert_eq!(decoded[i], values[i]);
        i += 1;
    }
}

#[test]
fn test_base64url() {
    let plain = b">>>";
    let url = b"Pj4-";

    let encoded = encode(plain, &ENC_URL_TABLE, Encode_Options::EMPTY);
    assert!(encoded == url, "encoded {:?}", encoded);

    let result = decode(url, &DEC_URL_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::None);
    assert!(result.0 == plain);
}

#[test]
fn test_strict_known() {
    struct Case {
        src: &'static [u8],
        options: Decode_Options,
        exp: &'static [u8],
    }
    let strict = Decode_Options::Strict;
    let strict_no_pad = Decode_Options::Strict.union(Decode_Options::No_Padding);
    let strict_optional = Decode_Options::Strict.union(Decode_Options::Optional_Padding);
    let cases = [
        Case {
            src: b"",
            options: strict,
            exp: b"",
        },
        Case {
            src: b"",
            options: strict_no_pad,
            exp: b"",
        },
        Case {
            src: b"Zg==",
            options: strict,
            exp: b"f",
        },
        Case {
            src: b"Zm8=",
            options: strict,
            exp: b"fo",
        },
        Case {
            src: b"Zm9v",
            options: strict,
            exp: b"foo",
        },
        Case {
            src: b"Zm9vYg==",
            options: strict,
            exp: b"foob",
        },
        Case {
            src: b"Zm9vYmE=",
            options: strict,
            exp: b"fooba",
        },
        Case {
            src: b"Zm9vYmFy",
            options: strict,
            exp: b"foobar",
        },
        Case {
            src: b"Zg",
            options: strict_no_pad,
            exp: b"f",
        },
        Case {
            src: b"Zm8",
            options: strict_no_pad,
            exp: b"fo",
        },
        Case {
            src: b"Zm9v",
            options: strict_no_pad,
            exp: b"foo",
        },
        Case {
            src: b"Zm9vYg",
            options: strict_no_pad,
            exp: b"foob",
        },
        Case {
            src: b"Zm9vYmE",
            options: strict_no_pad,
            exp: b"fooba",
        },
        Case {
            src: b"Zm9vYmFy",
            options: strict_no_pad,
            exp: b"foobar",
        },
        Case {
            src: b"",
            options: strict_optional,
            exp: b"",
        },
        Case {
            src: b"Zg",
            options: strict_optional,
            exp: b"f",
        },
        Case {
            src: b"Zg==",
            options: strict_optional,
            exp: b"f",
        },
        Case {
            src: b"Zm8",
            options: strict_optional,
            exp: b"fo",
        },
        Case {
            src: b"Zm8=",
            options: strict_optional,
            exp: b"fo",
        },
        Case {
            src: b"Zm9vYmFy",
            options: strict_optional,
            exp: b"foobar",
        },
        Case {
            src: b"Zg=",
            options: Decode_Options::Optional_Padding,
            exp: b"f",
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let result = decode(cases[i].src, &DEC_TABLE, cases[i].options);
        assert!(
            result.1 == Decode_Error::None,
            "decode({:?}, {:?}): {:?}",
            cases[i].src,
            cases[i].options,
            result.1
        );
        assert!(
            result.0 == cases[i].exp,
            "decode({:?}): got {:?}, want {:?}",
            cases[i].src,
            result.0,
            cases[i].exp
        );
        i += 1;
    }
}

#[test]
fn test_strict_reject() {
    struct Case {
        src: &'static [u8],
        options: Decode_Options,
        err: Decode_Error,
    }
    let strict = Decode_Options::Strict;
    let no_pad = Decode_Options::No_Padding;
    let optional = Decode_Options::Optional_Padding;
    let cases = [
        Case {
            src: b"A",
            options: strict,
            err: Decode_Error::Malformed_Quantum,
        },
        Case {
            src: b"AA",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zg",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm8",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zg=",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zg===",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"=Zg=",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm=8",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"AAAAAA=",
            options: strict,
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zh==",
            options: strict,
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"QR==",
            options: strict,
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"WvLTlMrX9NpYDQlEIFlnDB==",
            options: strict,
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"Zg==",
            options: strict.union(no_pad),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm8=",
            options: strict.union(no_pad),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Z",
            options: strict.union(no_pad),
            err: Decode_Error::Malformed_Quantum,
        },
        Case {
            src: b"QR",
            options: strict.union(no_pad),
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"Zg=",
            options: strict.union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zg===",
            options: strict.union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm8==",
            options: strict.union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm9v=",
            options: strict.union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Zm=8",
            options: strict.union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"Z",
            options: strict.union(optional),
            err: Decode_Error::Malformed_Quantum,
        },
        Case {
            src: b"QR",
            options: strict.union(optional),
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"QR==",
            options: strict.union(optional),
            err: Decode_Error::Non_Canonical,
        },
        Case {
            src: b"Zg==",
            options: strict.union(no_pad).union(optional),
            err: Decode_Error::Invalid_Padding,
        },
        Case {
            src: b"!!!!",
            options: strict,
            err: Decode_Error::Invalid_Character,
        },
        Case {
            src: b"Zm9!",
            options: strict,
            err: Decode_Error::Invalid_Character,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let result = decode(cases[i].src, &DEC_TABLE, cases[i].options);
        assert_eq!(
            result.1, cases[i].err,
            "decode({:?}, {:?}): got {:?}, want {:?}",
            cases[i].src, cases[i].options, result.1, cases[i].err
        );
        i += 1;
    }
}

#[test]
fn test_strict_trailing_bits() {
    let decoded = decode(
        b"WvLTlMrX9NpYDQlEIFlnDA==",
        &DEC_TABLE,
        Decode_Options::Strict,
    );
    assert!(
        decoded.1 == Decode_Error::None,
        "Go vector: {:?}",
        decoded.1
    );

    let bad = decode(
        b"WvLTlMrX9NpYDQlEIFlnDB==",
        &DEC_TABLE,
        Decode_Options::Strict,
    );
    assert_eq!(bad.1, Decode_Error::Non_Canonical);
    assert!(bad.0.is_empty());
}

#[test]
fn test_strict_base64url() {
    let strict_no_pad = Decode_Options::Strict.union(Decode_Options::No_Padding);
    let decoded = decode(b"Pj4-", &DEC_URL_TABLE, strict_no_pad);
    assert!(decoded.1 == Decode_Error::None);
    assert!(decoded.0 == b">>>");

    let bad = decode(b"Pj4-", &DEC_TABLE, strict_no_pad);
    assert_eq!(bad.1, Decode_Error::Invalid_Character);

    let padded = decode(b"--8=", &DEC_URL_TABLE, Decode_Options::Strict);
    assert!(padded.1 == Decode_Error::None);
    assert!(padded.0 == [0xFB, 0xEF]);
}

#[test]
fn test_strict_roundtrip() {
    let mut values = [0u8; 1024];
    let mut i: usize = 0;
    while i < values.len() {
        values[i] = i as u8;
        i += 1;
    }

    let strict = Decode_Options::Strict;
    let strict_no_pad = Decode_Options::Strict.union(Decode_Options::No_Padding);
    let mut n: usize = 0;
    while n <= values.len() {
        let data = &values[..n];

        let padded = encode(data, &ENC_TABLE, Encode_Options::EMPTY);
        let decoded = decode(&padded, &DEC_TABLE, strict);
        assert!(
            decoded.1 == Decode_Error::None,
            "strict padded decode n={}: {:?}",
            n,
            decoded.1
        );
        assert!(
            decoded.0 == data,
            "strict padded roundtrip mismatch n={}",
            n
        );

        let raw = trim_right_eq(&padded);
        let decoded_raw = decode(raw, &DEC_TABLE, strict_no_pad);
        assert!(
            decoded_raw.1 == Decode_Error::None,
            "strict raw decode n={}: {:?}",
            n,
            decoded_raw.1
        );
        assert!(
            decoded_raw.0 == data,
            "strict raw roundtrip mismatch n={}",
            n
        );
        n += 1;
    }
}

#[test]
fn test_strict_decode_into() {
    let mut builder: Vec<u8> = Vec::new();
    let err = decode_into(&mut builder, b"Zm9v", &DEC_TABLE, Decode_Options::Strict);
    assert!(err.is_ok());
    assert_eq!(builder, b"foo");

    let err = decode_into(&mut builder, b"Zh==", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(err, Err(Error::Decode(Decode_Error::Non_Canonical)));

    let mut buf = [0u8; 8];
    let decoded = decode_into_buf(
        &mut buf,
        b"Zm8",
        &DEC_TABLE,
        Decode_Options::Strict.union(Decode_Options::No_Padding),
    );
    assert!(decoded.1 == Error::None);
    assert!(decoded.0 == b"fo");

    let bad = decode_into_buf(
        &mut buf,
        b"Zm8=",
        &DEC_TABLE,
        Decode_Options::Strict.union(Decode_Options::No_Padding),
    );
    assert_eq!(bad.1, Error::Decode(Decode_Error::Invalid_Padding));
}

#[test]
fn test_strict_is_optional() {
    let lenient = [b"Zg".as_slice(), b"Zh==".as_slice()];
    let mut i: usize = 0;
    while i < lenient.len() {
        let decoded = decode(lenient[i], &DEC_TABLE, Decode_Options::EMPTY);
        assert!(
            decoded.1 == Decode_Error::None,
            "lenient decode({:?}): {:?}",
            lenient[i],
            decoded.1
        );
        i += 1;
    }
}

#[test]
fn test_encoding_no_padding() {
    let cases: [(&[u8], &[u8]); 7] = [
        (b"", b""),
        (b"f", b"Zg"),
        (b"fo", b"Zm8"),
        (b"foo", b"Zm9v"),
        (b"foob", b"Zm9vYg"),
        (b"fooba", b"Zm9vYmE"),
        (b"foobar", b"Zm9vYmFy"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let v = encode(cases[i].0, &ENC_TABLE, Encode_Options::No_Padding);
        assert!(v == cases[i].1, "encode raw: {:?}", v);
        i += 1;
    }

    let url_cases: [(&[u8], &[u8]); 2] = [(b">>>", b"Pj4-"), (&[0xFB, 0xEF], b"--8")];
    i = 0;
    while i < url_cases.len() {
        let v = encode(url_cases[i].0, &ENC_URL_TABLE, Encode_Options::No_Padding);
        assert!(v == url_cases[i].1, "encode url raw: {:?}", v);
        i += 1;
    }
}

#[test]
fn test_encoding_no_padding_roundtrip() {
    let mut values = [0u8; 1024];
    let mut i: usize = 0;
    while i < values.len() {
        values[i] = i as u8;
        i += 1;
    }

    struct Table {
        enc: [u8; 64],
        dec: [i8; 256],
    }
    let tables = [
        Table {
            enc: ENC_TABLE,
            dec: DEC_TABLE,
        },
        Table {
            enc: ENC_URL_TABLE,
            dec: DEC_URL_TABLE,
        },
    ];

    let mut ti: usize = 0;
    while ti < tables.len() {
        let table = &tables[ti];
        let mut n: usize = 0;
        while n <= values.len() {
            let data = &values[..n];

            let padded = encode(data, &table.enc, Encode_Options::EMPTY);
            let raw = encode(data, &table.enc, Encode_Options::No_Padding);

            assert!(
                raw == trim_right_eq(&padded),
                "table {} n={}: raw {:?}, padded {:?}",
                ti,
                n,
                raw,
                padded
            );
            assert!(
                encoded_len(data, Encode_Options::No_Padding) == raw.len(),
                "table {} n={}: encoded_len {}, raw len {}",
                ti,
                n,
                encoded_len(data, Encode_Options::No_Padding),
                raw.len()
            );
            let mut has_pad = false;
            let mut bi: usize = 0;
            while bi < raw.len() {
                if raw[bi] == PADDING {
                    has_pad = true;
                }
                bi += 1;
            }
            assert!(
                !has_pad,
                "table {} n={}: raw output contains padding: {:?}",
                ti, n, raw
            );

            let decoded = decode(
                &raw,
                &table.dec,
                Decode_Options::Strict.union(Decode_Options::No_Padding),
            );
            assert!(
                decoded.1 == Decode_Error::None,
                "table {} n={}: strict raw decode: {:?}",
                ti,
                n,
                decoded.1
            );
            assert!(
                decoded.0 == data,
                "table {} n={}: raw roundtrip mismatch",
                ti,
                n
            );
            n += 1;
        }
        ti += 1;
    }
}

#[test]
fn test_encoding_no_padding_into_buf() {
    let data = [0xFBu8, 0xEF, 0xFF, 0x01, 0x7A, 0x00];
    let no_pad = Decode_Options::Strict.union(Decode_Options::No_Padding);

    let mut n: usize = 0;
    while n <= data.len() {
        let raw_len = encoded_len(&data[..n], Encode_Options::No_Padding);

        // The tail is a canary: raw output must not write pad bytes past the advertised length, even with a buffer that covers them.
        let mut canary = [0xA5u8; 64];

        let encoded = encode_into_buf(
            &mut canary[..raw_len],
            &data[..n],
            &ENC_TABLE,
            Encode_Options::No_Padding,
        );
        assert!(
            encoded.1 == Error::None,
            "n={}: encode_into_buf: {:?}",
            n,
            encoded.1
        );
        let encoded_len_actual = encoded.0.len();
        assert_eq!(
            encoded_len_actual, raw_len,
            "n={}: returned {} bytes, want {}",
            n, encoded_len_actual, raw_len
        );

        let mut tail_i: usize = raw_len;
        while tail_i < canary.len() {
            assert!(
                canary[tail_i] == 0xA5,
                "n={}: byte {} past raw output overwritten: {:x}",
                n,
                tail_i,
                canary[tail_i]
            );
            tail_i += 1;
        }

        let decoded = decode(&canary[..raw_len], &DEC_TABLE, no_pad);
        assert!(
            decoded.1 == Decode_Error::None,
            "n={}: decode: {:?}",
            n,
            decoded.1
        );
        assert!(decoded.0 == data[..n], "n={}: roundtrip mismatch", n);

        if raw_len > 0 {
            let short = encode_into_buf(
                &mut canary[..raw_len - 1],
                &data[..n],
                &ENC_TABLE,
                Encode_Options::No_Padding,
            );
            assert!(
                short.1 == Error::Short_Buffer,
                "n={}: short buffer: {:?}",
                n,
                short.1
            );
        }
        n += 1;
    }
}

#[test]
fn test_encoding_no_padding_into() {
    let mut builder: Vec<u8> = Vec::new();
    let err = encode_into(
        &mut builder,
        b"foob",
        &ENC_TABLE,
        Encode_Options::No_Padding,
    );
    assert!(err.is_ok());
    assert_eq!(builder, b"Zm9vYg");

    let mut builder2: Vec<u8> = Vec::new();
    let err = encode_into(
        &mut builder2,
        b"fooba",
        &ENC_URL_TABLE,
        Encode_Options::No_Padding,
    );
    assert!(err.is_ok());
    assert_eq!(builder2, b"Zm9vYmE");

    let mut builder3: Vec<u8> = Vec::new();
    let err = encode_into(&mut builder3, b"", &ENC_TABLE, Encode_Options::No_Padding);
    assert!(err.is_ok());
    assert!(builder3.is_empty());
}

#[test]
fn test_rfc4648_and_go_vectors() {
    struct Test_Vector {
        vector: &'static [u8],
        base64: &'static [u8],
    }
    let vectors = [
        Test_Vector {
            vector: &[0x14, 0xFB, 0x9C, 0x03, 0xD9, 0x7E],
            base64: b"FPucA9l+",
        },
        Test_Vector {
            vector: &[0x14, 0xFB, 0x9C, 0x03, 0xD9],
            base64: b"FPucA9k=",
        },
        Test_Vector {
            vector: &[0x14, 0xFB, 0x9C, 0x03],
            base64: b"FPucAw==",
        },
        Test_Vector {
            vector: b"",
            base64: b"",
        },
        Test_Vector {
            vector: b"f",
            base64: b"Zg==",
        },
        Test_Vector {
            vector: b"fo",
            base64: b"Zm8=",
        },
        Test_Vector {
            vector: b"foo",
            base64: b"Zm9v",
        },
        Test_Vector {
            vector: b"foob",
            base64: b"Zm9vYg==",
        },
        Test_Vector {
            vector: b"fooba",
            base64: b"Zm9vYmE=",
        },
        Test_Vector {
            vector: b"foobar",
            base64: b"Zm9vYmFy",
        },
        Test_Vector {
            vector: b"sure.",
            base64: b"c3VyZS4=",
        },
        Test_Vector {
            vector: b"sure",
            base64: b"c3VyZQ==",
        },
        Test_Vector {
            vector: b"sur",
            base64: b"c3Vy",
        },
        Test_Vector {
            vector: b"su",
            base64: b"c3U=",
        },
        Test_Vector {
            vector: b"leasure.",
            base64: b"bGVhc3VyZS4=",
        },
        Test_Vector {
            vector: b"easure.",
            base64: b"ZWFzdXJlLg==",
        },
        Test_Vector {
            vector: b"asure.",
            base64: b"YXN1cmUu",
        },
        Test_Vector {
            vector: b"Twas brillig, and the slithy toves",
            base64: b"VHdhcyBicmlsbGlnLCBhbmQgdGhlIHNsaXRoeSB0b3Zlcw==",
        },
    ];

    struct Variant {
        name: &'static str,
        enc: [u8; 64],
        dec: [i8; 256],
        options: Encode_Options,
        doptions: Decode_Options,
        url: bool,
        raw: bool,
    }
    let variants = [
        Variant {
            name: "std",
            enc: ENC_TABLE,
            dec: DEC_TABLE,
            options: Encode_Options::EMPTY,
            doptions: Decode_Options::Strict,
            url: false,
            raw: false,
        },
        Variant {
            name: "url",
            enc: ENC_URL_TABLE,
            dec: DEC_URL_TABLE,
            options: Encode_Options::EMPTY,
            doptions: Decode_Options::Strict,
            url: true,
            raw: false,
        },
        Variant {
            name: "raw",
            enc: ENC_TABLE,
            dec: DEC_TABLE,
            options: Encode_Options::No_Padding,
            doptions: Decode_Options::Strict.union(Decode_Options::No_Padding),
            url: false,
            raw: true,
        },
        Variant {
            name: "raw url",
            enc: ENC_URL_TABLE,
            dec: DEC_URL_TABLE,
            options: Encode_Options::No_Padding,
            doptions: Decode_Options::Strict.union(Decode_Options::No_Padding),
            url: true,
            raw: true,
        },
    ];

    let mut vi: usize = 0;
    while vi < vectors.len() {
        let v = &vectors[vi];
        let mut ai: usize = 0;
        while ai < variants.len() {
            let variant = &variants[ai];
            let expected = transform_reference(v.base64, variant.url, variant.raw);

            let encoded = encode(v.vector, &variant.enc, variant.options);
            assert!(
                encoded == expected,
                "{} encode({:?}): got {:?}, want {:?}",
                variant.name,
                v.vector,
                encoded,
                expected
            );
            assert!(
                encoded_len(v.vector, variant.options) == expected.len(),
                "{} encoded_len({:?}): got {}, want {}",
                variant.name,
                v.vector,
                encoded_len(v.vector, variant.options),
                expected.len()
            );

            let decoded = decode(&expected, &variant.dec, variant.doptions);
            assert!(
                decoded.1 == Decode_Error::None,
                "{} decode({:?}): {:?}",
                variant.name,
                expected,
                decoded.1
            );
            assert!(
                decoded.0 == v.vector,
                "{} decode({:?}): got {:?}, want {:?}",
                variant.name,
                expected,
                decoded.0,
                v.vector
            );
            ai += 1;
        }
        vi += 1;
    }
}

#[test]
fn test_newline_rejected_strict() {
    let strict_cases = [
        "c3VyZQ==\r",
        "c3VyZQ==\n",
        "c3VyZQ==\r\n",
        "c3VyZ\r\nQ==",
        "c3V\ryZ\nQ==",
        "c3V\nyZ\rQ==",
        "c3VyZ\nQ==",
        "c3VyZQ\n==",
        "c3VyZQ=\n=",
        "c3VyZQ=\r\n\r\n=",
    ];
    let mut i: usize = 0;
    while i < strict_cases.len() {
        let decoded = decode(
            strict_cases[i].as_bytes(),
            &DEC_TABLE,
            Decode_Options::Strict,
        );
        assert!(
            decoded.1 != Decode_Error::None,
            "strict decode({:?}): expected rejection",
            strict_cases[i]
        );
        i += 1;
    }
}

#[test]
fn test_newline_rejected_lenient() {
    let lenient_cases = ["c3VyZQ\n==", "c3VyZQ==\n", "c3VyZQ=\n=", "c3V\ryZ\rQ=="];
    let mut i: usize = 0;
    while i < lenient_cases.len() {
        let decoded = decode(
            lenient_cases[i].as_bytes(),
            &DEC_TABLE,
            Decode_Options::EMPTY,
        );
        assert!(
            decoded.1 != Decode_Error::None,
            "lenient decode({:?}): expected rejection",
            lenient_cases[i]
        );
        assert!(decoded.0.is_empty());
        i += 1;
    }
}

#[test]
fn reject_lenient_malformed_quantum_1() {
    let decoded = decode(b"Q===", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(decoded.1, Decode_Error::Malformed_Quantum);
    assert!(decoded.0.is_empty());
}

#[test]
fn reject_strict_malformed_quantum_1() {
    let decoded = decode(b"Q===", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(decoded.1, Decode_Error::Malformed_Quantum);
    assert!(decoded.0.is_empty());
}

#[test]
fn reject_lenient_malformed_quantum_2() {
    let decoded = decode(b"QUJDQ===", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(decoded.1, Decode_Error::Malformed_Quantum);
    assert!(decoded.0.is_empty());
}

#[test]
fn reject_strict_malformed_quantum_2() {
    let decoded = decode(b"QUJDQ===", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(decoded.1, Decode_Error::Malformed_Quantum);
    assert!(decoded.0.is_empty());
}

#[test]
fn reject_lenient_malformed_quantum_3() {
    let decoded = decode(b"Q===QUJD", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(decoded.1 != Decode_Error::None);
    assert!(decoded.0.is_empty());
}

#[test]
fn reject_strict_malformed_quantum_3() {
    let decoded = decode(b"Q===QUJD", &DEC_TABLE, Decode_Options::Strict);
    assert!(decoded.1 != Decode_Error::None);
    assert!(decoded.0.is_empty());
}

#[test]
fn writer_path_malformed_tails() {
    let mut backing: Vec<u8> = Vec::new();
    let err = decode_into(&mut backing, b"QUJDQ", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(err, Err(Error::Decode(Decode_Error::Malformed_Quantum)));
}

#[test]
fn invalid_padding_error_lenient() {
    let decoded = decode(b"A=AA", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(decoded.1, Decode_Error::Invalid_Padding);
    assert!(decoded.0.is_empty());
}

#[test]
fn invalid_padding_error_strict() {
    let decoded = decode(b"A=AA", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(decoded.1, Decode_Error::Invalid_Padding);
    assert!(decoded.0.is_empty());
}

#[test]
fn invalid_padding_error_end_lenient() {
    let decoded = decode(b"QUJDA=A", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(decoded.1, Decode_Error::Invalid_Padding);
    assert!(decoded.0.is_empty());
}

#[test]
fn invalid_padding_error_end_strict() {
    let decoded = decode(b"QUJDA=A", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(decoded.1, Decode_Error::Invalid_Padding);
    assert!(decoded.0.is_empty());
}

#[test]
fn lenient_ignore_excess_padding() {
    let cases: [(&[u8], &[u8]); 4] = [
        (b"", b""),
        (b"QQ", b"A"),
        (b"QUI", b"AB"),
        (b"QUJD", b"ABC"),
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let mut num_padding: usize = 1;
        while num_padding <= 8 {
            let mut s: Vec<u8> = Vec::new();
            s.extend_from_slice(cases[ci].0);
            let mut p: usize = 0;
            while p < num_padding {
                s.push(b'=');
                p += 1;
            }
            let decoded = decode(&s, &DEC_TABLE, Decode_Options::EMPTY);
            assert_eq!(decoded.1, Decode_Error::None);
            assert!(decoded.0 == cases[ci].1);
            num_padding += 1;
        }
        ci += 1;
    }
}

#[test]
fn test_fix_writer_chunks() {
    let mut data = [0u8; 3000];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 7) as u8;
        i += 1;
    }
    let want = encode(&data, &ENC_TABLE, Encode_Options::EMPTY);

    let mut counter = Write_Counter {
        calls: 0,
        data: Vec::new(),
    };
    let enc_res = encode_into(&mut counter, &data, &ENC_TABLE, Encode_Options::EMPTY);
    assert!(enc_res.is_ok());
    assert!(counter.data == want);
    assert_eq!(counter.calls, 4);

    counter.calls = 0;
    counter.data.clear();
    let dec_res = decode_into(&mut counter, &want, &DEC_TABLE, Decode_Options::EMPTY);
    assert!(dec_res.is_ok());
    assert!(counter.data == data);
    assert_eq!(counter.calls, 3);
}

#[test]
fn test_fix_writer_chunk_boundaries() {
    let mut data = [0u8; 2800];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 13 + 5) as u8;
        i += 1;
    }

    let mut sb: Vec<u8> = Vec::new();
    let options_list = [Encode_Options::EMPTY, Encode_Options::No_Padding];
    let mut n: usize = 0;
    while n <= data.len() {
        let mut oi: usize = 0;
        while oi < options_list.len() {
            let options = options_list[oi];
            let want = encode(&data[..n], &ENC_TABLE, options);

            sb.clear();
            let err = encode_into(&mut sb, &data[..n], &ENC_TABLE, options);
            assert!(
                err.is_ok() && sb == want,
                "encode_into({} bytes, {:?}): {:?}",
                n,
                options,
                err
            );

            sb.clear();
            let derr = decode_into(&mut sb, &want, &DEC_TABLE, Decode_Options::EMPTY);
            assert!(
                derr.is_ok() && sb == data[..n],
                "decode_into({} chars, {:?}): {:?}",
                want.len(),
                options,
                derr
            );
            oi += 1;
        }
        n += 1;
    }
}

#[test]
fn test_review_tables() {
    let symbols = [
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
    ];
    let encs = [ENC_TABLE, ENC_URL_TABLE];
    let decs = [DEC_TABLE, DEC_URL_TABLE];
    let mut ai: usize = 0;
    while ai < 2 {
        assert!(encs[ai].as_slice() == symbols[ai].as_bytes());
        let mut c: usize = 0;
        while c < 256 {
            let want = index_symbol(symbols[ai], c as u8);
            assert!(
                decs[ai][c] == want,
                "alphabet {}: dec[{}] = {}, want {}",
                ai,
                c,
                decs[ai][c],
                want
            );
            c += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_paths_agree() {
    let mut data = [0u8; 64];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 37 + 11) as u8;
        i += 1;
    }

    struct Alphabet {
        enc: [u8; 64],
        dec: [i8; 256],
    }
    let alphabets = [
        Alphabet {
            enc: ENC_TABLE,
            dec: DEC_TABLE,
        },
        Alphabet {
            enc: ENC_URL_TABLE,
            dec: DEC_URL_TABLE,
        },
    ];
    let options_list = [Encode_Options::EMPTY, Encode_Options::No_Padding];
    let mut buf = [0u8; 128];
    let mut sb: Vec<u8> = Vec::new();

    let mut ai: usize = 0;
    while ai < alphabets.len() {
        let a = &alphabets[ai];
        let mut oi: usize = 0;
        while oi < options_list.len() {
            let options = options_list[oi];
            let mut n: usize = 0;
            while n <= data.len() {
                let encoded = encode(&data[..n], &a.enc, options);
                assert!(
                    encoded.len() == encoded_len(&data[..n], options),
                    "alphabet {} {:?} n={}: encoded_len",
                    ai,
                    options,
                    n
                );

                let into_buf = encode_into_buf(&mut buf, &data[..n], &a.enc, options);
                assert!(
                    into_buf.1 == Error::None && into_buf.0 == encoded,
                    "alphabet {} {:?} n={}: encode_into_buf {:?}",
                    ai,
                    options,
                    n,
                    into_buf.1
                );

                sb.clear();
                let enc_res = encode_into(&mut sb, &data[..n], &a.enc, options);
                assert!(
                    enc_res.is_ok() && sb == encoded,
                    "alphabet {} {:?} n={}: encode_into",
                    ai,
                    options,
                    n
                );

                let decoded = decode(&encoded, &a.dec, Decode_Options::EMPTY);
                assert!(
                    decoded.1 == Decode_Error::None && decoded.0 == data[..n],
                    "alphabet {} {:?} n={}: decode {:?}",
                    ai,
                    options,
                    n,
                    decoded.1
                );

                let decoded_buf =
                    decode_into_buf(&mut buf, &encoded, &a.dec, Decode_Options::EMPTY);
                assert!(
                    decoded_buf.1 == Error::None && decoded_buf.0 == &data[..n],
                    "alphabet {} {:?} n={}: decode_into_buf {:?}",
                    ai,
                    options,
                    n,
                    decoded_buf.1
                );

                sb.clear();
                let dec_res = decode_into(&mut sb, &encoded, &a.dec, Decode_Options::EMPTY);
                assert!(
                    dec_res.is_ok() && sb == data[..n],
                    "alphabet {} {:?} n={}: decode_into",
                    ai,
                    options,
                    n
                );
                n += 1;
            }
            oi += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_decoded_len() {
    let mut data = [0u8; 40];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 5 + 3) as u8;
        i += 1;
    }

    let mut n: usize = 0;
    while n <= data.len() {
        let padded = encode(&data[..n], &ENC_TABLE, Encode_Options::EMPTY);
        let raw = encode(&data[..n], &ENC_TABLE, Encode_Options::No_Padding);

        let padded_cases = [
            (padded.as_slice(), Decode_Options::EMPTY),
            (padded.as_slice(), Decode_Options::Strict),
        ];
        let mut ci: usize = 0;
        while ci < padded_cases.len() {
            let res = decoded_len(padded_cases[ci].0, &DEC_TABLE, padded_cases[ci].1);
            assert!(
                res.1 == Decode_Error::None && res.0 == n,
                "decoded_len(padded, {:?}) = {} {:?}, want {}",
                padded_cases[ci].1,
                res.0,
                res.1,
                n
            );
            ci += 1;
        }

        let raw_cases = [
            (raw.as_slice(), Decode_Options::EMPTY),
            (raw.as_slice(), Decode_Options::No_Padding),
            (
                raw.as_slice(),
                Decode_Options::Strict.union(Decode_Options::No_Padding),
            ),
        ];
        ci = 0;
        while ci < raw_cases.len() {
            let res = decoded_len(raw_cases[ci].0, &DEC_TABLE, raw_cases[ci].1);
            assert!(
                res.1 == Decode_Error::None && res.0 == n,
                "decoded_len(raw, {:?}) = {} {:?}, want {}",
                raw_cases[ci].1,
                res.0,
                res.1,
                n
            );
            ci += 1;
        }
        n += 1;
    }

    let length = decoded_len(b"!!!!", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(length.0, 3);
    assert_eq!(length.1, Decode_Error::None);

    let err = decoded_len(b"QUJDQ", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(err.1, Decode_Error::Malformed_Quantum);

    let err = decoded_len(b"QQ", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(err.1, Decode_Error::Invalid_Padding);

    let err = decoded_len(b"QR==", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(err.1, Decode_Error::Non_Canonical);
}

#[test]
fn test_review_short_buffer() {
    let mut buf = [0u8; 8];
    let foo = b"foo";
    let f = b"f";

    let err = encode_into_buf(&mut buf[..3], foo, &ENC_TABLE, Encode_Options::EMPTY);
    assert!(err.1 == Error::Short_Buffer);
    let err = encode_into_buf(&mut buf[..3], f, &ENC_TABLE, Encode_Options::EMPTY);
    assert!(err.1 == Error::Short_Buffer);
    let encoded = encode_into_buf(&mut buf[..4], f, &ENC_TABLE, Encode_Options::EMPTY);
    assert!(encoded.1 == Error::None && encoded.0 == b"Zg==");

    let err = decode_into_buf(&mut buf[..2], b"Zm9v", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(err.1 == Error::Short_Buffer);
    let decoded = decode_into_buf(&mut buf[..3], b"Zm9v", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(decoded.1 == Error::None && decoded.0 == b"foo");
}

#[test]
fn test_review_writer_error() {
    let mut w = Fail_Writer;
    let foo = b"foo";
    let enc = encode_into(&mut w, foo, &ENC_TABLE, Encode_Options::EMPTY);
    assert_eq!(enc, Err(Error::Unexpected_EOF));
    let dec = decode_into(&mut w, b"Zm9v", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(dec, Err(Error::Unexpected_EOF));
}
