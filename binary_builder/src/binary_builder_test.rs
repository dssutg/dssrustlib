// Port of binary_builder_test.rs — package-internal tests.
//
// The tracked allocator live-count assertions are dropped (Rust
// ownership frees the backing buffers); every other assertion is preserved.
// The original's `defer binary_builder_destroy(&b)` becomes an explicit destroy call
// at the end of each test. Helper procs that mirrored core:mem/core:slice
// (any_to_bytes, slice_to_bytes) are re-declared here, as the original test
// imported those packages itself.
use crate::*;
use std::ffi::CStr;
use std::mem::size_of;

// Test_Header mirrors the original test struct. #[repr(C)] keeps the byte layout
// well-defined for the raw-bytes append/comparisons.
#[repr(C)]
struct Test_Header {
    id: u32,
    version: u8,
}

// any_to_bytes mirrors core:mem's mem.any_to_bytes: raw bytes of a value.
fn any_to_bytes<T>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v as *const T as *const u8, size_of::<T>()) }
}

// slice_to_bytes mirrors core:slice's slice.to_bytes: raw bytes of a slice.
fn slice_to_bytes<T>(s: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(s.as_ptr() as *const u8, s.len() * size_of::<T>()) }
}

// (live_allocations — the tracked allocator helper — is dropped.)
#[test]
fn test_create_destroy_empty() {
    let mut b = binary_builder_create();
    assert!(
        binary_builder_offset(&b) == 0,
        "empty builder starts at offset 0"
    );
    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_string_offsets() {
    let mut b = binary_builder_create();

    let off1 = binary_builder_append_string(&mut b, "hello");
    let off2 = binary_builder_append_string(&mut b, " world");

    assert!(off1 == 0, "first append at offset 0");
    assert!(off2 == 5, "second append at offset 5");
    assert!(binary_builder_offset(&b) == 11, "total length 11");
    assert!(
        b.data[..] == *b"hello world",
        "data = {:?}",
        String::from_utf8_lossy(&b.data)
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_string_with_nil() {
    let mut b = binary_builder_create();

    let off = binary_builder_append_string_with_nil(&mut b, "abc");
    assert!(off == 0, "starts at offset 0");
    assert!(
        binary_builder_offset(&b) == 4,
        "length includes nil terminator"
    );
    assert!(b.data[..3] == *b"abc", "string bytes present");
    assert!(b.data[3] == 0, "trailing nil byte");

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_cstring() {
    let mut b = binary_builder_create();

    let off = binary_builder_append_cstring_with_nil(&mut b, c"abc");
    assert!(off == 0, "with_nil starts at offset 0");
    assert!(
        binary_builder_offset(&b) == 4,
        "with_nil includes terminator"
    );
    assert!(b.data[..3] == *b"abc", "with_nil string bytes present");
    assert!(b.data[3] == 0, "with_nil trailing nil byte");

    // A cstring pointing into a buffer with bytes after the NUL must stop there.
    let embedded_bytes: [u8; 8] = [b'k', b'e', b'y', 0, b'j', b'u', b'n', b'k'];
    let cstr = CStr::from_bytes_until_nul(&embedded_bytes).unwrap();
    let off = binary_builder_append_cstring(&mut b, cstr);
    assert!(off == 4, "append_cstring follows previous");
    assert!(b.data[4..7] == *b"key", "append_cstring stops at NUL");
    assert!(
        binary_builder_offset(&b) == 7,
        "append_cstring emits no terminator"
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_copy_cstring_at() {
    let mut b = binary_builder_create();

    binary_builder_reserve_bytes(&mut b, 8);
    binary_builder_copy_cstring_at(&mut b, c"ab", 3);
    let expected: [u8; 8] = [0, 0, 0, b'a', b'b', 0, 0, 0];
    assert!(b.data[..] == expected, "data = {:?}", b.data);

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_u32le_and_u64le() {
    let mut b = binary_builder_create();

    let off_u32 = binary_builder_append_u32le(&mut b, u32le(0x01020304));
    let off_u64 = binary_builder_append_u64le(&mut b, u64le(0x1122334455667788));

    assert!(off_u32 == 0, "u32 at offset 0");
    assert!(off_u64 == 4, "u64 at offset 4");
    assert!(binary_builder_offset(&b) == 12, "total 12 bytes");

    let expect_bytes: [u8; 12] = [
        0x04, 0x03, 0x02, 0x01, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11,
    ];
    assert!(b.data[..] == expect_bytes, "data = {:?}", b.data);

    binary_builder_destroy(&mut b);
}

#[test]
#[allow(unused_assignments)] // The original assigns `o` twice with the same discard behavior
fn test_append_integer_widths() {
    let mut b = binary_builder_create();

    let mut o = binary_builder_append_u8(&mut b, 0xAB);
    assert!(o == 0 && b.data[0] == 0xAB, "u8");

    o = binary_builder_append_i8(&mut b, -1);
    assert!(o == 1 && b.data[1] == 0xFF, "i8");

    o = binary_builder_append_u16le(&mut b, u16le(0x1122));
    assert!(o == 2 && b.data[2] == 0x22 && b.data[3] == 0x11, "u16le");

    o = binary_builder_append_i16le(&mut b, i16le(-2));
    assert!(o == 4 && b.data[4] == 0xFE && b.data[5] == 0xFF, "i16le");

    o = binary_builder_append_i32le(&mut b, i32le(0x01020304));
    assert!(o == 6, "i32le offset");
    let expect_i32: [u8; 4] = [0x04, 0x03, 0x02, 0x01];
    assert!(
        b.data[6..10] == expect_i32,
        "i32le bytes = {:?}",
        &b.data[6..10]
    );

    o = binary_builder_append_i64le(&mut b, i64le(0x1122334455667788));
    assert!(o == 10, "i64le offset");
    let expect_i64: [u8; 8] = [0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11];
    assert!(
        b.data[10..18] == expect_i64,
        "i64le bytes = {:?}",
        &b.data[10..18]
    );

    o = binary_builder_append_u32le(&mut b, u32le(0xAABBCCDD));
    o = binary_builder_append_u64le(&mut b, u64le(0x0102030405060708));
    assert!(o == 22, "u64le follows u32le");
    assert!(binary_builder_offset(&b) == 30, "total 30 bytes");
    let expect_tail: [u8; 12] = [
        0xDD, 0xCC, 0xBB, 0xAA, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01,
    ];
    assert!(
        b.data[18..] == expect_tail,
        "tail bytes = {:?}",
        &b.data[18..]
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_floats() {
    let mut b = binary_builder_create();

    let mut o = binary_builder_append_f32le(&mut b, f32le(1.5));
    assert!(o == 0, "f32le offset");
    let expect_f32: [u8; 4] = [0x00, 0x00, 0xC0, 0x3F];
    assert!(
        b.data[0..4] == expect_f32,
        "f32le bytes = {:?}",
        &b.data[0..4]
    );

    o = binary_builder_append_f64le(&mut b, f64le(1.5));
    assert!(o == 4, "f64le offset");
    let expect_f64: [u8; 8] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF8, 0x3F];
    assert!(
        b.data[4..12] == expect_f64,
        "f64le bytes = {:?}",
        &b.data[4..12]
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_bool() {
    let mut b = binary_builder_create();

    let o_true = binary_builder_append_bool(&mut b, true);
    let o_false = binary_builder_append_bool(&mut b, false);

    assert!(o_true == 0, "true at offset 0");
    assert!(o_false == 1, "false at offset 1");
    assert!(binary_builder_offset(&b) == 2, "one byte per bool");
    assert!(b.data[0] == 1 && b.data[1] == 0, "true=1, false=0");

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_struct_and_create_with_header() {
    // mem::zeroed mirrors mem.any_to_bytes determinism: padding bytes are zero.
    let mut hdr: Test_Header = unsafe { std::mem::zeroed() };
    hdr.id = 0xCAFEBABE;
    hdr.version = 3;
    let expected = any_to_bytes(&hdr);

    let mut b = binary_builder_create();
    binary_builder_append_struct(&mut b, &hdr);
    assert!(b.data[..] == *expected, "struct bytes = {:?}", b.data);

    let mut b2 = binary_builder_create_with_header(&hdr);
    assert!(
        b2.data[..] == *expected,
        "create_with_header prefixes the raw struct bytes"
    );
    assert!(
        binary_builder_offset(&b2) == size_of::<Test_Header>() as isize,
        "header offset"
    );

    let off = binary_builder_append_string(&mut b2, "body");
    assert!(
        off == size_of::<Test_Header>() as isize,
        "string follows header"
    );
    let mut expected_full = vec![0u8; expected.len() + 4];
    expected_full[..expected.len()].copy_from_slice(expected);
    expected_full[expected.len()..].copy_from_slice(b"body");
    assert!(b2.data[..] == expected_full[..], "full = {:?}", b2.data);

    binary_builder_destroy(&mut b);
    binary_builder_destroy(&mut b2);
}

#[test]
fn test_reserve_bytes_zeroed() {
    let mut b = binary_builder_create();

    let off = binary_builder_reserve_bytes(&mut b, 4);
    assert!(off == 0, "reserve returns current offset");
    assert!(binary_builder_offset(&b) == 4, "length grown by 4");
    let mut all_zero = true;
    for byte in &b.data {
        all_zero &= *byte == 0;
    }
    assert!(all_zero, "newly reserved bytes are zeroed");

    let off2 = binary_builder_append_u32le(&mut b, u32le(0xDEADBEEF));
    assert!(off2 == 4, "append continues after reserved region");

    binary_builder_destroy(&mut b);
}

#[test]
fn test_reserve_slice() {
    let mut b = binary_builder_create();

    let nums = [1u32, 2, 3];
    let off = binary_builder_reserve_slice(&mut b, &nums);
    assert!(off == 0, "reserve_slice returns current offset");
    assert!(
        binary_builder_offset(&b) == 12,
        "3 * u32 = 12 bytes reserved"
    );
    let mut all_zero = true;
    for byte in &b.data {
        all_zero &= *byte == 0;
    }
    assert!(all_zero, "reserved slice region is zeroed");

    binary_builder_destroy(&mut b);
}

#[test]
fn test_copy_slice_at() {
    let mut b = binary_builder_create();

    binary_builder_reserve_bytes(&mut b, 8);

    let nums = [0x1122u16, 0x3344];
    let copy_off: isize = 2;
    binary_builder_copy_slice_at(&mut b, &nums, copy_off);

    let expected: [u8; 8] = [0, 0, 0x22, 0x11, 0x44, 0x33, 0, 0];
    assert!(b.data[..] == expected, "data = {:?}", b.data);

    let partial = [0x0A0B0C0Du32];
    binary_builder_copy_slice_at(&mut b, &partial, 6);
    assert!(
        b.data[6] == 0x0D && b.data[7] == 0x0C,
        "copy truncates at the buffer end, no overflow"
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_append_bytes_and_slice() {
    let mut b = binary_builder_create();

    let off1 = binary_builder_append_bytes(&mut b, &[0xDE, 0xAD, 0xBE, 0xEF]);
    assert!(off1 == 0, "append_bytes at offset 0");
    assert!(binary_builder_offset(&b) == 4, "4 raw bytes appended");

    let nums = [0x1000u16, 0x2000, 0x3000];
    let expected = slice_to_bytes(&nums);
    let off2 = binary_builder_append_slice(&mut b, &nums);
    assert!(off2 == 4, "append_slice follows raw bytes");
    assert!(
        binary_builder_offset(&b) == 10,
        "3 * u16 = 6 bytes appended"
    );
    assert!(b.data[4..] == *expected, "slice bytes = {:?}", &b.data[4..]);

    binary_builder_destroy(&mut b);
}

#[test]
fn test_copy_string_at() {
    let mut b = binary_builder_create();

    let off = binary_builder_append_string(&mut b, "xxxxxxxxx");
    binary_builder_copy_string_at(&mut b, "abc", off);
    assert!(
        b.data[..] == *b"abcxxxxxx",
        "data = {:?}",
        String::from_utf8_lossy(&b.data)
    );
    assert!(
        binary_builder_offset(&b) == 9,
        "copy_string_at overwrites in place, does not grow"
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_clear() {
    let mut b = binary_builder_create();

    binary_builder_append_string_with_nil(&mut b, "junk");
    assert!(binary_builder_offset(&b) == 5, "built something first");

    binary_builder_clear(&mut b);
    assert!(binary_builder_offset(&b) == 0, "clear resets length to 0");
    assert!(b.data.capacity() >= 5, "clear keeps the backing buffer");

    let off = binary_builder_append_string(&mut b, "fresh");
    assert!(
        off == 0 && binary_builder_offset(&b) == 5,
        "builder is reusable after clear"
    );

    binary_builder_destroy(&mut b);
}

#[test]
fn test_write_to_file() {
    let mut b = binary_builder_create();
    binary_builder_append_string_with_nil(&mut b, "binary_builder");

    // (os.temp_directory cannot fail in Rust's std::env::temp_dir, so the
    // `err == nil` expect has no counterpart.)
    let dir = std::env::temp_dir();
    let path = dir.join("binary_builder_test.bin");
    // (the original: defer os.remove(path).)
    let _ = std::fs::remove_file(&path);

    binary_builder_write_to_file(&b, path.to_str().unwrap()).expect("write_to_file");

    let data = std::fs::read(&path).expect("read_entire_file");
    assert!(data == b.data, "file bytes = {:?}", data);

    std::fs::remove_file(&path).unwrap();

    binary_builder_destroy(&mut b);
}
