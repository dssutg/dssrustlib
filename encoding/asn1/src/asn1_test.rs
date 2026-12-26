//! Includes `test_core_asn1`, `test_core_asn1_fixes`, `test_core_asn1_review`, `test_writer`, `fuzz_asn1`, and `fuzz_writer`.
//! Fake-huge-slice size assertions use the crate's internal length measurement helper so the same arithmetic boundaries are exercised without constructing forged slices.

use crate::asn1::{
    bit_string_octets, bit_string_wrap, boolean, context_explicit, context_primitive,
    context_specific, cursor_init, done, encoded_len, expect, generalized_time, integer_raw,
    integer_unsigned, is_empty, marshal, measure_content_only, null, object_identifier,
    octet_string, octet_string_wrap, oid_components, oid_to_string, peek_tag, primitive, raw,
    read_any, read_bit_string, read_bit_string_octets, read_boolean, read_explicit,
    read_generalized_time, read_i64, read_null, read_octet_string, read_oid, read_sequence,
    read_set, read_time, read_unsigned_integer_bytes, read_utc_time, sequence, set, set_of, time,
    universal, utc_time, Class, Cursor, Error, Tag, Tag_Number, Value, INT_MAX,
};
use crate::time as time_support;
use crate::{encode, Time};

struct Test_Rng {
    state: u64,
}

impl Test_Rng {
    fn new() -> Test_Rng {
        return Test_Rng {
            state: 0x9E3779B97F4A7C15,
        };
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        return x;
    }

    fn next_u32(&mut self) -> u32 {
        return (self.next_u64() >> 32) as u32;
    }

    fn int_max(&mut self, n: usize) -> usize {
        if n <= 1 {
            return 0;
        }
        return (self.next_u64() % n as u64) as usize;
    }

    fn int63_max(&mut self, n: i64) -> i64 {
        if n <= 0 {
            return 0;
        }
        return (self.next_u64() % n as u64) as i64;
    }
}

fn instant(y: i64, m: i64, d: i64, h: i64, mi: i64, s: i64, nsec: i64) -> Time {
    let res = time_support::components_to_time(y, m, d, h, mi, s, nsec);
    assert!(res.1, "invalid instant");
    return res.0;
}

fn tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(content.len() + 2);
    out.push(tag);
    out.push(content.len() as u8);
    out.extend_from_slice(content);
    return out;
}

fn expect_rejected(v: &Value, want: Error) {
    let mut buf = [0u8; 64];
    let enc = encode(v, &mut buf);
    assert_eq!(enc.1, want, "encode error");
    assert_eq!(enc.0, 0, "encode wrote bytes on error");
    let m = marshal(v);
    assert_eq!(m.1, want, "marshal error");
    assert!(m.0.is_empty(), "marshal returned bytes with an error");
    assert_eq!(encoded_len(v), INT_MAX, "encoded_len on rejected value");
}

fn expect_der(v: &Value, want: &[u8]) {
    let got = marshal(v);
    assert_eq!(got.1, Error::None, "marshal error");
    assert_eq!(
        got.0.len(),
        encoded_len(v),
        "encoded_len must match written"
    );
    assert!(got.0 == want, "got {:02x?}, want {:02x?}", got.0, want);
}

fn expect_time(v: &Value, tag: u8, ascii: &str) {
    let got = marshal(v);
    assert_eq!(got.1, Error::None, "marshal error");
    let mut want: Vec<u8> = Vec::with_capacity(2 + ascii.len());
    want.push(tag);
    want.push(ascii.len() as u8);
    want.extend_from_slice(ascii.as_bytes());
    assert!(got.0 == want, "got {:02x?}, want {:02x?}", got.0, want);
}

fn make_spki() -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.push(0x30);
    out.push(0x59);
    out.push(0x30);
    out.push(0x13);
    out.extend_from_slice(&[0x06, 0x07, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01]);
    out.extend_from_slice(&[0x06, 0x08, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07]);
    out.extend_from_slice(&[0x03, 0x42, 0x00]);
    out.push(0x04);
    let mut i: usize = 0;
    while i < 64 {
        out.push(i as u8);
        i += 1;
    }
    return out;
}

fn parse_spki<'a>(data: &'a [u8]) -> (&'a [u8], Error) {
    let mut r = Cursor { data, pos: 0 };

    let sp_res = read_sequence(&mut r);
    if sp_res.1 != Error::None {
        return (&data[..0], sp_res.1);
    }
    let mut spki = sp_res.0;
    let derr = done(&r);
    if derr != Error::None {
        return (&data[..0], derr);
    }

    let alg_res = read_sequence(&mut spki);
    if alg_res.1 != Error::None {
        return (&data[..0], alg_res.1);
    }
    let mut alg = alg_res.0;
    let oid1 = read_oid(&mut alg);
    if oid1.1 != Error::None {
        return (&data[..0], oid1.1);
    }
    let oid2 = read_oid(&mut alg);
    if oid2.1 != Error::None {
        return (&data[..0], oid2.1);
    }
    let aderr = done(&alg);
    if aderr != Error::None {
        return (&data[..0], aderr);
    }

    let key_res = read_bit_string_octets(&mut spki);
    if key_res.1 != Error::None {
        return (&data[..0], key_res.1);
    }
    let sderr = done(&spki);
    if sderr != Error::None {
        return (&data[..0], sderr);
    }
    return (key_res.0, Error::None);
}

#[test]
fn test_tag_forms() {
    {
        let bytes = [0x02u8, 0x01, 0x05];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_any(&mut r);
        assert_eq!(res.2, Error::None);
        assert_eq!(res.0, universal(Tag_Number::Integer, false));
        assert_eq!(res.1.len(), 1);
        assert_eq!(done(&r), Error::None);
    }
    {
        let bytes = [0xA0u8, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_any(&mut r);
        assert_eq!(res.2, Error::None);
        assert_eq!(res.0, context_specific(0, true));
    }
    {
        let bytes = [0x9Fu8, 0x1F, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Tag);
    }
    {
        let bytes = [0x9Fu8, 0x1E, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Tag);
    }
    {
        let bytes = [0x9Fu8, 0x80, 0x1F, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Tag);
    }
}

#[test]
fn test_length_forms() {
    {
        let mut buf = [0u8; 131];
        buf[0] = 0x04;
        buf[1] = 0x81;
        buf[2] = 0x80;
        let mut r = Cursor { data: &buf, pos: 0 };
        let res = read_any(&mut r);
        assert_eq!(res.2, Error::None);
        assert_eq!(res.1.len(), 128);
    }
    {
        let bytes = [0x04u8, 0x81, 0x05, 1, 2, 3, 4, 5];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Length);
    }
    {
        let mut buf = [0u8; 131];
        buf[0] = 0x04;
        buf[1] = 0x82;
        buf[2] = 0x00;
        buf[3] = 0x80;
        let mut r = Cursor { data: &buf, pos: 0 };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Length);
    }
    {
        let bytes = [0x30u8, 0x80, 0x00, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Invalid_Length);
    }
    {
        let bytes = [0x04u8, 0x05, 1, 2];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_any(&mut r).2, Error::Truncated);
    }
}

#[test]
fn test_boolean() {
    {
        let bytes = [0x01u8, 0x01, 0xFF];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_boolean(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0, true);
    }
    {
        let bytes = [0x01u8, 0x01, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_boolean(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0, false);
    }
    {
        let bytes = [0x01u8, 0x01, 0x01];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_boolean(&mut r).1, Error::Invalid_Boolean);
    }
    {
        let bytes = [0x01u8, 0x02, 0xFF, 0xFF];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_boolean(&mut r).1, Error::Invalid_Boolean);
    }
}

#[test]
fn test_integer() {
    struct Case {
        der: &'static [u8],
        value: i64,
        err: Error,
    }
    let cases = [
        Case {
            der: &[0x02, 0x01, 0x00],
            value: 0,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x01, 0x7F],
            value: 127,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x02, 0x00, 0x80],
            value: 128,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x01, 0x80],
            value: -128,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x02, 0xFF, 0x7F],
            value: -129,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x08, 0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            value: i64::MAX,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x08, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            value: i64::MIN,
            err: Error::None,
        },
        Case {
            der: &[0x02, 0x02, 0x00, 0x05],
            value: 0,
            err: Error::Invalid_Integer,
        },
        Case {
            der: &[0x02, 0x02, 0xFF, 0x85],
            value: 0,
            err: Error::Invalid_Integer,
        },
        Case {
            der: &[0x02, 0x00],
            value: 0,
            err: Error::Invalid_Integer,
        },
        Case {
            der: &[0x02, 0x09, 0x01, 0, 0, 0, 0, 0, 0, 0, 0],
            value: 0,
            err: Error::Integer_Overflow,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let mut r = Cursor {
            data: cases[i].der,
            pos: 0,
        };
        let res = read_i64(&mut r);
        assert_eq!(res.1, cases[i].err);
        if cases[i].err == Error::None {
            assert_eq!(res.0, cases[i].value);
        }
        i += 1;
    }
}

