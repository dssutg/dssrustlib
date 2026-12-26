use crate::hash;
use crate::io;
use crate::legacy;
use crate::time;
use crate::time::Time;
use crate::Algorithm;
use crate::Identifier;
use crate::Namespace_DNS;
use crate::Namespace_OID;
use crate::Namespace_URL;
use crate::Namespace_X500;
use crate::Read_Error;
use crate::Variant_Type;
use crate::EXPECTED_LENGTH;
use crate::VARIANT_BYTE_INDEX;

const GREGORIAN_TO_UNIX_OFFSET: i128 = 0x01B21DD213814000;

const RFC_TIME: Time = Time {
    _nsec: 1_645_557_742_000_000_000,
};
const RFC_TIMESTAMP: u64 = 0x01EC_9414_C232_AB00;
const RFC_NODE: [u8; 6] = [0x9F, 0x6B, 0xDE, 0xCE, 0xD8, 0x46];

struct Stingy_Writer {
    sb: String,
    per_call: usize,
    err: Option<io::Error>,
}

impl io::Writer for Stingy_Writer {
    fn write(&mut self, p: &[u8]) -> (usize, Result<(), io::Error>) {
        let mut k = p.len();
        if k > self.per_call {
            k = self.per_call;
        }
        let mut i: usize = 0;
        while i < k {
            self.sb.push(p[i] as char);
            i += 1;
        }
        match self.err {
            Some(err) => return (k, Err(err)),
            None => return (k, Ok(())),
        }
    }
}

#[allow(clippy::manual_range_contains)]
fn lower(s: &mut [u8]) {
    let mut i: usize = 0;
    while i < s.len() {
        let c = s[i];
        if c >= b'A' && c <= b'F' {
            s[i] = c + (b'a' - b'A');
        }
        i += 1;
    }
    return;
}

#[test]
fn test_version_and_variant() {
    let v1 = crate::generate_v1(0, None, None);
    let v3 = legacy::generate_v3(Namespace_DNS, "");
    let v4 = crate::generate_v4();
    let v5 = legacy::generate_v5(Namespace_DNS, "");
    let v6 = crate::generate_v6(None, None, None);
    let v7 = crate::generate_v7(None);

    let v8_array_bytes: [u8; 16] = [0xff; 16];
    let v8_int = crate::stamp_v8_int(u128::MAX);
    let v8_array = crate::stamp_v8_array(v8_array_bytes);
    let v8_slice = crate::stamp_v8(&v8_array_bytes[..]);
    let v8_hash = crate::generate_v8_hash(Namespace_DNS, "", Algorithm::SHA512);

    assert!(
        crate::version(v1) == 1 && crate::variant(v1) == Variant_Type::RFC_4122,
        "v1: version {}, variant {:?}",
        crate::version(v1),
        crate::variant(v1)
    );
    assert!(
        crate::version(v3) == 3 && crate::variant(v3) == Variant_Type::RFC_4122,
        "v3: version {}, variant {:?}",
        crate::version(v3),
        crate::variant(v3)
    );
    assert!(
        crate::version(v4) == 4 && crate::variant(v4) == Variant_Type::RFC_4122,
        "v4: version {}, variant {:?}",
        crate::version(v4),
        crate::variant(v4)
    );
    assert!(
        crate::version(v5) == 5 && crate::variant(v5) == Variant_Type::RFC_4122,
        "v5: version {}, variant {:?}",
        crate::version(v5),
        crate::variant(v5)
    );
    assert!(
        crate::version(v6) == 6 && crate::variant(v6) == Variant_Type::RFC_4122,
        "v6: version {}, variant {:?}",
        crate::version(v6),
        crate::variant(v6)
    );
    assert!(
        crate::version(v7) == 7 && crate::variant(v7) == Variant_Type::RFC_4122,
        "v7: version {}, variant {:?}",
        crate::version(v7),
        crate::variant(v7)
    );
    assert!(
        crate::version(v8_int) == 8 && crate::variant(v8_int) == Variant_Type::RFC_4122,
        "v8 int: version {}, variant {:?}",
        crate::version(v8_int),
        crate::variant(v8_int)
    );
    assert!(
        crate::version(v8_array) == 8 && crate::variant(v8_array) == Variant_Type::RFC_4122,
        "v8 array: version {}, variant {:?}",
        crate::version(v8_array),
        crate::variant(v8_array)
    );
    assert!(
        crate::version(v8_slice) == 8 && crate::variant(v8_slice) == Variant_Type::RFC_4122,
        "v8 slice: version {}, variant {:?}",
        crate::version(v8_slice),
        crate::variant(v8_slice)
    );
    assert!(
        crate::version(v8_hash) == 8 && crate::variant(v8_hash) == Variant_Type::RFC_4122,
        "v8 hash: version {}, variant {:?}",
        crate::version(v8_hash),
        crate::variant(v8_hash)
    );
    return;
}

#[test]
fn test_timestamps() {
    let n: i64 = i64::MAX;
    let max_time = Time { _nsec: n };
    let mac: [u8; 6] = [0u8; 6];

    let v1 = crate::generate_v1(0, Some(mac), Some(max_time));
    let v6 = crate::generate_v6(Some(0), Some(mac), Some(max_time));
    let v7 = crate::generate_v7_basic(Some(max_time));
    let v7_counter = crate::generate_v7_with_counter(0, Some(max_time));

    let v1_result = crate::time_v1(v1);
    let v6_result = crate::time_v6(v6);
    let v7_result = crate::time_v7(v7);
    let v7_counter_result = crate::time_v7(v7_counter);
    let v1_time = v1_result.0;
    let v6_time = v6_result.0;
    let v7_time = v7_result.0;
    let v7_counter_time = v7_counter_result.0;

    let max_time_hns_resolution = Time {
        _nsec: n / 100 * 100,
    };
    let max_time_ms_resolution = Time {
        _nsec: n / 1_000_000 * 1_000_000,
    };

    assert!(
        time::diff(max_time_hns_resolution, v1_time) == 0,
        "v1 UUID timestamp is invalid, expected {:?}, got {:?}",
        max_time_hns_resolution,
        v1_time
    );
    assert!(
        time::diff(max_time_hns_resolution, v6_time) == 0,
        "v6 UUID timestamp is invalid, expected {:?}, got {:?}",
        max_time_hns_resolution,
        v6_time
    );
    assert!(
        time::diff(max_time_ms_resolution, v7_time) == 0,
        "v7 UUID timestamp is invalid, expected {:?}, got {:?}",
        max_time_ms_resolution,
        v7_time
    );
    assert!(
        time::diff(max_time_ms_resolution, v7_counter_time) == 0,
        "v7 UUID (with counter) timestamp is invalid, expected {:?}, got {:?}",
        max_time_ms_resolution,
        v7_counter_time
    );
    return;
}

