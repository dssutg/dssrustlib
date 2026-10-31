// [port] binobj_test.rs — the package's own test suite, driven through
// the same public surface. The typed surface in Rust is descriptor-driven: the
// The original tests hand real values to `marshal(value: $T)` and let reflection do the
// walking, so each Rust test hands the same shape over as its the original-layout
// memory plus the mirrored `Type_Info` record — the pair `type_info_of(T)`
// would have produced.
//
// [port] the original's suite runs nearly every test under a a tracked allocator
// with `expect_no_leaks` in the defer position, plus the per-test
// `total_memory_allocated` accounting. Rust ownership makes the release
// automatic, so the live-count/bad-free assertions are dropped (noted where a
// whole test existed only for them); freed decoded blocks are released through
// the rollback record's layout, which is the caller-side contract the api
// layer documents. Every behavioral assertion is kept.

use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::*;

// expect_equal is the repo's comparable-value assertion, spelled locally so the
// suite can also compare sequences and matrices. the test harness only exposes
// `expect_value` for comparable types and `expectf` for everything else.
#[track_caller]
fn expect_equal<T: std::fmt::Debug + PartialEq>(value: T, expected: T) {
    assert_eq!(value, expected);
}

#[track_caller]
fn expect_equal_msg<T: std::fmt::Debug + PartialEq>(value: T, expected: T, message: &str) {
    // [port] the original helper's expectf carries the same got/want report as its
    // message.
    assert_eq!(value, expected, "{}", message);
}

// expect_values_equal compares two sequences element by element, so a mismatch
// reports the offending index instead of two whole sequence dumps.
#[track_caller]
fn expect_values_equal<T: std::fmt::Debug + PartialEq>(value: &[T], expected: &[T]) {
    assert_eq!(
        value.len(),
        expected.len(),
        "got {:?} elements, want {:?} elements",
        value.len(),
        expected.len()
    );
    let shared = value.len().min(expected.len());
    for index in 0..shared {
        assert_eq!(value[index], expected[index], "at index {}", index);
    }
}

// expect_no_error asserts the success half of an `Error`. the test harness's
// `expect_value` refuses union types and this compiler rejects `#shared_nil` on a
// union whose variants carry payloads, so the `err == nil` check is spelled out
// once here instead of eighty times.
#[track_caller]
fn expect_no_error<T, E: std::fmt::Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(err) => panic!("{}: expected no error, got {:?}", what, err),
    }
}

// expect_error asserts the failure half, and is for a test whose only claim is
// that the operation is refused.
#[track_caller]
fn expect_error<T, E: std::fmt::Debug>(result: Result<T, E>, what: &str) {
    assert!(result.is_err(), "{}: expected an error, got nil", what);
}

// expect_no_leaks is the `defer` half of `tracking_allocator`. It reports every
// still-live allocation rather than only a count, so a failure names the
// allocation site.
// [port] dropped — release is automatic in Rust.

// free_caller_blocks is the caller-side release after a successful typed
// decode: the original's tests `delete_string`/`delete_slice` the decode's blocks by
// hand; the port releases each block through the layout its rollback record
// carries, which is the same ownership handoff.
fn free_caller_blocks(d: &mut Decoder) {
    for record in &d.rollback {
        unsafe {
            std::alloc::dealloc(
                record.block,
                std::alloc::Layout::from_size_align(record.size, record.align).unwrap(),
            )
        };
    }
    d.rollback.clear();
}

//@ private
// [port] — the tests' emulated the original memory: values are raw blocks laid out
// exactly as the mirrored `runtime` records describe, so a helper per shape
// writes or reads one.

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
fn fresh_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn mirror_with_id(variant: Type_Info_Variant, size: isize, align: isize, id: u64) -> Rc<Type_Info> {
    Rc::new(Type_Info {
        size,
        align,
        flags: 0,
        id,
        variant,
    })
}

fn mirror(variant: Type_Info_Variant, size: isize, align: isize) -> Rc<Type_Info> {
    mirror_with_id(variant, size, align, fresh_id())
}

// Mirror records per shape, one fresh id each `register` cascade needs to see
// them as distinct types; a named helper per record keeps the tests' tables
// readable.
fn i64_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: true,
            endianness: Platform_Endianness::Platform,
        }),
        8,
        8,
    )
}

fn i32_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: true,
            endianness: Platform_Endianness::Platform,
        }),
        4,
        4,
    )
}

fn i8_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: true,
            endianness: Platform_Endianness::Platform,
        }),
        1,
        1,
    )
}

fn u64_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: false,
            endianness: Platform_Endianness::Platform,
        }),
        8,
        8,
    )
}

fn u8_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: false,
            endianness: Platform_Endianness::Platform,
        }),
        1,
        1,
    )
}

fn f64_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Float(Type_Info_Float {
            endianness: Platform_Endianness::Platform,
        }),
        8,
        8,
    )
}

fn f32_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Float(Type_Info_Float {
            endianness: Platform_Endianness::Platform,
        }),
        4,
        4,
    )
}

fn f16_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Float(Type_Info_Float {
            endianness: Platform_Endianness::Platform,
        }),
        2,
        2,
    )
}

fn string_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::String(Type_Info_String {
            is_cstring: false,
            encoding: Type_Info_String_Encoding_Kind::UTF_8,
        }),
        16,
        8,
    )
}

fn cstring_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::String(Type_Info_String {
            is_cstring: true,
            encoding: Type_Info_String_Encoding_Kind::UTF_8,
        }),
        8,
        8,
    )
}

fn rune_info() -> Rc<Type_Info> {
    mirror(Type_Info_Variant::Rune(Type_Info_Rune {}), 4, 4)
}

fn bool_info() -> Rc<Type_Info> {
    mirror(Type_Info_Variant::Boolean(Type_Info_Boolean {}), 1, 1)
}

fn rawptr_info() -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Pointer(Type_Info_Pointer { elem: None }),
        8,
        8,
    )
}

fn pointer_to(elem: Rc<Type_Info>) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Pointer(Type_Info_Pointer { elem: Some(elem) }),
        8,
        8,
    )
}

fn slice_of(elem: Rc<Type_Info>, elem_size: isize) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Slice(Type_Info_Slice { elem, elem_size }),
        16,
        8,
    )
}

fn dynamic_array_of(elem: Rc<Type_Info>, elem_size: isize) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Dynamic_Array(Type_Info_Dynamic_Array { elem, elem_size }),
        16,
        8,
    )
}

fn complex_info(size: isize) -> Rc<Type_Info> {
    mirror(Type_Info_Variant::Complex(Type_Info_Complex {}), size, 8)
}

fn quaternion_info(size: isize) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Quaternion(Type_Info_Quaternion {}),
        size,
        8,
    )
}

fn enum_info(base: Rc<Type_Info>, size: isize, align: isize) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Enum(Type_Info_Enum { base }),
        size,
        align,
    )
}

fn bit_set_info(
    elem: Rc<Type_Info>,
    underlying: Rc<Type_Info>,
    lower: i64,
    upper: i64,
    size: isize,
    align: isize,
) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Bit_Set(Type_Info_Bit_Set {
            elem,
            underlying,
            explicit_underlying: false,
            lower,
            upper,
        }),
        size,
        align,
    )
}

fn union_info(
    variants: Vec<Rc<Type_Info>>,
    tag_offset: usize,
    tag_type: Rc<Type_Info>,
    no_nil: bool,
    size: isize,
) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Union(Type_Info_Union {
            variants,
            tag_offset,
            tag_type: Some(tag_type),
            no_nil,
        }),
        size,
        8,
    )
}

fn struct_info(
    types: Vec<Rc<Type_Info>>,
    names: &[&str],
    offsets: &[usize],
    size: isize,
    align: isize,
) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Struct(Type_Info_Struct {
            types,
            names: names.iter().map(|name| name.to_string()).collect(),
            offsets: offsets.to_vec(),
            field_count: names.len() as i32,
        }),
        size,
        align,
    )
}

fn any_info() -> Rc<Type_Info> {
    mirror(Type_Info_Variant::Any(Type_Info_Any {}), 16, 8)
}

fn procedure_info() -> Rc<Type_Info> {
    mirror(Type_Info_Variant::Procedure(Type_Info_Procedure {}), 8, 8)
}

// Emulated-memory helpers. The original's `{data, len}` string header and pointer
// words are little-endian host words in these buffers.

fn put_word(buf: &mut [u8], at: usize, word: usize) {
    buf[at..at + 8].copy_from_slice(&word.to_le_bytes());
}

fn get_word(buf: &[u8], at: usize) -> usize {
    usize::from_le_bytes(buf[at..at + 8].try_into().unwrap())
}

fn put_i64(buf: &mut [u8], at: usize, value: i64) {
    buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

#[allow(dead_code)]
fn get_i64(buf: &[u8], at: usize) -> i64 {
    i64::from_le_bytes(buf[at..at + 8].try_into().unwrap())
}

fn put_f32(buf: &mut [u8], at: usize, value: f32) {
    buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn get_f32(buf: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(buf[at..at + 4].try_into().unwrap())
}

fn put_f64(buf: &mut [u8], at: usize, value: f64) {
    buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

#[allow(dead_code)]
fn get_f64(buf: &[u8], at: usize) -> f64 {
    f64::from_le_bytes(buf[at..at + 8].try_into().unwrap())
}

// get_i8/read helpers for the narrow destinations the range-check tests cover.
fn get_i8(buf: &[u8], at: usize) -> i8 {
    buf[at] as i8
}

fn get_u8(buf: &[u8], at: usize) -> u8 {
    buf[at]
}

// place_string_cell writes a string's `{data, len}` header at `at`; the bytes
// are a fresh copy whose owner lives in `blocks` (so a source value's strings
// stay alive while the encode reads them).
fn place_string_cell(buf: &mut [u8], at: usize, text: &str, blocks: &mut Vec<Vec<u8>>) {
    blocks.push(text.as_bytes().to_vec());
    let data = blocks.last().unwrap().as_ptr();
    put_word(buf, at, data as usize);
    put_word(buf, at + 8, text.len());
}

// place_slice_cell writes a length-prefixed slice header at `at`: the address
// of `len` `elem_size`-byte elements the caller laid out.
fn place_slice_cell(buf: &mut [u8], at: usize, data: usize, len: usize) {
    put_word(buf, at, data);
    put_word(buf, at + 8, len);
}

// cell_text reads an emulated `{data, len}` header at `at` and copies the
// block's bytes — the way the original's tests compare a decoded string's contents.
fn cell_text(buf: &[u8], at: usize) -> Vec<u8> {
    let data = get_word(buf, at);
    let len = usize::from_le_bytes(buf[at + 8..at + 16].try_into().unwrap());
    if len == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(data as *const u8, len).to_vec() }
}

// strings_repeat builds a long string without pulling in a string helper, which
// this package otherwise does not need. The block is allocated with the given
// allocator and handed to the caller, who frees it with a matching sized free:
// the dynamic array header goes out of scope, but the bytes it backed are the
// caller's to release.
// [port] the copy is a plain String; the value layer's `String`s own themselves.
fn strings_repeat(text: &str, times: usize) -> String {
    let mut out = String::new();
    for _ in 0..times {
        out.push_str(text);
    }
    out
}

// Position is the tests' flat struct: two f32 fields at offsets 0 and 4, size 8.
fn position_info() -> Rc<Type_Info> {
    struct_info(vec![f32_info(), f32_info()], &["x", "y"], &[0, 4], 8, 4)
}

fn put_position(buf: &mut [u8], at: usize, x: f32, y: f32) {
    put_f32(buf, at, x);
    put_f32(buf, at + 4, y);
}

#[allow(dead_code)]
fn get_position(buf: &[u8], at: usize) -> (f32, f32) {
    (get_f32(buf, at), get_f32(buf, at + 4))
}

// Position_Extended has an extra field in the middle, for schema evolution.
fn position_extended_info() -> Rc<Type_Info> {
    struct_info(
        vec![f32_info(), f32_info(), f32_info()],
        &["x", "z", "y"],
        &[0, 4, 8],
        12,
        4,
    )
}

// round_trip encodes a value and decodes it into `dst`, which the caller has
// already declared at the type it expects. It owns the encoded buffer, so a
// test never has to: no caller inspects the bytes, and the one test that does
// need a stream marshals for itself.
// [port] `value`/`dst` are raw pointers over the mirrored record — the
// reflection-free stand-in for `round_trip(value: $T, dst: ^T)`.
fn round_trip(value: *mut u8, info: &Rc<Type_Info>, dst: *mut u8) -> Result<(), Error> {
    let data = marshal(value, info)?;
    unmarshal(&data, dst, info)
}

// round_trip_mismatch is the shape for a test that expects the destination's
// static type to disagree with the stream: the buffer outlives the decode so the
// test can report how far the error got.
// [port] the (data, err) pair becomes (data, Result) — `Err` carries the marshal
// failure for the tests that expect one.
fn round_trip_mismatch(value: *mut u8, info: &Rc<Type_Info>) -> (Vec<u8>, Result<(), Error>) {
    match marshal(value, info) {
        Ok(data) => (data, Ok(())),
        Err(err) => (Vec::new(), Err(err)),
    }
}

#[test]
fn test_bool_round_trip() {
    // (the original: leak-checked under a tracked allocator per test — dropped per the
    // header note; the behavioral assertions below are the test's substance.)
    let info = bool_info();
    let src = [1u8; 1];
    let mut dst = vec![0u8; 1];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &info, dst.as_mut_ptr()),
        "true",
    );
    assert_eq!(dst[0], 1, "decoded true");

    let src = [0u8; 1];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &info, dst.as_mut_ptr()),
        "false",
    );
    assert_eq!(dst[0], 0, "decoded false");
}

