//!

use crate::{
    block_bytes, block_delete, decode, encode, encode_bytes, Decode_Error, Error,
    LABEL_ATTRIBUTE_CERTIFICATE, LABEL_CERTIFICATE, LABEL_CERTIFICATE_REQUEST, LABEL_CMS,
    LABEL_ENCRYPTED_PRIVATE_KEY, LABEL_PKCS7, LABEL_PRIVATE_KEY, LABEL_PUBLIC_KEY, LABEL_X509_CRL,
};

const CMS_PEM_TEXT: &str = r#"-----BEGIN CMS-----
MIGDBgsqhkiG9w0BCRABCaB0MHICAQAwDQYLKoZIhvcNAQkQAwgwXgYJKoZIhvcN
AQcBoFEET3icc87PK0nNK9ENqSxItVIoSa0o0S/ISczMs1ZIzkgsKk4tsQ0N1nUM
dvb05OXi5XLPLEtViMwvLVLwSE0sKlFIVHAqSk3MBkkBAJv0Fx0=
-----END CMS-----"#;

const CMS_PEM_PAYLOAD: &str = "308183060b2a864886f70d0109100109a0743072020100300d060b2a864886f70d0109100308305e06092a864886f70d010701a051044f789c73cecf2b49cd2bd10da92c48b5522849ad28d12fc849ccccb35648ce482c2a4e2db10d0dd6750c76f6f4e4e5e2e572cf2c4b5588cc2f2d52f0484d2c2a514854702a4a4dcc064901009bf4171d";

const NOT_PEM_TEXT: &str = r#"
Socialism is not in the least what it pretends to be.
It is not the pioneer of a better and finer world, but the spoiler of what thousands of years of civilization have created.
It does not build, it destroys.
For destruction is the essence of it.
It produces nothing, it only consumes what the social order based on private ownership in the means of production has created. "#;

const COMMENT_TEXT: &str = "# 9.  Textual Encoding of Cryptographic Message Syntax";