#[test]
fn test_v8_hash_implementation() {
    let id = crate::generate_v8_hash(Namespace_DNS, "www.example.com", Algorithm::SHA256);
    let id_str = crate::to_string_allocated(id);
    assert!(
        id_str == "5c146b14-3c52-8afd-938a-375d0df1fbf6",
        "v8 SHA-256 RFC example: got {}, want 5c146b14-3c52-8afd-938a-375d0df1fbf6",
        id_str
    );
    return;
}

#[test]
fn test_legacy_namespaced_uuids() {
    const TEST_NAME: &str = "0123456789ABCDEF0123456789ABCDEF";
    struct Expected_Result {
        namespace: Identifier,
        v3: &'static str,
        v5: &'static str,
    }
    let expected: [Expected_Result; 4] = [
        Expected_Result {
            namespace: Namespace_DNS,
            v3: "80147f37-36db-3b82-b78f-810c3c6504ba",
            v5: "18394c41-13a2-593f-abf2-a63e163c2860",
        },
        Expected_Result {
            namespace: Namespace_URL,
            v3: "8136789b-8e16-3fbd-800b-1587e2f22521",
            v5: "07337422-eb77-5fd3-99af-c7f59e641e13",
        },
        Expected_Result {
            namespace: Namespace_OID,
            v3: "adbb95bc-ea50-3226-9a75-20c34a6030f8",
            v5: "24db9b0f-70b8-53c4-a301-f695ce17276d",
        },
        Expected_Result {
            namespace: Namespace_X500,
            v3: "a8965ad1-0e54-3d65-b933-8b7cca8e8313",
            v5: "3012bf2d-fac4-5187-9825-493e6636b936",
        },
    ];

    let mut i: usize = 0;
    while i < expected.len() {
        let item = &expected[i];
        let v3 = legacy::generate_v3(item.namespace, TEST_NAME);
        let v5 = legacy::generate_v5(item.namespace, TEST_NAME);
        let v3_str = crate::to_string_allocated(v3);
        let v5_str = crate::to_string_allocated(v5);
        assert!(
            v3_str == item.v3,
            "v3 namespace {}: got {}, want {}",
            i,
            v3_str,
            item.v3
        );
        assert!(
            v5_str == item.v5,
            "v5 namespace {}: got {}, want {}",
            i,
            v5_str,
            item.v5
        );
        i += 1;
    }
    return;
}

#[test]
fn test_v1() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);

    const CLOCK: u16 = 0x3A1A;
    let mac: [u8; 6] = [0xFF, 0x10, 0xAA, 0x55, 0x01, 0xFF];

    let v1_a = crate::generate_v1(CLOCK, Some(mac), Some(point_a));
    let v1_b = crate::generate_v1(CLOCK, Some(mac), Some(point_b));
    let v1_c = crate::generate_v1(CLOCK, Some(mac), Some(point_c));

    assert!(
        crate::clock_seq(v1_a) == CLOCK,
        "clock sequence: got {}, want {}",
        crate::clock_seq(v1_a),
        CLOCK
    );

    let extracted_mac = crate::node(v1_a);
    let mut i: usize = 0;
    while i < mac.len() {
        assert!(
            mac[i] == extracted_mac[i],
            "node byte {}: got {:02x}, want {:02x}",
            i,
            extracted_mac[i],
            mac[i]
        );
        i += 1;
    }

    let time_a_result = crate::time_v1(v1_a);
    let time_b_result = crate::time_v1(v1_b);
    let time_c_result = crate::time_v1(v1_c);
    let time_a = time_a_result.0;
    let time_b = time_b_result.0;
    let time_c = time_c_result.0;

    assert!(
        time::diff(time_a, time_b) > 0,
        "The time on the later-generated v1 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_b, time_c) > 0,
        "The time on the later-generated v1 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_a, time_c) > 0,
        "The time on the later-generated v1 UUID is earlier than its successor."
    );
    return;
}

#[test]
fn test_v6() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);

    const CLOCK: u16 = 0x3A1A;
    let mac: [u8; 6] = [0xFF, 0x10, 0xAA, 0x55, 0x01, 0xFF];

    let v6_a = crate::generate_v6(Some(CLOCK), Some(mac), Some(point_a));
    let v6_b = crate::generate_v6(Some(CLOCK), Some(mac), Some(point_b));
    let v6_c = crate::generate_v6(Some(CLOCK), Some(mac), Some(point_c));

    assert!(
        crate::clock_seq(v6_a) == CLOCK,
        "clock sequence: got {}, want {}",
        crate::clock_seq(v6_a),
        CLOCK
    );

    let extracted_mac = crate::node(v6_a);
    let mut i: usize = 0;
    while i < mac.len() {
        assert!(
            mac[i] == extracted_mac[i],
            "node byte {}: got {:02x}, want {:02x}",
            i,
            extracted_mac[i],
            mac[i]
        );
        i += 1;
    }

    let time_a_result = crate::time_v6(v6_a);
    let time_b_result = crate::time_v6(v6_b);
    let time_c_result = crate::time_v6(v6_c);
    let time_a = time_a_result.0;
    let time_b = time_b_result.0;
    let time_c = time_c_result.0;

    assert!(
        time::diff(time_a, time_b) > 0,
        "The time on the later-generated v6 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_b, time_c) > 0,
        "The time on the later-generated v6 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_a, time_c) > 0,
        "The time on the later-generated v6 UUID is earlier than its successor."
    );
    return;
}

