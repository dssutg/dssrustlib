//!

use crate::{
    decode_ileb128_buffer, decode_ileb128_byte, decode_uleb128_buffer, decode_uleb128_byte,
    encode_ileb128, encode_uleb128, Error, LEB128_MAX_BYTES,
};

struct Test_Rng {
    state: u64,
}

fn test_rng_next_u32(rng: &mut Test_Rng) -> u32 {
    let mut x = rng.state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    rng.state = x;
    return (x >> 32) as u32;
}

fn decode_uleb_bytewise(buf: &[u8]) -> (u128, usize, Error) {
    let mut val: u128 = 0;
    let mut size: usize = 0;
    let mut err = Error::Buffer_Too_Small;
    let mut i: usize = 0;
    while i < buf.len() {
        let result = decode_uleb128_byte(buf[i], size, val);
        val = result.0;
        size = result.1;
        err = result.2;
        if err != Error::Buffer_Too_Small {
            return (val, size, err);
        }
        i += 1;
    }
    return (0, 0, err);
}

fn decode_ileb_bytewise(buf: &[u8]) -> (i128, usize, Error) {
    let mut val: i128 = 0;
    let mut size: usize = 0;
    let mut err = Error::Buffer_Too_Small;
    let mut i: usize = 0;
    while i < buf.len() {
        let result = decode_ileb128_byte(buf[i], size, val);
        val = result.0;
        size = result.1;
        err = result.2;
        if err != Error::Buffer_Too_Small {
            return (val, size, err);
        }
        i += 1;
    }
    return (0, 0, err);
}

fn check_uleb_round_trip(value: u128, want_size: usize) {
    let mut buf = [0u8; LEB128_MAX_BYTES];
    let enc = encode_uleb128(&mut buf, value);
    assert!(
        enc.1 == Error::None && enc.0 == want_size,
        "encode_uleb128({}): got {}, {:?}, want size {}",
        value,
        enc.0,
        enc.1,
        want_size
    );
    if enc.1 != Error::None || enc.0 != want_size {
        return;
    }
    let size = enc.0;

    let dec = decode_uleb128_buffer(&buf[..size]);
    assert!(
        dec.0 == value && dec.1 == size && dec.2 == Error::None,
        "decode_uleb128({:02x?}): got {}, {}, {:?}, want {}",
        &buf[..size],
        dec.0,
        dec.1,
        dec.2,
        value
    );

    let bytewise = decode_uleb_bytewise(&buf[..size]);
    assert!(
        bytewise.0 == value && bytewise.1 == size && bytewise.2 == Error::None,
        "decode_uleb128 byte at a time ({:02x?}): got {}, {}, {:?}, want {}",
        &buf[..size],
        bytewise.0,
        bytewise.1,
        bytewise.2,
        value
    );

    let mut k: usize = 0;
    while k < size {
        let truncated = decode_uleb128_buffer(&buf[..k]);
        assert!(
            truncated.0 == 0 && truncated.1 == 0 && truncated.2 == Error::Buffer_Too_Small,
            "decode_uleb128({:02x?}) truncated: got {}, {}, {:?}",
            &buf[..k],
            truncated.0,
            truncated.1,
            truncated.2
        );
        k += 1;
    }

    let mut short = [0u8; LEB128_MAX_BYTES];
    let short_enc = encode_uleb128(&mut short[..size - 1], value);
    assert!(
        short_enc.0 == 0 && short_enc.1 == Error::Buffer_Too_Small,
        "encode_uleb128({}) into {} bytes: got {}, {:?}",
        value,
        size - 1,
        short_enc.0,
        short_enc.1
    );
}