#[test]
fn test_unsigned_integer() {
    {
        let bytes = [0x02u8, 0x02, 0x00, 0xFF];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_unsigned_integer_bytes(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0.len(), 1);
        assert_eq!(res.0[0], 0xFF);
    }
    {
        let bytes = [0x02u8, 0x01, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_unsigned_integer_bytes(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0.len(), 1);
        assert_eq!(res.0[0], 0x00);
    }
    {
        let bytes = [0x02u8, 0x01, 0x80];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(
            read_unsigned_integer_bytes(&mut r).1,
            Error::Negative_Integer
        );
    }
}

#[test]
fn test_bit_string() {
    {
        let bytes = [0x03u8, 0x03, 0x00, 0xA0, 0x0F];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_bit_string_octets(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0.len(), 2);
    }
    {
        let bytes = [0x03u8, 0x02, 0x04, 0xA0];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_bit_string(&mut r);
        assert_eq!(res.2, Error::None);
        assert_eq!(res.1, 4);
        assert_eq!(res.0.len(), 1);
    }
    {
        let bytes = [0x03u8, 0x02, 0x04, 0xA1];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_bit_string(&mut r).2, Error::Invalid_Bit_String);
    }
    {
        let bytes = [0x03u8, 0x02, 0x08, 0xA0];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_bit_string(&mut r).2, Error::Invalid_Bit_String);
    }
    {
        let bytes = [0x03u8, 0x01, 0x03];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_bit_string(&mut r).2, Error::Invalid_Bit_String);
    }
    {
        let bytes = [0x03u8, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_bit_string(&mut r).2, Error::Invalid_Bit_String);
    }
    {
        let bytes = [0x03u8, 0x02, 0x04, 0xA0];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_bit_string_octets(&mut r).1, Error::Invalid_Bit_String);
    }
}

#[test]
fn test_null() {
    {
        let bytes = [0x05u8, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_null(&mut r), Error::None);
    }
    {
        let bytes = [0x05u8, 0x01, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_null(&mut r), Error::Invalid_Null);
    }
}

#[test]
fn test_oid() {
    let rsa_encryption: &[u8] = &[
        0x06, 0x09, 0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01,
    ];
    {
        let mut r = Cursor {
            data: rsa_encryption,
            pos: 0,
        };
        let res = read_oid(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(res.0.len(), 9);

        let str_res = oid_to_string(res.0);
        assert_eq!(str_res.1, Error::None);
        assert_eq!(str_res.0, "1.2.840.113549.1.1.1");

        let arcs_res = oid_components(res.0);
        assert_eq!(arcs_res.1, Error::None);
        assert_eq!(arcs_res.0.len(), 7);
        assert_eq!(arcs_res.0[3], 113549);
    }
    {
        let bytes = [0x06u8, 0x07, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_oid(&mut r);
        assert_eq!(res.1, Error::None);
        let str_res = oid_to_string(res.0);
        assert_eq!(str_res.1, Error::None);
        assert_eq!(str_res.0, "1.2.840.10045.2.1");
    }
    {
        let bytes = [0x06u8, 0x03, 0x55, 0x04, 0x03];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        let res = read_oid(&mut r);
        assert_eq!(res.1, Error::None);
        let str_res = oid_to_string(res.0);
        assert_eq!(str_res.1, Error::None);
        assert_eq!(str_res.0, "2.5.4.3");
    }
    {
        let bytes = [0x06u8, 0x00];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_oid(&mut r).1, Error::Invalid_Object_Identifier);
    }
    {
        let bytes = [0x06u8, 0x03, 0x2A, 0x80, 0x01];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_oid(&mut r).1, Error::Invalid_Object_Identifier);
    }
    {
        let bytes = [0x06u8, 0x02, 0x2A, 0x86];
        let mut r = Cursor {
            data: &bytes,
            pos: 0,
        };
        assert_eq!(read_oid(&mut r).1, Error::Invalid_Object_Identifier);
    }
}

#[test]
fn test_time() {
    {
        let der = [
            0x17u8, 0x0D, b'9', b'9', b'0', b'1', b'0', b'1', b'0', b'0', b'0', b'0', b'0', b'0',
            b'Z',
        ];
        let mut r = Cursor { data: &der, pos: 0 };
        let res = read_utc_time(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(res.0), 915148800);
    }
    {
        let der = [
            0x17u8, 0x0D, b'4', b'9', b'0', b'1', b'0', b'1', b'0', b'0', b'0', b'0', b'0', b'0',
            b'Z',
        ];
        let mut r = Cursor { data: &der, pos: 0 };
        let res = read_utc_time(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(res.0), 2493072000);
    }
    {
        let der = [
            0x18u8, 0x0F, b'2', b'0', b'2', b'6', b'0', b'6', b'1', b'2', b'1', b'5', b'3', b'0',
            b'0', b'0', b'Z',
        ];
        let mut r = Cursor { data: &der, pos: 0 };
        let res = read_generalized_time(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(res.0), 1781278200);
    }
    {
        let der = [
            0x18u8, 0x0F, b'2', b'0', b'5', b'0', b'0', b'1', b'0', b'1', b'0', b'0', b'0', b'0',
            b'0', b'0', b'Z',
        ];
        let mut r = Cursor { data: &der, pos: 0 };
        let res = read_time(&mut r);
        assert_eq!(res.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(res.0), 2524608000);
    }
    {
        let der = [
            0x18u8, 0x0F, b'9', b'9', b'9', b'9', b'1', b'2', b'3', b'1', b'2', b'3', b'5', b'9',
            b'5', b'9', b'Z',
        ];
        let mut r = Cursor { data: &der, pos: 0 };
        let res = read_generalized_time(&mut r);
        assert_eq!(res.1, Error::None);
        assert!(time_support::to_unix_seconds(res.0) >= 9_223_372_036);
        assert!(time_support::to_unix_seconds(res.0) < 253402300799);
    }
    let bad: [&[u8]; 6] = [
        &[
            0x17, 0x11, b'9', b'9', b'0', b'1', b'0', b'1', b'0', b'0', b'0', b'0', b'0', b'0',
            b'+', b'0', b'1', b'0', b'0',
        ],
        &[
            0x17, 0x0B, b'9', b'9', b'0', b'1', b'0', b'1', b'0', b'0', b'0', b'0', b'Z',
        ],
        &[
            0x18, 0x12, b'2', b'0', b'2', b'6', b'0', b'6', b'1', b'2', b'1', b'5', b'3', b'0',
            b'0', b'0', b'.', b'5', b'0', b'Z',
        ],
        &[
            0x17, 0x0D, b'9', b'9', b'1', b'3', b'0', b'1', b'0', b'0', b'0', b'0', b'0', b'0',
            b'Z',
        ],
        &[
            0x17, 0x0D, b'9', b'9', b'0', b'1', b'0', b'0', b'0', b'0', b'0', b'0', b'0', b'0',
            b'Z',
        ],
        &[
            0x17, 0x0D, b'9', b'9', b'0', b'1', b'0', b'1', b'2', b'4', b'0', b'0', b'0', b'0',
            b'Z',
        ],
    ];
    let mut i: usize = 0;
    while i < bad.len() {
        let mut r = Cursor {
            data: bad[i],
            pos: 0,
        };
        assert!(
            read_time(&mut r).1 != Error::None,
            "malformed time rejected"
        );
        i += 1;
    }
}

#[test]
fn test_spki_walk() {
    let spki = make_spki();
    let res = parse_spki(&spki);
    assert_eq!(res.1, Error::None);
    assert_eq!(res.0.len(), 65);
    assert_eq!(res.0[0], 0x04);
}

#[test]
fn test_truncation_sweep() {
    let spki = make_spki();
    let mut n: usize = 0;
    while n < spki.len() {
        let res = parse_spki(&spki[..n]);
        assert!(res.1 != Error::None, "truncated input must be rejected");
        n += 1;
    }
}