#[test]
fn test_v7() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);

    let v7_a = crate::generate_v7_basic(Some(point_a));
    let v7_b = crate::generate_v7_basic(Some(point_b));
    let v7_c = crate::generate_v7_basic(Some(point_c));

    let time_a_result = crate::time_v7(v7_a);
    let time_b_result = crate::time_v7(v7_b);
    let time_c_result = crate::time_v7(v7_c);
    let time_a = time_a_result.0;
    let time_b = time_b_result.0;
    let time_c = time_c_result.0;

    assert!(
        time::diff(time_a, time_b) > 0,
        "The time on the later-generated v7 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_b, time_c) > 0,
        "The time on the later-generated v7 UUID is earlier than its successor."
    );
    assert!(
        time::diff(time_a, time_c) > 0,
        "The time on the later-generated v7 UUID is earlier than its successor."
    );

    let v7_with_counter = crate::generate_v7_with_counter(0x555, None);
    assert!(
        crate::counter_v7(v7_with_counter) == 0x555,
        "v7 counter: got {:x}, want 555",
        crate::counter_v7(v7_with_counter)
    );
    return;
}

// Version 1 UUIDs deliberately do not sort by time.
#[test]
fn test_sorting_v1() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);
    let point_d = time::unix(397, 0);
    let point_e = time::unix(399, 0);

    let mac: [u8; 6] = [0u8; 6];
    let v1_a = crate::generate_v1(0, Some(mac), Some(point_a));
    let v1_b = crate::generate_v1(0, Some(mac), Some(point_b));
    let v1_c = crate::generate_v1(0, Some(mac), Some(point_c));
    let v1_d = crate::generate_v1(0, Some(mac), Some(point_d));
    let v1_e = crate::generate_v1(0, Some(mac), Some(point_e));

    let mut sort_test: [u128; 5] = [
        u128::from_be_bytes(v1_e),
        u128::from_be_bytes(v1_a),
        u128::from_be_bytes(v1_d),
        u128::from_be_bytes(v1_b),
        u128::from_be_bytes(v1_c),
    ];
    sort_test.sort();

    assert!(
        sort_test[0] != u128::from_be_bytes(v1_a),
        "v1 UUIDs are sorting by time, despite this not being possible."
    );
    assert!(
        sort_test[1] != u128::from_be_bytes(v1_b),
        "v1 UUIDs are sorting by time, despite this not being possible."
    );
    assert!(
        sort_test[2] != u128::from_be_bytes(v1_c),
        "v1 UUIDs are sorting by time, despite this not being possible."
    );
    assert!(
        sort_test[3] != u128::from_be_bytes(v1_d),
        "v1 UUIDs are sorting by time, despite this not being possible."
    );
    assert!(
        sort_test[4] != u128::from_be_bytes(v1_e),
        "v1 UUIDs are sorting by time, despite this not being possible."
    );
    return;
}

#[test]
fn test_sorting_v6() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);
    let point_d = time::unix(7, 0);
    let point_e = time::unix(11, 0);

    let mac: [u8; 6] = [0u8; 6];
    let v6_a = crate::generate_v6(Some(0), Some(mac), Some(point_a));
    let v6_b = crate::generate_v6(Some(0), Some(mac), Some(point_b));
    let v6_c = crate::generate_v6(Some(0), Some(mac), Some(point_c));
    let v6_d = crate::generate_v6(Some(0), Some(mac), Some(point_d));
    let v6_e = crate::generate_v6(Some(0), Some(mac), Some(point_e));

    let mut sort_test: [u128; 5] = [
        u128::from_be_bytes(v6_e),
        u128::from_be_bytes(v6_a),
        u128::from_be_bytes(v6_d),
        u128::from_be_bytes(v6_b),
        u128::from_be_bytes(v6_c),
    ];
    sort_test.sort();

    assert!(
        sort_test[0] < sort_test[1],
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[1] < sort_test[2],
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[2] < sort_test[3],
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[3] < sort_test[4],
        "v6 UUIDs are failing to sort properly."
    );

    assert!(
        sort_test[0] == u128::from_be_bytes(v6_a),
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[1] == u128::from_be_bytes(v6_b),
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[2] == u128::from_be_bytes(v6_c),
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[3] == u128::from_be_bytes(v6_d),
        "v6 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[4] == u128::from_be_bytes(v6_e),
        "v6 UUIDs are failing to sort properly."
    );
    return;
}

#[test]
fn test_sorting_v7() {
    let point_a = time::unix(1, 0);
    let point_b = time::unix(3, 0);
    let point_c = time::unix(5, 0);
    let point_d = time::unix(7, 0);
    let point_e = time::unix(11, 0);

    let v7_a = crate::generate_v7_basic(Some(point_a));
    let v7_b = crate::generate_v7_basic(Some(point_b));
    let v7_c = crate::generate_v7_basic(Some(point_c));
    let v7_d = crate::generate_v7_basic(Some(point_d));
    let v7_e = crate::generate_v7_basic(Some(point_e));

    let mut sort_test: [u128; 5] = [
        u128::from_be_bytes(v7_e),
        u128::from_be_bytes(v7_a),
        u128::from_be_bytes(v7_d),
        u128::from_be_bytes(v7_b),
        u128::from_be_bytes(v7_c),
    ];
    sort_test.sort();

    assert!(
        sort_test[0] < sort_test[1],
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[1] < sort_test[2],
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[2] < sort_test[3],
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[3] < sort_test[4],
        "v7 UUIDs are failing to sort properly."
    );

    assert!(
        sort_test[0] == u128::from_be_bytes(v7_a),
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[1] == u128::from_be_bytes(v7_b),
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[2] == u128::from_be_bytes(v7_c),
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[3] == u128::from_be_bytes(v7_d),
        "v7 UUIDs are failing to sort properly."
    );
    assert!(
        sort_test[4] == u128::from_be_bytes(v7_e),
        "v7 UUIDs are failing to sort properly."
    );
    return;
}