fn check_ileb_round_trip(value: i128, want_size: usize) {
    let mut buf = [0u8; LEB128_MAX_BYTES];
    let enc = encode_ileb128(&mut buf, value);
    assert!(
        enc.1 == Error::None && enc.0 == want_size,
        "encode_ileb128({}): got {}, {:?}, want size {}",
        value,
        enc.0,
        enc.1,
        want_size
    );
    if enc.1 != Error::None || enc.0 != want_size {
        return;
    }
    let size = enc.0;

    let dec = decode_ileb128_buffer(&buf[..size]);
    assert!(
        dec.0 == value && dec.1 == size && dec.2 == Error::None,
        "decode_ileb128({:02x?}): got {}, {}, {:?}, want {}",
        &buf[..size],
        dec.0,
        dec.1,
        dec.2,
        value
    );

    let bytewise = decode_ileb_bytewise(&buf[..size]);
    assert!(
        bytewise.0 == value && bytewise.1 == size && bytewise.2 == Error::None,
        "decode_ileb128 byte at a time ({:02x?}): got {}, {}, {:?}, want {}",
        &buf[..size],
        bytewise.0,
        bytewise.1,
        bytewise.2,
        value
    );

    let mut k: usize = 0;
    while k < size {
        let truncated = decode_ileb128_buffer(&buf[..k]);
        assert!(
            truncated.0 == 0 && truncated.1 == 0 && truncated.2 == Error::Buffer_Too_Small,
            "decode_ileb128({:02x?}) truncated: got {}, {}, {:?}",
            &buf[..k],
            truncated.0,
            truncated.1,
            truncated.2
        );
        k += 1;
    }

    let mut short = [0u8; LEB128_MAX_BYTES];
    let short_enc = encode_ileb128(&mut short[..size - 1], value);
    assert!(
        short_enc.0 == 0 && short_enc.1 == Error::Buffer_Too_Small,
        "encode_ileb128({}) into {} bytes: got {}, {:?}",
        value,
        size - 1,
        short_enc.0,
        short_enc.1
    );
}

#[test]
fn test_uleb() {
    struct Vector {
        encoded: &'static [u8],
        value: u128,
        size: usize,
        error: Error,
    }
    let vectors = [
        Vector {
            encoded: &[0x00],
            value: 0,
            size: 1,
            error: Error::None,
        },
        Vector {
            encoded: &[0x7f],
            value: 127,
            size: 1,
            error: Error::None,
        },
        Vector {
            encoded: &[0xE5, 0x8E, 0x26],
            value: 624485,
            size: 3,
            error: Error::None,
        },
        Vector {
            encoded: &[0x80],
            value: 0,
            size: 0,
            error: Error::Buffer_Too_Small,
        },
        Vector {
            encoded: &[],
            value: 0,
            size: 0,
            error: Error::Buffer_Too_Small,
        },
        Vector {
            encoded: &[
                0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                0xff, 0xff, 0xff, 0xff, 0x03,
            ],
            value: u128::MAX,
            size: 19,
            error: Error::None,
        },
    ];

    let mut buf = [0u8; LEB128_MAX_BYTES];
    let mut i: usize = 0;
    while i < vectors.len() {
        let vector = &vectors[i];
        let dec = decode_uleb128_buffer(vector.encoded);
        assert!(
            dec.1 == vector.size && dec.0 == vector.value,
            "Expected {:02x?} to decode to {} consuming {} bytes, got {} and {}",
            vector.encoded,
            vector.value,
            vector.size,
            dec.0,
            dec.1
        );
        assert!(
            dec.2 == vector.error,
            "Expected decoder to return error {:?}, got {:?} for vector {:02x?}",
            vector.error,
            dec.2,
            vector.encoded
        );
        if dec.2 == Error::None {
            let enc = encode_uleb128(&mut buf, vector.value);
            assert!(
                enc.0 == vector.size && vector.encoded == &buf[..enc.0],
                "Expected {} to encode to {:02x?}, got {:02x?}",
                vector.value,
                vector.encoded,
                &buf[..enc.0]
            );
        }
        i += 1;
    }
}