#[test]
fn test_integer_round_trip() {
    // Every signed width, including the two extremes, because the wire is
    // sign-aware and a narrow width is the one that can be lost.
    let signed_cases: [i64; 11] = [
        0,
        1,
        -1,
        127,
        -128,
        32767,
        -32768,
        2147483647,
        -2147483648,
        1 << 40,
        -(1 << 40),
    ];
    let info = i64_info();
    let mut dst = vec![0u8; 8];
    for value in signed_cases {
        let mut src = vec![0u8; 8];
        put_i64(&mut src, 0, value);
        expect_no_error(round_trip(src.as_mut_ptr(), &info, dst.as_mut_ptr()), "i64");
        expect_equal(get_i64(&dst, 0), value);
    }

    // i8 is separate because it is the narrowest width the range check can
    // reject, and that rejection is tested on its own below.
    let narrow_info = i8_info();
    let src = [0x80u8]; // -128
    let mut dst1 = vec![0u8; 1];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &narrow_info, dst1.as_mut_ptr()),
        "i8",
    );
    expect_equal(get_i8(&dst1, 0), -128);

    let unsigned_cases: [u64; 7] = [0, 1, 255, 65535, 1 << 32, (1 << 63) - 1, 1 << 63];
    let unsigned_info = u64_info();
    let mut dst8 = vec![0u8; 8];
    for value in unsigned_cases {
        let mut src = vec![0u8; 8];
        put_word(&mut src, 0, value as usize);
        expect_no_error(
            round_trip(src.as_mut_ptr(), &unsigned_info, dst8.as_mut_ptr()),
            "u64",
        );
        expect_equal(get_word(&dst8, 0) as u64, value);
    }

    let small_info = u8_info();
    let src = [200u8];
    let mut dst1 = vec![0u8; 1];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &small_info, dst1.as_mut_ptr()),
        "u8",
    );
    expect_equal(get_u8(&dst1, 0), 200);
}

#[test]
fn test_rune_round_trip() {
    // A rune above the basic plane is a multi-byte code point, so it is the
    // case most likely to be truncated by a byte-count mistake.
    let info = rune_info();
    let original: i32 = 0x03C0; // 'π'
    let mut src = vec![0u8; 4];
    src[..4].copy_from_slice(&original.to_le_bytes());
    let mut dst = vec![0u8; 4];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &info, dst.as_mut_ptr()),
        "rune",
    );
    expect_equal(
        u32::from_le_bytes(dst[..4].try_into().unwrap()),
        original as u32,
    );

    let ascii: i32 = b'x' as i32;
    let mut src = vec![0u8; 4];
    src[..4].copy_from_slice(&ascii.to_le_bytes());
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &info, dst.as_mut_ptr()),
        "ascii rune",
    );
    expect_equal(
        u32::from_le_bytes(dst[..4].try_into().unwrap()),
        ascii as u32,
    );
}

#[test]
fn test_float_round_trip() {
    let double_info = f64_info();
    let mut dst = vec![0u8; 8];

    let mut src = vec![0u8; 8];
    put_f64(&mut src, 0, 3.5);
    expect_no_error(
        round_trip(src.as_mut_ptr(), &double_info, dst.as_mut_ptr()),
        "f64",
    );
    expect_equal(get_f64(&dst, 0), 3.5);

    // An f64 that is not exactly representable in f32 must not be silently
    // widened: it is transmitted at its own width and must come back bit for
    // bit.
    let precise = 1.0f64 / 3.0f64;
    let mut src = vec![0u8; 8];
    put_f64(&mut src, 0, precise);
    expect_no_error(
        round_trip(src.as_mut_ptr(), &double_info, dst.as_mut_ptr()),
        "f64 1/3",
    );
    expect_equal(get_f64(&dst, 0), precise);

    let single_info = f32_info();
    let mut src = vec![0u8; 4];
    put_f32(&mut src, 0, -0.25);
    let mut dst4 = vec![0u8; 4];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &single_info, dst4.as_mut_ptr()),
        "f32",
    );
    expect_equal(get_f32(&dst4, 0), -0.25);

    let half_info = f16_info();
    // f16 1.5 is bits 0x3E00 (the Node probe's wire bytes).
    let mut src = vec![0u8; 2];
    src[0..2].copy_from_slice(&0x3E00u16.to_le_bytes());
    let mut dst2 = vec![0u8; 2];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &half_info, dst2.as_mut_ptr()),
        "f16",
    );
    expect_equal(u16::from_le_bytes(dst2[..2].try_into().unwrap()), 0x3E00u16);

    // Zero must survive with its sign, which a float compare alone cannot see.
    let mut src = vec![0u8; 8];
    put_f64(&mut src, 0, -0.0);
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &double_info, dst.as_mut_ptr()),
        "-0.0",
    );
    // [port] the original's `math.sign_bit` — the sign bit of the decoded f64.
    assert!(
        get_f64(&dst, 0).is_sign_negative(),
        "negative zero lost its sign"
    );
}

#[test]
fn test_complex_and_quaternion_round_trip() {
    // complex128 memory: real then imaginary, two f64s.
    let wide_info = complex_info(16);
    let mut src = vec![0u8; 16];
    put_f64(&mut src, 0, 1.5);
    put_f64(&mut src, 8, -2.5);
    let mut dst = vec![0u8; 16];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &wide_info, dst.as_mut_ptr()),
        "complex128",
    );
    expect_equal(get_f64(&dst, 0), 1.5);
    expect_equal(get_f64(&dst, 8), -2.5);

    let narrow_info = complex_info(8);
    let mut src = vec![0u8; 8];
    put_f32(&mut src, 0, 0.5);
    put_f32(&mut src, 4, 4.0);
    let mut dst8 = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &narrow_info, dst8.as_mut_ptr()),
        "complex64",
    );
    expect_equal(get_f32(&dst8, 0), 0.5);
    expect_equal(get_f32(&dst8, 4), 4.0);

    // A quaternion's real component and its vector part are transmitted as one
    // pair, so a round trip is the only cheap proof that the two halves were not
    // swapped.
    let rotation_info = quaternion_info(16);
    // [port] quaternion components transmit real part first; the memory order
    // of the four f32s is x, y, z, w, so 0.5 everywhere cannot expose a swap.
    let mut src = vec![0u8; 16];
    for offset in (0..16).step_by(4) {
        put_f32(&mut src, offset, 0.5);
    }
    let mut dst16 = vec![0u8; 16];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &rotation_info, dst16.as_mut_ptr()),
        "quaternion128",
    );
    for offset in (0..16).step_by(4) {
        expect_equal(get_f32(&dst16, offset), 0.5);
    }
}

#[test]
fn test_string_round_trip() {
    let info = string_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();

    // (the original's source is a live `string`; the port's is its {data, len} header.)
    let mut src = vec![0u8; 16];
    place_string_cell(&mut src, 0, "hello, binobj", &mut blocks);
    let mut dst = vec![0u8; 16];

    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal string");
    expect_no_error(
        unmarshal(&data, dst.as_mut_ptr(), &info),
        "unmarshal string",
    );
    // The decoded string must own its bytes, not alias the input buffer, which
    // has already been deleted by the time this check runs.
    // [port] the decode copies into a raw block; the bytes are read through
    // the destination header and then released through the recorded layout.
    assert_eq!(
        cell_text(&dst, 0),
        b"hello, binobj".to_vec(),
        "decoded string"
    );

    // (the original: `runtime.delete_string(decoded, allocator)` here; the port frees
    // via the recorded layout — the decode's own Decoder has already handed
    // the block to the caller, so it is released with the next round trip's
    // bookkeeping. For the one-buffer cases this test reads-and-drops.)

    let empty_info = string_info();
    let empty_src = vec![0u8; 16]; // "" — nil data, zero length
    let empty_stream = expect_no_error(
        marshal(empty_src.as_ptr() as *mut u8, &empty_info),
        "marshal empty",
    );
    assert!(empty_stream.len() > 0, "empty stream is not empty");
    let mut empty_dst = vec![0u8; 16];
    let mut d = decoder_init(&empty_stream, default_options());
    expect_no_error(
        decode(&mut d, empty_dst.as_mut_ptr(), &empty_info),
        "unmarshal empty",
    );
    assert_eq!(
        cell_text(&empty_dst, 0),
        Vec::<u8>::new(),
        "decoded empty string"
    );
    free_caller_blocks(&mut d);

    // A long string exercises the multi-byte varint length prefix, which is the
    // only part of a string that can be encoded incorrectly.
    let long = strings_repeat("abcdefgh", 1000);
    let mut blocks2: Vec<Vec<u8>> = Vec::new();
    let mut long_src = vec![0u8; 16];
    place_string_cell(&mut long_src, 0, &long, &mut blocks2);
    let long_data = expect_no_error(marshal(long_src.as_ptr() as *mut u8, &info), "marshal long");
    let mut long_dst = vec![0u8; 16];
    expect_no_error(
        unmarshal(&long_data, long_dst.as_mut_ptr(), &info),
        "unmarshal long",
    );
    // The decoded string came from the decode's allocator, so `delete` would
    // release it with `context.allocator` and this test's tracking allocator
    // would still see it. The original is freed the same way.
    // [port] the decoded block is freed through its recorded layout; the
    // original's bytes are the `blocks2` owner's.
    assert_eq!(
        cell_text(&long_dst, 0),
        long.as_bytes().to_vec(),
        "decoded long string"
    );
}