fn test_hex_decode(src: &str) -> Vec<u8> {
    let bytes = src.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() / 2);
    let mut i: usize = 0;
    while i + 1 < bytes.len() {
        let hi = hex_digit(bytes[i]);
        let lo = hex_digit(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

fn hex_digit(c: u8) -> u8 {
    if c >= b'0' && c <= b'9' {
        return c - b'0';
    }
    if c >= b'a' && c <= b'f' {
        return c - b'a' + 10;
    }
    if c >= b'A' && c <= b'F' {
        return c - b'A' + 10;
    }
    return 0;
}

fn repeat_str(s: &str, count: usize) -> String {
    let mut out = String::new();
    let mut i: usize = 0;
    while i < count {
        out.push_str(s);
        i += 1;
    }
    return out;
}

fn wrap(label: &str, body: &str) -> Vec<u8> {
    let s = format!(
        "-----BEGIN {}-----\n{}-----END {}-----\n",
        label, body, label
    );
    return s.into_bytes();
}

fn block_text(label: &str, body: &str, newline: bool) -> String {
    let mut out = String::new();
    out.push_str("-----BEGIN ");
    out.push_str(label);
    out.push_str("-----\n");
    out.push_str(body);
    out.push_str("-----END ");
    out.push_str(label);
    out.push_str("-----");
    if newline {
        out.push('\n');
    }
    return out;
}

fn block_text_bytes(label: &[u8], body: &[u8], newline: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"-----BEGIN ");
    out.extend_from_slice(label);
    out.extend_from_slice(b"-----\n");
    out.extend_from_slice(body);
    out.extend_from_slice(b"-----END ");
    out.extend_from_slice(label);
    out.extend_from_slice(b"-----");
    if newline {
        out.push(b'\n');
    }
    return out;
}

#[test]
fn test_pem_roundtrip() {
    let decoded = decode(CMS_PEM_TEXT.as_bytes());
    assert!(
        decoded.2 == Decode_Error::None,
        "PEM decode failed: {:?}",
        decoded.2
    );
    let blk = match decoded.0 {
        Some(v) => v,
        None => {
            assert!(false, "PEM decode returned no block");
            return;
        }
    };

    assert!(
        decoded.1.is_empty(),
        "PEM decode left trailing garbage: {:?}",
        decoded.1
    );
    assert!(
        blk.label == LABEL_CMS,
        "PEM unexpected label: {:?}",
        blk.label
    );
    let expected_payload = test_hex_decode(CMS_PEM_PAYLOAD);
    assert!(
        block_bytes(&blk) == expected_payload.as_slice(),
        "PEM unexpected data: {:02x?}",
        block_bytes(&blk)
    );

    let encoded = encode(&blk.label, block_bytes(&blk), false);
    match encoded {
        Ok(v) => assert!(v == CMS_PEM_TEXT.as_bytes(), "PEM encode mismatch: {:?}", v),
        Err(e) => assert!(false, "PEM encode failed: {:?}", e),
    }
}

#[test]
fn test_pem_no_blocks() {
    let decoded = decode(NOT_PEM_TEXT.as_bytes());
    assert!(decoded.0.is_none());
    assert!(decoded.1.is_empty());
    assert!(decoded.2 == Decode_Error::None);
}

#[test]
fn test_pem_surrounded() {
    let blob = format!("{}\n{}\n{}", COMMENT_TEXT, CMS_PEM_TEXT, NOT_PEM_TEXT);

    let decoded = decode(blob.as_bytes());
    assert!(
        decoded.2 == Decode_Error::None,
        "PEM decode failed: {:?}",
        decoded.2
    );
    let blk = match decoded.0 {
        Some(v) => v,
        None => {
            assert!(false, "PEM decode returned no block");
            return;
        }
    };

    let encoded = encode(&blk.label, block_bytes(&blk), false);
    match encoded {
        Ok(v) => assert!(v == CMS_PEM_TEXT.as_bytes(), "PEM encode mismatch: {:?}", v),
        Err(e) => assert!(false, "PEM encode failed: {:?}", e),
    }

    assert!(
        decoded.1 == NOT_PEM_TEXT.as_bytes(),
        "PEM remaining not preserved: {:?}",
        decoded.1
    );
}

#[test]
fn test_fix_x509_crl_label() {
    assert_eq!(LABEL_X509_CRL, "X509 CRL");

    let input = wrap("X509 CRL", "QUFB\n");
    let decoded = decode(&input);
    assert!(
        decoded.2 == Decode_Error::None,
        "decode failed: {:?}",
        decoded.2
    );
    if let Some(blk) = decoded.0 {
        assert_eq!(blk.label, LABEL_X509_CRL);
    } else {
        assert!(false, "decode returned no block");
    }
}

#[test]
fn test_fix_single_allocation() {
    let mut data = vec![0u8; 4096];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 7 + 1) as u8;
        i += 1;
    }

    let encoded = match encode(LABEL_PRIVATE_KEY, &data, true) {
        Ok(v) => v,
        Err(e) => {
            assert!(false, "encode failed: {:?}", e);
            return;
        }
    };

    let decoded = decode(&encoded);
    assert!(
        decoded.2 == Decode_Error::None,
        "decode failed: {:?}",
        decoded.2
    );
    assert!(decoded.1.is_empty());
    if let Some(blk) = decoded.0 {
        assert!(block_bytes(&blk) == data.as_slice());
    } else {
        assert!(false, "decode returned no block");
    }
}