#[test]
fn test_writing() {
    let mut id: Identifier = [0u8; 16];
    let mut i: usize = 0;
    while i < id.len() {
        id[i] = i as u8;
        i += 1;
    }

    let mut buf = [0u8; EXPECTED_LENGTH];
    let s_alloc = crate::to_string_allocated(id);
    let s_buf = crate::to_string_buffer(id, &mut buf);
    let s_alias = crate::to_string(id);

    assert!(
        s_alloc == "00010203-0405-0607-0809-0a0b0c0d0e0f",
        "to_string_allocated: got {}, want 00010203-0405-0607-0809-0a0b0c0d0e0f",
        s_alloc
    );
    assert!(
        s_buf == "00010203-0405-0607-0809-0a0b0c0d0e0f",
        "to_string_buffer: got {}, want 00010203-0405-0607-0809-0a0b0c0d0e0f",
        s_buf
    );
    assert!(
        s_alias == "00010203-0405-0607-0809-0a0b0c0d0e0f",
        "to_string: got {}, want 00010203-0405-0607-0809-0a0b0c0d0e0f",
        s_alias
    );
    return;
}

#[test]
fn test_reading() {
    let result = crate::read("00010203-0405-0607-0809-0a0b0c0d0e0f");
    let id = result.0;
    let err = result.1;
    assert!(
        err == Read_Error::None,
        "read valid UUID: got {:?}, want None",
        err
    );

    let mut i: usize = 0;
    while i < id.len() {
        assert!(
            id[i] == i as u8,
            "read byte {}: got {:02x}, want {:02x}",
            i,
            id[i],
            i
        );
        i += 1;
    }
    return;
}

#[test]
fn test_reading_errors() {
    let bad_separator = "|.......@....@....@....@............";
    let separator_result = crate::read(bad_separator);
    assert!(
        separator_result.1 == Read_Error::Invalid_Separator,
        "separators: got {:?}, want Invalid_Separator",
        separator_result.1
    );

    let bad_hex = "|.......-....-....-....-............";
    let hex_result = crate::read(bad_hex);
    assert!(
        hex_result.1 == Read_Error::Invalid_Hexadecimal,
        "hex digits: got {:?}, want Invalid_Hexadecimal",
        hex_result.1
    );

    let short_one = ".......-....-....-....-............";
    let short_result = crate::read(short_one);
    assert!(
        short_result.1 == Read_Error::Invalid_Length,
        "short length: got {:?}, want Invalid_Length",
        short_result.1
    );

    let long_pipe = "|.......-....-....-....-............|";
    let long_pipe_result = crate::read(long_pipe);
    assert!(
        long_pipe_result.1 == Read_Error::Invalid_Length,
        "piped length: got {:?}, want Invalid_Length",
        long_pipe_result.1
    );

    let trailing = "00000000-0000-0000-0000-0000000000001";
    let trailing_result = crate::read(trailing);
    assert!(
        trailing_result.1 == Read_Error::Invalid_Length,
        "trailing digit: got {:?}, want Invalid_Length",
        trailing_result.1
    );

    let flat = "00000000000000000000000000000000";
    let flat_result = crate::read(flat);
    assert!(
        flat_result.1 == Read_Error::Invalid_Length,
        "no separators: got {:?}, want Invalid_Length",
        flat_result.1
    );

    let ok_string = "00000000-0000-0000-0000-000000000000";
    let ok_result = crate::read(ok_string);
    assert!(
        ok_result.1 == Read_Error::None,
        "valid nil UUID: got {:?}, want None",
        ok_result.1
    );
    return;
}

#[test]
fn test_fix_v1_rfc_layout() {
    let mut buf = [0u8; EXPECTED_LENGTH];
    let generated = crate::generate_v1(0x33C8, Some(RFC_NODE), Some(RFC_TIME));
    let text = crate::to_string_buffer(generated, &mut buf);
    assert!(
        text == "c232ab00-9414-11ec-b3c8-9f6bdeced846",
        "RFC 9562 A.1 v1: got {}, want c232ab00-9414-11ec-b3c8-9f6bdeced846",
        text
    );

    let read_result = crate::read("C232AB00-9414-11EC-B3C8-9F6BDECED846");
    let id = read_result.0;
    let err = read_result.1;
    assert!(err == Read_Error::None, "read uppercase: got {:?}", err);
    assert!(
        crate::raw_time_v1(id) == RFC_TIMESTAMP,
        "raw_time_v1: got {:x}, want {:x}",
        crate::raw_time_v1(id),
        RFC_TIMESTAMP
    );
    let time_result = crate::time_v1(id);
    let got = time_result.0;
    let ok = time_result.1;
    assert!(
        ok && got == RFC_TIME,
        "time_v1 of RFC 9562 A.1: got {:?}, ok {}, want {:?}",
        got,
        ok,
        RFC_TIME
    );
    assert!(
        crate::clock_seq(id) == 0x33C8,
        "clock_seq: got {:x}, want 33c8",
        crate::clock_seq(id)
    );
    assert!(
        crate::node(id) == RFC_NODE,
        "node: got {:?}, want {:?}",
        crate::node(id),
        RFC_NODE
    );
    return;
}