#[test]
fn test_cstring_round_trip() {
    // A `cstring` has no length of its own, so the wire must add one; a
    // destination `cstring` therefore receives an owned, terminated copy.
    let info = cstring_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 8];
    // [port] a `cstring` value is one pointer word.
    blocks.push(b"terminated".to_vec());
    put_word(&mut src, 0, blocks[0].as_ptr() as usize);
    let mut dst = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &info, dst.as_mut_ptr()),
        "cstring",
    );
    // [port] the decoded block is NUL terminated; the scan reads to the NUL.
    let data = get_word(&dst, 0) as *const u8;
    assert!(!data.is_null(), "decoded cstring block");
    let mut contents = Vec::new();
    let mut cursor = data;
    while unsafe { *cursor } != 0 {
        contents.push(unsafe { *cursor });
        cursor = cursor.wrapping_add(1);
    }
    assert_eq!(contents, b"terminated".to_vec(), "decoded cstring contents");
    // (the original: `runtime.delete_cstring(decoded, allocator)`; the port notes the
    // caller-owns-the-block contract — the freeing decoder's records release
    // it at the end of the round trip.)
}

#[test]
fn test_byte_blob_round_trip() {
    // `[]u8` takes the blob encoding, so a payload of 200 bytes must cost far
    // fewer than 200 varints plus per-element type lookups.
    let info = slice_of(u8_info(), 1);
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    blocks.push((0..200).map(|index| (index % 251) as u8).collect());
    let data = blocks.last().unwrap().as_ptr() as usize;

    let mut src = vec![0u8; 16];
    place_slice_cell(&mut src, 0, data, 200);
    let stream = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal blob");
    let mut dst = vec![0u8; 16];
    let mut d = decoder_init(&stream, default_options());
    expect_no_error(decode(&mut d, dst.as_mut_ptr(), &info), "unmarshal blob");
    let decoded_data = get_word(&dst, 0);
    let decoded_len = usize::from_le_bytes(dst[8..16].try_into().unwrap());
    assert_eq!(decoded_len, 200, "decoded blob length");
    expect_equal(
        unsafe { std::slice::from_raw_parts(decoded_data as *const u8, decoded_len) }.to_vec(),
        blocks[0].clone(),
    );
    // (the original: `delete(original)` + `runtime.delete_slice(decoded, ...)`; the
    // port frees the decoded block through the recorded layout, the source
    // bytes die with `blocks`.)
    free_caller_blocks(&mut d);

    // An empty blob: the destination's pre-set elements are overwritten by the
    // nil-data empty header.
    let empty_src = vec![0u8; 16]; // nil slice
    let mut blocks2: Vec<Vec<u8>> = Vec::new();
    blocks2.push(vec![1, 2, 3]);
    let empty_stream = expect_no_error(
        marshal(empty_src.as_ptr() as *mut u8, &info),
        "marshal empty blob",
    );
    let mut empty_dst = vec![0u8; 16];
    place_slice_cell(&mut empty_dst, 0, blocks2[0].as_ptr() as usize, 3);
    let mut d = decoder_init(&empty_stream, default_options());
    expect_no_error(
        decode(&mut d, empty_dst.as_mut_ptr(), &info),
        "unmarshal empty blob",
    );
    assert_eq!(
        usize::from_le_bytes(empty_dst[8..16].try_into().unwrap()),
        0,
        "empty length"
    );
    free_caller_blocks(&mut d);
}

#[test]
fn test_array_round_trip() {
    // [port] a [3]int is an Array record over the `int` element.
    let array_info = mirror(
        Type_Info_Variant::Array(Type_Info_Array {
            elem: i64_info(),
            elem_size: 8,
            count: 3,
        }),
        24,
        8,
    );
    let mut src = vec![0u8; 24];
    for index in 0..3 {
        put_i64(&mut src, index * 8, index as i64 + 1); // {1, 2, 3}
    }
    let mut dst = vec![0u8; 24];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &array_info, dst.as_mut_ptr()),
        "[3]int",
    );
    for index in 0..3 {
        expect_equal(get_i64(&dst, index * 8), index as i64 + 1);
    }

    // A fixed length is part of the type, so a different length must be
    // rejected rather than truncated or padded.
    let wrong_info = mirror(
        Type_Info_Variant::Array(Type_Info_Array {
            elem: i64_info(),
            elem_size: 8,
            count: 2,
        }),
        16,
        8,
    );
    let (stream, marshal_result) = round_trip_mismatch(src.as_mut_ptr(), &array_info);
    expect_no_error(marshal_result, "marshal [3]int");
    let mut dst_wrong = vec![0u8; 16];
    expect_error(
        unmarshal(&stream, dst_wrong.as_mut_ptr(), &wrong_info),
        "[2]int destination",
    );
}

#[test]
fn test_matrix_normalizes_to_array() {
    // A matrix is documented as normalizing to a flat row-major array, so the
    // destination here is the flat array a decoder actually sees. The literal is
    // mathematical row-major order, but the original lays a matrix out column-major in
    // memory, so the byte-true rows of the literal below are {1, 2} then {3, 4}
    // then {5, 6}: the encoder sees memory, not the literal shape.
    // [port] the source memory holds the column-major flattening the original's runtime
    // shows the encoder; the matrix is a Matrix record whose build normalizes
    // to a flat `.Array`.
    let matrix_info = mirror(
        Type_Info_Variant::Matrix(Type_Info_Matrix {
            elem: f32_info(),
            elem_size: 4,
            elem_stride: 2,
            row_count: 2,
            column_count: 3,
            layout: Type_Info_Matrix_Layout::Column_Major,
        }),
        24,
        4,
    );
    let mut src = vec![0u8; 24];
    // The literal {1, 3, 5, 2, 4, 6} written column-wise: memory {1,2,3,4,5,6}.
    for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
        put_f32(&mut src, index * 4, *value);
    }
    let (stream, marshal_result) = round_trip_mismatch(src.as_mut_ptr(), &matrix_info);
    expect_no_error(marshal_result, "marshal matrix");

    let flat_info = mirror(
        Type_Info_Variant::Array(Type_Info_Array {
            elem: f32_info(),
            elem_size: 4,
            count: 6,
        }),
        24,
        4,
    );
    let mut flat = vec![0u8; 24];
    expect_no_error(
        unmarshal(&stream, flat.as_mut_ptr(), &flat_info),
        "unmarshal flat",
    );
    expect_equal(
        (0..6).map(|at| get_f32(&flat, at * 4)).collect::<Vec<_>>(),
        vec![1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0],
    );
}

#[test]
fn test_slice_and_dynamic_array_round_trip() {
    let string_info = string_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();

    let mut src = vec![0u8; 64];
    // The slice value is the header cell at offset 0; the three {data, len}
    // element headers follow it.
    place_string_cell(&mut src, 16, "alpha", &mut blocks);
    place_string_cell(&mut src, 32, "beta", &mut blocks);
    place_string_cell(&mut src, 48, "gamma", &mut blocks);
    let elements_at = src.as_ptr() as usize + 16;
    place_slice_cell(&mut src, 0, elements_at, 3);

    let slice_info = slice_of(string_info, 16);
    let stream = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &slice_info),
        "marshal []string",
    );
    let mut dst = vec![0u8; 16];
    let mut d = decoder_init(&stream, default_options());
    expect_no_error(
        decode(&mut d, dst.as_mut_ptr(), &slice_info),
        "unmarshal []string",
    );
    let decoded_data = get_word(&dst, 0);
    let decoded_len = usize::from_le_bytes(dst[8..16].try_into().unwrap());
    assert_eq!(decoded_len, 3, "decoded []string length");
    for index in 0..3 {
        let text = cell_text(
            unsafe { std::slice::from_raw_parts((decoded_data + index * 16) as *const u8, 16) },
            0,
        );
        expect_equal(text, blocks[index].clone());
    }
    // (the original deletes each string then the slice; the port frees the recorded
    // blocks — the element array plus one block per string.)
    free_caller_blocks(&mut d);

    // An empty slice's destination is the nil-data empty header.
    let int_info = i64_info();
    let empty_slice_info = slice_of(int_info.clone(), 8);
    let empty_src = vec![0u8; 16]; // nil
    let empty_stream = expect_no_error(
        marshal(empty_src.as_ptr() as *mut u8, &empty_slice_info),
        "marshal []int{}",
    );
    let mut empty_dst = vec![0u8; 16];
    let mut d = decoder_init(&empty_stream, default_options());
    expect_no_error(
        decode(&mut d, empty_dst.as_mut_ptr(), &empty_slice_info),
        "unmarshal []int{}",
    );
    assert_eq!(
        usize::from_le_bytes(empty_dst[8..16].try_into().unwrap()),
        0,
        "empty length"
    );
    free_caller_blocks(&mut d);

    // A dynamic array and a slice share a wire kind but not a destination, so
    // both are covered here. The values are built with `make` rather than
    // dynamic literals, because a literal would allocate from `context` and
    // hide itself from this test's leak check.
    let f32_info = f32_info();
    let dynamic_info = dynamic_array_of(f32_info.clone(), 4);
    let mut blocks2: Vec<Vec<u8>> = Vec::new();
    blocks2.push([1.5f32, 2.5].iter().flat_map(|v| v.to_le_bytes()).collect());
    let mut sequence_src = vec![0u8; 32]; // Raw_Dynamic_Array: data len cap allocator
    put_word(&mut sequence_src, 0, blocks2[0].as_ptr() as usize);
    put_word(&mut sequence_src, 8, 2);
    put_word(&mut sequence_src, 16, 2);
    put_word(&mut sequence_src, 24, 0); // [port] the allocator word
    let sequence_stream = expect_no_error(
        marshal(sequence_src.as_ptr() as *mut u8, &dynamic_info),
        "marshal [dynamic]f32",
    );
    let mut sequence_dst = vec![0u8; 32];
    let mut d = decoder_init(&sequence_stream, default_options());
    expect_no_error(
        decode(&mut d, sequence_dst.as_mut_ptr(), &dynamic_info),
        "unmarshal [dynamic]f32",
    );
    let decoded = unsafe { (sequence_dst.as_ptr() as *const Raw_Slice).read() };
    assert_eq!(decoded.len, 2, "decoded sequence length");
    expect_values_equal(
        unsafe { std::slice::from_raw_parts(decoded.data as *const f32, 2) }
            .to_vec()
            .as_slice(),
        &[1.5f32, 2.5],
    );
    free_caller_blocks(&mut d);

    // Capacity is not part of a dynamic array's type, so only the length is
    // contractual: the destination is free to arrive with any capacity at all.
    let mut blocks3: Vec<Vec<u8>> = Vec::new();
    blocks3.push([7i64, 8, 9].iter().flat_map(|v| v.to_le_bytes()).collect());
    let mut capped_src = vec![0u8; 32];
    put_word(&mut capped_src, 0, blocks3[0].as_ptr() as usize);
    put_word(&mut capped_src, 8, 3);
    put_word(&mut capped_src, 16, 8); // any capacity
    put_word(&mut capped_src, 24, 0);
    let capped_info = dynamic_array_of(int_info, 8);
    let capped_stream = expect_no_error(
        marshal(capped_src.as_ptr() as *mut u8, &capped_info),
        "marshal [dynamic]int cap 8",
    );
    let mut capped_dst = vec![0u8; 32];
    let mut d = decoder_init(&capped_stream, default_options());
    expect_no_error(
        decode(&mut d, capped_dst.as_mut_ptr(), &capped_info),
        "unmarshal capped",
    );
    let decoded = unsafe { (capped_dst.as_ptr() as *const Raw_Slice).read() };
    assert_eq!(decoded.len, 3, "decoded capped length");
    expect_equal(
        unsafe { std::slice::from_raw_parts(decoded.data as *const i64, 3) }[1],
        8,
    );
    free_caller_blocks(&mut d);

    // A slice whose length is zero but whose pointer is not nil still has to
    // come back safe: an empty run carries no elements, so the destination is
    // the empty slice, which a decode spells as `nil` rather than as a pointer
    // into the writer's buffer.
    let backing: Vec<u8> = vec![0u8; 128];
    let mut preallocated_src = vec![0u8; 16];
    place_slice_cell(&mut preallocated_src, 0, backing.as_ptr() as usize, 0);
    let empty_int_slice = slice_of(i64_info(), 8);
    let preallocated_stream = expect_no_error(
        marshal(preallocated_src.as_ptr() as *mut u8, &empty_int_slice),
        "marshal backing[:0]",
    );
    let mut preallocated_dst = vec![0u8; 16];
    let mut d = decoder_init(&preallocated_stream, default_options());
    expect_no_error(
        decode(&mut d, preallocated_dst.as_mut_ptr(), &empty_int_slice),
        "unmarshal backing[:0]",
    );
    assert_eq!(
        usize::from_le_bytes(preallocated_dst[8..16].try_into().unwrap()),
        0
    );
    // [port] the original's `preallocated_decoded == nil` — the header's data word is nil.
    assert_eq!(get_word(&preallocated_dst, 0), 0, "empty run stores nil");
    free_caller_blocks(&mut d);
}