#[test]
fn test_fix_strict_base64() {
    let full_padded = format!("{}==", repeat_str("A", 62)) + "\n";

    struct Case {
        body: String,
        err: Decode_Error,
    }
    let cases = [
        Case {
            body: "AAAA====\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: "====\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: "AB==\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: "AAA=AAAA\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: "QUFB \n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: "\nQUFB\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            body: format!("{}QUFB\n", full_padded),
            err: Decode_Error::Missing_End_Boundary,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let input = wrap("X", &cases[i].body);
        let decoded = decode(&input);
        assert!(
            decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == cases[i].err,
            "{:?}: got {:?}, want {:?}",
            cases[i].body,
            decoded.2,
            cases[i].err
        );
        i += 1;
    }

    let input = wrap("X", &full_padded);
    let decoded = decode(&input);
    assert!(
        decoded.2 == Decode_Error::None && decoded.1.is_empty(),
        "padded full last line: {:?}",
        decoded.2
    );
    if let Some(blk) = decoded.0 {
        assert_eq!(blk.data.len(), 46);
    } else {
        assert!(false, "padded full last line returned no block");
    }
}

#[test]
fn test_fix_label_grammar() {
    let bad = [
        "A--B",
        "A  B",
        "A- B",
        "A-----B",
        " A",
        "A ",
        "-A",
        "A-",
        "A\tB",
        "é",
        "A\n-----END A-----\nQUFB\n-----BEGIN A",
    ];
    let mut i: usize = 0;
    while i < bad.len() {
        let input = wrap(bad[i], "QUFB\n");
        let decoded = decode(&input);
        assert!(
            decoded.0.is_none() && decoded.1.is_empty() && decoded.2 != Decode_Error::None,
            "decode {:?}: {:?}",
            bad[i],
            decoded.2
        );

        let res = encode(bad[i], b"AAA", true);
        match res {
            Err(Error::Bad_Label) => {}
            other => assert!(
                false,
                "encode {:?}: got {:?}, want Bad_Label",
                bad[i], other
            ),
        }
        i += 1;
    }

    let good = ["", "A", "A-B C", "x!~", LABEL_PRIVATE_KEY];
    i = 0;
    while i < good.len() {
        let res = match encode(good[i], b"AAA", true) {
            Ok(v) => v,
            Err(e) => {
                assert!(false, "encode {:?}: {:?}", good[i], e);
                i += 1;
                continue;
            }
        };

        let decoded = decode(&res);
        assert!(
            decoded.2 == Decode_Error::None && decoded.1.is_empty(),
            "decode {:?}: {:?}",
            good[i],
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, good[i]);
            assert!(block_bytes(&blk) == b"AAA");
        } else {
            assert!(false, "decode {:?}: no block", good[i]);
        }
        i += 1;
    }
}

#[test]
fn test_fix_line_endings() {
    let eols = ["\n", "\r\n", "\r"];
    let mut i: usize = 0;
    while i < eols.len() {
        let eol = eols[i];
        let input = format!(
            "text{}-----BEGIN X-----{}QUFB{}-----END X-----{}tail",
            eol, eol, eol, eol
        );
        let decoded = decode(input.as_bytes());
        assert!(
            decoded.2 == Decode_Error::None,
            "{:?}: {:?}",
            eol,
            decoded.2
        );
        assert!(decoded.1 == b"tail", "{:?}: rest {:?}", eol, decoded.1);
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, "X");
            assert!(block_bytes(&blk) == b"AAA");
        } else {
            assert!(false, "{:?}: no block", eol);
        }
        i += 1;
    }
}

#[test]
fn test_fix_skip_bad_begin() {
    let input = "-----BEGIN here is a key\n-----BEGIN A--B-----\n-----BEGIN X-----\nQUFB\n-----END X-----\n";
    let decoded = decode(input.as_bytes());
    assert!(
        decoded.2 == Decode_Error::None && decoded.1.is_empty(),
        "skip: {:?}",
        decoded.2
    );
    if let Some(blk) = decoded.0 {
        assert_eq!(blk.label, "X");
    } else {
        assert!(false, "skip: no block");
    }

    let cases: [(&str, Decode_Error); 3] = [
        (
            "-----BEGIN here is a key\ntext\n",
            Decode_Error::Bad_Boundary,
        ),
        (
            "-----BEGIN A--B-----\nQUFB\n-----END A--B-----\n",
            Decode_Error::Bad_Label,
        ),
        (
            "-----BEGIN A--B-----\n-----BEGIN oops\n",
            Decode_Error::Bad_Label,
        ),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let decoded = decode(cases[i].0.as_bytes());
        assert!(
            decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == cases[i].1,
            "{:?}: got {:?}, want {:?}",
            cases[i].0,
            decoded.2,
            cases[i].1
        );
        i += 1;
    }
}