#[test]
fn test_fix_random_node_multicast_bit() {
    let mut i: usize = 0;
    while i < 1000 {
        let v1 = crate::generate_v1(0, None, None);
        let v6 = crate::generate_v6(None, None, None);
        let v1_node = crate::node(v1);
        let v6_node = crate::node(v6);
        assert!(
            v1_node[0] & 1 == 1,
            "v1 random node without the multicast bit: {:02x?}",
            v1
        );
        assert!(
            v6_node[0] & 1 == 1,
            "v6 random node without the multicast bit: {:02x?}",
            v6
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fix_times_before_1970() {
    struct Case {
        ns: i64,
        want: i64,
    }
    let cases: [Case; 6] = [
        Case { ns: -1, want: -100 },
        Case {
            ns: -100,
            want: -100,
        },
        Case {
            ns: -101,
            want: -200,
        },
        Case {
            ns: -150,
            want: -200,
        },
        Case {
            ns: -200,
            want: -200,
        },
        Case {
            ns: -201,
            want: -300,
        },
    ];
    let node: [u8; 6] = [0u8; 6];
    let mut i: usize = 0;
    while i < cases.len() {
        let case = &cases[i];
        let when = Time { _nsec: case.ns };
        let v1 = crate::generate_v1(0, Some(node), Some(when));
        let v6 = crate::generate_v6(Some(0), Some(node), Some(when));
        let want_raw = (GREGORIAN_TO_UNIX_OFFSET + (case.want / 100) as i128) as u64;
        assert!(
            crate::raw_time_v1(v1) == want_raw,
            "v1 at {} ns: raw {:x}, want {:x}",
            case.ns,
            crate::raw_time_v1(v1),
            want_raw
        );
        assert!(
            crate::raw_time_v6(v6) == want_raw,
            "v6 at {} ns: raw {:x}, want {:x}",
            case.ns,
            crate::raw_time_v6(v6),
            want_raw
        );
        let back1_result = crate::time_v1(v1);
        let back6_result = crate::time_v6(v6);
        assert!(
            back1_result.1 && back1_result.0._nsec == case.want,
            "v1 at {} ns reads back as {}",
            case.ns,
            back1_result.0._nsec
        );
        assert!(
            back6_result.1 && back6_result.0._nsec == case.want,
            "v6 at {} ns reads back as {}",
            case.ns,
            back6_result.0._nsec
        );
        i += 1;
    }
    return;
}

#[test]
#[should_panic(
    expected = "The version 7 UUID timestamp counts milliseconds since 1970-01-01, therefore no time before then."
)]
fn test_fix_v7_before_1970() {
    let _ = crate::generate_v7_basic(Some(Time { _nsec: -1 }));
    return;
}

#[test]
#[should_panic(
    expected = "The version 7 UUID timestamp counts milliseconds since 1970-01-01, therefore no time before then."
)]
fn test_fix_v7_with_counter_before_1970() {
    let _ = crate::generate_v7_with_counter(0, Some(Time { _nsec: -1_000_000 }));
    return;
}

#[test]
fn test_fix_times_out_of_range() {
    struct Case {
        id: &'static str,
        raw: u64,
        version: u32,
    }
    let cases: [Case; 5] = [
        Case {
            id: "ffffffff-ffff-1fff-bfff-ffffffffffff",
            raw: (1u64 << 60) - 1,
            version: 1,
        },
        Case {
            id: "00000000-0000-1000-8000-000000000000",
            raw: 0,
            version: 1,
        },
        Case {
            id: "ffffffff-ffff-6fff-bfff-ffffffffffff",
            raw: (1u64 << 60) - 1,
            version: 6,
        },
        Case {
            id: "00000000-0000-6000-8000-000000000000",
            raw: 0,
            version: 6,
        },
        Case {
            id: "ffffffff-ffff-7fff-bfff-ffffffffffff",
            raw: (1u64 << 48) - 1,
            version: 7,
        },
    ];

    let mut i: usize = 0;
    while i < cases.len() {
        let case = &cases[i];
        let read_result = crate::read(case.id);
        let id = read_result.0;
        let err = read_result.1;
        assert!(err == Read_Error::None, "read({}): {:?}", case.id, err);
        let got: Time;
        let ok: bool;
        let raw: u64;
        match case.version {
            1 => {
                let result = crate::time_v1(id);
                got = result.0;
                ok = result.1;
                raw = crate::raw_time_v1(id);
            }
            6 => {
                let result = crate::time_v6(id);
                got = result.0;
                ok = result.1;
                raw = crate::raw_time_v6(id);
            }
            7 => {
                let result = crate::time_v7(id);
                got = result.0;
                ok = result.1;
                raw = crate::raw_time_v7(id);
            }
            _ => panic!("unexpected version {}", case.version),
        }
        assert!(
            !ok && got == Time { _nsec: 0 },
            "time_v{}: got {:?}, {}",
            case.version,
            got,
            ok
        );
        assert!(
            raw == case.raw,
            "raw_time_v{}: got {:x}, want {:x}",
            case.version,
            raw,
            case.raw
        );
        i += 1;
    }

    let node: [u8; 6] = [0u8; 6];
    let earliest = crate::generate_v1(0, Some(node), Some(Time { _nsec: i64::MIN }));
    let earliest_result = crate::time_v1(earliest);
    assert!(
        !earliest_result.1 && earliest_result.0 == Time { _nsec: 0 },
        "time_v1 of the earliest time.Time, floored: {:?}, {}",
        earliest_result.0,
        earliest_result.1
    );
    let whole = crate::generate_v1(
        0,
        Some(node),
        Some(Time {
            _nsec: i64::MIN + 8,
        }),
    );
    let whole_result = crate::time_v1(whole);
    assert!(
        whole_result.1 && whole_result.0._nsec == i64::MIN + 8,
        "time_v1 of the earliest whole interval: {:?}, {}",
        whole_result.0,
        whole_result.1
    );

    let in_range_ms = (i64::MAX / 1_000_000) as u128;
    let in_range: Identifier = (in_range_ms << 80).to_be_bytes();
    let in_range_result = crate::time_v7(in_range);
    assert!(
        in_range_result.1 && in_range_result.0._nsec == i64::MAX / 1_000_000 * 1_000_000,
        "time_v7 of the last millisecond time.Time holds: {:?}, {}",
        in_range_result.0,
        in_range_result.1
    );

    let past_ms = in_range_ms + 1;
    let past: Identifier = (past_ms << 80).to_be_bytes();
    let past_result = crate::time_v7(past);
    assert!(
        !past_result.1 && past_result.0 == Time { _nsec: 0 },
        "time_v7 past time.Time: {:?}, {}",
        past_result.0,
        past_result.1
    );
    return;
}