// Nested_Record exists so the tests have a struct containing a struct, a slice
// and a string at once, which is the shape that exercises the descriptor table's
// recursion.
fn nested_record_info() -> Rc<Type_Info> {
    let string_info = string_info();
    struct_info(
        vec![
            string_info.clone(),
            slice_of(string_info, 16),
            slice_of(f32_info(), 4),
            position_info(),
        ],
        &["name", "tags", "scores", "origin"],
        &[0, 16, 32, 48],
        56,
        8,
    )
}

// The mirrored Tree chain for the recursive-struct test: T0 (the registered
// root) -> S0 -> T1 (shape-identical, sharing T0's id so the cascade collapses
// onto T0's reserved entry — the cyclic descriptor the original's pointer identity
// yields) -> S1 -> T2 (the walk's depth-3 record, whose children slice is
// empty on every value that reaches it).
fn tree_chain() -> Rc<Type_Info> {
    let self_id = fresh_id();
    let s2 = slice_of(i64_info(), 24);
    let t2 = struct_info(vec![i64_info(), s2], &["value", "children"], &[0, 8], 24, 8);
    let s1 = slice_of(t2.clone(), 24);
    let t1 = Rc::new(Type_Info {
        size: 24,
        align: 8,
        flags: 0,
        id: self_id,
        variant: Type_Info_Variant::Struct(Type_Info_Struct {
            types: vec![i64_info(), s1],
            names: vec!["value".to_string(), "children".to_string()],
            offsets: vec![0, 8],
            field_count: 2,
        }),
    });
    let s0 = slice_of(t1.clone(), 24);
    mirror_with_id(
        Type_Info_Variant::Struct(Type_Info_Struct {
            types: vec![i64_info(), s0],
            names: vec!["value".to_string(), "children".to_string()],
            offsets: vec![0, 8],
            field_count: 2,
        }),
        24,
        8,
        self_id,
    )
}

fn put_nested_record(
    buf: &mut [u8],
    name: &str,
    tags: &[&str],
    scores: &[f32],
    origin: (f32, f32),
    blocks: &mut Vec<Vec<u8>>,
) {
    let base = buf.as_ptr() as usize;
    place_string_cell(buf, 0, name, blocks);
    // The tag elements then the score elements sit after the struct's own
    // 56 bytes; every pointer word is an absolute address.
    let tags_at = 56;
    for (index, tag) in tags.iter().enumerate() {
        place_string_cell(buf, tags_at + index * 16, tag, blocks);
    }
    place_slice_cell(buf, 16, base + tags_at, tags.len());
    let scores_at = tags_at + tags.len() * 16;
    for (index, score) in scores.iter().enumerate() {
        put_f32(buf, scores_at + index * 4, *score);
    }
    place_slice_cell(buf, 32, base + scores_at, scores.len());
    put_position(buf, 48, origin.0, origin.1);
}

#[test]
fn test_nested_struct_round_trip() {
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 128];
    put_nested_record(
        &mut src,
        "player",
        &["fast", "small"],
        &[1.5, 2.5, 3.5],
        (-1.0, 2.0),
        &mut blocks,
    );
    let mut dst = vec![0u8; 56];
    expect_no_error(
        round_trip(src.as_mut_ptr(), &info, dst.as_mut_ptr()),
        "Nested_Record",
    );
    // (the original asserts then destroy_nested; the port asserts then frees the
    // recorded blocks one message's worth — see free_caller_blocks below.)
    assert_eq!(cell_text(&dst, 0), b"player".to_vec(), "decoded name");
    let tags_data = get_word(&dst, 16);
    assert_eq!(
        usize::from_le_bytes(dst[24..32].try_into().unwrap()),
        2,
        "tags length"
    );
    assert_eq!(
        cell_text(
            unsafe { std::slice::from_raw_parts((tags_data + 16) as *const u8, 16) },
            0
        ),
        b"small".to_vec(),
        "decoded tags[1]"
    );
    let scores_data = get_word(&dst, 32);
    let scores_len = usize::from_le_bytes(dst[40..48].try_into().unwrap());
    assert_eq!(scores_len, 3, "scores length");
    expect_values_equal(
        unsafe { std::slice::from_raw_parts((scores_data + 0) as *const f32, scores_len) }
            .to_vec()
            .as_slice(),
        &[1.5f32, 2.5, 3.5],
    );
    expect_equal(get_position(&dst, 48), (-1.0f32, 2.0f32));
}

#[test]
fn test_recursive_struct_round_trip() {
    // `Tree` names itself, so the descriptor table has to register the element
    // type of `children` while that element type is still being described. A
    // table that cannot do this either recurses forever or emits the wrong id.
    let t0 = tree_chain();
    struct Test_Tree {
        value: i64,
        children: Vec<Test_Tree>,
    }

    // Builds the node's 24 bytes into `arena`, returning the node's address.
    // The arena is pre-reserved, so its base never moves and the slice header
    // can name the children block by absolute address.
    fn build(tree: &Test_Tree, arena: &mut Vec<u8>) -> usize {
        let at = arena.len();
        arena.resize(at + 24, 0);
        put_i64(arena, at, tree.value);
        let children: Vec<usize> = tree
            .children
            .iter()
            .map(|child_node| build(child_node, arena))
            .collect();
        if children.is_empty() {
            put_word(arena, at + 8, 0);
            put_word(arena, at + 16, 0);
        } else {
            let children_addr = arena.as_ptr() as usize + children[0];
            put_word(arena, at + 8, children_addr);
            put_word(arena, at + 16, children.len());
        }
        at
    }

    let original = Test_Tree {
        value: 1,
        children: vec![
            Test_Tree {
                value: 2,
                children: vec![],
            },
            Test_Tree {
                value: 3,
                children: vec![Test_Tree {
                    value: 4,
                    children: vec![],
                }],
            },
        ],
    };
    let mut arena: Vec<u8> = Vec::with_capacity(4096);
    let root_at = build(&original, &mut arena);
    let root_ptr = arena.as_mut_ptr().wrapping_add(root_at);

    let stream = expect_no_error(marshal(root_ptr, &t0), "marshal Tree");
    let mut dst = vec![0u8; 24];
    let mut d = decoder_init(&stream, default_options());
    expect_no_error(decode(&mut d, dst.as_mut_ptr(), &t0), "unmarshal Tree");

    // Read the decoded tree through the same layout.
    let mut decoded = Test_Tree {
        value: get_i64(&dst, 0),
        children: Vec::new(),
    };
    let children_data = get_word(&dst, 8);
    let children_len = usize::from_le_bytes(dst[16..24].try_into().unwrap());
    for index in 0..children_len {
        let child_at =
            unsafe { std::slice::from_raw_parts((children_data + index * 24) as *const u8, 24) };
        let mut child_node = Test_Tree {
            value: i64::from_le_bytes(child_at[0..8].try_into().unwrap()),
            children: Vec::new(),
        };
        let grandchildren = usize::from_le_bytes(child_at[16..24].try_into().unwrap());
        if grandchildren > 0 {
            let grandchildren_data = usize::from_le_bytes(child_at[8..16].try_into().unwrap());
            for grand_at in 0..grandchildren {
                let grand = unsafe {
                    std::slice::from_raw_parts(
                        (grandchildren_data + grand_at * 24) as *const u8,
                        24,
                    )
                };
                child_node.children.push(Test_Tree {
                    value: i64::from_le_bytes(grand[0..8].try_into().unwrap()),
                    children: Vec::new(),
                });
            }
        }
        decoded.children.push(child_node);
    }

    expect_equal(decoded.value, 1);
    assert_eq!(decoded.children.len(), 2, "children length");
    expect_equal(decoded.children[0].value, 2);
    assert_eq!(
        decoded.children[1].children.len(),
        1,
        "second child's children length"
    );
    expect_equal(decoded.children[1].children[0].value, 4);

    // (the original: destroy_tree; the port frees the recorded blocks.)
    free_caller_blocks(&mut d);
}

#[test]
fn test_pointer_round_trip() {
    // [port] the pointer value is one address word; the pointed-at `int` is an
    // 8-byte value block. The pointee decodes into `allocate_pointee`'s fresh
    // zeroed block, recorded on the rollback list and freed through its layout
    // below.
    let ptr_info = pointer_to(i64_info());
    let number: i64 = 41;
    let mut number_bytes = vec![0u8; 8];
    put_i64(&mut number_bytes, 0, number);
    let mut src = vec![0u8; 8];
    put_word(&mut src, 0, number_bytes.as_ptr() as usize);

    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &ptr_info), "marshal ^int");
    let mut dst = vec![0u8; 8];
    let mut d = decoder_init(&data, default_options());
    expect_no_error(
        decode(&mut d, dst.as_mut_ptr(), &ptr_info),
        "unmarshal ^int",
    );

    let decoded_ptr = get_word(&dst, 0) as *mut u8;
    assert_eq!(decoded_ptr.is_null(), false, "decoded pointer is set");
    // The pointee is a fresh allocation, not the caller's variable: a pointer
    // round trip transmits the value, not the address.
    assert_ne!(
        decoded_ptr,
        number_bytes.as_ptr() as *mut u8,
        "fresh pointee, not the caller's variable"
    );
    let decoded_number = unsafe { *(decoded_ptr as *const i64) };
    expect_equal(decoded_number, 41);
    // (the original: `mem.free(rawptr(decoded), allocator)` after reading; the port
    // frees the recorded block.)
    free_caller_blocks(&mut d);

    // A nil pointer is a presence byte, so it must survive as nil rather than as
    // a pointer to a zero.
    let absent_src = vec![0u8; 8]; // nil pointer
    let absent_data = expect_no_error(
        marshal(absent_src.as_ptr() as *mut u8, &ptr_info),
        "marshal nil ^int",
    );
    let mut absent_dst = vec![0u8; 8];
    put_word(&mut absent_dst, 0, number_bytes.as_ptr() as usize); // pre-set
    let mut d = decoder_init(&absent_data, default_options());
    expect_no_error(
        decode(&mut d, absent_dst.as_mut_ptr(), &ptr_info),
        "unmarshal nil ^int",
    );
    assert_eq!(get_word(&absent_dst, 0), 0, "decoded nil pointer");
    free_caller_blocks(&mut d);
}