#[test]
fn test_fix_block_delete_nil() {
    let mut decoded = decode(b"no PEM here\n");
    assert!(decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == Decode_Error::None);
    block_delete(decoded.0.as_mut());
    block_delete(None);
}

#[test]
fn test_fix_newline_default() {
    let a = match encode("A", b"AAA", true) {
        Ok(v) => v,
        Err(e) => {
            assert!(false, "encode A: {:?}", e);
            return;
        }
    };
    let b = match encode("B", b"BBB", true) {
        Ok(v) => v,
        Err(e) => {
            assert!(false, "encode B: {:?}", e);
            return;
        }
    };
    assert!(a.len() > 0 && a[a.len() - 1] == b'\n');

    let mut joined = a;
    joined.extend_from_slice(&b);

    let wanted = ["A", "B"];
    let mut rest: &[u8] = &joined;
    let mut i: usize = 0;
    while i < wanted.len() {
        let decoded = decode(rest);
        assert!(
            decoded.2 == Decode_Error::None && decoded.0.is_some(),
            "block {}: {:?}",
            wanted[i],
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, wanted[i]);
        }
        rest = decoded.1;
        i += 1;
    }
    assert!(rest.is_empty());
}

#[test]
fn test_fix_roundtrip_lengths() {
    let mut data = [0u8; 200];
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = (i * 37 + 11) as u8;
        i += 1;
    }

    let mut n: usize = 0;
    while n <= data.len() {
        let mut newline_i: usize = 0;
        while newline_i < 2 {
            let newline = newline_i == 1;
            let encoded = match encode(LABEL_PUBLIC_KEY, &data[..n], newline) {
                Ok(v) => v,
                Err(e) => {
                    assert!(false, "encode {}: {:?}", n, e);
                    newline_i += 1;
                    continue;
                }
            };

            let decoded = decode(&encoded);
            assert!(
                decoded.2 == Decode_Error::None && decoded.1.is_empty(),
                "decode {}: {:?}",
                n,
                decoded.2
            );
            if let Some(blk) = decoded.0 {
                assert!(block_bytes(&blk) == &data[..n], "data {}", n);
            } else {
                assert!(false, "decode {}: no block", n);
            }
            newline_i += 1;
        }
        n += 1;
    }
}

#[test]
fn test_review_label_constants() {
    let cases = [
        (LABEL_CERTIFICATE, "CERTIFICATE"),
        (LABEL_X509_CRL, "X509 CRL"),
        (LABEL_CERTIFICATE_REQUEST, "CERTIFICATE REQUEST"),
        (LABEL_PKCS7, "PKCS7"),
        (LABEL_CMS, "CMS"),
        (LABEL_PRIVATE_KEY, "PRIVATE KEY"),
        (LABEL_ENCRYPTED_PRIVATE_KEY, "ENCRYPTED PRIVATE KEY"),
        (LABEL_ATTRIBUTE_CERTIFICATE, "ATTRIBUTE CERTIFICATE"),
        (LABEL_PUBLIC_KEY, "PUBLIC KEY"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        assert_eq!(cases[i].0, cases[i].1);

        let encoded = match encode(cases[i].0, b"AAA", true) {
            Ok(v) => v,
            Err(e) => {
                assert!(false, "encode {:?}: {:?}", cases[i].0, e);
                i += 1;
                continue;
            }
        };
        let want = block_text(cases[i].1, "QUFB\n", true);
        assert!(encoded == want.as_bytes());

        let decoded = decode(&encoded);
        assert!(
            decoded.2 == Decode_Error::None && decoded.0.is_some() && decoded.1.is_empty(),
            "decode {:?}: {:?}",
            cases[i].0,
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, cases[i].1);
            assert!(block_bytes(&blk) == b"AAA");
        }
        i += 1;
    }
}