#[test]
fn test_fix_stamp_v8_short_slices() {
    let mut buf = [0u8; EXPECTED_LENGTH];
    let empty = crate::stamp_v8_slice(&[]);
    let empty_text = crate::to_string_buffer(empty, &mut buf);
    assert!(
        empty_text == "00000000-0000-8000-8000-000000000000",
        "empty slice stamp: got {}, want 00000000-0000-8000-8000-000000000000",
        empty_text
    );

    let short = crate::stamp_v8_slice(&[1, 2, 3]);
    let short_text = crate::to_string_buffer(short, &mut buf);
    assert!(
        short_text == "01020300-0000-8000-8000-000000000000",
        "short slice stamp: got {}, want 01020300-0000-8000-8000-000000000000",
        short_text
    );
    return;
}

#[test]
fn test_fix_variant_every_value() {
    let mut value: u32 = 0;
    while value < 256 {
        let byte = value as u8;
        let mut id: Identifier = [0u8; 16];
        id[VARIANT_BYTE_INDEX] = byte;
        let want: Variant_Type = if byte >> 7 == 0b0 {
            Variant_Type::Reserved_Apollo_NCS
        } else if byte >> 6 == 0b10 {
            Variant_Type::RFC_4122
        } else if byte >> 5 == 0b110 {
            Variant_Type::Reserved_Microsoft_COM
        } else {
            Variant_Type::Reserved_Future
        };
        let got = crate::variant(id);
        assert!(
            got == want,
            "variant of octet 8 = {:02x}: {:?}, want {:?}",
            byte,
            got,
            want
        );
        value += 1;
    }
    let all_ones: Identifier = [0xff; 16];
    assert!(
        crate::variant(all_ones) == Variant_Type::Reserved_Future,
        "variant of max UUID: {:?}, want Reserved_Future",
        crate::variant(all_ones)
    );
    return;
}

#[test]
fn test_fix_write_errors() {
    struct Case {
        per_call: usize,
        err: Option<io::Error>,
        want_err: Option<io::Error>,
        want: &'static str,
    }
    let cases: [Case; 5] = [
        Case {
            per_call: 0,
            err: None,
            want_err: Some(io::Error::Short_Write),
            want: "",
        },
        Case {
            per_call: 0,
            err: Some(io::Error::EOF),
            want_err: Some(io::Error::EOF),
            want: "",
        },
        Case {
            per_call: 1,
            err: None,
            want_err: None,
            want: "00112233-4455-6677-8899-aabbccddeeff",
        },
        Case {
            per_call: 7,
            err: None,
            want_err: None,
            want: "00112233-4455-6677-8899-aabbccddeeff",
        },
        Case {
            per_call: 36,
            err: None,
            want_err: None,
            want: "00112233-4455-6677-8899-aabbccddeeff",
        },
    ];

    let read_result = crate::read("00112233-4455-6677-8899-aabbccddeeff");
    let id = read_result.0;

    let mut i: usize = 0;
    while i < cases.len() {
        let case = &cases[i];
        let mut writer = Stingy_Writer {
            sb: String::new(),
            per_call: case.per_call,
            err: case.err,
        };
        let got = crate::write(&mut writer, id);
        let matches = matches_result(got, case.want_err);
        assert!(
            matches && writer.sb == case.want,
            "write, {} bytes per call, {:?}: got {:?}, {:?}, want {:?}, {:?}",
            case.per_call,
            case.err,
            got,
            writer.sb,
            case.want_err,
            case.want
        );
        i += 1;
    }
    return;
}

#[allow(clippy::redundant_pattern_matching)]
fn matches_result(got: Result<(), io::Error>, want: Option<io::Error>) -> bool {
    return match got {
        Ok(()) => match want {
            Some(_) => false,
            None => true,
        },
        Err(err) => match want {
            None => false,
            Some(expected) => err == expected,
        },
    };
}