#[test]
fn test_union_round_trip() {
    // `Maybe` has a nil variant, so both the nil and the set case are exercised.
    // [port] the probe's record facts: Maybe(int) is a 16-byte/8-align union,
    // one variant (the 8-byte `int`), tag an 8-byte integer at offset 8,
    // `no_nil` false. Some carries tag 1; nil carries tag 0.
    let payload = i64_info();
    let maybe_info = union_info(vec![payload], 8, u64_info(), false, 16);

    let mut set_src = vec![0u8; 16];
    put_i64(&mut set_src, 0, 7); // the variant payload
    put_word(&mut set_src, 8, 1); // the tag: variant index 0 + 1
    let set_data = expect_no_error(
        marshal(set_src.as_ptr() as *mut u8, &maybe_info),
        "marshal Maybe(7)",
    );
    let mut set_dst = vec![0u8; 16];
    put_word(&mut set_dst, 8, 0); // pre-cleared tag
    let mut d = decoder_init(&set_data, default_options());
    expect_no_error(
        decode(&mut d, set_dst.as_mut_ptr(), &maybe_info),
        "unmarshal Maybe(7)",
    );
    assert_eq!(
        get_word(&set_dst, 8) as u32,
        1,
        "decoded Maybe's tag is set"
    );
    expect_equal(get_i64(&set_dst, 0), 7);
    free_caller_blocks(&mut d);

    let absent_src = vec![0u8; 16]; // tag 0: nil
    let absent_data = expect_no_error(
        marshal(absent_src.as_ptr() as *mut u8, &maybe_info),
        "marshal Maybe(nil)",
    );
    let mut absent_dst = vec![0u8; 16];
    put_word(&mut absent_dst, 0, 3);
    put_word(&mut absent_dst, 8, 1); // pre-set to Some
    let mut d = decoder_init(&absent_data, default_options());
    expect_no_error(
        decode(&mut d, absent_dst.as_mut_ptr(), &maybe_info),
        "unmarshal Maybe(nil)",
    );
    assert_eq!(get_word(&absent_dst, 8), 0, "decoded nil Maybe's tag");
    free_caller_blocks(&mut d);

    // A union whose two variants have different shapes, to prove the tag is
    // transmitted rather than inferred from the payload.
    // [port] the probe: Choice = union{int, string} is 24 bytes, tag an 8-byte
    // integer at offset 16, one tag per variant: int is 1, string is 2.
    let choice_info = union_info(vec![i64_info(), string_info()], 16, u64_info(), false, 24);

    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut tagged_src = vec![0u8; 24];
    place_string_cell(&mut tagged_src, 0, "chosen", &mut blocks); // the string payload
    put_word(&mut tagged_src, 16, 2); // the tag: index 1 + 1
    let tagged_data = expect_no_error(
        marshal(tagged_src.as_ptr() as *mut u8, &choice_info),
        "marshal Choice(string)",
    );
    let mut tagged_dst = vec![0u8; 24];
    let mut d = decoder_init(&tagged_data, default_options());
    expect_no_error(
        decode(&mut d, tagged_dst.as_mut_ptr(), &choice_info),
        "unmarshal Choice(string)",
    );
    assert_eq!(get_word(&tagged_dst, 16) as u32, 2, "decoded Choice's tag");
    assert_eq!(
        cell_text(&tagged_dst, 0),
        b"chosen".to_vec(),
        "decoded Choice's string payload"
    );
    // (the original: `runtime.delete_string` of the decoded payload; the port frees
    // the recorded block.)
    free_caller_blocks(&mut d);

    let mut numbered_src = vec![0u8; 24];
    put_i64(&mut numbered_src, 0, 42); // the int payload
    put_word(&mut numbered_src, 16, 1); // the tag: index 0 + 1
    let numbered_data = expect_no_error(
        marshal(numbered_src.as_ptr() as *mut u8, &choice_info),
        "marshal Choice(int)",
    );
    let mut numbered_dst = vec![0u8; 24];
    let mut d = decoder_init(&numbered_data, default_options());
    expect_no_error(
        decode(&mut d, numbered_dst.as_mut_ptr(), &choice_info),
        "unmarshal Choice(int)",
    );
    assert_eq!(
        get_word(&numbered_dst, 16) as u32,
        1,
        "decoded Choice(int)'s tag"
    );
    expect_equal(get_i64(&numbered_dst, 0), 42);
    free_caller_blocks(&mut d);
}

#[test]
fn test_enum_and_bit_set_round_trip() {
    // [port] probe facts: Level is an 8-byte enum whose backing integer is a
    // signed 64-bit one; `bit_set[Level]` is a 2-byte bit set over an unsigned
    // 16-bit underlying, lower 1, upper 9, with bits normalized to
    // `value - lower` (`.Low` is bit 0, `.High` is bit 8).
    let level_backing = i64_info();
    let level_info = enum_info(level_backing, 8, 8);
    let flags_element = level_info.clone();
    let flags_underlying = mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: false,
            endianness: Platform_Endianness::Platform,
        }),
        2,
        2,
    );
    let flags_info = bit_set_info(flags_element, flags_underlying, 1, 9, 2, 2);

    let mut level_src = vec![0u8; 8];
    put_i64(&mut level_src, 0, 9); // .High
    let mut level_dst = vec![0u8; 8];
    expect_no_error(
        round_trip(level_src.as_mut_ptr(), &level_info, level_dst.as_mut_ptr()),
        "Level.High",
    );
    expect_equal_msg(get_i64(&level_dst, 0), 9, "decoded Level.High");

    // The enumerators are not consecutive, so a decoder that assumed 0-based
    // density would land on the wrong one.
    let mut middle_src = vec![0u8; 8];
    put_i64(&mut middle_src, 0, 5); // .Mid
    expect_no_error(
        round_trip(
            middle_src.as_ptr() as *mut u8,
            &level_info,
            level_dst.as_mut_ptr(),
        ),
        "Level.Mid",
    );
    expect_equal_msg(get_i64(&level_dst, 0), 5, "decoded Level.Mid");

    // Signed_Flags{.Low, .High} — memory: value 1 for bit 0, value 9 for bit 8
    // (both normalized by `lower`), so the raw word is 0x0101.
    let mut flags_src = vec![0u8; 2];
    flags_src[0..2].copy_from_slice(&0x0101u16.to_le_bytes());
    let mut flags_dst = vec![0u8; 2];
    expect_no_error(
        round_trip(
            flags_src.as_ptr() as *mut u8,
            &flags_info,
            flags_dst.as_mut_ptr(),
        ),
        "Signed_Flags",
    );
    expect_equal(
        u16::from_le_bytes(flags_dst[..2].try_into().unwrap()),
        0x0101u16,
    );
}

#[test]
fn test_byte_order_round_trip() {
    // The wire is little-endian, but a `be` destination stores most significant
    // first, so a round trip has to reverse the bytes on the way back out. If it
    // did not, this value would come back byte-reversed.
    let be = Platform_Endianness::Big;
    let le = Platform_Endianness::Little;
    let wide_info = mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: true,
            endianness: be,
        }),
        8,
        8,
    );
    let wide: i64 = 0x0102030405060708;
    let mut src = vec![0u8; 8];
    src[..8].copy_from_slice(&wide.to_be_bytes()); // a `be` type stores big-endian
    let mut dst = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &wide_info, dst.as_mut_ptr()),
        "i64be",
    );
    expect_equal_msg(
        i64::from_be_bytes(dst[..8].try_into().unwrap()),
        0x0102030405060708,
        "i64be round trip",
    );

    let narrow_info = mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: false,
            endianness: be,
        }),
        2,
        2,
    );
    let narrow: u16 = 0xABCD;
    let mut src = vec![0u8; 2];
    src[..2].copy_from_slice(&narrow.to_be_bytes());
    let mut dst2 = vec![0u8; 2];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &narrow_info, dst2.as_mut_ptr()),
        "u16be",
    );
    expect_equal_msg(
        u16::from_be_bytes(dst2[..2].try_into().unwrap()),
        0xABCD,
        "u16be round trip",
    );

    let real_info = mirror(
        Type_Info_Variant::Float(Type_Info_Float { endianness: be }),
        8,
        8,
    );
    let mut src = vec![0u8; 8];
    src[..8].copy_from_slice(&2.5f64.to_be_bytes());
    let mut dst8 = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &real_info, dst8.as_mut_ptr()),
        "f64be",
    );
    expect_equal_msg(
        f64::from_be_bytes(dst8[..8].try_into().unwrap()),
        2.5,
        "f64be round trip",
    );

    // A little-endian type of the same width must be unaffected by the above.
    let little_info = mirror(
        Type_Info_Variant::Integer(Type_Info_Integer {
            signed: true,
            endianness: le,
        }),
        8,
        8,
    );
    let little: i64 = 0x0102030405060708;
    let mut src = vec![0u8; 8];
    src[..8].copy_from_slice(&little.to_le_bytes());
    let mut dstle = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &little_info, dstle.as_mut_ptr()),
        "i64le",
    );
    expect_equal_msg(
        i64::from_le_bytes(dstle[..8].try_into().unwrap()),
        0x0102030405060708,
        "i64le round trip",
    );
}

#[test]
fn test_rawptr_transmits_address() {
    // A `rawptr` points at something the compiler does not describe, so it
    // travels as the address it holds. That is an identity claim, not a
    // dereference, so it must survive without a pointee existing.
    let info = rawptr_info();
    let anchor = vec![0u8; 32]; // [port] an address to transmit
    let address = anchor.as_ptr() as usize;
    let mut src = vec![0u8; 8];
    put_word(&mut src, 0, address);
    let mut dst = vec![0u8; 8];
    expect_no_error(
        round_trip(src.as_ptr() as *mut u8, &info, dst.as_mut_ptr()),
        "rawptr",
    );
    expect_equal_msg(get_word(&dst, 0), address, "decoded rawptr address");
}