#[test]
fn test_review_label_bytes() {
    let mut b: usize = 0;
    while b < 256 {
        let byte = b as u8;
        let middle = [b'A', byte, b'A'];
        let alone = [byte];

        struct Label_Case {
            label: [u8; 3],
            len: usize,
            valid: bool,
        }
        let middle_valid = (byte >= 0x21 && byte <= 0x7e) || byte == b' ';
        let alone_valid = byte >= 0x21 && byte <= 0x7e && byte != b'-';
        let labels = [
            Label_Case {
                label: middle,
                len: 3,
                valid: middle_valid,
            },
            Label_Case {
                label: [alone[0], 0, 0],
                len: 1,
                valid: alone_valid,
            },
        ];
        let mut li: usize = 0;
        while li < labels.len() {
            let label = &labels[li].label[..labels[li].len];
            if !labels[li].valid {
                let res = encode_bytes(label, b"AAA", true);
                match res {
                    Err(Error::Bad_Label) => {}
                    other => assert!(false, "encode {:?}: {:?}, want Bad_Label", label, other),
                }

                let input = block_text_bytes(label, b"QUFB\n", true);
                let decoded = decode(&input);
                assert!(
                    decoded.0.is_none() && decoded.1.is_empty() && decoded.2 != Decode_Error::None,
                    "decode {:?}: {:?}",
                    label,
                    decoded.2
                );
                li += 1;
                continue;
            }
            let encoded = match encode_bytes(label, b"AAA", true) {
                Ok(v) => v,
                Err(e) => {
                    assert!(false, "encode {:?}: {:?}", label, e);
                    li += 1;
                    continue;
                }
            };
            let want = block_text_bytes(label, b"QUFB\n", true);
            assert!(encoded == want);

            let decoded = decode(&encoded);
            assert!(
                decoded.2 == Decode_Error::None && decoded.0.is_some() && decoded.1.is_empty(),
                "decode {:?}: {:?}",
                label,
                decoded.2
            );
            if let Some(blk) = decoded.0 {
                assert!(blk.label.as_bytes() == label);
            }
            li += 1;
        }
        b += 1;
    }
}

#[test]
fn test_review_decode_errors() {
    let full = repeat_str("A", 64);
    let long = repeat_str("A", 68);

    struct Case {
        input: String,
        err: Decode_Error,
    }
    let cases = [
        Case {
            input: "-----BEGIN X----\nQUFB\n-----END X-----\n".to_string(),
            err: Decode_Error::Bad_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----END X----\n".to_string(),
            err: Decode_Error::Bad_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----END X-----junk\n".to_string(),
            err: Decode_Error::Bad_Boundary,
        },
        Case {
            input: "-----BEGIN -X-----\nQUFB\n-----END -X-----\n".to_string(),
            err: Decode_Error::Bad_Label,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----END -X-----\n".to_string(),
            err: Decode_Error::Bad_Label,
        },
        Case {
            input: "-----BEGIN X-----\nQU!B\n-----END X-----\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            input: "-----BEGIN X-----\nQUF\n-----END X-----\n".to_string(),
            err: Decode_Error::Bad_Data,
        },
        Case {
            input: block_text("X", &format!("{}\n", long), true),
            err: Decode_Error::Bad_Data,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----END Y-----\n".to_string(),
            err: Decode_Error::Label_Mismatch,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----END x-----\n".to_string(),
            err: Decode_Error::Label_Mismatch,
        },
        Case {
            input: "-----BEGIN X-----".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\n".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\ntext\n".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: "-----BEGIN X-----\nQUFB\n-----BEGIN X-----\n".to_string(),
            err: Decode_Error::Missing_End_Boundary,
        },
        Case {
            input: format!("-----BEGIN X-----\n{}\n", full),
            err: Decode_Error::Missing_End_Boundary,
        },
    ];
    let eols = ["\n", "\r\n", "\r"];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let mut ei: usize = 0;
        while ei < eols.len() {
            let input = cases[ci].input.replace('\n', eols[ei]);
            let decoded = decode(input.as_bytes());
            assert!(
                decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == cases[ci].err,
                "{:?}: got {:?}, want {:?}",
                input,
                decoded.2,
                cases[ci].err
            );
            ei += 1;
        }
        ci += 1;
    }
}