#[test]
fn test_review_rfc_vectors() {
    let mut buf = [0u8; EXPECTED_LENGTH];

    let v3 = legacy::generate_v3(Namespace_DNS, "www.example.com");
    let v3_text = crate::to_string_buffer(v3, &mut buf);
    assert!(
        v3_text == "5df41881-3aed-3515-88a7-2f4a814cf09e",
        "v3 www.example.com: got {}, want 5df41881-3aed-3515-88a7-2f4a814cf09e",
        v3_text
    );
    let v5 = legacy::generate_v5(Namespace_DNS, "www.example.com");
    let v5_text = crate::to_string_buffer(v5, &mut buf);
    assert!(
        v5_text == "2ed6657d-e927-568b-95e1-2665a8aea6a2",
        "v5 www.example.com: got {}, want 2ed6657d-e927-568b-95e1-2665a8aea6a2",
        v5_text
    );

    let v6 = crate::generate_v6(Some(0x33C8), Some(RFC_NODE), Some(RFC_TIME));
    let v6_text = crate::to_string_buffer(v6, &mut buf);
    assert!(
        v6_text == "1ec9414c-232a-6b00-b3c8-9f6bdeced846",
        "v6 RFC 9562 A.5: got {}, want 1ec9414c-232a-6b00-b3c8-9f6bdeced846",
        v6_text
    );
    assert!(
        crate::raw_time_v6(v6) == RFC_TIMESTAMP,
        "raw_time_v6: got {:x}, want {:x}",
        crate::raw_time_v6(v6),
        RFC_TIMESTAMP
    );
    let v6_time_result = crate::time_v6(v6);
    assert!(
        v6_time_result.1 && v6_time_result.0 == RFC_TIME,
        "time_v6 of RFC 9562 A.5: {:?}, {}",
        v6_time_result.0,
        v6_time_result.1
    );

    let v7_time = Time {
        _nsec: 0x017F22E279B0 * 1_000_000,
    };
    let v7 = crate::generate_v7_with_counter(0xCC3, Some(v7_time));
    let v7_text = crate::to_string_buffer(v7, &mut buf);
    assert!(
        &v7_text[..19] == "017f22e2-79b0-7cc3-",
        "v7 prefix: got {}, want 017f22e2-79b0-7cc3-",
        &v7_text[..19]
    );
    assert!(
        crate::variant(v7) == Variant_Type::RFC_4122,
        "v7 variant: got {:?}, want RFC_4122",
        crate::variant(v7)
    );

    let rfc_v7_result = crate::read("017F22E2-79B0-7CC3-98C4-DC0C0C07398F");
    let rfc_v7 = rfc_v7_result.0;
    let err = rfc_v7_result.1;
    assert!(err == Read_Error::None, "read RFC v7: got {:?}", err);
    assert!(
        crate::raw_time_v7(rfc_v7) == 0x017F22E279B0,
        "raw_time_v7: got {:x}, want 17f22e279b0",
        crate::raw_time_v7(rfc_v7)
    );
    assert!(
        crate::counter_v7(rfc_v7) == 0xCC3,
        "counter_v7: got {:x}, want cc3",
        crate::counter_v7(rfc_v7)
    );
    let rfc_v7_time_result = crate::time_v7(rfc_v7);
    assert!(
        rfc_v7_time_result.1 && rfc_v7_time_result.0 == v7_time,
        "time_v7 of RFC 9562 A.6: {:?}, {}",
        rfc_v7_time_result.0,
        rfc_v7_time_result.1
    );

    let v8 = crate::stamp_v8_int(0x2489E9AD2EE28E008EC932D5F69181C0);
    let v8_text = crate::to_string_buffer(v8, &mut buf);
    assert!(
        v8_text == "2489e9ad-2ee2-8e00-8ec9-32d5f69181c0",
        "stamp_v8_int: got {}, want 2489e9ad-2ee2-8e00-8ec9-32d5f69181c0",
        v8_text
    );
    return;
}

#[test]
fn test_review_nil_and_max() {
    struct Case {
        text: &'static str,
        id: Identifier,
    }
    let cases: [Case; 2] = [
        Case {
            text: "00000000-0000-0000-0000-000000000000",
            id: [0u8; 16],
        },
        Case {
            text: "ffffffff-ffff-ffff-ffff-ffffffffffff",
            id: [0xff; 16],
        },
    ];

    let mut i: usize = 0;
    while i < cases.len() {
        let case = &cases[i];
        let result = crate::read(case.text);
        let id = result.0;
        let err = result.1;
        assert!(
            err == Read_Error::None && id == case.id,
            "read({}): {:02x?}, {:?}",
            case.text,
            id,
            err
        );
        let mut buf = [0u8; EXPECTED_LENGTH];
        let got = crate::to_string_buffer(case.id, &mut buf);
        assert!(
            got == case.text,
            "to_string({}): got {}, want {}",
            case.text,
            got,
            case.text
        );
        i += 1;
    }
    return;
}

#[test]
fn test_review_read_every_byte_everywhere() {
    const VALID: &str = "0123abcd-4567-89EF-ABCD-0123456789ef";
    let source = VALID.as_bytes();

    let mut pos: usize = 0;
    while pos < source.len() {
        let separator = pos == 8 || pos == 13 || pos == 18 || pos == 23;
        let mut value: u32 = 0;
        while value < 256 {
            let byte = value as u8;
            let mut text = [0u8; EXPECTED_LENGTH];
            let mut i: usize = 0;
            while i < source.len() {
                text[i] = source[i];
                i += 1;
            }
            text[pos] = byte;
            let hex_digit = byte.is_ascii_hexdigit();

            let mut want_error = false;
            let mut want = Read_Error::None;
            if separator && byte != b'-' {
                want_error = true;
                want = Read_Error::Invalid_Separator;
            } else if !separator && !hex_digit {
                want_error = true;
                want = Read_Error::Invalid_Hexadecimal;
            }

            let result = crate::reading::read_bytes(&text[..]);
            let id = result.0;
            let err = result.1;
            if want_error {
                assert!(
                    err == want && id == [0u8; 16],
                    "read({:02x?}): {:02x?}, {:?}, want {:?}",
                    text,
                    id,
                    err,
                    want
                );
            } else {
                lower(&mut text);
                let mut buf = [0u8; EXPECTED_LENGTH];
                let got = crate::to_string_buffer(id, &mut buf);
                assert!(
                    err == Read_Error::None && got.as_bytes() == &text[..],
                    "read({:02x?}): {}, {:?}",
                    text,
                    got,
                    err
                );
            }
            value += 1;
        }
        pos += 1;
    }

    let length_cases: [&str; 3] = [
        "",
        "0123abcd-4567-89ef-abcd-0123456789e",
        "0123abcd-4567-89ef-abcd-0123456789eff",
    ];
    let mut j: usize = 0;
    while j < length_cases.len() {
        let result = crate::read(length_cases[j]);
        assert!(
            result.1 == Read_Error::Invalid_Length && result.0 == [0u8; 16],
            "read({}): {:02x?}, {:?}, want Invalid_Length",
            length_cases[j],
            result.0,
            result.1
        );
        j += 1;
    }

    let separator_first = crate::read("g123abcd_4567-89ef-abcd-0123456789ef");
    assert!(
        separator_first.1 == Read_Error::Invalid_Separator && separator_first.0 == [0u8; 16],
        "separators are checked before digits: {:?}",
        separator_first.1
    );
    return;
}