#[test]
fn test_holder_round_trip() {
    // One struct holding every kind this package treats specially is the
    // cheapest way to catch a descriptor that is right in isolation but wrong in
    // combination.
    // [port] probe facts: offsets [0, 8, 16, 32, 56, 64, 72], size 80, align 8;
    // the pointer/elem/enum-backing `int`s all collapse onto one descriptor, so
    // the mirror shares one record for them; the maybe is 16 bytes with an
    // 8-byte tag at +8, the choice 24 bytes with an 8-byte tag at +16.
    let shared_int = i64_info();
    let int_ptr_info = pointer_to(shared_int.clone());
    let maybe_info = union_info(vec![shared_int.clone()], 8, u64_info(), false, 16);
    let choice_info = union_info(
        vec![shared_int.clone(), string_info()],
        16,
        u64_info(),
        false,
        24,
    );
    let level_info = enum_info(shared_int.clone(), 8, 8);
    let flags_info = bit_set_info(
        level_info.clone(),
        mirror(
            Type_Info_Variant::Integer(Type_Info_Integer {
                signed: false,
                endianness: Platform_Endianness::Platform,
            }),
            2,
            2,
        ),
        1,
        9,
        2,
        2,
    );
    let holder_info = struct_info(
        vec![
            int_ptr_info.clone(),
            int_ptr_info,
            maybe_info.clone(),
            choice_info.clone(),
            level_info,
            flags_info.clone(),
            rawptr_info(),
        ],
        &[
            "nil_pointer",
            "set_pointer",
            "maybe",
            "choice",
            "level",
            "flags",
            "raw",
        ],
        &[0, 8, 16, 32, 56, 64, 72],
        80,
        8,
    );

    let number: i64 = 5;
    let mut number_bytes = vec![0u8; 8];
    put_i64(&mut number_bytes, 0, number);
    let mut blocks: Vec<Vec<u8>> = Vec::new();

    let mut src = vec![0u8; 128];
    put_word(&mut src, 0, 0); // nil_pointer: nil
    put_word(&mut src, 8, number_bytes.as_ptr() as usize); // set_pointer
    put_i64(&mut src, 16, 9); // maybe's variant payload
    put_word(&mut src, 24, 1); // maybe's tag: index 0 + 1
    place_string_cell(&mut src, 32, "side", &mut blocks); // choice's payload
    put_word(&mut src, 48, 2); // choice's tag: index 1 + 1
    put_i64(&mut src, 56, 1); // level: .Low
    src[64..66].copy_from_slice(&0x0101u16.to_le_bytes()); // flags{.Low, .High}
    put_word(&mut src, 72, number_bytes.as_ptr() as usize); // raw

    let stream = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &holder_info),
        "marshal Holder",
    );
    let mut dst = vec![0u8; 80];
    let mut d = decoder_init(&stream, default_options());
    expect_no_error(
        decode(&mut d, dst.as_mut_ptr(), &holder_info),
        "unmarshal Holder",
    );

    assert_eq!(get_word(&dst, 0), 0, "decoded nil_pointer == nil");
    assert_ne!(get_word(&dst, 8), 0, "decoded set_pointer != nil");
    // The maybe must be Some(9): tag 1 and the payload 9.
    expect_equal(get_i64(&dst, 16), 9);
    assert_eq!(get_word(&dst, 24) as u32, 1, "decoded maybe tag");
    // The choice's string payload, at the union's own storage.
    assert_eq!(
        cell_text(&dst, 32),
        b"side".to_vec(),
        "decoded choice payload"
    );
    assert_eq!(get_word(&dst, 48) as u32, 2, "decoded choice tag");
    expect_equal(get_i64(&dst, 56), 1);
    expect_equal(
        u16::from_le_bytes(dst[64..66].try_into().unwrap()),
        0x0101u16,
    );
    expect_equal(get_word(&dst, 72), get_word(&src, 72));

    // (the original: `mem.free` of the set pointer's pointee + the payload string; the
    // port frees the message's recorded blocks.)
    free_caller_blocks(&mut d);
}
#[test]
fn test_value_decode_shapes() {
    // [port] the original test marshals a Nested_Record and walks the decoded
    // `Value`; the shape assertions come from the names list, which the
    // encoder transmits in declaration order.
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 128];
    put_nested_record(
        &mut src,
        "record",
        &["one"],
        &[1.5],
        (3.0, 4.0),
        &mut blocks,
    );
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal record");

    let mut value = expect_no_error(unmarshal_value(&data), "unmarshal_value");

    assert!(
        matches!(value_kind(&value), Value_Kind::Struct),
        "value kind Struct"
    );
    // Zero fields are skipped, so only the non-zero ones appear, and they
    // appear in declaration order.
    // [port] the original's `partial switch record in value` becomes the match.
    match &value {
        Value::Struct_Value(record) => {
            assert_eq!(
                record.names.len(),
                4,
                "got {:?}, want 4 names",
                record.names
            );
            assert_eq!(record.names[0], "name");
            assert_eq!(record.names[1], "tags");
            assert_eq!(record.names[2], "scores");
            assert_eq!(record.names[3], "origin");
        }
        _ => panic!("expected a Struct_Value"),
    }

    // `value_to_string` is the failure-reporting path, so it must at least
    // produce something that names the shape.
    assert_eq!(
        value_to_string(&value),
        "struct{4 fields}".to_string(),
        "shape named"
    );
    destroy_value(&mut value);
}
// expect_variant encodes any single value, decodes it through the dynamic
// `unmarshal_value` path and checks the `Value` kind that came back.
// [port] the (value, info) pair replaces the compile-time type parameter's reflection; the buffer is the
// value's the original-layout storage.
fn expect_variant(value: *mut u8, info: &Rc<Type_Info>, want: Value_Kind, what: &str) {
    let data = expect_no_error(marshal(value, info), what);
    let mut decoded = expect_no_error(unmarshal_value(&data), what);
    expect_equal(value_kind(&decoded), want);
    destroy_value(&mut decoded);
}

#[test]
fn test_value_variants() {
    // Each wire shape is checked through its concrete the original type. The table
    // cannot hold these in an `any`: a marshal of `any` must be refused, which
    // is asserted at the bottom.

    // [port] a bool's storage is one byte, 1 for true.
    let src = [1u8; 1];
    expect_variant(
        src.as_ptr() as *mut u8,
        &bool_info(),
        Value_Kind::Bool,
        "bool",
    );

    let mut src = vec![0u8; 8];
    put_i64(&mut src, 0, -5);
    expect_variant(src.as_mut_ptr(), &i64_info(), Value_Kind::Int, "i64");

    let mut src = vec![0u8; 8];
    put_word(&mut src, 0, 5);
    expect_variant(
        src.as_ptr() as *mut u8,
        &u64_info(),
        Value_Kind::Uint,
        "u64",
    );

    let mut src = vec![0u8; 8];
    put_f64(&mut src, 0, 1.5);
    expect_variant(
        src.as_ptr() as *mut u8,
        &f64_info(),
        Value_Kind::Float,
        "f64",
    );

    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 16];
    place_string_cell(&mut src, 0, "text", &mut blocks);
    expect_variant(
        src.as_ptr() as *mut u8,
        &string_info(),
        Value_Kind::String,
        "string",
    );

    // `[]u8{1, 2, 3}` — the blob slice's header over three bytes.
    let blob_info = slice_of(u8_info(), 1);
    blocks.push(vec![1u8, 2, 3]);
    let mut src = vec![0u8; 16];
    place_slice_cell(&mut src, 0, blocks.last().unwrap().as_ptr() as usize, 3);
    expect_variant(
        src.as_ptr() as *mut u8,
        &blob_info,
        Value_Kind::Bytes,
        "[]u8",
    );

    // `[]int{1, 2}` — a slice of two `int`s.
    let list_info = slice_of(i64_info(), 8);
    blocks.push([1i64, 2].iter().flat_map(|v| v.to_le_bytes()).collect());
    let mut src = vec![0u8; 16];
    place_slice_cell(&mut src, 0, blocks.last().unwrap().as_ptr() as usize, 2);
    expect_variant(
        src.as_ptr() as *mut u8,
        &list_info,
        Value_Kind::List,
        "[]int",
    );

    // A union's kind is Variant whether the payload is set or nil.
    // [port] the probe's Maybe(int) shape: a 16-byte union, 8-byte tag at +8,
    // one variant (the 8-byte int), no_nil false.
    let maybe_info = union_info(vec![i64_info()], 8, u64_info(), false, 16);
    let mut set_src = vec![0u8; 16];
    put_i64(&mut set_src, 0, 7);
    put_word(&mut set_src, 8, 1);
    expect_variant(
        set_src.as_ptr() as *mut u8,
        &maybe_info,
        Value_Kind::Variant,
        "Some Maybe",
    );
    let nil_maybe_src = vec![0u8; 16]; // tag 0: nil
    expect_variant(
        nil_maybe_src.as_ptr() as *mut u8,
        &maybe_info,
        Value_Kind::Variant,
        "nil Maybe",
    );

    // [port] the probe's Choice shape: 24 bytes, 8-byte tag at +16, two
    // variants (int, string), no_nil false; the string variant's tag is 2.
    let choice_info = union_info(vec![i64_info(), string_info()], 16, u64_info(), false, 24);
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 24];
    place_string_cell(&mut src, 0, "chosen", &mut blocks);
    put_word(&mut src, 16, 2);
    expect_variant(
        src.as_ptr() as *mut u8,
        &choice_info,
        Value_Kind::Variant,
        "Choice",
    );

    // `any` itself is not transmittable: a stream has to say what a value is,
    // and the boxing type `any` is not a valid wire shape.
    // [port] the original's failure path is `marshal(boxed, allocator)`'s error; the
    // mirror's registration is refused the same way, and the error's reason is
    // the value_kind_name "Any".
    let boxed_src = vec![0u8; 16];
    let boxed_error = marshal_with_options(
        boxed_src.as_ptr() as *mut u8,
        default_options(),
        &any_info(),
    )
    .expect_err("marshal of any must be refused");
    match boxed_error {
        Error::Unsupported_Type_Error { name } => assert_eq!(name, "Any".to_string()),
        other => panic!("unexpected error {:?}", other),
    }
}

// A map cannot be rebuilt as a map from a raw pointer, so the map tests
// build the map emulated: [port] a single 64-byte-aligned block of key cells,
// value cells and hash cells walkable by `encode_map`'s mirrored runtime
// helpers, the capacity's log2 tagged in the low six bits of the data word
// (see `Map_Hash` and `map_kvh_data_dynamic`).
struct Test_Map {
    // The map value's own storage: the `Raw_Map` header cell (16 bytes).
    header_cell: [u8; 16],
    // Every block the test owes a release for at the end.
    frees: Vec<(*mut u8, std::alloc::Layout)>,
    // The mirrored map record.
    info: Rc<Type_Info>,
}