#[test]
fn test_ileb() {
    struct Vector {
        encoded: &'static [u8],
        value: i128,
        size: usize,
        error: Error,
    }
    let vectors = [
        Vector {
            encoded: &[0x00],
            value: 0,
            size: 1,
            error: Error::None,
        },
        Vector {
            encoded: &[0x3f],
            value: 63,
            size: 1,
            error: Error::None,
        },
        Vector {
            encoded: &[0x40],
            value: -64,
            size: 1,
            error: Error::None,
        },
        Vector {
            encoded: &[0xC0, 0xBB, 0x78],
            value: -123456,
            size: 3,
            error: Error::None,
        },
        Vector {
            encoded: &[],
            value: 0,
            size: 0,
            error: Error::Buffer_Too_Small,
        },
        Vector {
            encoded: &[
                0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
                0x80, 0x80, 0x80, 0x80, 0x7e,
            ],
            value: i128::MIN,
            size: 19,
            error: Error::None,
        },
        Vector {
            encoded: &[
                0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                0xff, 0xff, 0xff, 0xff, 0x01,
            ],
            value: i128::MAX,
            size: 19,
            error: Error::None,
        },
    ];

    let mut buf = [0u8; LEB128_MAX_BYTES];
    let mut i: usize = 0;
    while i < vectors.len() {
        let vector = &vectors[i];
        let dec = decode_ileb128_buffer(vector.encoded);
        assert!(
            dec.1 == vector.size && dec.0 == vector.value,
            "Expected {:02x?} to decode to {} consuming {} bytes, got {} and {}",
            vector.encoded,
            vector.value,
            vector.size,
            dec.0,
            dec.1
        );
        assert!(
            dec.2 == vector.error,
            "Expected decoder to return error {:?}, got {:?}",
            vector.error,
            dec.2
        );
        if dec.2 == Error::None {
            let enc = encode_ileb128(&mut buf, vector.value);
            assert!(
                enc.0 == vector.size && vector.encoded == &buf[..enc.0],
                "Expected {} to encode to {:02x?}, got {:02x?}",
                vector.value,
                vector.encoded,
                &buf[..enc.0]
            );
        }
        i += 1;
    }
}

fn get_random(byte_count: usize, rng: &mut Test_Rng) -> (u128, i128) {
    let mut unsigned: u128 = 0;
    let mut i: usize = 0;
    while i < byte_count {
        unsigned <<= 8;
        unsigned |= (test_rng_next_u32(rng) & 0xff) as u128;
        i += 1;
    }
    let bias = (1i128 << (byte_count * 7)) - 1;
    let signed = (unsigned as i128).wrapping_sub(bias);
    return (unsigned, signed);
}

#[test]
fn test_random() {
    let mut rng = Test_Rng {
        state: 0x9E3779B97F4A7C15,
    };
    let mut buf = [0u8; LEB128_MAX_BYTES];

    let mut num_bytes: usize = 1;
    while num_bytes <= 16 {
        let mut iter: usize = 0;
        while iter <= 10_000 {
            let pair = get_random(num_bytes, &mut rng);
            let unsigned = pair.0;
            let signed = pair.1;

            let enc = encode_uleb128(&mut buf, unsigned);
            assert!(
                enc.1 == Error::None,
                "{} failed to encode as an unsigned LEB128 value, got {:?}",
                unsigned,
                enc.1
            );
            let dec = decode_uleb128_buffer(&buf);
            assert!(
                dec.2 == Error::None && dec.1 == enc.0 && dec.0 == unsigned,
                "Expected {:02x?} to decode as {}, got {}",
                &buf[..enc.0],
                unsigned,
                dec.0
            );

            let enc_s = encode_ileb128(&mut buf, signed);
            assert!(
                enc_s.1 == Error::None,
                "{} failed to encode as a signed LEB128 value, got {:?}",
                signed,
                enc_s.1
            );
            let dec_s = decode_ileb128_buffer(&buf);
            assert!(
                dec_s.2 == Error::None && dec_s.1 == enc_s.0 && dec_s.0 == signed,
                "Expected {:02x?} to decode as {}, got {}, err: {:?}",
                &buf[..enc_s.0],
                signed,
                dec_s.0,
                dec_s.2
            );

            iter += 1;
        }
        num_bytes += 1;
    }
}