#[test]
fn test_review_to_string() {
    let read_result = crate::read("00112233-4455-6677-8899-aabbccddeeff");
    let id = read_result.0;
    let want = "00112233-4455-6677-8899-aabbccddeeff";

    let mut buf = [b'X'; 40];
    let got = crate::to_string_buffer(id, &mut buf);
    assert!(got == want, "to_string_buffer: got {}, want {}", got, want);
    assert!(
        got.as_ptr() == buf.as_ptr(),
        "to_string_buffer's result is not in the buffer"
    );
    assert!(
        &buf[EXPECTED_LENGTH..] == b"XXXX",
        "to_string_buffer wrote past EXPECTED_LENGTH"
    );

    let allocated = crate::to_string_allocated(id);
    assert!(
        allocated == want,
        "to_string_allocated: got {}, want {}",
        allocated,
        want
    );

    let mut writer = Stingy_Writer {
        sb: String::new(),
        per_call: usize::MAX,
        err: None,
    };
    crate::unsafe_write(&mut writer, id);
    assert!(
        writer.sb == want,
        "unsafe_write: got {}, want {}",
        writer.sb,
        want
    );
    return;
}

#[test]
fn test_review_clock_seq_and_node() {
    let mut c: u16 = 0;
    while c <= 0x3FFF {
        let node: [u8; 6] = [c as u8, (c >> 8) as u8, 0xA5, 0x5A, 0xFF, 0x00];
        let when = Time {
            _nsec: c as i64 * 1_000_000_000,
        };
        let v1 = crate::generate_v1(c, Some(node), Some(when));
        let v6 = crate::generate_v6(Some(c), Some(node), Some(when));
        let ids: [Identifier; 2] = [v1, v6];
        let mut i: usize = 0;
        while i < ids.len() {
            let id = ids[i];
            assert!(
                crate::clock_seq(id) == c && crate::node(id) == node,
                "clock sequence {:x}: {:02x?}",
                c,
                id
            );
            let want_version: usize = if i == 0 { 1 } else { 6 };
            assert!(
                crate::version(id) == want_version && crate::variant(id) == Variant_Type::RFC_4122,
                "version and variant at {:x}: {:02x?}",
                c,
                id
            );
            i += 1;
        }
        let back1_result = crate::time_v1(v1);
        let back6_result = crate::time_v6(v6);
        assert!(
            back1_result.1 && back6_result.1 && back1_result.0 == when && back6_result.0 == when,
            "time at {} s: {:?}, {:?}",
            c,
            back1_result.0,
            back6_result.0
        );
        if c == 0x3FFF {
            break;
        }
        c += 1;
    }
    return;
}

#[test]
fn test_review_counter_v7() {
    let when = Time {
        _nsec: 1_700_000_000_123 * 1_000_000,
    };
    let mut c: u16 = 0;
    while c <= 0x0FFF {
        let id = crate::generate_v7_with_counter(c, Some(when));
        let back_result = crate::time_v7(id);
        assert!(
            crate::counter_v7(id) == c && back_result.1 && back_result.0 == when,
            "counter {:x}: {:02x?}",
            c,
            id
        );
        assert!(
            crate::version(id) == 7 && crate::variant(id) == Variant_Type::RFC_4122,
            "version and variant: {:02x?}",
            id
        );
        if c == 0x0FFF {
            break;
        }
        c += 1;
    }
    return;
}

#[test]
fn test_review_v8_hash_every_algorithm() {
    let name = "www.example.com";
    let namespace = Namespace_DNS;
    let mut message = [0u8; 16 + 15];
    let mut i: usize = 0;
    while i < 16 {
        message[i] = namespace[i];
        i += 1;
    }
    let name_bytes = name.as_bytes();
    let mut j: usize = 0;
    while j < name_bytes.len() {
        message[16 + j] = name_bytes[j];
        j += 1;
    }

    let algorithms: [Algorithm; 18] = [
        Algorithm::BLAKE2B,
        Algorithm::BLAKE2S,
        Algorithm::SHA224,
        Algorithm::SHA256,
        Algorithm::SHA384,
        Algorithm::SHA512,
        Algorithm::SHA512_256,
        Algorithm::SHA3_224,
        Algorithm::SHA3_256,
        Algorithm::SHA3_384,
        Algorithm::SHA3_512,
        Algorithm::SM3,
        Algorithm::Legacy_KECCAK_224,
        Algorithm::Legacy_KECCAK_256,
        Algorithm::Legacy_KECCAK_384,
        Algorithm::Legacy_KECCAK_512,
        Algorithm::Insecure_MD5,
        Algorithm::Insecure_SHA1,
    ];

    let mut a: usize = 0;
    while a < algorithms.len() {
        let algorithm = algorithms[a];
        if hash::digest_size(algorithm) >= 16 {
            let mut digest = [0u8; hash::MAX_DIGEST_SIZE];
            let mut context = hash::empty_context();
            hash::init(&mut context, algorithm);
            hash::update(&mut context, &message[..]);
            hash::finalize(&mut context, &mut digest);
            let want = crate::stamp_v8_slice(&digest[..]);
            let got = crate::generate_v8_hash(Namespace_DNS, name, algorithm);
            assert!(
                got == want,
                "generate_v8_hash with {:?}: {:02x?}, want {:02x?}",
                algorithm,
                got,
                want
            );
            let got_bytes = crate::generate_v8_hash_bytes(Namespace_DNS, name_bytes, algorithm);
            assert!(
                got_bytes == want,
                "generate_v8_hash_bytes with {:?}: {:02x?}, want {:02x?}",
                algorithm,
                got_bytes,
                want
            );
        }
        a += 1;
    }
    return;
}