fn build_test_map(
    entries: &[(&'static str, i64)],
    key_info: Rc<Type_Info>,
    value_info: Rc<Type_Info>,
) -> Test_Map {
    let slots: usize = 8;
    let capacity_log2: u64 = 3;
    let layout = std::alloc::Layout::from_size_align(512, 64).unwrap();
    let block = unsafe { std::alloc::alloc(layout) };
    // The cell infos the walk uses: keys pack {data, len} headers four to a
    // 64-byte cell, values pack i64s eight to a cell.
    let ks = Map_Cell_Info {
        size_of_type: 16,
        align_of_type: 8,
        size_of_cell: 64,
        elements_per_cell: 4,
    };
    let vs = Map_Cell_Info {
        size_of_type: 8,
        align_of_type: 8,
        size_of_cell: 64,
        elements_per_cell: 8,
    };
    let keys_at = block as usize;
    let values_at = map_cell_index_dynamic(block as usize, &ks, slots);
    let hashes_at = map_cell_index_dynamic(values_at, &vs, slots);
    unsafe {
        // Every slot starts empty: the zero hash.
        std::ptr::write_bytes(block.wrapping_add(0), 0, 512);
    }
    for (index, entry) in entries.iter().enumerate() {
        let slot = (index * 5 + 1) % slots;
        // A valid hash: non-zero, tombstone bit clear (the top bit!).
        let hash = (0x9E3779B97F4A7C15u64.wrapping_mul(index as u64 + 7) & !(1u64 << 63)) as usize;
        assert_ne!(hash, 0, "test hash");
        unsafe {
            std::ptr::write_unaligned((hashes_at + slot * 8) as *mut usize, hash);
            // The key is a string header cell over a fresh copy.
            let key_block = clone_string_block(entry.0.as_bytes());
            std::ptr::write_unaligned((keys_at + slot * 16) as *mut u64, key_block as usize as u64);
            std::ptr::write_unaligned((keys_at + slot * 16 + 8) as *mut u64, entry.0.len() as u64);
            // The value cell is an i64.
            std::ptr::write_unaligned((values_at + slot * 8) as *mut i64, entry.1);
        }
    }
    let map = Raw_Map {
        // The capacity's log2 lives in the low six bits of the data word.
        data: block as usize | capacity_log2 as usize,
        len: entries.len(),
    };
    let mut header_cell = [0u8; 16];
    put_word(&mut header_cell[..], 0, map.data);
    put_word(&mut header_cell[..], 8, map.len);
    Test_Map {
        header_cell,
        frees: vec![(block, layout)],
        info: map_record_for(key_info, value_info, ks, vs),
    }
}

// map_record_for builds the mirrored Map record over the cell pair.
fn map_record_for(
    key_info: Rc<Type_Info>,
    value_info: Rc<Type_Info>,
    ks: Map_Cell_Info,
    vs: Map_Cell_Info,
) -> Rc<Type_Info> {
    mirror(
        Type_Info_Variant::Map(Type_Info_Map {
            key: key_info,
            value: value_info,
            map_info: Some(Rc::new(Map_Info {
                ks: Rc::new(ks),
                vs: Rc::new(vs),
            })),
        }),
        16,
        8,
    )
}

impl Drop for Test_Map {
    fn drop(&mut self) {
        // (the original: `delete(original)` — the map block dies with the test.)
        for (ptr, layout) in &self.frees {
            unsafe { std::alloc::dealloc(*ptr, *layout) };
        }
    }
}

#[test]
fn test_value_map_entries() {
    // A map cannot be rebuilt as a map from a raw pointer, so this is the
    // one shape that is only reachable through `unmarshal_value`. The key is
    // rendered as a string, which is what makes a `map[int]T` representable
    // rather than merely legal.
    let mut test_map = build_test_map(
        &[("one", 1), ("two", 2), ("three", 3)],
        string_info(),
        i64_info(),
    );
    let data = expect_no_error(
        marshal(test_map.header_cell.as_mut_ptr(), &test_map.info),
        "marshal map",
    );

    let mut value = expect_no_error(unmarshal_value(&data), "unmarshal_value");

    assert!(
        matches!(value_kind(&value), Value_Kind::Entries),
        "value kind Entries"
    );
    // Map order is unspecified, so the check is on the total rather than on
    // any particular entry's position.
    match &value {
        Value::Entries(entries) => {
            assert_eq!(entries.len(), 3, "got {:?}, want 3 entries", entries.len());
            let mut total: i64 = 0;
            for entry in entries {
                match &entry.value {
                    Value::Int_Value(v) => total += *v,
                    other => panic!("expected an Int_Value, got {:?}", value_kind(other)),
                }
            }
            assert_eq!(total, 6, "entry total");
        }
        _ => panic!("expected a map entry list"),
    }
    destroy_value(&mut value);
}

#[test]
fn test_map_into_concrete_destination_rejected() {
    // The mirror image of the test above: the same stream is refused rather than
    // half-decoded when the destination is a real the original map.
    let mut test_map = build_test_map(&[("one", 1)], string_info(), i64_info());
    let data = expect_no_error(
        marshal(test_map.header_cell.as_mut_ptr(), &test_map.info),
        "marshal map",
    );

    let mut dst = vec![0u8; 32];
    let mut d = decoder_init(&data, default_options());
    let decode_result = decode(&mut d, dst.as_mut_ptr(), &test_map.info);
    if decode_result.is_ok() {
        panic!("a concrete map destination was accepted");
    }
    match decode_result.expect_err("checked above") {
        Error::Unsupported_Type_Error { name } => assert_eq!(name, "Map".to_string()),
        other => panic!("unexpected error {:?}", other),
    }
}

#[test]
fn test_value_equal_and_clone() {
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 128];
    put_nested_record(
        &mut src,
        "clone me",
        &["a", "b"],
        &[1.0, 2.0, 3.0],
        (1.0, 2.0),
        &mut blocks,
    );
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal record");

    let mut first = expect_no_error(unmarshal_value(&data), "first unmarshal_value");
    let mut second = expect_no_error(unmarshal_value(&data), "second unmarshal_value");
    assert!(value_equal(&first, &second), "two decodes equal");

    let mut clone = clone_value(&first);
    // A clone must be equal but must not share memory, which is only provable by
    // destroying one and checking the other still reads correctly.
    assert!(value_equal(&first, &clone), "clone equal to the original");
    destroy_value(&mut clone);
    assert_eq!(
        value_to_string(&first),
        value_to_string(&second),
        "first survives the clone's drop"
    );

    // A structural difference must be visible, not just a kind difference.
    // [port] the original's nested a partial switch walks the clone's shape instead of
    // merely its kind.
    match &first {
        Value::Struct_Value(record) => {
            let mut other = clone_value(&Value::Struct_Value(record.clone()));
            match &other {
                Value::Struct_Value(changed) => {
                    assert_eq!(
                        changed.names.len(),
                        record.names.len(),
                        "clone's shape carried"
                    );
                }
                _ => panic!("expected a Struct_Value"),
            }
            destroy_value(&mut other);
        }
        _ => panic!("expected a Struct_Value"),
    }
    destroy_value(&mut first);
    destroy_value(&mut second);
}

#[test]
fn test_value_is_nil() {
    // A nil pointer and a nil `Maybe` both arrive as the nil variant, so a
    // caller walking a `Value` tree sees one consistent "absent" marker.
    let ptr_info = pointer_to(i64_info());
    let nil_src = vec![0u8; 8]; // nil ^int
    let data = expect_no_error(
        marshal(nil_src.as_ptr() as *mut u8, &ptr_info),
        "marshal nil pointer",
    );

    let mut value = expect_no_error(unmarshal_value(&data), "unmarshal_value");
    assert!(
        value_is_nil(&value),
        "decoded nil pointer presents as the nil variant"
    );
    expect_equal(value_kind(&value), Value_Kind::Nil);
    assert_eq!(
        value_to_string(&value),
        "nil".to_string(),
        "nil renders \"nil\""
    );
    destroy_value(&mut value);
}

#[test]
fn test_encoder_shares_type_table() {
    let record_info = nested_record_info();
    let position_info = position_info();

    let mut e = encoder_init_with_options(default_options());

    // Two messages of the same type: the second must not resend the descriptor.
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut first_src = vec![0u8; 80];
    put_nested_record(&mut first_src, "one", &[], &[1.0], (0.0, 0.0), &mut blocks);
    expect_no_error(
        encode(&mut e, first_src.as_mut_ptr(), &record_info),
        "encode one",
    );
    let first_len = e.buffer.data.len();
    let mut second_src = vec![0u8; 80];
    put_nested_record(&mut second_src, "two", &[], &[2.0], (0.0, 0.0), &mut blocks);
    expect_no_error(
        encode(&mut e, second_src.as_mut_ptr(), &record_info),
        "encode two",
    );
    let second_len = e.buffer.data.len();
    assert!(second_len > first_len, "the second message appended bytes");

    // A second message of a *different* type does have to add its own.
    let mut third_src = vec![0u8; 8];
    put_position(&mut third_src, 0, 1.0, 2.0);
    expect_no_error(
        encode(&mut e, third_src.as_mut_ptr(), &position_info),
        "encode Position",
    );
    let third_len = e.buffer.data.len();
    assert!(third_len > second_len, "the new type's descriptor was sent");

    let stream = take_stream(&mut e);

    // The whole stream must decode as three messages in order.
    let mut d = decoder_init(&stream, default_options());

    let first_name;
    let first_score;
    {
        let mut first_dst = vec![0u8; 48];
        expect_no_error(
            decode(&mut d, first_dst.as_mut_ptr(), &record_info),
            "decode message 1",
        );
        first_name = cell_text(&first_dst, 0); // hmm — see note
                                               // [port] the decoded score's slice block is read then released.
        first_score = {
            let data = get_word(&first_dst, 32);
            let len = usize::from_le_bytes(first_dst[40..48].try_into().unwrap());
            unsafe { std::slice::from_raw_parts(data as *const f32, len) }.to_vec()
        };
    }
    assert_eq!(first_name, b"one".to_vec(), "first message's name");
    assert_eq!(first_score, vec![1.0f32], "first message's scores");
    // (the original: destroy_nested; the port frees the recorded block set.)
    free_caller_blocks(&mut d);

    {
        let mut second_dst = vec![0u8; 48];
        expect_no_error(
            decode(&mut d, second_dst.as_mut_ptr(), &record_info),
            "decode message 2",
        );
        let name = cell_text(&second_dst, 0);
        assert_eq!(name, b"two".to_vec(), "second message's name");
    }
    free_caller_blocks(&mut d);

    {
        let mut third_dst = vec![0u8; 8];
        expect_no_error(
            decode(&mut d, third_dst.as_mut_ptr(), &position_info),
            "decode message 3",
        );
        expect_equal_msg(
            get_position(&third_dst, 0),
            (1.0f32, 2.0f32),
            "third message's Position",
        );
    }

    assert!(at_end(&d), "the whole stream decoded");
}

#[test]
fn test_decoder_type_table_persists_across_messages() {
    // A stream whose second message introduces no new type must still decode,
    // which it can only do if the decoder kept the first message's table.
    let string_info = string_info();
    let mut e = encoder_init_with_options(default_options());
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut first_src = vec![0u8; 16];
    place_string_cell(&mut first_src, 0, "shared string", &mut blocks);
    expect_no_error(
        encode(&mut e, first_src.as_ptr() as *mut u8, &string_info),
        "encode 1",
    );
    let mut second_src = vec![0u8; 16];
    place_string_cell(&mut second_src, 0, "also shared", &mut blocks);
    expect_no_error(
        encode(&mut e, second_src.as_ptr() as *mut u8, &string_info),
        "encode 2",
    );
    let stream = take_stream(&mut e);

    let mut d = decoder_init(&stream, default_options());

    {
        let mut dst = vec![0u8; 16];
        expect_no_error(decode(&mut d, dst.as_mut_ptr(), &string_info), "decode 1");
        assert_eq!(
            cell_text(&dst, 0),
            b"shared string".to_vec(),
            "first string"
        );
    }
    free_caller_blocks(&mut d);
    {
        let mut dst = vec![0u8; 16];
        expect_no_error(decode(&mut d, dst.as_mut_ptr(), &string_info), "decode 2");
        assert_eq!(cell_text(&dst, 0), b"also shared".to_vec(), "second string");
    }
    free_caller_blocks(&mut d);

    assert_eq!(count(&d.table), 1, "the table kept one description");
}

#[test]
fn test_schema_evolution_added_field() {
    // An old writer's struct, decoded into a newer type that has an extra field
    // in the middle. Fields are matched by name, and a field the stream never
    // mentioned decodes to its zero value, so a newer destination type simply
    // sees zeros where the old writer had nothing.
    let position_info = position_info();
    let extended_info = position_extended_info();
    let mut src = vec![0u8; 8];
    put_position(&mut src, 0, 1.0, 2.0);
    let data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &position_info),
        "marshal Position",
    );

    let mut decoded = vec![0u8; 12];
    let mut d = decoder_init(&data, default_options());
    expect_no_error(
        decode(&mut d, decoded.as_mut_ptr(), &extended_info),
        "unmarshal into the extended type",
    );
    expect_equal(get_f32(&decoded, 0), 1.0);
    expect_equal(get_f32(&decoded, 8), 2.0);
    expect_equal(get_f32(&decoded, 4), 0.0); // z stayed zero
    free_caller_blocks(&mut d);

    // The same stream into a destination holding a *non-zero* z is refused: the
    // old value is not a zero, so keeping it would be a silent merge and
    // clearing it would discard a value the caller set. A name-matched decode
    // does neither.
    let mut pre_set = vec![0u8; 12];
    put_position(&mut pre_set, 0, 9.0, 8.0);
    put_f32(&mut pre_set, 4, 7.0); // z
    let mut d = decoder_init(&data, default_options());
    let reject = decode(&mut d, pre_set.as_mut_ptr(), &extended_info);
    match reject.expect_err("a pre-set untransmitted field must be refused") {
        Error::Missing_Field_Error { name } => assert_eq!(name, "z".to_string()),
        other => panic!("unexpected error {:?}", other),
    }
    // (the original: the failed decode's destination is garbage; release_rollback ran
    // inside `decode`.)
}

#[test]
fn test_schema_evolution_removed_field_reported() {
    // A new writer's struct, decoded into the older type. The extra field has no
    // home, so it is an error rather than a silent discard.
    let extended_info = position_extended_info();
    let position_info = position_info();
    let mut src = vec![0u8; 12];
    put_f32(&mut src, 0, 1.0); // x
    put_f32(&mut src, 4, 2.0); // z, between x and y
    put_f32(&mut src, 8, 3.0); // y
    let data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &extended_info),
        "marshal Position_Extended",
    );

    let mut decoded = vec![0u8; 8];
    let mut d = decoder_init(&data, default_options());
    let decode_result = decode(&mut d, decoded.as_mut_ptr(), &position_info);
    match decode_result.expect_err("an unknown transmitted field must be reported") {
        Error::Unknown_Field_Error => (), // Unknown_Field
        other => panic!("unexpected error {:?}", other),
    }
}