#[test]
fn test_explicit_optional() {
    let der = [0xA0u8, 0x03, 0x02, 0x01, 0x02, 0x02, 0x01, 0x07];
    let mut r = Cursor { data: &der, pos: 0 };

    let exp_res = read_explicit(&mut r, 0);
    assert_eq!(exp_res.2, Error::None);
    assert_eq!(exp_res.1, true);
    let mut inner = exp_res.0;
    let ver_res = read_i64(&mut inner);
    assert_eq!(ver_res.1, Error::None);
    assert_eq!(ver_res.0, 2);
    assert_eq!(done(&inner), Error::None);

    let exp2 = read_explicit(&mut r, 1);
    assert_eq!(exp2.2, Error::None);
    assert_eq!(exp2.1, false);

    let serial = read_i64(&mut r);
    assert_eq!(serial.1, Error::None);
    assert_eq!(serial.0, 7);
    assert_eq!(done(&r), Error::None);
}

#[test]
fn test_fix_impossible_dates() {
    let years = [1999i64, 2000, 2024, 2100];
    let mut yi: usize = 0;
    while yi < years.len() {
        let year = years[yi];
        let mut month: i64 = 1;
        while month <= 12 {
            let mut day: i64 = 1;
            while day <= 32 {
                let valid = time_support::validate_date(year, month, day);
                let mut want: i64 = 0;
                if valid {
                    want = time_support::to_unix_seconds(instant(year, month, day, 12, 0, 0, 0));
                }
                let gen_text = format!("{:04}{:02}{:02}120000Z", year, month, day);
                let mut c = Cursor { data: &[], pos: 0 };
                let gen_buf = tlv(0x18, gen_text.as_bytes());
                cursor_init(&mut c, &gen_buf);
                let got = read_generalized_time(&mut c);
                assert_eq!(
                    got.1 == Error::None,
                    valid,
                    "{:04}-{:02}-{:02} GeneralizedTime: {:?}",
                    year,
                    month,
                    day,
                    got.1
                );
                if valid {
                    assert_eq!(time_support::to_unix_seconds(got.0), want);
                }
                if year <= 2049 {
                    let utc_text = format!("{:02}{:02}{:02}120000Z", year % 100, month, day);
                    let utc_buf = tlv(0x17, utc_text.as_bytes());
                    let mut c2 = Cursor {
                        data: &utc_buf,
                        pos: 0,
                    };
                    let got2 = read_utc_time(&mut c2);
                    assert_eq!(
                        got2.1 == Error::None,
                        valid,
                        "{:04}-{:02}-{:02} UTCTime: {:?}",
                        year,
                        month,
                        day,
                        got2.1
                    );
                    if valid {
                        assert_eq!(time_support::to_unix_seconds(got2.0), want);
                    }
                }
                day += 1;
            }
            month += 1;
        }
        yi += 1;
    }
    let bad_times = [
        "990101240000Z",
        "990101236000Z",
        "990101235960Z",
        "991301000000Z",
        "990001000000Z",
        "990100000000Z",
    ];
    let mut i: usize = 0;
    while i < bad_times.len() {
        let buf = tlv(0x17, bad_times[i].as_bytes());
        let mut c = Cursor { data: &buf, pos: 0 };
        let res = read_utc_time(&mut c);
        assert_eq!(res.1, Error::Invalid_Time, "{}: {:?}", bad_times[i], res.1);
        i += 1;
    }
}

#[test]
fn test_fix_oid_helpers() {
    let invalid: [&[u8]; 6] = [
        &[],
        &[0x81],
        &[0x2A, 0x86],
        &[0x80, 0x01],
        &[0x2A, 0x80, 0x01],
        &[0x2A, 0xFF],
    ];
    let mut i: usize = 0;
    while i < invalid.len() {
        let arcs = oid_components(invalid[i]);
        assert!(
            arcs.1 == Error::Invalid_Object_Identifier && arcs.0.is_empty(),
            "oid_components({:02x?}): {:?} {:?}",
            invalid[i],
            arcs.0,
            arcs.1
        );
        let str_res = oid_to_string(invalid[i]);
        assert!(
            str_res.1 == Error::Invalid_Object_Identifier && str_res.0.is_empty(),
            "oid_to_string({:02x?}): {:?} {:?}",
            invalid[i],
            str_res.0,
            str_res.1
        );
        i += 1;
    }

    struct Valid {
        raw: &'static [u8],
        arcs: &'static [u64],
        str_value: &'static str,
    }
    let valid = [
        Valid {
            raw: &[0x00],
            arcs: &[0, 0],
            str_value: "0.0",
        },
        Valid {
            raw: &[0x27],
            arcs: &[0, 39],
            str_value: "0.39",
        },
        Valid {
            raw: &[0x28],
            arcs: &[1, 0],
            str_value: "1.0",
        },
        Valid {
            raw: &[0x4F],
            arcs: &[1, 39],
            str_value: "1.39",
        },
        Valid {
            raw: &[0x50],
            arcs: &[2, 0],
            str_value: "2.0",
        },
        Valid {
            raw: &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01],
            arcs: &[1, 2, 840, 113549, 1, 1, 1],
            str_value: "1.2.840.113549.1.1.1",
        },
        Valid {
            raw: &[0x88, 0x37, 0x03],
            arcs: &[2, 999, 3],
            str_value: "2.999.3",
        },
        Valid {
            raw: &[0x81, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
            arcs: &[2, u64::MAX - 80],
            str_value: "2.18446744073709551535",
        },
        Valid {
            raw: &[
                0x2A, 0x81, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F,
            ],
            arcs: &[1, 2, u64::MAX],
            str_value: "1.2.18446744073709551615",
        },
    ];
    i = 0;
    while i < valid.len() {
        let arcs = oid_components(valid[i].raw);
        assert_eq!(arcs.1, Error::None);
        assert!(
            arcs.0 == valid[i].arcs,
            "oid_components({:02x?}) = {:?}, want {:?}",
            valid[i].raw,
            arcs.0,
            valid[i].arcs
        );
        let str_res = oid_to_string(valid[i].raw);
        assert_eq!(str_res.1, Error::None);
        assert_eq!(str_res.0, valid[i].str_value);
        i += 1;
    }

    let overflow: &[u8] = &[
        0x2A, 0x82, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00,
    ];
    let arcs = oid_components(overflow);
    assert_eq!(arcs.1, Error::Arc_Overflow);
    assert!(arcs.0.is_empty());
    let str_res = oid_to_string(overflow);
    assert_eq!(str_res.1, Error::Arc_Overflow);
    assert!(str_res.0.is_empty());
}