#[test]
fn ileb128_19th_byte_out_of_range() {
    struct Last_Byte {
        fill: u8,
        last: u8,
        value: i128,
    }
    let valid = [
        Last_Byte {
            fill: 0x80,
            last: 0x00,
            value: 0,
        },
        Last_Byte {
            fill: 0x80,
            last: 0x01,
            value: 1i128 << 126,
        },
        Last_Byte {
            fill: 0x80,
            last: 0x7e,
            value: i128::MIN,
        },
        Last_Byte {
            fill: 0x80,
            last: 0x7f,
            value: -(1i128 << 126),
        },
        Last_Byte {
            fill: 0xff,
            last: 0x00,
            value: (1i128 << 126) - 1,
        },
        Last_Byte {
            fill: 0xff,
            last: 0x01,
            value: i128::MAX,
        },
        Last_Byte {
            fill: 0xff,
            last: 0x7e,
            value: -(1i128 << 126) - 1,
        },
        Last_Byte {
            fill: 0xff,
            last: 0x7f,
            value: -1,
        },
    ];
    let fills = [0x80u8, 0xffu8];
    let mut fi: usize = 0;
    while fi < fills.len() {
        let fill = fills[fi];
        let mut buf = [0u8; LEB128_MAX_BYTES];
        let mut k: usize = 0;
        while k < LEB128_MAX_BYTES - 1 {
            buf[k] = fill;
            k += 1;
        }
        let mut last: usize = 0;
        while last < 256 {
            buf[LEB128_MAX_BYTES - 1] = last as u8;

            let mut want_val: i128 = 0;
            let mut want_size: usize = 0;
            let mut want_err = Error::Value_Too_Large;
            let mut vi: usize = 0;
            while vi < valid.len() {
                let v = &valid[vi];
                if v.fill == fill && v.last as usize == last {
                    want_val = v.value;
                    want_size = LEB128_MAX_BYTES;
                    want_err = Error::None;
                }
                vi += 1;
            }

            let dec = decode_ileb128_buffer(&buf);
            assert!(
                dec.0 == want_val && dec.1 == want_size && dec.2 == want_err,
                "decode_ileb128({:02x?}): got {}, {}, {:?}, want {}, {}, {:?}",
                buf,
                dec.0,
                dec.1,
                dec.2,
                want_val,
                want_size,
                want_err
            );

            let mut acc: i128 = 0;
            let mut n: usize = 0;
            let mut e = Error::Buffer_Too_Small;
            let mut bi: usize = 0;
            while bi < buf.len() {
                let r = decode_ileb128_byte(buf[bi], n, acc);
                acc = r.0;
                n = r.1;
                e = r.2;
                if e != Error::Buffer_Too_Small {
                    break;
                }
                bi += 1;
            }
            assert!(
                acc == want_val && n == want_size && e == want_err,
                "decode_ileb128 byte at a time ({:02x?}): got {}, {}, {:?}, want {}, {}, {:?}",
                buf,
                acc,
                n,
                e,
                want_val,
                want_size,
                want_err
            );

            last += 1;
        }
        fi += 1;
    }
}

#[test]
fn uleb128_every_7_bit_boundary() {
    let mut k: u32 = 0;
    while k < 128 {
        check_uleb_round_trip(1u128 << k, ((k + 7) / 7) as usize);
        k += 1;
    }
    let mut k2: u32 = 0;
    while k2 <= 128 {
        let value: u128 = if k2 == 128 {
            u128::MAX
        } else {
            (1u128 << k2) - 1
        };
        let want = (k2.div_ceil(7)).max(1) as usize;
        check_uleb_round_trip(value, want);
        k2 += 1;
    }
}

#[test]
fn ileb128_every_7_bit_boundary() {
    let mut k: u32 = 0;
    while k < 127 {
        check_ileb_round_trip(1i128 << k, ((k + 1) / 7 + 1) as usize);
        check_ileb_round_trip(-(1i128 << k) - 1, ((k + 1) / 7 + 1) as usize);
        k += 1;
    }
    let mut k2: u32 = 0;
    while k2 < 128 {
        let value: i128 = if k2 == 127 {
            i128::MAX
        } else {
            (1i128 << k2) - 1
        };
        check_ileb_round_trip(value, ((k2 + 7) / 7) as usize);
        k2 += 1;
    }
    let mut k3: u32 = 0;
    while k3 < 128 {
        let value: i128 = if k3 == 127 { i128::MIN } else { -(1i128 << k3) };
        check_ileb_round_trip(value, ((k3 + 7) / 7) as usize);
        k3 += 1;
    }
}