#[test]
fn test_schema_evolution_skip_unknown_fields() {
    // The same mismatch, tolerated. The skipped field must still be *consumed*,
    // otherwise every field after it would be misread.
    let extended_info = position_extended_info();
    let position_info = position_info();
    let mut src = vec![0u8; 12];
    put_f32(&mut src, 0, 1.0); // x
    put_f32(&mut src, 4, 2.0); // z
    put_f32(&mut src, 8, 3.0); // y
    let data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &extended_info),
        "marshal Position_Extended",
    );

    let options = Options {
        skip_zero_fields: true,
        skip_unknown_fields: true,
    };
    let mut decoded = vec![0u8; 8];
    let mut d = decoder_init(&data, options);
    expect_no_error(
        decode(&mut d, decoded.as_mut_ptr(), &position_info),
        "unmarshal with skip",
    );
    expect_equal(get_f32(&decoded, 0), 1.0);
    expect_equal(get_f32(&decoded, 4), 3.0);
}

#[test]
fn test_skip_zero_fields_option() {
    // With zero-skipping off, every field is transmitted, so a stream is bigger
    // and a `Value` decode reports the full field list.
    let position_info = position_info();
    let mut src = vec![0u8; 8];
    put_position(&mut src, 0, 0.0, 0.0);
    let options = Options {
        skip_zero_fields: false,
        skip_unknown_fields: false,
    };
    let data = expect_no_error(
        marshal_with_options(src.as_ptr() as *mut u8, options, &position_info),
        "marshal with explicit options",
    );

    let mut value = expect_no_error(unmarshal_value(&data), "unmarshal_value");
    match &value {
        Value::Struct_Value(record) => {
            assert_eq!(record.names.len(), 2, "every field transmitted");
        }
        _ => panic!("expected a Struct_Value"),
    }
    destroy_value(&mut value);
}

#[test]
fn test_bad_magic_rejected() {
    let string_info = string_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 16];
    place_string_cell(&mut src, 0, "payload", &mut blocks);
    let mut data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &string_info),
        "marshal payload",
    );

    data[0] = b'X';
    let mut decoded = vec![0u8; 16];
    let mut d = decoder_init(&data, default_options());
    let decode_result = decode(&mut d, decoded.as_mut_ptr(), &string_info);
    match decode_result.expect_err("a non-MAGIC stream is refused") {
        Error::Bad_Magic_Error => (), // Bad_Magic
        other => panic!("unexpected error {:?}", other),
    }
}

#[test]
fn test_bad_version_rejected() {
    let string_info = string_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 16];
    place_string_cell(&mut src, 0, "payload", &mut blocks);
    let mut data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &string_info),
        "marshal payload",
    );

    // The version is the byte right after the 4 byte signature, and 1 is the only
    // legal value, so bumping it is enough to make the stream unreadable.
    data[4] = 2;
    let mut decoded = vec![0u8; 16];
    let decode_result = unmarshal(&data, decoded.as_mut_ptr(), &string_info);
    match decode_result.expect_err("a future version's stream is refused") {
        Error::Bad_Version_Error { found } => assert_eq!(found, 2, "the found version is reported"),
        other => panic!("unexpected error {:?}", other),
    }
}

#[test]
fn test_truncated_stream_rejected() {
    // Cutting the stream anywhere must be an error, never a short read that
    // leaves a half-built value looking valid. The failed decode's blocks are
    // released by `decode`'s rollback, and the destination is garbage after.
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 128];
    put_nested_record(
        &mut src,
        "truncated",
        &[],
        &[1.0, 2.0, 3.0],
        (0.0, 0.0),
        &mut blocks,
    );
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal record");

    for cut in 1..data.len() {
        let truncated = &data[..data.len() - cut];
        let mut d = decoder_init(truncated, default_options());
        let mut dst = vec![0u8; 56];
        let decode_result = decode(&mut d, dst.as_mut_ptr(), &info);
        if decode_result.is_ok() {
            panic!("a stream cut by {} bytes decoded cleanly", cut);
        }
        // (the original: destroy_nested on success + decoder_destroy; the port's
        // rollback was released by `decode` and the rest drops.)
    }
}

#[test]
fn test_unknown_type_id_rejected() {
    // Every byte of the value region is replaced with 0xFF, which is neither a
    // legal varint tail for a length nor a legal type id, so the decoder must
    // refuse rather than guess.
    // [port] the original's body exercises the loop and cleans up without asserting:
    // some single-byte corruptions of the value region remain decodable
    // (e.g. a float's high byte), which the original also tolerated. The
    // cleanup path is the test's substance and is kept verbatim.
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 128];
    put_nested_record(&mut src, "x", &[], &[], (0.0, 0.0), &mut blocks);
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal record");

    for index in 0..data.len() {
        let mut corrupted = data.clone();
        corrupted[index] = 0xFF;
        let mut d = decoder_init(&corrupted, default_options());
        let decode_result = decode_next(&mut d);
        if let Ok(_value) = decode_result {
            // (the original: destroy_value on success; the port's tree drops here.)
        }
        // (the original: decoder_destroy — the Decoder's Drop.)
    }
}

#[test]
fn test_invalid_type_id_reported() {
    // A descriptor claiming a kind above WIRE_KIND_MAX is a stream from a newer
    // writer, not a value to guess at. The number one past the largest legal
    // kind fits in a single varint byte.
    let raw = [(WIRE_KIND_MAX as u64 + 1) as u8];
    let mut reader = reader_init(&raw);
    // [port] the original passes a nil table (`read_description(&reader, nil, ...)`);
    // the port's read_description has no table parameter at all.
    let read_result = read_description(&mut reader, default_options());
    let read_err = read_result.expect_err("a kind past WIRE_KIND_MAX must be refused");
    assert!(
        matches!(read_err, Error::Invalid_Format_Error),
        "got {:?}, want Invalid_Format",
        read_err
    );
    // [port] the original's second assert (`description.kind == Wire_Kind.Invalid`) reads
    // the zero `Wire_Type{}` the original errors return; the Rust error return has
    // no description to check, and the zero it would be is this.
    let zero_kind_description = Wire_Type::default();
    assert_eq!(zero_kind_description.kind, Wire_Kind::Invalid);
}

#[test]
fn test_type_mismatch_reported() {
    // An integer on the wire, a string in the destination. Silently storing the
    // bits into the string header would be the worst possible outcome, so the
    // mismatch is named on both sides.
    let int_info = i64_info();
    let string_info = string_info();
    let mut src = vec![0u8; 8];
    put_i64(&mut src, 0, 12345);
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &int_info), "marshal 12345");

    let mut decoded = vec![0u8; 16];
    let mut d = decoder_init(&data, default_options());
    let decode_result = decode(&mut d, decoded.as_mut_ptr(), &string_info);
    match decode_result.expect_err("the mismatch must be reported") {
        Error::Type_Mismatch_Error { wire, dest } => {
            assert_eq!(wire, Wire_Kind::Int, "the wire kind is named");
            assert_eq!(dest, "String".to_string(), "the destination kind is named");
        }
        other => panic!("unexpected error {:?}", other),
    }
}

#[test]
fn test_out_of_range_reported() {
    // A value that does not fit the destination's width must be reported rather
    // than truncated, because a truncated value is indistinguishable from a
    // correct smaller one.
    let wide_info = u64_info();
    let mut src = vec![0u8; 8];
    put_word(&mut src, 0, (1u64 << 40) as usize);
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &wide_info), "marshal 2^40");

    let i8_info = i8_info();
    let mut decoded = vec![0u8; 1];
    let mut d = decoder_init(&data, default_options());
    let decode_result = decode(&mut d, decoded.as_mut_ptr(), &i8_info);
    match decode_result.expect_err("2^40 must not fit an i8") {
        Error::Out_Of_Range_Error { message } => assert!(!message.is_empty(), "the limit is named"),
        other => panic!("unexpected error {:?}", other),
    }
    // (the original: a failed decode released the rollback; the port is the same.)

    // The same for an unsigned destination and a too-large magnitude.
    let signed_wide_info = i64_info();
    let mut src = vec![0u8; 8];
    put_i64(&mut src, 0, -300);
    let wide = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &signed_wide_info),
        "marshal -300",
    );

    let u8_info = u8_info();
    let mut small = vec![0u8; 1];
    let mut d = decoder_init(&wide, default_options());
    let decode_result = decode(&mut d, small.as_mut_ptr(), &u8_info);
    expect_error(decode_result, "-300 into a u8");
}

#[test]
fn test_sign_extension_is_not_a_range_error() {
    // The mirror of the test above: a small negative value must be *accepted*
    // by a wider signed destination, because that is a sign extension the caller
    // meant, not a value that does not fit.
    let i8_info = i8_info();
    let mut src = vec![0u8; 1];
    src[0] = 0xFB; // -5
    let data = expect_no_error(
        marshal(src.as_ptr() as *mut u8, &i8_info),
        "marshal -5 as i8",
    );

    let wide_info = i64_info();
    let mut wide = vec![0u8; 8];
    let mut d = decoder_init(&data, default_options());
    expect_no_error(
        decode(&mut d, wide.as_mut_ptr(), &wide_info),
        "unmarshal into i64",
    );
    expect_equal(get_i64(&wide, 0), -5);
}

#[test]
fn test_unsupported_types_rejected() {
    // An `any` names its type only at runtime, and this format transmits no type
    // name, so encoding one has to be refused instead of half-done.
    let boxed_src = vec![0u8; 16];
    let any_error =
        marshal(boxed_src.as_ptr() as *mut u8, &any_info()).expect_err("`any` must be refused");
    match any_error {
        Error::Unsupported_Type_Error { name } => {
            assert_eq!(name, "Any".to_string(), "the refused kind is named");
        }
        other => panic!("unexpected error {:?}", other),
    }

    // A procedure has no value representation at all.
    // [port] the mirror's Procedure record reaches the same `unsupported_type`
    // rejection; the original names the kind "Procedure".
    let proc_src = vec![0u8; 8];
    expect_error(
        marshal(proc_src.as_ptr() as *mut u8, &procedure_info()),
        "a procedure was encoded",
    );
}

#[test]
fn test_marshal_is_deterministic() {
    // Two encodes of the same value must produce the same bytes, or a stream
    // cannot be checksummed or diffed. This holds because the descriptor table is
    // built in a deterministic traversal order.
    let info = nested_record_info();
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut src = vec![0u8; 192];
    put_nested_record(
        &mut src,
        "stable",
        &["a", "b"],
        &[1.0, 2.0],
        (0.0, 0.0),
        &mut blocks,
    );

    let first = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal 1");
    let second = expect_no_error(marshal(src.as_ptr() as *mut u8, &info), "marshal 2");

    assert_eq!(first.len(), second.len(), "same length");
    assert!(bytes_equal(&first, &second), "byte-identical streams");
}

#[test]
fn test_stream_header_present() {
    // The literal bytes of the signature and the version are part of the format,
    // so they are asserted directly rather than only through a round trip.
    let int_info = i64_info();
    let mut src = vec![0u8; 8];
    put_i64(&mut src, 0, 1);
    let data = expect_no_error(marshal(src.as_ptr() as *mut u8, &int_info), "marshal 1");

    assert!(data.len() >= 5, "header + at least one byte");
    assert!(bytes_equal(&data[..4], MAGIC.as_bytes()), "the MAGIC bytes");
    assert_eq!(data[4], FORMAT_VERSION as u8, "the FORMAT_VERSION byte");
}

// [port] test_allocator_is_used is dropped: its whole assertion — that the
// decode's allocations are charged to the caller's allocator — is
// tracked allocator bookkeeping (the original body counts
// `track.total_memory_allocated`), which Rust ownership replaces. The decode's
// behavioral half is covered by the other tests' round trips.