#[test]
fn test_fix_time_forms() {
    struct Case {
        y: i64,
        m: i64,
        d: i64,
        h: i64,
        mi: i64,
        s: i64,
        nsec: i64,
        tag: u8,
        text: &'static str,
    }
    let cases = [
        Case {
            y: 1900,
            m: 1,
            d: 1,
            h: 0,
            mi: 0,
            s: 0,
            nsec: 0,
            tag: 0x18,
            text: "19000101000000Z",
        },
        Case {
            y: 1949,
            m: 12,
            d: 31,
            h: 23,
            mi: 59,
            s: 59,
            nsec: 0,
            tag: 0x18,
            text: "19491231235959Z",
        },
        Case {
            y: 1949,
            m: 12,
            d: 31,
            h: 23,
            mi: 59,
            s: 59,
            nsec: 999_999_999,
            tag: 0x18,
            text: "19491231235959Z",
        },
        Case {
            y: 1950,
            m: 1,
            d: 1,
            h: 0,
            mi: 0,
            s: 0,
            nsec: 0,
            tag: 0x17,
            text: "500101000000Z",
        },
        Case {
            y: 2049,
            m: 12,
            d: 31,
            h: 23,
            mi: 59,
            s: 59,
            nsec: 999_999_999,
            tag: 0x17,
            text: "491231235959Z",
        },
        Case {
            y: 2050,
            m: 1,
            d: 1,
            h: 0,
            mi: 0,
            s: 0,
            nsec: 0,
            tag: 0x18,
            text: "20500101000000Z",
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let at = instant(c.y, c.m, c.d, c.h, c.mi, c.s, c.nsec);
        let der = marshal(&time(at));
        assert_eq!(der.1, Error::None);
        assert!(
            der.0.len() == 2 + c.text.len()
                && der.0[0] == c.tag
                && der.0[2..] == *c.text.as_bytes(),
            "time wrote {:02x?}, want {:02x} {}",
            der.0,
            c.tag,
            c.text
        );
        let mut cur = Cursor {
            data: &der.0,
            pos: 0,
        };
        let got = read_time(&mut cur);
        assert_eq!(got.1, Error::None);
        assert_eq!(
            time_support::to_unix_seconds(got.0),
            time_support::to_unix_seconds(instant(c.y, c.m, c.d, c.h, c.mi, c.s, 0))
        );
        i += 1;
    }

    let rejected = [
        instant(1949, 12, 31, 23, 59, 59, 500_000_000),
        instant(1940, 6, 1, 0, 0, 0, 0),
        instant(2050, 1, 1, 0, 0, 0, 0),
        instant(2060, 6, 1, 0, 0, 0, 0),
    ];
    i = 0;
    while i < rejected.len() {
        expect_rejected(&utc_time(rejected[i]), Error::Invalid_Time);
        let inner = [null(), utc_time(rejected[i])];
        expect_rejected(&sequence(&inner), Error::Invalid_Time);
        i += 1;
    }
}

#[test]
fn test_fix_high_tags() {
    expect_rejected(&context_primitive(31, &[0xAB]), Error::Invalid_Tag);
    expect_rejected(&context_explicit(255, &[]), Error::Invalid_Tag);
    expect_rejected(
        &primitive(
            Tag {
                class: Class::Private,
                constructed: false,
                number: u32::MAX,
            },
            &[],
        ),
        Error::Invalid_Tag,
    );
    let inner = [context_primitive(31, &[])];
    expect_rejected(&sequence(&inner), Error::Invalid_Tag);
    expect_rejected(&bit_string_wrap(&inner), Error::Invalid_Tag);

    let der = marshal(&context_primitive(30, &[0xAB]));
    assert_eq!(der.1, Error::None);
    assert!(der.0 == [0x9Eu8, 0x01, 0xAB]);

    let inputs: [&[u8]; 5] = [
        &[0x9F, 0x1F, 0x00],
        &[0x1F, 0x1F, 0x00],
        &[0xBF, 0x81, 0x00, 0x00],
        &[0xDF, 0x80, 0x1F, 0x00],
        &[0x9F],
    ];
    let mut i: usize = 0;
    while i < inputs.len() {
        let mut c = Cursor {
            data: inputs[i],
            pos: 0,
        };
        assert_eq!(peek_tag(&c).1, Error::Invalid_Tag);
        assert_eq!(read_any(&mut c).2, Error::Invalid_Tag);
        c.pos = 0;
        let exp_res = read_explicit(&mut c, 31);
        assert!(
            exp_res.2 == Error::Invalid_Tag && !exp_res.1,
            "read_explicit({:02x?}): {:?} {:?}",
            inputs[i],
            exp_res.1,
            exp_res.2
        );
        i += 1;
    }
    let bytes = [0x9Eu8, 0x01, 0xAB];
    let mut c = Cursor {
        data: &bytes,
        pos: 0,
    };
    let res = read_any(&mut c);
    assert_eq!(res.2, Error::None);
    assert_eq!(
        res.0,
        Tag {
            class: Class::Context_Specific,
            constructed: false,
            number: 30,
        }
    );
    assert_eq!(res.1.len(), 1);
}

#[test]
fn test_fix_sizes() {
    let r1 = measure_content_only((INT_MAX - 3) as u64);
    assert_eq!(r1.1, Error::Invalid_Length);
    let r2 = measure_content_only(INT_MAX as u64 + 1);
    assert_eq!(r2.1, Error::Invalid_Length);

    let gib_content: u64 = 1 << 30;
    let gib_len = measure_content_only(gib_content);
    assert_eq!(gib_len.1, Error::None);
    assert_eq!(gib_len.0, (1usize << 30) + 6);

    let two_content: u64 = 2 * ((1usize << 30) + 6) as u64;
    if std::mem::size_of::<usize>() == 4 {
        let two = measure_content_only(two_content);
        assert_eq!(two.1, Error::Invalid_Length);
        let r3 = measure_content_only((INT_MAX - 5) as u64);
        assert_eq!(r3.1, Error::Invalid_Length);
        let r4 = measure_content_only((INT_MAX - 6) as u64);
        assert_eq!(r4.1, Error::None);
        assert_eq!(r4.0, INT_MAX);
    } else {
        let seq_len = two_content + 6;
        assert_eq!(seq_len, (2 * ((1usize << 30) + 6) + 6) as u64);
        let max_u32_content = measure_content_only(u32::MAX as u64);
        assert_eq!(max_u32_content.1, Error::None);
        assert_eq!(max_u32_content.0, u32::MAX as usize + 6);
        let over = measure_content_only(u32::MAX as u64 + 1);
        assert_eq!(over.1, Error::Invalid_Length);
        let bit_over = measure_content_only(u32::MAX as u64 + 1);
        assert_eq!(bit_over.1, Error::Invalid_Length);
        let four_content: u64 = 4 * ((1usize << 30) + 6) as u64;
        assert_eq!(measure_content_only(four_content).1, Error::Invalid_Length);
        let nested_content: u64 = 2 * seq_len as u64;
        assert_eq!(
            measure_content_only(nested_content).1,
            Error::Invalid_Length
        );
    }

    let mut small = [0u8; 3];
    let big = octet_string(&vec![0u8; 4]);
    let enc = encode(&big, &mut small);
    assert_eq!(enc.1, Error::Buffer_Too_Small);
    assert_eq!(enc.0, 0);
}

#[test]
fn test_review_round_trip() {
    let oid: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
    let inner_der: &[u8] = &[0x02, 0x01, 0x07];
    let at_utc = instant(2026, 11, 30, 23, 59, 58, 0);
    let at_gen = instant(2150, 2, 28, 1, 2, 3, 0);
    let wrapped = [integer_unsigned(&[0x05])];
    let explicit = [boolean(true)];
    let set_items = [null()];
    let children = [
        boolean(false),
        integer_unsigned(&[0x00, 0x00, 0x80, 0x01]),
        integer_raw(&[0xFF, 0x7F]),
        octet_string(&[0xDE, 0xAD]),
        octet_string_wrap(&wrapped),
        null(),
        object_identifier(oid),
        bit_string_octets(&[0x01, 0x02]),
        bit_string_wrap(&wrapped),
        utc_time(at_utc),
        generalized_time(at_gen),
        time(at_utc),
        time(at_gen),
        context_primitive(2, &[0x61, 0x62]),
        context_explicit(0, &explicit),
        set(&set_items),
        raw(inner_der),
        primitive(universal(Tag_Number::UTF8_String, false), &[0x68, 0x69]),
    ];
    let top_val = sequence(&children);
    let der_res = marshal(&top_val);
    assert_eq!(der_res.1, Error::None);
    let der = der_res.0;
    assert_eq!(der.len(), encoded_len(&top_val));

    let mut top = Cursor { data: &der, pos: 0 };
    let seq_res = read_sequence(&mut top);
    assert_eq!(seq_res.1, Error::None);
    let mut c = seq_res.0;
    assert_eq!(done(&top), Error::None);

    let b = read_boolean(&mut c);
    assert!(b.1 == Error::None && !b.0);
    let mag = read_unsigned_integer_bytes(&mut c);
    assert!(mag.1 == Error::None && mag.0 == [0x80, 0x01]);
    let i = read_i64(&mut c);
    assert!(i.1 == Error::None && i.0 == -129);
    let os = read_octet_string(&mut c);
    assert!(os.1 == Error::None && os.0 == [0xDE, 0xAD]);
    let ow = read_octet_string(&mut c);
    assert!(ow.1 == Error::None && ow.0 == [0x02, 0x01, 0x05]);
    assert_eq!(read_null(&mut c), Error::None);
    let o = read_oid(&mut c);
    assert!(o.1 == Error::None && o.0 == oid);
    let bits = read_bit_string_octets(&mut c);
    assert!(bits.1 == Error::None && bits.0 == [0x01, 0x02]);
    let bw = read_bit_string_octets(&mut c);
    assert!(bw.1 == Error::None && bw.0 == [0x02, 0x01, 0x05]);
    let wants = [
        time_support::to_unix_seconds(at_utc),
        time_support::to_unix_seconds(at_gen),
        time_support::to_unix_seconds(at_utc),
        time_support::to_unix_seconds(at_gen),
    ];
    let mut wi: usize = 0;
    while wi < wants.len() {
        let got = read_time(&mut c);
        assert!(got.1 == Error::None && time_support::to_unix_seconds(got.0) == wants[wi]);
        wi += 1;
    }
    let cp = expect(&mut c, context_specific(2, false));
    assert!(cp.1 == Error::None && cp.0 == b"ab");
    let ce = read_explicit(&mut c, 0);
    assert!(ce.2 == Error::None && ce.1);
    let mut ce_cur = ce.0;
    let eb = read_boolean(&mut ce_cur);
    assert!(eb.1 == Error::None && eb.0 && done(&ce_cur) == Error::None);
    let st = read_set(&mut c);
    assert!(st.1 == Error::None);
    let mut st_cur = st.0;
    assert!(read_null(&mut st_cur) == Error::None && done(&st_cur) == Error::None);
    let r = read_i64(&mut c);
    assert!(r.1 == Error::None && r.0 == 7);
    let u = expect(&mut c, universal(Tag_Number::UTF8_String, false));
    assert!(u.1 == Error::None && u.0 == b"hi");
    assert_eq!(done(&c), Error::None);
}

#[test]
fn test_review_short_buffers() {
    let big = vec![0u8; 200];
    let kids = [
        integer_unsigned(&[0xFF]),
        octet_string(&big),
        time(instant(2077, 1, 2, 3, 4, 5, 0)),
    ];
    let v = sequence(&kids);
    let want_res = marshal(&v);
    assert_eq!(want_res.1, Error::None);
    let want = want_res.0;
    let mut buf = vec![0u8; want.len() + 4];
    let mut size: usize = 0;
    while size <= buf.len() {
        let mut bi: usize = 0;
        while bi < buf.len() {
            buf[bi] = 0xAA;
            bi += 1;
        }
        let enc = encode(&v, &mut buf[..size]);
        if size < want.len() {
            assert!(enc.1 == Error::Buffer_Too_Small && enc.0 == 0);
            let mut bi2: usize = 0;
            while bi2 < buf.len() {
                assert!(buf[bi2] == 0xAA);
                bi2 += 1;
            }
        } else {
            assert!(enc.1 == Error::None && enc.0 == want.len() && buf[..enc.0] == want);
            let mut bi2 = enc.0;
            while bi2 < buf.len() {
                assert!(buf[bi2] == 0xAA);
                bi2 += 1;
            }
        }
        size += 1;
    }
}

fn padded_less(a: &[u8], b: &[u8]) -> bool {
    let mut n = a.len();
    if b.len() > n {
        n = b.len();
    }
    let mut i: usize = 0;
    while i < n {
        let x: u8 = if i < a.len() { a[i] } else { 0 };
        let y: u8 = if i < b.len() { b[i] } else { 0 };
        if x != y {
            return x < y;
        }
        i += 1;
    }
    return false;
}

#[test]
fn test_review_set_of_order() {
    let mut rng = Test_Rng::new();
    let mut iter: usize = 0;
    while iter < 500 {
        let n = 2 + rng.int_max(6);
        let mut contents: Vec<Vec<u8>> = Vec::with_capacity(n);
        let mut kids: Vec<Value> = Vec::with_capacity(n);
        let mut i: usize = 0;
        while i < n {
            let len = rng.int_max(4);
            let mut c = vec![0u8; len];
            let mut bi: usize = 0;
            while bi < len {
                c[bi] = rng.int_max(3) as u8;
                bi += 1;
            }
            let kind = rng.int_max(3);
            if kind == 0 {
                kids.push(octet_string(&c));
            } else if kind == 1 {
                kids.push(integer_unsigned(&c));
            } else {
                kids.push(raw(&c));
            }
            contents.push(c);
            i += 1;
        }
        let mut encs: Vec<Vec<u8>> = Vec::with_capacity(n);
        i = 0;
        while i < kids.len() {
            let enc = marshal(&kids[i]);
            assert_eq!(enc.1, Error::None);
            encs.push(enc.0);
            i += 1;
        }
        let mut si: usize = 1;
        while si < encs.len() {
            let mut sj = si;
            while sj > 0 && padded_less(&encs[sj], &encs[sj - 1]) {
                encs.swap(sj, sj - 1);
                sj -= 1;
            }
            si += 1;
        }

        let set_res = set_of(kids);
        assert_eq!(set_res.1, Error::None);
        let der_res = marshal(&set_res.0);
        assert_eq!(der_res.1, Error::None);
        let der = der_res.0;
        let mut want: Vec<u8> = Vec::new();
        i = 0;
        while i < encs.len() {
            want.extend_from_slice(&encs[i]);
            i += 1;
        }
        assert!(
            der[der.len() - want.len()..] == want,
            "set_of order: {:02x?}, want {:02x?}",
            der,
            want
        );
        iter += 1;
    }
}

fn encode_arc(out: &mut Vec<u8>, arc: u64) {
    let mut groups = [0u8; 10];
    let mut n: usize = 0;
    let mut x = arc;
    loop {
        groups[n] = (x & 0x7f) as u8;
        n += 1;
        if x < 0x80 {
            break;
        }
        x >>= 7;
    }
    let mut i = n;
    while i > 0 {
        i -= 1;
        let mut byte = groups[i];
        if i > 0 {
            byte |= 0x80;
        }
        out.push(byte);
    }
    return;
}

fn push_decimal(out: &mut String, v: u64) {
    let s = format!("{}", v);
    out.push_str(&s);
    return;
}

#[test]
fn test_review_oid_random() {
    let mut rng = Test_Rng::new();
    let mut iter: usize = 0;
    while iter < 2000 {
        let mut arcs: Vec<u64> = Vec::new();
        let first = rng.int_max(3) as u64;
        arcs.push(first);
        let shift = rng.int_max(64) as u32;
        let mut second = rng.next_u64() >> shift;
        if first < 2 {
            second %= 40;
        } else if second > u64::MAX - 80 {
            second -= 80;
        }
        arcs.push(second);
        let extra = rng.int_max(6);
        let mut ei: usize = 0;
        while ei < extra {
            let extra_shift = rng.int_max(64) as u32;
            let extra_arc = rng.next_u64() >> extra_shift;
            arcs.push(extra_arc);
            ei += 1;
        }
        let mut raw_bytes: Vec<u8> = Vec::new();
        encode_arc(&mut raw_bytes, arcs[0] * 40 + arcs[1]);
        let mut ai: usize = 2;
        while ai < arcs.len() {
            encode_arc(&mut raw_bytes, arcs[ai]);
            ai += 1;
        }
        let got = oid_components(&raw_bytes);
        assert!(
            got.1 == Error::None && got.0 == arcs,
            "oid_components({:02x?}) = {:?} {:?}, want {:?}",
            raw_bytes,
            got.0,
            got.1,
            arcs
        );
        let mut want_str = String::new();
        ai = 0;
        while ai < arcs.len() {
            if ai > 0 {
                want_str.push('.');
            }
            push_decimal(&mut want_str, arcs[ai]);
            ai += 1;
        }
        let str_res = oid_to_string(&raw_bytes);
        assert_eq!(str_res.1, Error::None);
        assert_eq!(str_res.0, want_str);
        iter += 1;
    }

    let interesting = [0x00u8, 0x01, 0x7F, 0x80, 0x81, 0xFF];
    let mut iter2: usize = 0;
    while iter2 < 5000 {
        let len = rng.int_max(8);
        let mut raw_bytes = vec![0u8; len];
        let mut bi: usize = 0;
        while bi < len {
            if rng.int_max(2) == 0 {
                raw_bytes[bi] = interesting[rng.int_max(6)];
            } else {
                raw_bytes[bi] = rng.next_u32() as u8;
            }
            bi += 1;
        }
        let mut enc: Vec<u8> = Vec::with_capacity(len + 2);
        enc.push(0x06);
        enc.push(len as u8);
        enc.extend_from_slice(&raw_bytes);
        let mut c = Cursor { data: &enc, pos: 0 };
        let read_res = read_oid(&mut c);
        let arcs = oid_components(&raw_bytes);
        let str_res = oid_to_string(&raw_bytes);
        if read_res.1 != Error::None {
            assert!(
                arcs.1 == read_res.1
                    && str_res.1 == read_res.1
                    && arcs.0.is_empty()
                    && str_res.0.is_empty(),
                "{:02x?}: read_oid {:?}, oid_components {:?}, oid_to_string {:?}",
                raw_bytes,
                read_res.1,
                arcs.1,
                str_res.1
            );
        } else {
            assert!(
                arcs.1 == str_res.1 && (arcs.1 == Error::None || arcs.1 == Error::Arc_Overflow),
                "{:02x?}: oid_components {:?}, oid_to_string {:?}",
                raw_bytes,
                arcs.1,
                str_res.1
            );
        }
        iter2 += 1;
    }
}

#[test]
fn test_review_time_round_trip() {
    let mut rng = Test_Rng::new();
    let lo = time_support::to_unix_seconds(instant(1678, 1, 1, 0, 0, 0, 0));
    let hi = time_support::to_unix_seconds(instant(2262, 1, 1, 0, 0, 0, 0));
    let mut i: usize = 0;
    while i < 20000 {
        let mut secs = lo + rng.int63_max(hi - lo);
        if i % 4 == 0 {
            let base_year = 1949 + (rng.int_max(3) as i64) * 50;
            secs = time_support::to_unix_seconds(instant(base_year, 12, 31, 23, 59, 59, 0))
                + rng.int63_max(3);
        }
        let at = time_support::unix(secs, 0);
        let der_res = marshal(&time(at));
        assert_eq!(der_res.1, Error::None);
        let der = der_res.0;
        let ymd = time_support::date(at);
        let y = ymd.0;
        assert_eq!(
            der[0] == 0x17,
            1950 <= y && y <= 2049,
            "written with tag {:02x}",
            der[0]
        );
        let mut c = Cursor { data: &der, pos: 0 };
        let got = read_time(&mut c);
        assert!(
            got.1 == Error::None && time_support::to_unix_seconds(got.0) == secs,
            "read back {:?} {:?}",
            got.0,
            got.1
        );
        let gen_res = marshal(&generalized_time(at));
        assert_eq!(gen_res.1, Error::None);
        let mut c2 = Cursor {
            data: &gen_res.0,
            pos: 0,
        };
        let got2 = read_generalized_time(&mut c2);
        assert!(
            got2.1 == Error::None && time_support::to_unix_seconds(got2.0) == secs,
            "generalized read back {:?} {:?}",
            got2.0,
            got2.1
        );
        i += 1;
    }
}

#[test]
fn test_review_length_limits() {
    struct Case {
        input: &'static [u8],
        want: Error,
    }
    let wide_value: Error = if std::mem::size_of::<usize>() == 8 {
        Error::Truncated
    } else {
        Error::Invalid_Length
    };
    let cases = [
        Case {
            input: &[0x04, 0x80],
            want: Error::Invalid_Length,
        },
        Case {
            input: &[0x04, 0x85, 0x01, 0x00, 0x00, 0x00, 0x00],
            want: Error::Invalid_Length,
        },
        Case {
            input: &[0x04, 0x81, 0x7F],
            want: Error::Invalid_Length,
        },
        Case {
            input: &[0x04, 0x82, 0x00, 0xFF],
            want: Error::Invalid_Length,
        },
        Case {
            input: &[0x04, 0x84, 0x7F, 0xFF, 0xFF, 0xFF],
            want: Error::Truncated,
        },
        Case {
            input: &[0x04, 0x84, 0xFF, 0xFF, 0xFF, 0xFF],
            want: wide_value,
        },
        Case {
            input: &[0x04, 0x81, 0x80],
            want: Error::Truncated,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let mut r = Cursor {
            data: cases[i].input,
            pos: 0,
        };
        let res = read_any(&mut r);
        assert_eq!(
            res.2, cases[i].want,
            "{:02x?}: got {:?}, want {:?}",
            cases[i].input, res.2, cases[i].want
        );
        i += 1;
    }
}

#[test]
fn test_review_enter_errors() {
    struct Case {
        input: &'static [u8],
        sequence: Error,
        set: Error,
        explicit: Error,
    }
    let cases = [
        Case {
            input: &[0x30, 0x01, 0x05, 0x00],
            sequence: Error::None,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x31, 0x02, 0x05, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::None,
            explicit: Error::None,
        },
        Case {
            input: &[0xA0, 0x02, 0x05, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x10, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x80, 0x01, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x20, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x02, 0x01, 0x00],
            sequence: Error::Unexpected_Tag,
            set: Error::Unexpected_Tag,
            explicit: Error::None,
        },
        Case {
            input: &[0x30, 0x05, 0x00],
            sequence: Error::Truncated,
            set: Error::Truncated,
            explicit: Error::None,
        },
        Case {
            input: &[0x31, 0x81, 0x05, 0, 0, 0, 0],
            sequence: Error::Invalid_Length,
            set: Error::Invalid_Length,
            explicit: Error::None,
        },
        Case {
            input: &[0xA0, 0x05, 0x00],
            sequence: Error::Truncated,
            set: Error::Truncated,
            explicit: Error::Truncated,
        },
        Case {
            input: &[0xA0, 0x81, 0x01, 0x00],
            sequence: Error::Invalid_Length,
            set: Error::Invalid_Length,
            explicit: Error::Invalid_Length,
        },
        Case {
            input: &[0xA0],
            sequence: Error::Truncated,
            set: Error::Truncated,
            explicit: Error::Truncated,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let mut r = Cursor {
            data: c.input,
            pos: 0,
        };
        let seq = read_sequence(&mut r);
        assert!(
            seq.1 == c.sequence && (seq.1 == Error::None) == (seq.0.data.len() > 0),
            "read_sequence({:02x?}): {:?}",
            c.input,
            seq.1
        );
        let mut r2 = Cursor {
            data: c.input,
            pos: 0,
        };
        let set_res = read_set(&mut r2);
        assert!(
            set_res.1 == c.set && (set_res.1 == Error::None) == (set_res.0.data.len() > 0),
            "read_set({:02x?}): {:?}",
            c.input,
            set_res.1
        );

        let mut r3 = Cursor {
            data: c.input,
            pos: 0,
        };
        let exp = read_explicit(&mut r3, 0);
        let want_present = c.input[0] == 0xA0 && c.explicit == Error::None;
        assert!(
            exp.2 == c.explicit && exp.1 == want_present && (exp.0.data.len() > 0) == exp.1,
            "read_explicit({:02x?}): {:?} {:?} {:?}",
            c.input,
            exp.0.data.len(),
            exp.1,
            exp.2
        );
        assert!(
            exp.1 || exp.2 != Error::None || r3.pos == 0,
            "read_explicit({:02x?}) consumed an absent element",
            c.input
        );
        i += 1;
    }
}

#[test]
fn test_writer_integer_unsigned() {
    expect_der(&integer_unsigned(&[]), &[0x02, 0x01, 0x00]);
    expect_der(&integer_unsigned(&[0x00]), &[0x02, 0x01, 0x00]);
    expect_der(&integer_unsigned(&[0x00, 0x00]), &[0x02, 0x01, 0x00]);
    expect_der(&integer_unsigned(&[0x2A]), &[0x02, 0x01, 0x2A]);
    expect_der(&integer_unsigned(&[0x00, 0x2A]), &[0x02, 0x01, 0x2A]);
    expect_der(&integer_unsigned(&[0x80]), &[0x02, 0x02, 0x00, 0x80]);
    expect_der(
        &integer_unsigned(&[0xFF, 0xFF]),
        &[0x02, 0x03, 0x00, 0xFF, 0xFF],
    );
    expect_der(
        &integer_unsigned(&[0x01, 0x00, 0x01]),
        &[0x02, 0x03, 0x01, 0x00, 0x01],
    );
}

#[test]
fn test_writer_length_forms() {
    struct Case {
        n: usize,
        head: &'static [u8],
    }
    let cases = [
        Case {
            n: 0,
            head: &[0x04, 0x00],
        },
        Case {
            n: 1,
            head: &[0x04, 0x01],
        },
        Case {
            n: 127,
            head: &[0x04, 0x7F],
        },
        Case {
            n: 128,
            head: &[0x04, 0x81, 0x80],
        },
        Case {
            n: 255,
            head: &[0x04, 0x81, 0xFF],
        },
        Case {
            n: 256,
            head: &[0x04, 0x82, 0x01, 0x00],
        },
        Case {
            n: 300,
            head: &[0x04, 0x82, 0x01, 0x2C],
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let content = vec![0u8; cases[i].n];
        let v = octet_string(&content);
        let got_res = marshal(&v);
        assert_eq!(got_res.1, Error::None);
        let got = got_res.0;
        assert!(got.len() >= cases[i].head.len());
        assert!(
            got[..cases[i].head.len()] == *cases[i].head,
            "n={}: header {:02x?}, want {:02x?}",
            cases[i].n,
            &got[..cases[i].head.len()],
            cases[i].head
        );
        assert_eq!(got.len(), cases[i].head.len() + cases[i].n);
        i += 1;
    }
}

#[test]
fn test_writer_buffer_too_small() {
    let v = integer_unsigned(&[0x80]);
    let need = encoded_len(&v);
    assert_eq!(need, 4);

    let mut short = vec![0u8; need - 1];
    let res = encode(&v, &mut short);
    assert_eq!(res.1, Error::Buffer_Too_Small);
    assert_eq!(res.0, 0);

    let mut exact = vec![0u8; need];
    let res2 = encode(&v, &mut exact);
    assert_eq!(res2.1, Error::None);
    assert_eq!(res2.0, need);
}

#[test]
fn test_writer_roundtrip_ecdsa_sig() {
    let r: &[u8] = &[0x01, 0x23, 0x45, 0x67];
    let s: &[u8] = &[0x80, 0x00, 0x00, 0x01];
    let kids = [integer_unsigned(r), integer_unsigned(s)];
    let sig_val = sequence(&kids);
    let sig_res = marshal(&sig_val);
    assert_eq!(sig_res.1, Error::None);
    let sig = sig_res.0;
    assert_eq!(sig.len(), 15);

    let mut cur = Cursor { data: &sig, pos: 0 };
    let seq_res = read_sequence(&mut cur);
    assert_eq!(seq_res.1, Error::None);
    let mut seq = seq_res.0;
    let gr = read_unsigned_integer_bytes(&mut seq);
    let gs = read_unsigned_integer_bytes(&mut seq);
    assert_eq!(gr.1, Error::None);
    assert_eq!(gs.1, Error::None);
    assert_eq!(done(&seq), Error::None);
    assert_eq!(done(&cur), Error::None);
    assert!(gr.0 == r);
    assert!(gs.0 == s);
}

#[test]
fn test_writer_structural() {
    expect_der(&null(), &[0x05, 0x00]);
    expect_der(
        &bit_string_octets(&[0xCA, 0xFE]),
        &[0x03, 0x03, 0x00, 0xCA, 0xFE],
    );
    expect_der(&bit_string_octets(&[]), &[0x03, 0x01, 0x00]);
    let rsa_oid: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
    expect_der(
        &object_identifier(rsa_oid),
        &[
            0x06, 0x09, 0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01,
        ],
    );
    expect_der(
        &context_primitive(0, &[0xAB, 0xCD]),
        &[0x80, 0x02, 0xAB, 0xCD],
    );
    let inner = [integer_unsigned(&[0x02])];
    expect_der(
        &context_explicit(0, &inner),
        &[0xA0, 0x03, 0x02, 0x01, 0x02],
    );
    let set_kids = [boolean(false)];
    expect_der(&set(&set_kids), &[0x31, 0x03, 0x01, 0x01, 0x00]);
}

#[test]
fn test_writer_spki_shape() {
    let oid: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
    let key: &[u8] = &[0x30, 0x06, 0x02, 0x01, 0x2A, 0x02, 0x01, 0x03];
    let alg_kids = [object_identifier(oid), null()];
    let spki_kids = [sequence(&alg_kids), bit_string_octets(key)];
    let spki_val = sequence(&spki_kids);
    let der_res = marshal(&spki_val);
    assert_eq!(der_res.1, Error::None);
    let der = der_res.0;

    let mut cur = Cursor { data: &der, pos: 0 };
    let sp_res = read_sequence(&mut cur);
    assert_eq!(sp_res.1, Error::None);
    let mut spki = sp_res.0;
    let alg_res = read_sequence(&mut spki);
    assert_eq!(alg_res.1, Error::None);
    let mut alg = alg_res.0;
    let got_oid = read_oid(&mut alg);
    assert_eq!(got_oid.1, Error::None);
    assert!(got_oid.0 == oid);
    assert_eq!(read_null(&mut alg), Error::None);
    assert_eq!(done(&alg), Error::None);
    let got_key = read_bit_string_octets(&mut spki);
    assert_eq!(got_key.1, Error::None);
    assert!(got_key.0 == key);
    assert_eq!(done(&spki), Error::None);
    assert_eq!(done(&cur), Error::None);
}

#[test]
fn test_writer_time_auto() {
    let before = marshal(&time(time_support::unix(2524607999, 0)));
    assert_eq!(before.1, Error::None);
    assert_eq!(before.0[0], 0x17);
    let after = marshal(&time(time_support::unix(2524608000, 0)));
    assert_eq!(after.1, Error::None);
    assert_eq!(after.0[0], 0x18);
}

#[test]
fn test_writer_set_of() {
    let kids = vec![
        integer_unsigned(&[0x03]),
        integer_unsigned(&[0x01]),
        integer_unsigned(&[0x02]),
    ];
    let res = set_of(kids);
    assert_eq!(res.1, Error::None);
    let out_res = marshal(&res.0);
    assert_eq!(out_res.1, Error::None);
    let out = out_res.0;

    let mut cur = Cursor { data: &out, pos: 0 };
    let set_res = read_set(&mut cur);
    assert_eq!(set_res.1, Error::None);
    let mut s = set_res.0;
    let wants = [0x01u8, 0x02, 0x03];
    let mut i: usize = 0;
    while i < wants.len() {
        let got = read_unsigned_integer_bytes(&mut s);
        assert_eq!(got.1, Error::None);
        assert!(got.0.len() == 1 && got.0[0] == wants[i]);
        i += 1;
    }
    assert_eq!(done(&s), Error::None);

    let kids2 = vec![integer_unsigned(&[0x01, 0x00]), integer_unsigned(&[0x02])];
    let res2 = set_of(kids2);
    assert_eq!(res2.1, Error::None);
    expect_der(
        &res2.0,
        &[0x31, 0x07, 0x02, 0x01, 0x02, 0x02, 0x02, 0x01, 0x00],
    );
}

#[test]
fn test_writer_raw() {
    let pre: &[u8] = &[0x02, 0x01, 0x2A];
    expect_der(&raw(pre), &[0x02, 0x01, 0x2A]);
    let kids = [raw(pre), boolean(true)];
    expect_der(
        &sequence(&kids),
        &[0x30, 0x06, 0x02, 0x01, 0x2A, 0x01, 0x01, 0xFF],
    );
}

#[test]
fn test_writer_time() {
    let epoch = time_support::unix(0, 0);
    expect_time(&generalized_time(epoch), 0x18, "19700101000000Z");
    expect_time(&utc_time(epoch), 0x17, "700101000000Z");

    let y2027 = time_support::unix(1798761600, 0);
    expect_time(&generalized_time(y2027), 0x18, "20270101000000Z");
    expect_time(&utc_time(y2027), 0x17, "270101000000Z");

    let tod = time_support::unix(1700000000, 0);
    expect_time(&generalized_time(tod), 0x18, "20231114221320Z");

    {
        let der = marshal(&generalized_time(tod));
        assert_eq!(der.1, Error::None);
        let mut cur = Cursor {
            data: &der.0,
            pos: 0,
        };
        let got = read_generalized_time(&mut cur);
        assert_eq!(got.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(got.0), 1700000000);
    }
    {
        let der = marshal(&utc_time(y2027));
        assert_eq!(der.1, Error::None);
        let mut cur = Cursor {
            data: &der.0,
            pos: 0,
        };
        let got = read_utc_time(&mut cur);
        assert_eq!(got.1, Error::None);
        assert_eq!(time_support::to_unix_seconds(got.0), 1798761600);
    }
}

#[test]
fn test_writer_nested_and_idempotent() {
    let inner_kids = [integer_unsigned(&[0x2A])];
    let inner = sequence(&inner_kids);
    let outer_kids = [boolean(true), inner];
    let outer = sequence(&outer_kids);
    let der_res = marshal(&outer);
    assert_eq!(der_res.1, Error::None);
    let der = der_res.0;
    let want = [0x30u8, 0x08, 0x01, 0x01, 0xFF, 0x30, 0x03, 0x02, 0x01, 0x2A];
    assert!(der == want);

    let mut cur = Cursor { data: &der, pos: 0 };
    let o_res = read_sequence(&mut cur);
    assert_eq!(o_res.1, Error::None);
    let mut o = o_res.0;
    let b_res = read_boolean(&mut o);
    assert_eq!(b_res.1, Error::None);
    assert_eq!(b_res.0, true);
    let i_res = read_sequence(&mut o);
    assert_eq!(i_res.1, Error::None);
    let mut i = i_res.0;
    let mag = read_unsigned_integer_bytes(&mut i);
    assert_eq!(mag.1, Error::None);
    assert!(mag.0 == [0x2A]);
    assert_eq!(done(&o), Error::None);
    assert_eq!(done(&cur), Error::None);
}

fn encode_header(tag: Tag, length: usize, out: &mut Vec<u8>) {
    let mut b = (tag.class as u8) << 6;
    if tag.constructed {
        b |= 0x20;
    }
    if tag.number < 0x1F {
        out.push(b | (tag.number as u8));
    } else {
        out.push(b | 0x1F);
        let mut tmp = [0u8; 5];
        let mut n: usize = 0;
        let mut v = tag.number;
        loop {
            tmp[n] = (v & 0x7F) as u8;
            n += 1;
            v >>= 7;
            if v == 0 {
                break;
            }
        }
        let mut i = n;
        while i > 0 {
            i -= 1;
            let mut c = tmp[i];
            if i > 0 {
                c |= 0x80;
            }
            out.push(c);
        }
    }

    if length < 0x80 {
        out.push(length as u8);
    } else {
        let mut tmp = [0u8; 4];
        let mut n: usize = 0;
        let mut v = length;
        while v > 0 {
            tmp[n] = (v & 0xFF) as u8;
            n += 1;
            v >>= 8;
        }
        out.push(0x80 | (n as u8));
        let mut i = n;
        while i > 0 {
            i -= 1;
            out.push(tmp[i]);
        }
    }
    return;
}

fn walk_canonical(r: &mut Cursor<'_>, depth: usize, scratch: &mut Vec<u8>) {
    while !is_empty(r) {
        let start = r.pos;
        let res = read_any(r);
        if res.2 != Error::None {
            return;
        }
        let tag = res.0;
        let content = res.1;
        let base = r.data;
        let element = &base[start..r.pos];

        scratch.clear();
        encode_header(tag, content.len(), scratch);
        scratch.extend_from_slice(content);
        assert!(
            scratch.as_slice() == element,
            "accepted non-canonical element: {:02x?}",
            element
        );

        if tag.constructed && depth < 8 {
            let mut sub = Cursor {
                data: content,
                pos: 0,
            };
            walk_canonical(&mut sub, depth + 1, scratch);
        }
    }
}

#[test]
fn test_fuzz_read_any_random() {
    let mut rng = Test_Rng::new();
    let mut scratch: Vec<u8> = Vec::new();
    let mut iter: usize = 0;
    while iter < 4096 {
        let n = rng.int_max(97);
        let mut input = vec![0u8; n];
        let mut i: usize = 0;
        while i < n {
            input[i] = rng.next_u32() as u8;
            i += 1;
        }
        if n >= 2 && rng.int_max(2) == 0 {
            let tags = [0x02u8, 0x03, 0x04, 0x05, 0x06, 0x17, 0x18, 0x30, 0x31, 0xA0];
            input[0] = tags[rng.int_max(10)];
            input[1] = rng.int_max(n) as u8;
        }
        let mut r = Cursor {
            data: &input,
            pos: 0,
        };
        walk_canonical(&mut r, 0, &mut scratch);
        iter += 1;
    }
}

#[test]
fn test_fuzz_typed_readers_random() {
    let mut rng = Test_Rng::new();
    let mut iter: usize = 0;
    while iter < 4096 {
        let n = rng.int_max(97);
        let mut input = vec![0u8; n];
        let mut i: usize = 0;
        while i < n {
            input[i] = rng.next_u32() as u8;
            i += 1;
        }
        {
            let mut r = Cursor {
                data: &input,
                pos: 0,
            };
            let res = read_i64(&mut r);
            if res.1 == Error::None {
                let _v = res.0;
            }
        }
        {
            let mut r = Cursor {
                data: &input,
                pos: 0,
            };
            let res = read_unsigned_integer_bytes(&mut r);
            if res.1 == Error::None && res.0.len() > 1 {
                assert!(res.0[0] != 0x00, "non-minimal magnitude");
            }
        }
        {
            let mut r = Cursor {
                data: &input,
                pos: 0,
            };
            let res = read_bit_string(&mut r);
            if res.2 == Error::None {
                let bits = res.0;
                let unused = res.1;
                assert!(unused <= 7);
                if unused > 0 {
                    assert!(bits.len() > 0);
                    let mask = ((1u16 << unused) - 1) as u8;
                    assert!(bits[bits.len() - 1] & mask == 0, "padding bits set");
                }
            }
        }
        {
            let mut r = Cursor {
                data: &input,
                pos: 0,
            };
            let res = read_oid(&mut r);
            if res.1 == Error::None {
                let arcs = oid_components(res.0);
                let str_res = oid_to_string(res.0);
                assert!(
                    arcs.1 == Error::None || arcs.1 == Error::Arc_Overflow,
                    "components: structural error after acceptance"
                );
                assert_eq!(str_res.1, arcs.1);
                if arcs.1 == Error::None {
                    assert!(arcs.0.len() >= 2);
                    assert!(str_res.0.len() >= 3);
                }
            }
        }
        {
            let mut r = Cursor {
                data: &input,
                pos: 0,
            };
            let res = read_time(&mut r);
            if res.1 == Error::None {
                iter += 1;
                continue;
            }
        }
        iter += 1;
    }
}

#[test]
fn test_fuzz_mutated_spki() {
    let spki = make_spki();
    let mut rng = Test_Rng::new();
    let mut buf = vec![0u8; spki.len()];
    let mut iter: usize = 0;
    while iter < 2048 {
        buf.copy_from_slice(&spki);
        let mutations = 1 + rng.int_max(8);
        let mut mi: usize = 0;
        while mi < mutations {
            let pos = rng.int_max(buf.len());
            buf[pos] = rng.next_u32() as u8;
            mi += 1;
        }
        let _res = parse_spki(&buf);
        iter += 1;
    }
}

fn gen_bytes(rng: &mut Test_Rng, max: usize) -> Vec<u8> {
    let n = rng.int_max(max);
    let mut out = vec![0u8; n];
    let mut i: usize = 0;
    while i < n {
        out[i] = rng.int_max(256) as u8;
        i += 1;
    }
    return out;
}

fn gen_leaf(rng: &mut Test_Rng) -> Value {
    let kind = rng.int_max(7);
    if kind == 0 {
        return boolean(rng.int_max(2) == 1);
    }
    if kind == 1 {
        return null();
    }
    if kind == 2 {
        let bytes = gen_bytes(rng, 20);
        return integer_unsigned(&bytes);
    }
    if kind == 3 {
        let bytes = gen_bytes(rng, 20);
        return octet_string(&bytes);
    }
    if kind == 4 {
        let bytes = gen_bytes(rng, 20);
        return bit_string_octets(&bytes);
    }
    if kind == 5 {
        let bytes = gen_bytes(rng, 12);
        return object_identifier(&bytes);
    }
    return generalized_time(time_support::unix(rng.int_max(2_000_000_000) as i64, 0));
}

fn gen_value(rng: &mut Test_Rng, depth: i32) -> Value {
    if depth <= 0 || rng.int_max(3) == 0 {
        return gen_leaf(rng);
    }
    let n = rng.int_max(4);
    let mut kids: Vec<Value> = Vec::with_capacity(n);
    let mut i: usize = 0;
    while i < n {
        kids.push(gen_value(rng, depth - 1));
        i += 1;
    }
    let kind = rng.int_max(5);
    if kind == 0 {
        return sequence(&kids);
    }
    if kind == 1 {
        return set(&kids);
    }
    if kind == 2 {
        let number = rng.int_max(8) as u32;
        return context_explicit(number, &kids);
    }
    if kind == 3 {
        return bit_string_wrap(&kids);
    }
    let res = set_of(kids.clone());
    if res.1 != Error::None {
        return set(&kids);
    }
    return res.0;
}

fn walk_writer_output(data: &[u8], depth: i32) {
    let mut cur = Cursor { data, pos: 0 };
    while !is_empty(&cur) {
        let res = read_any(&mut cur);
        assert_eq!(res.2, Error::None, "walk read_any");
        if res.2 != Error::None {
            return;
        }
        if res.0.constructed && depth > 0 {
            walk_writer_output(res.1, depth - 1);
        }
    }
}

#[test]
fn test_fuzz_writer_wellformed() {
    let mut rng = Test_Rng::new();
    let mut iter: usize = 0;
    while iter < 2048 {
        let tree = gen_value(&mut rng, 6);
        let res = marshal(&tree);
        assert_eq!(res.1, Error::None);
        if res.1 == Error::None {
            assert_eq!(res.0.len(), encoded_len(&tree));
            walk_writer_output(&res.0, 64);
        }
        iter += 1;
    }
}

#[test]
fn test_fuzz_writer_roundtrip() {
    let mut rng = Test_Rng::new();
    let mut iter: usize = 0;
    while iter < 2048 {
        let payload = gen_bytes(&mut rng, 32);
        let o = marshal(&octet_string(&payload));
        if o.1 == Error::None {
            let mut cur = Cursor { data: &o.0, pos: 0 };
            let got = read_octet_string(&mut cur);
            assert_eq!(got.1, Error::None);
            assert_eq!(done(&cur), Error::None);
            assert!(got.0 == payload.as_slice(), "octet string round-trip");
        }

        let bits = gen_bytes(&mut rng, 32);
        let o2 = marshal(&bit_string_octets(&bits));
        if o2.1 == Error::None {
            let mut cur = Cursor {
                data: &o2.0,
                pos: 0,
            };
            let got = read_bit_string_octets(&mut cur);
            assert_eq!(got.1, Error::None);
            assert!(got.0 == bits.as_slice(), "bit string round-trip");
        }

        let bv = rng.int_max(2) == 1;
        let o3 = marshal(&boolean(bv));
        if o3.1 == Error::None {
            let mut cur = Cursor {
                data: &o3.0,
                pos: 0,
            };
            let got = read_boolean(&mut cur);
            assert_eq!(got.1, Error::None);
            assert_eq!(got.0, bv);
        }
        iter += 1;
    }
}