#[test]
fn uleb128_19th_byte_limit() {
    let fills = [0x80u8, 0xffu8];
    let mut fi: usize = 0;
    while fi < fills.len() {
        let fill = fills[fi];
        let mut buf = [0u8; LEB128_MAX_BYTES + 1];
        let mut k: usize = 0;
        while k < LEB128_MAX_BYTES - 1 {
            buf[k] = fill;
            k += 1;
        }
        let low: u128 = if fill == 0x80 { 0 } else { (1u128 << 126) - 1 };
        let mut last: usize = 0;
        while last < 256 {
            buf[LEB128_MAX_BYTES - 1] = last as u8;
            let input = &buf[..LEB128_MAX_BYTES];

            let mut want_val: u128 = 0;
            let mut want_size: usize = 0;
            let mut want_err = Error::Value_Too_Large;
            if last <= 0x03 {
                want_val = low | ((last as u128) << 126);
                want_size = LEB128_MAX_BYTES;
                want_err = Error::None;
            }

            let dec = decode_uleb128_buffer(input);
            assert!(
                dec.0 == want_val && dec.1 == want_size && dec.2 == want_err,
                "decode_uleb128({:02x?}): got {}, {}, {:?}, want {}, {}, {:?}",
                input,
                dec.0,
                dec.1,
                dec.2,
                want_val,
                want_size,
                want_err
            );

            let bytewise = decode_uleb_bytewise(input);
            assert!(
                bytewise.0 == want_val && bytewise.1 == want_size && bytewise.2 == want_err,
                "decode_uleb128 byte at a time ({:02x?}): got {}, {}, {:?}, want {}, {}, {:?}",
                input,
                bytewise.0,
                bytewise.1,
                bytewise.2,
                want_val,
                want_size,
                want_err
            );

            last += 1;
        }
        fi += 1;
    }
}

#[test]
fn leb128_longer_than_max_bytes() {
    let mut buf = [0u8; LEB128_MAX_BYTES + 1];
    let mut k: usize = 0;
    while k < LEB128_MAX_BYTES {
        buf[k] = 0x80;
        k += 1;
    }

    let u = decode_uleb128_buffer(&buf);
    assert!(
        u.0 == 0 && u.1 == 0 && u.2 == Error::Value_Too_Large,
        "decode_uleb128({:02x?}): got {}, {}, {:?}",
        buf,
        u.0,
        u.1,
        u.2
    );
    let ub = decode_uleb_bytewise(&buf);
    assert!(
        ub.0 == 0 && ub.1 == 0 && ub.2 == Error::Value_Too_Large,
        "decode_uleb128 byte at a time ({:02x?}): got {}, {}, {:?}",
        buf,
        ub.0,
        ub.1,
        ub.2
    );

    let iv = decode_ileb128_buffer(&buf);
    assert!(
        iv.0 == 0 && iv.1 == 0 && iv.2 == Error::Value_Too_Large,
        "decode_ileb128({:02x?}): got {}, {}, {:?}",
        buf,
        iv.0,
        iv.1,
        iv.2
    );
    let ib = decode_ileb_bytewise(&buf);
    assert!(
        ib.0 == 0 && ib.1 == 0 && ib.2 == Error::Value_Too_Large,
        "decode_ileb128 byte at a time ({:02x?}): got {}, {}, {:?}",
        buf,
        ib.0,
        ib.1,
        ib.2
    );

    let u19 = decode_uleb128_buffer(&buf[..LEB128_MAX_BYTES]);
    assert!(
        u19.0 == 0 && u19.1 == 0 && u19.2 == Error::Value_Too_Large,
        "decode_uleb128 of 19 continuation bytes: got {}, {}, {:?}",
        u19.0,
        u19.1,
        u19.2
    );
    let i19 = decode_ileb128_buffer(&buf[..LEB128_MAX_BYTES]);
    assert!(
        i19.0 == 0 && i19.1 == 0 && i19.2 == Error::Value_Too_Large,
        "decode_ileb128 of 19 continuation bytes: got {}, {}, {:?}",
        i19.0,
        i19.1,
        i19.2
    );

    let mut offset: usize = LEB128_MAX_BYTES;
    while offset <= LEB128_MAX_BYTES + 1 {
        let ub2 = decode_uleb128_byte(0x00, offset, 0);
        assert!(
            ub2.0 == 0 && ub2.1 == 0 && ub2.2 == Error::Value_Too_Large,
            "decode_uleb128_byte(0x00, {}, 0): got {}, {}, {:?}",
            offset,
            ub2.0,
            ub2.1,
            ub2.2
        );
        let ib2 = decode_ileb128_byte(0x00, offset, 0);
        assert!(
            ib2.0 == 0 && ib2.1 == 0 && ib2.2 == Error::Value_Too_Large,
            "decode_ileb128_byte(0x00, {}, 0): got {}, {}, {:?}",
            offset,
            ib2.0,
            ib2.1,
            ib2.2
        );
        offset += 1;
    }
}

