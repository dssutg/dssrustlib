//! Writer tests use `std::io::Write`; a failed write maps to `Error::Unexpected_EOF`.

use crate::{
    decode, decode_into, decode_into_buf, decoded_len, encode, encode_into, encode_into_buf,
    encoded_len, Decode_Error, Decode_Options, Encode_Options, Error, DEC_HEX_TABLE, DEC_TABLE,
    ENC_HEX_TABLE, ENC_TABLE, PADDING,
};
use std::io::{self, Write};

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

struct Alphabet {
    name: &'static str,
    symbols: &'static str,
    enc: [u8; 32],
    dec: [i8; 256],
}

fn alphabets() -> [Alphabet; 2] {
    return [
        Alphabet {
            name: "standard",
            symbols: "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567",
            enc: ENC_TABLE,
            dec: DEC_TABLE,
        },
        Alphabet {
            name: "extended hex",
            symbols: "0123456789ABCDEFGHIJKLMNOPQRSTUV",
            enc: ENC_HEX_TABLE,
            dec: DEC_HEX_TABLE,
        },
    ];
}

fn reference_encode(data: &[u8], symbols: &[u8], pad: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len() * 2);
    let mut bits: u64 = 0;
    let mut count: u32 = 0;
    let mut i: usize = 0;
    while i < data.len() {
        bits = (bits << 8) | data[i] as u64;
        count += 8;
        while count >= 5 {
            count -= 5;
            out.push(symbols[((bits >> count) & 31) as usize]);
        }
        i += 1;
    }
    if count > 0 {
        out.push(symbols[((bits << (5 - count)) & 31) as usize]);
    }
    if pad {
        while out.len() % 8 != 0 {
            out.push(PADDING);
        }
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
fn test_base32_decode_valid() {
    let cases: [(&str, &str); 7] = [
        ("", ""),
        ("MY======", "f"),
        ("MZXQ====", "fo"),
        ("MZXW6===", "foo"),
        ("MZXW6YQ=", "foob"),
        ("MZXW6YTB", "fooba"),
        ("MZXW6YTBOI======", "foobar"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let result = decode(cases[i].0.as_bytes(), &DEC_TABLE, Decode_Options::EMPTY);
        assert_eq!(result.1, Decode_Error::None, "decode {} error", cases[i].0);
        assert!(
            result.0 == cases[i].1.as_bytes(),
            "decode {} -> {:?} (want {:?})",
            cases[i].0,
            result.0,
            cases[i].1
        );
        i += 1;
    }
}

#[test]
fn test_base32_encode() {
    let cases: [(&str, &str); 7] = [
        ("", ""),
        ("f", "MY======"),
        ("fo", "MZXQ===="),
        ("foo", "MZXW6==="),
        ("foob", "MZXW6YQ="),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI======"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let output = encode(cases[i].0.as_bytes(), &ENC_TABLE, Encode_Options::EMPTY);
        assert!(
            output == cases[i].1.as_bytes(),
            "encode {} -> {:?}, want {:?}",
            cases[i].0,
            output,
            cases[i].1
        );
        i += 1;
    }
}

#[test]
fn test_base32_decode_invalid() {
    let result = decode(b"MZ1W6YTB", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Invalid_Character);
    assert!(result.0.is_empty());

    let result = decode(b"mzxq====", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Invalid_Character);

    let result = decode(b"MZ===YTBMZXW6YTB", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Invalid_Padding);

    let result = decode(b"MZ=Q====", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Invalid_Padding);

    let result = decode(b"MZXQ", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(result.1, Decode_Error::Invalid_Padding);

    let result = decode(b"MZXQ=", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(result.1, Decode_Error::Invalid_Padding);

    let result = decode(b"MY=========", &DEC_TABLE, Decode_Options::Strict);
    assert_eq!(result.1, Decode_Error::Invalid_Padding);

    let result = decode(b"M", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Malformed_Quantum);
}

#[test]
fn test_base32_roundtrip() {
    let cases = ["", "f", "fo", "foo", "foob", "fooba", "foobar"];
    let mut i: usize = 0;
    while i < cases.len() {
        let encoded = encode(cases[i].as_bytes(), &ENC_TABLE, Encode_Options::EMPTY);
        let result = decode(&encoded, &DEC_TABLE, Decode_Options::EMPTY);
        assert_eq!(result.1, Decode_Error::None);
        assert!(result.0 == cases[i].as_bytes());
        i += 1;
    }
}

#[test]
fn test_base32_custom_alphabet() {
    let mut custom_enc_table = [0u8; 32];
    let symbols = b"0123456789ABCDEFGHIJKLMNOPQRSTUV";
    let mut i: usize = 0;
    while i < 32 {
        custom_enc_table[i] = symbols[i];
        i += 1;
    }

    let mut custom_dec_table = [-1i8; 256];
    i = 0;
    while i < custom_enc_table.len() {
        custom_dec_table[custom_enc_table[i] as usize] = i as i8;
        i += 1;
    }

    let cases: [(&str, &str); 3] = [("f", "CO======"), ("fo", "CPNG===="), ("foo", "CPNMU===")];
    i = 0;
    while i < cases.len() {
        let encoded = encode(
            cases[i].0.as_bytes(),
            &custom_enc_table,
            Encode_Options::EMPTY,
        );
        assert!(encoded == cases[i].1.as_bytes());

        let result = decode(&encoded, &custom_dec_table, Decode_Options::EMPTY);
        assert_eq!(result.1, Decode_Error::None);
        assert!(result.0 == cases[i].0.as_bytes());
        i += 1;
    }

    let result = decode(b"WXYZ====", &custom_dec_table, Decode_Options::EMPTY);
    assert_eq!(result.1, Decode_Error::Invalid_Character);
}

#[test]
fn test_fix_padding_after_full_quantum() {
    let cases: [(&str, &str); 4] = [
        ("MZXW6YTB=", "fooba"),
        ("MZXW6YTB========", "fooba"),
        ("==", ""),
        ("========", ""),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let decoded = decode(cases[i].0.as_bytes(), &DEC_TABLE, Decode_Options::EMPTY);
        assert!(
            decoded.1 == Decode_Error::None && decoded.0 == cases[i].1.as_bytes(),
            "decode({:?}): {:?} {:?}",
            cases[i].0,
            decoded.1,
            decoded.0
        );

        let strict = decode(cases[i].0.as_bytes(), &DEC_TABLE, Decode_Options::Strict);
        assert!(
            strict.1 == Decode_Error::Invalid_Padding,
            "decode({:?}, Strict): {:?}",
            cases[i].0,
            strict.1
        );
        i += 1;
    }
}

#[test]
fn test_fix_extended_hex_tables() {
    let cases: [(&str, &str); 7] = [
        ("", ""),
        ("f", "CO======"),
        ("fo", "CPNG===="),
        ("foo", "CPNMU==="),
        ("foob", "CPNMUOG="),
        ("fooba", "CPNMUOJ1"),
        ("foobar", "CPNMUOJ1E8======"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let encoded = encode(cases[i].0.as_bytes(), &ENC_HEX_TABLE, Encode_Options::EMPTY);
        assert!(encoded == cases[i].1.as_bytes());

        let decoded = decode(
            cases[i].1.as_bytes(),
            &DEC_HEX_TABLE,
            Decode_Options::Strict,
        );
        assert!(
            decoded.1 == Decode_Error::None && decoded.0 == cases[i].0.as_bytes(),
            "decode({:?}): {:?} {:?}",
            cases[i].1,
            decoded.1,
            decoded.0
        );
        i += 1;
    }

    let zero = decode(b"00======", &DEC_HEX_TABLE, Decode_Options::EMPTY);
    assert!(
        zero.1 == Decode_Error::None && zero.0.len() == 1 && zero.0[0] == 0,
        "decode 00======: {:?} {:?}",
        zero.1,
        zero.0
    );

    let invalid = [b"WY======", b"ZZ======"];
    let mut j: usize = 0;
    while j < invalid.len() {
        let decoded = decode(&invalid[j][..], &DEC_HEX_TABLE, Decode_Options::EMPTY);
        assert_eq!(decoded.1, Decode_Error::Invalid_Character);
        j += 1;
    }

    let standard = decode(b"00======", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(standard.1, Decode_Error::Invalid_Character);
}

#[test]
fn test_fix_options() {
    let cases: [(&str, &str); 7] = [
        ("", ""),
        ("f", "MY"),
        ("fo", "MZXQ"),
        ("foo", "MZXW6"),
        ("foob", "MZXW6YQ"),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI"),
    ];
    let options_list = [
        Decode_Options::EMPTY,
        Decode_Options::No_Padding,
        Decode_Options::Strict.union(Decode_Options::No_Padding),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let encoded = encode(
            cases[i].0.as_bytes(),
            &ENC_TABLE,
            Encode_Options::No_Padding,
        );
        assert!(encoded == cases[i].1.as_bytes());
        assert!(encoded_len(cases[i].0.as_bytes(), Encode_Options::No_Padding) == cases[i].1.len());

        let mut oi: usize = 0;
        while oi < options_list.len() {
            let decoded = decode(cases[i].1.as_bytes(), &DEC_TABLE, options_list[oi]);
            assert!(
                decoded.1 == Decode_Error::None && decoded.0 == cases[i].0.as_bytes(),
                "decode({:?}, {:?}): {:?} {:?}",
                cases[i].1,
                options_list[oi],
                decoded.1,
                decoded.0
            );
            oi += 1;
        }
        i += 1;
    }

    struct Error_Case {
        src: &'static [u8],
        options: Decode_Options,
        err: Decode_Error,
    }
    let errors = [
        Error_Case {
            src: b"MY======",
            options: Decode_Options::No_Padding,
            err: Decode_Error::Invalid_Padding,
        },
        Error_Case {
            src: b"MZXQ",
            options: Decode_Options::Strict,
            err: Decode_Error::Invalid_Padding,
        },
        Error_Case {
            src: b"MZXQ==",
            options: Decode_Options::Strict,
            err: Decode_Error::Invalid_Padding,
        },
        Error_Case {
            src: b"MZ=Q====",
            options: Decode_Options::EMPTY,
            err: Decode_Error::Invalid_Padding,
        },
        Error_Case {
            src: b"MZ!Q====",
            options: Decode_Options::EMPTY,
            err: Decode_Error::Invalid_Character,
        },
        Error_Case {
            src: b"MZ======",
            options: Decode_Options::Strict,
            err: Decode_Error::Non_Canonical,
        },
        Error_Case {
            src: b"MZ",
            options: Decode_Options::Strict.union(Decode_Options::No_Padding),
            err: Decode_Error::Non_Canonical,
        },
        Error_Case {
            src: b"MZXR====",
            options: Decode_Options::Strict,
            err: Decode_Error::Non_Canonical,
        },
        Error_Case {
            src: b"MZXW7===",
            options: Decode_Options::Strict,
            err: Decode_Error::Non_Canonical,
        },
        Error_Case {
            src: b"MZXW6YR=",
            options: Decode_Options::Strict,
            err: Decode_Error::Non_Canonical,
        },
        Error_Case {
            src: b"M",
            options: Decode_Options::EMPTY,
            err: Decode_Error::Malformed_Quantum,
        },
        Error_Case {
            src: b"MZX",
            options: Decode_Options::EMPTY,
            err: Decode_Error::Malformed_Quantum,
        },
        Error_Case {
            src: b"MZXW6Y",
            options: Decode_Options::EMPTY,
            err: Decode_Error::Malformed_Quantum,
        },
        Error_Case {
            src: b"MZX=====",
            options: Decode_Options::Strict,
            err: Decode_Error::Malformed_Quantum,
        },
    ];
    let mut ei: usize = 0;
    while ei < errors.len() {
        let decoded = decode(errors[ei].src, &DEC_TABLE, errors[ei].options);
        assert_eq!(
            decoded.1, errors[ei].err,
            "decode({:?}, {:?}): got {:?}, want {:?}",
            errors[ei].src, errors[ei].options, decoded.1, errors[ei].err
        );
        ei += 1;
    }

    let lenient = decode(b"MZ======", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(
        lenient.1 == Decode_Error::None && lenient.0 == b"f",
        "decode lenient: {:?} {:?}",
        lenient.1,
        lenient.0
    );
}

#[test]
fn test_fix_into() {
    let mut buf = [0u8; 16];
    let encoded = encode_into_buf(&mut buf, b"foobar", &ENC_TABLE, Encode_Options::EMPTY);
    assert!(
        encoded.1 == Error::None && encoded.0 == b"MZXW6YTBOI======",
        "encode_into_buf: {:?} {:?}",
        encoded.1,
        encoded.0
    );
    let short = encode_into_buf(&mut buf[..15], b"foobar", &ENC_TABLE, Encode_Options::EMPTY);
    assert!(short.1 == Error::Short_Buffer);

    let mut out = [0u8; 6];
    let decoded = decode_into_buf(
        &mut out,
        b"MZXW6YTBOI======",
        &DEC_TABLE,
        Decode_Options::EMPTY,
    );
    assert!(
        decoded.1 == Error::None && decoded.0 == b"foobar",
        "decode_into_buf: {:?} {:?}",
        decoded.1,
        decoded.0
    );
    let short_dec = decode_into_buf(
        &mut out[..5],
        b"MZXW6YTBOI======",
        &DEC_TABLE,
        Decode_Options::EMPTY,
    );
    assert!(short_dec.1 == Error::Short_Buffer);

    let mut sb: Vec<u8> = Vec::new();
    let enc_res = encode_into(&mut sb, b"foobar", &ENC_TABLE, Encode_Options::No_Padding);
    assert!(enc_res == Ok(()));
    assert_eq!(sb, b"MZXW6YTBOI");

    sb.clear();
    let dec_res = decode_into(&mut sb, b"MZXW6YTBOI", &DEC_TABLE, Decode_Options::EMPTY);
    assert!(dec_res == Ok(()));
    assert_eq!(sb, b"foobar");

    let length = decoded_len(b"MZXW6YTBOI======", &DEC_TABLE, Decode_Options::EMPTY);
    assert_eq!(length.1, Decode_Error::None);
    assert_eq!(length.0, 6);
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
    assert!(enc_res == Ok(()));
    assert_eq!(counter.data, want);
    assert_eq!(counter.calls, 5);

    counter.calls = 0;
    counter.data.clear();
    let dec_res = decode_into(&mut counter, &want, &DEC_TABLE, Decode_Options::EMPTY);
    assert!(dec_res == Ok(()));
    assert!(counter.data == data);
    assert_eq!(counter.calls, 3);
}

#[test]
fn test_fix_writer_chunk_boundaries() {
    let mut data = [0u8; 3400];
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
fn test_fix_writer_error() {
    let mut w = Fail_Writer;
    let enc_res = encode_into(&mut w, b"foobar", &ENC_TABLE, Encode_Options::EMPTY);
    assert!(enc_res == Err(Error::Unexpected_EOF));
    let dec_res = decode_into(
        &mut w,
        b"MZXW6YTBOI======",
        &DEC_TABLE,
        Decode_Options::EMPTY,
    );
    assert!(dec_res == Err(Error::Unexpected_EOF));
}

#[test]
fn test_review_tables() {
    let list = alphabets();
    let mut ai: usize = 0;
    while ai < list.len() {
        let a = &list[ai];
        assert!(
            a.enc == a.symbols.as_bytes(),
            "{} encoding table: {:?}",
            a.name,
            a.enc
        );
        let mut c: usize = 0;
        while c < 256 {
            let want = index_symbol(a.symbols, c as u8);
            assert!(
                a.dec[c] == want,
                "{} decoding table[{}]: got {}, want {}",
                a.name,
                c,
                a.dec[c],
                want
            );
            c += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_every_length() {
    let mut data = [0u8; 40];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 73 + 41) as u8;
        i += 1;
    }
    let mut buf = [0u8; 64];
    let padded_options = [Decode_Options::EMPTY, Decode_Options::Strict];
    let unpadded_options = [
        Decode_Options::EMPTY,
        Decode_Options::No_Padding,
        Decode_Options::Strict.union(Decode_Options::No_Padding),
    ];

    let list = alphabets();
    let mut ai: usize = 0;
    while ai < list.len() {
        let a = &list[ai];
        let symbols = a.symbols.as_bytes();
        let mut n: usize = 0;
        while n <= data.len() {
            let plain = &data[..n];
            let mut pad_i: usize = 0;
            while pad_i < 2 {
                let pad = pad_i == 0;
                let want = reference_encode(plain, symbols, pad);
                let enc_options = if pad {
                    Encode_Options::EMPTY
                } else {
                    Encode_Options::No_Padding
                };

                assert!(
                    encoded_len(plain, enc_options) == want.len(),
                    "{}, {} bytes, padded {}: encoded_len {}, want {}",
                    a.name,
                    n,
                    pad,
                    encoded_len(plain, enc_options),
                    want.len()
                );

                let encoded = encode(plain, &a.enc, enc_options);
                assert!(
                    encoded == want,
                    "{}, {} bytes, padded {}: encode gave {:?}, want {:?}",
                    a.name,
                    n,
                    pad,
                    encoded,
                    want
                );

                let into_buf = encode_into_buf(&mut buf, plain, &a.enc, enc_options);
                assert!(
                    into_buf.1 == Error::None && into_buf.0 == want,
                    "{}, {} bytes, padded {}: encode_into_buf gave {:?} {:?}, want {:?}",
                    a.name,
                    n,
                    pad,
                    into_buf.1,
                    into_buf.0,
                    want
                );

                let mut out: Vec<u8> = Vec::new();
                let w_err = encode_into(&mut out, plain, &a.enc, enc_options);
                assert!(
                    w_err.is_ok() && out == want,
                    "{}, {} bytes, padded {}: encode_into gave {:?} {:?}, want {:?}",
                    a.name,
                    n,
                    pad,
                    w_err,
                    out,
                    want
                );

                let mut oi: usize = 0;
                if pad {
                    while oi < padded_options.len() {
                        let options = padded_options[oi];
                        let length = decoded_len(&want, &a.dec, options);
                        assert!(
                            length.1 == Decode_Error::None && length.0 == n,
                            "{}, decoded_len({:?}, {:?}): {:?} {}, want {}",
                            a.name,
                            want,
                            options,
                            length.1,
                            length.0,
                            n
                        );

                        let decoded = decode(&want, &a.dec, options);
                        assert!(
                            decoded.1 == Decode_Error::None && decoded.0 == plain,
                            "{}, decode({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            decoded.1,
                            decoded.0,
                            plain
                        );

                        let into = decode_into_buf(&mut buf[..n], &want, &a.dec, options);
                        assert!(
                            into.1 == Error::None && into.0 == plain,
                            "{}, decode_into_buf({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            into.1,
                            into.0,
                            plain
                        );

                        out.clear();
                        let dw_err = decode_into(&mut out, &want, &a.dec, options);
                        assert!(
                            dw_err.is_ok() && out == plain,
                            "{}, decode_into({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            dw_err,
                            out,
                            plain
                        );
                        oi += 1;
                    }
                } else {
                    while oi < unpadded_options.len() {
                        let options = unpadded_options[oi];
                        let length = decoded_len(&want, &a.dec, options);
                        assert!(
                            length.1 == Decode_Error::None && length.0 == n,
                            "{}, decoded_len({:?}, {:?}): {:?} {}, want {}",
                            a.name,
                            want,
                            options,
                            length.1,
                            length.0,
                            n
                        );

                        let decoded = decode(&want, &a.dec, options);
                        assert!(
                            decoded.1 == Decode_Error::None && decoded.0 == plain,
                            "{}, decode({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            decoded.1,
                            decoded.0,
                            plain
                        );

                        let into = decode_into_buf(&mut buf[..n], &want, &a.dec, options);
                        assert!(
                            into.1 == Error::None && into.0 == plain,
                            "{}, decode_into_buf({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            into.1,
                            into.0,
                            plain
                        );

                        out.clear();
                        let dw_err = decode_into(&mut out, &want, &a.dec, options);
                        assert!(
                            dw_err.is_ok() && out == plain,
                            "{}, decode_into({:?}, {:?}): {:?} {:?}, want {:?}",
                            a.name,
                            want,
                            options,
                            dw_err,
                            out,
                            plain
                        );
                        oi += 1;
                    }
                }
                pad_i += 1;
            }
            n += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_every_symbol_in_every_position() {
    let list = alphabets();
    let mut ai: usize = 0;
    while ai < list.len() {
        let a = &list[ai];
        let symbols = a.symbols.as_bytes();
        let mut pos: usize = 0;
        while pos < 8 {
            let mut v: usize = 0;
            while v < 32 {
                let bits = (v as u64) << (35 - 5 * pos);
                let mut plain = [0u8; 5];
                let mut i: usize = 0;
                while i < plain.len() {
                    plain[i] = (bits >> (32 - 8 * i)) as u8;
                    i += 1;
                }
                let mut want = [symbols[0]; 8];
                want[pos] = symbols[v];

                let encoded = encode(&plain, &a.enc, Encode_Options::EMPTY);
                assert!(
                    encoded == want,
                    "{}, symbol {} at {}: encode gave {:?}, want {:?}",
                    a.name,
                    v,
                    pos,
                    encoded,
                    want
                );

                let decoded = decode(&want, &a.dec, Decode_Options::Strict);
                assert!(
                    decoded.1 == Decode_Error::None && decoded.0 == plain,
                    "{}, decode({:?}): {:?} {:?}, want {:?}",
                    a.name,
                    want,
                    decoded.1,
                    decoded.0,
                    plain
                );
                v += 1;
            }
            pos += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_invalid_bytes() {
    let list = alphabets();
    let mut ai: usize = 0;
    while ai < list.len() {
        let a = &list[ai];
        let symbols = a.symbols.as_bytes();
        let mut c: usize = 0;
        while c < 256 {
            if c as u8 != PADDING && index_symbol(a.symbols, c as u8) < 0 {
                let mut pos: usize = 0;
                while pos < 8 {
                    let mut src = [symbols[0]; 8];
                    src[pos] = c as u8;
                    let options = [Decode_Options::EMPTY, Decode_Options::Strict];
                    let mut oi: usize = 0;
                    while oi < options.len() {
                        let decoded = decode(&src, &a.dec, options[oi]);
                        assert!(
                            decoded.1 == Decode_Error::Invalid_Character,
                            "{}, byte {} at {}, {:?}: got {:?}",
                            a.name,
                            c,
                            pos,
                            options[oi],
                            decoded.1
                        );
                        oi += 1;
                    }
                    pos += 1;
                }
            }
            c += 1;
        }

        let mut pos: usize = 0;
        while pos < 7 {
            let mut src = [symbols[0]; 8];
            src[pos] = PADDING;
            let options = [Decode_Options::EMPTY, Decode_Options::Strict];
            let mut oi: usize = 0;
            while oi < options.len() {
                let decoded = decode(&src, &a.dec, options[oi]);
                assert!(
                    decoded.1 == Decode_Error::Invalid_Padding,
                    "{}, decode({:?}, {:?}): got {:?}",
                    a.name,
                    src,
                    options[oi],
                    decoded.1
                );
                oi += 1;
            }
            pos += 1;
        }
        ai += 1;
    }
}

#[test]
fn test_review_trailing_bits() {
    struct Case {
        symbols: usize,
        unused: usize,
        bytes: usize,
    }
    let cases = [
        Case {
            symbols: 2,
            unused: 2,
            bytes: 1,
        },
        Case {
            symbols: 4,
            unused: 4,
            bytes: 2,
        },
        Case {
            symbols: 5,
            unused: 1,
            bytes: 3,
        },
        Case {
            symbols: 7,
            unused: 3,
            bytes: 4,
        },
    ];

    let list = alphabets();
    let mut ai: usize = 0;
    while ai < list.len() {
        let a = &list[ai];
        let symbols = a.symbols.as_bytes();
        let mut ci: usize = 0;
        while ci < cases.len() {
            let c = &cases[ci];
            let mask: usize = (1usize << c.unused) - 1;
            let mut v: usize = 0;
            while v < 32 {
                let mut src = [PADDING; 8];
                let mut i: usize = 0;
                while i < c.symbols - 1 {
                    src[i] = symbols[0];
                    i += 1;
                }
                src[c.symbols - 1] = symbols[v];
                let mut canonical = src;
                canonical[c.symbols - 1] = symbols[v & !mask];

                let want = decode(&canonical, &a.dec, Decode_Options::Strict);
                assert!(
                    want.1 == Decode_Error::None && want.0.len() == c.bytes,
                    "{}, decode({:?}, Strict): {:?} {:?}",
                    a.name,
                    canonical,
                    want.1,
                    want.0
                );

                let lenient = decode(&src, &a.dec, Decode_Options::EMPTY);
                assert!(
                    lenient.1 == Decode_Error::None && lenient.0 == want.0,
                    "{}, decode({:?}): {:?} {:?}, want {:?}",
                    a.name,
                    src,
                    lenient.1,
                    lenient.0,
                    want.0
                );

                let strict = decode(&src, &a.dec, Decode_Options::Strict);
                if v & mask == 0 {
                    assert!(
                        strict.1 == Decode_Error::None && strict.0 == want.0,
                        "{}, decode({:?}, Strict): {:?} {:?}, want {:?}",
                        a.name,
                        src,
                        strict.1,
                        strict.0,
                        want.0
                    );
                } else {
                    assert!(
                        strict.1 == Decode_Error::Non_Canonical,
                        "{}, decode({:?}, Strict): got {:?}",
                        a.name,
                        src,
                        strict.1
                    );
                }
                v += 1;
            }
            ci += 1;
        }
        ai += 1;
    }
}