#[test]
fn test_review_empty_block() {
    let mut newline_i: usize = 0;
    while newline_i < 2 {
        let newline = newline_i == 1;
        let want = block_text("X", "", newline);
        let encoded = match encode("X", &[], newline) {
            Ok(v) => v,
            Err(e) => {
                assert!(false, "encode, newline {}: {:?}", newline, e);
                newline_i += 1;
                continue;
            }
        };
        assert!(encoded == want.as_bytes());

        let decoded = decode(want.as_bytes());
        assert!(
            decoded.2 == Decode_Error::None && decoded.0.is_some() && decoded.1.is_empty(),
            "decode {:?}: {:?}",
            want,
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, "X");
            assert_eq!(block_bytes(&blk).len(), 0);
        }
        newline_i += 1;
    }
}

#[test]
fn test_review_several_blocks() {
    let input = "head\n-----BEGIN A-----\nQUFB\n-----END A-----\nmiddle\n-----BEGIN B-----\nQkJC\n-----END B-----\ntail\n";
    struct Want {
        label: &'static str,
        data: &'static str,
        rest: &'static str,
    }
    let wants = [
        Want {
            label: "A",
            data: "AAA",
            rest: "middle\n-----BEGIN B-----\nQkJC\n-----END B-----\ntail\n",
        },
        Want {
            label: "B",
            data: "BBB",
            rest: "tail\n",
        },
    ];

    let mut rest: &[u8] = input.as_bytes();
    let mut i: usize = 0;
    while i < wants.len() {
        let decoded = decode(rest);
        assert!(
            decoded.2 == Decode_Error::None && decoded.0.is_some(),
            "block {}: {:?}",
            wants[i].label,
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert_eq!(blk.label, wants[i].label);
            assert!(block_bytes(&blk) == wants[i].data.as_bytes());
        }
        assert!(decoded.1 == wants[i].rest.as_bytes());
        rest = decoded.1;
        i += 1;
    }

    let decoded = decode(rest);
    assert!(decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == Decode_Error::None);
}

#[test]
fn test_review_text_before_block() {
    let text = " -----BEGIN X-----\n----BEGIN X-----\n-----BEGINX-----\n-----END X-----\n-----begin X-----\n\n";

    let decoded = decode(text.as_bytes());
    assert!(decoded.0.is_none() && decoded.1.is_empty() && decoded.2 == Decode_Error::None);

    let input = format!("{}{}", text, block_text("X", "QUFB\n", true));
    let decoded = decode(input.as_bytes());
    assert!(
        decoded.2 == Decode_Error::None && decoded.0.is_some() && decoded.1.is_empty(),
        "decode: {:?}",
        decoded.2
    );
    if let Some(blk) = decoded.0 {
        assert_eq!(blk.label, "X");
        assert!(block_bytes(&blk) == b"AAA");
    }
}

#[test]
fn test_review_encode_line_breaks() {
    let data = [0u8; 145];
    let full = repeat_str("A", 64);
    let mut n: usize = 0;
    while n <= data.len() {
        let mut body = String::new();
        let mut full_count: usize = 0;
        while full_count < n / 48 {
            body.push_str(&full);
            body.push('\n');
            full_count += 1;
        }
        let tail = n % 48;
        if tail > 0 {
            let mut group_count: usize = 0;
            while group_count < tail / 3 {
                body.push_str("AAAA");
                group_count += 1;
            }
            match tail % 3 {
                1 => body.push_str("AA=="),
                2 => body.push_str("AAA="),
                _ => {}
            }
            body.push('\n');
        }
        let want = block_text("X", &body, true);

        let encoded = match encode("X", &data[..n], true) {
            Ok(v) => v,
            Err(e) => {
                assert!(false, "encode {} bytes: {:?}", n, e);
                n += 1;
                continue;
            }
        };
        assert!(
            encoded == want.as_bytes(),
            "encode {} bytes: {:?}, want {:?}",
            n,
            encoded,
            want
        );

        let decoded = decode(want.as_bytes());
        assert!(
            decoded.2 == Decode_Error::None && decoded.0.is_some() && decoded.1.is_empty(),
            "decode {} bytes: {:?}",
            n,
            decoded.2
        );
        if let Some(blk) = decoded.0 {
            assert!(
                block_bytes(&blk) == &data[..n],
                "decode {} bytes: {:?}",
                n,
                block_bytes(&blk)
            );
        }
        n += 1;
    }
}