#[test]
fn leb128_non_minimal_encodings() {
    struct Vector {
        encoded: &'static [u8],
        unsigned: u128,
        signed: i128,
    }
    let vectors = [
        Vector {
            encoded: &[0x80, 0x00],
            unsigned: 0,
            signed: 0,
        },
        Vector {
            encoded: &[0x80, 0x80, 0x00],
            unsigned: 0,
            signed: 0,
        },
        Vector {
            encoded: &[0xff, 0x00],
            unsigned: 127,
            signed: 127,
        },
        Vector {
            encoded: &[0xff, 0x7f],
            unsigned: 0x3fff,
            signed: -1,
        },
        Vector {
            encoded: &[0xc0, 0x7f],
            unsigned: 0x3fc0,
            signed: -64,
        },
        Vector {
            encoded: &[0x81, 0x80, 0x00],
            unsigned: 1,
            signed: 1,
        },
    ];
    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let u = decode_uleb128_buffer(v.encoded);
        assert!(
            u.0 == v.unsigned && u.1 == v.encoded.len() && u.2 == Error::None,
            "decode_uleb128({:02x?}): got {}, {}, {:?}, want {}",
            v.encoded,
            u.0,
            u.1,
            u.2,
            v.unsigned
        );
        let s = decode_ileb128_buffer(v.encoded);
        assert!(
            s.0 == v.signed && s.1 == v.encoded.len() && s.2 == Error::None,
            "decode_ileb128({:02x?}): got {}, {}, {:?}, want {}",
            v.encoded,
            s.0,
            s.1,
            s.2,
            v.signed
        );
        i += 1;
    }
}

#[test]
fn leb128_stops_at_terminator() {
    let input = [0xe5u8, 0x8e, 0x26, 0xff, 0xff];
    let u = decode_uleb128_buffer(&input);
    assert!(
        u.0 == 624485 && u.1 == 3 && u.2 == Error::None,
        "decode_uleb128({:02x?}): got {}, {}, {:?}",
        input,
        u.0,
        u.1,
        u.2
    );

    let signed = [0xc0u8, 0xbb, 0x78, 0x80];
    let s = decode_ileb128_buffer(&signed);
    assert!(
        s.0 == -123456 && s.1 == 3 && s.2 == Error::None,
        "decode_ileb128({:02x?}): got {}, {}, {:?}",
        signed,
        s.0,
        s.1,
        s.2
    );
}

#[test]
fn leb128_encode_empty_buffer() {
    let mut empty: [u8; 0] = [];
    let u = encode_uleb128(&mut empty, 0);
    assert!(
        u.0 == 0 && u.1 == Error::Buffer_Too_Small,
        "encode_uleb128(nil, 0): got {}, {:?}",
        u.0,
        u.1
    );
    let s = encode_ileb128(&mut empty, 0);
    assert!(
        s.0 == 0 && s.1 == Error::Buffer_Too_Small,
        "encode_ileb128(nil, 0): got {}, {:?}",
        s.0,
        s.1
    );
}

#[test]
fn leb128_doc_example() {
    let mut buf = [0u8; LEB128_MAX_BYTES];
    let value: u128 = 42;
    let enc = encode_uleb128(&mut buf, value);
    assert!(enc.0 == 1 && enc.1 == Error::None, "doc encode");
    let dec = decode_uleb128_buffer(&buf);
    assert!(
        dec.0 == value && dec.1 == enc.0 && dec.2 == Error::None,
        "doc decode"
    );
}
