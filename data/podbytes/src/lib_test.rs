use crate::{
    bytes_of, bytes_of_mut, bytes_of_slice, bytes_of_slice_mut, cast, cast_mut, cast_ref,
    cast_slice, cast_slice_mut, fill_zeroed, fill_zeroes, from_bytes, pod_collect_to_vec,
    pod_read_unaligned, try_cast, try_cast_slice, try_cast_slice_mut, try_from_bytes,
    try_pod_read_unaligned, try_zeroed, zeroed, zeroed_box, zeroed_slice_box, zeroed_vec,
    CheckedBitPattern, Pod, PodCastError, Zeroable,
};

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, podbytes::Pod, podbytes::Zeroable)]
struct DirectedVertex {
    position: [f32; 3],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[podbytes(crate = "::podbytes")]
struct CustomPath {
    value: u32,
}

#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
struct Wrap<T> {
    inner: T,
}

#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
struct Bounded<T: Copy>
where
    T: 'static,
{
    inner: T,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
struct Fixed<T, const N: usize> {
    values: [T; N],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
struct ManualPod {
    a: u16,
    b: u16,
}

unsafe impl Zeroable for ManualPod {}
unsafe impl Pod for ManualPod {}

#[repr(align(4))]
struct AlignedBytes([u8; 5]);

#[repr(align(4))]
struct AlignedU16([u16; 3]);

#[repr(align(4))]
struct AlignedU32([u32; 1]);

#[test]
fn derive_and_bytes_of_round_trip() {
    let vertex = Vertex {
        position: [1.0, 2.0, 3.0],
        uv: [0.5, 0.25],
    };
    let bytes = bytes_of(&vertex);
    assert_eq!(bytes.len(), core::mem::size_of::<Vertex>(), "byte length");
    let borrowed: &Vertex = from_bytes(bytes);
    assert_eq!(*borrowed, vertex, "from_bytes round trip");
    let owned: Vertex = pod_read_unaligned(bytes);
    assert_eq!(owned, vertex, "pod_read_unaligned round trip");

    let directed = DirectedVertex {
        position: [4.0, 5.0, 6.0],
        uv: [0.75, 0.125],
    };
    let directed_bytes = bytes_of(&directed);
    let directed_back: &DirectedVertex = from_bytes(directed_bytes);
    assert_eq!(*directed_back, directed, "directed round trip");

    let directed_ref: &Vertex = cast_ref(&directed);
    assert_eq!(bytes_of(directed_ref), directed_bytes, "cast_ref byte view");

    let custom = CustomPath { value: 0x1234_5678 };
    let custom_bytes = bytes_of(&custom);
    let custom_back: &CustomPath = from_bytes(custom_bytes);
    assert_eq!(*custom_back, custom, "custom crate path round trip");
    return;
}

#[test]
fn bytes_mut_and_slice_views() {
    let mut value = 0u32;
    let bytes = bytes_of_mut(&mut value);
    assert_eq!(bytes.len(), 4, "u32 byte length");
    bytes[0] = 0xab;
    assert_eq!(bytes_of(&value)[0], 0xab, "mutable byte view writes");

    let mut values = [1u32, 2, 3];
    {
        let slice_bytes = bytes_of_slice_mut(&mut values);
        assert_eq!(slice_bytes.len(), 12, "slice byte length");
        slice_bytes[0] = 0xcd;
    }
    assert_eq!(bytes_of_slice(&values)[0], 0xcd, "slice byte write");
    return;
}

#[test]
fn cast_slices_and_values() {
    let words = [0x1234_5678u32, 0x9abc_def0u32];
    let halfwords: &[u16] = cast_slice(&words);
    assert_eq!(halfwords.len(), 4, "halfword count");
    let back: &[u32] = cast_slice(halfwords);
    assert_eq!(back, &words[..], "word round trip");

    let vertex_bytes: [u8; 20] = [7u8; 20];
    let vertices: &[Vertex] = pod_align_to_vertices(&vertex_bytes);
    assert_eq!(vertices.len(), 1, "vertex count from aligned bytes");

    let state: (u32, u32) = (0x1122_3344, 0x5566_7788);
    let state_bytes = bytes_of(&state);
    assert_eq!(state_bytes.len(), 8, "tuple byte length");
    let state_back: (u32, u32) = cast([0u32; 2]);
    assert_eq!(state_back, (0, 0), "array to tuple cast");
    let array: [u32; 2] = cast(state);
    assert_eq!(array[0], 0x1122_3344, "tuple to array low");
    assert_eq!(array[1], 0x5566_7788, "tuple to array high");

    let packed: [u8; 4] = [1, 2, 3, 4];
    let packed_word: u32 = cast(packed);
    assert_eq!(
        packed_word,
        u32::from_ne_bytes(packed),
        "array to integer cast"
    );

    let mut mutable_words = [0u32];
    {
        let byte_slice: &mut [u8] = cast_slice_mut(&mut mutable_words);
        byte_slice[0] = 1;
        byte_slice[1] = 2;
        byte_slice[2] = 3;
        byte_slice[3] = 4;
    }
    assert_eq!(
        mutable_words[0],
        u32::from_ne_bytes([1, 2, 3, 4]),
        "mutable slice cast"
    );

    let mut mutable_word = 0xffff_ffffu32;
    {
        let signed: &mut i32 = cast_mut(&mut mutable_word);
        *signed = -1;
    }
    assert_eq!(mutable_word, u32::MAX, "mutable single cast");

    let mismatch = try_cast::<u32, u16>(0u32);
    assert_eq!(mismatch, Err(PodCastError::SizeMismatch), "size mismatch");
    return;
}

fn pod_align_to_vertices(bytes: &[u8]) -> &[Vertex] {
    match try_cast_slice::<u8, Vertex>(bytes) {
        Ok(vertices) => return vertices,
        Err(error) => panic!("vertex cast failed: {}", error),
    }
}

#[test]
fn cast_slice_errors() {
    let storage = AlignedBytes([0u8; 5]);
    let misaligned: &[u8] = &storage.0[1..5];
    let result = try_cast_slice::<u8, u32>(misaligned);
    assert_eq!(
        result,
        Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned),
        "alignment error"
    );

    let aligned: &[u8] = &storage.0[0..4];
    let success = try_cast_slice::<u8, u32>(aligned);
    assert!(success.is_ok(), "aligned cast succeeds");

    let slop_storage = AlignedU16([1, 2, 3]);
    let slop = try_cast_slice::<u16, u32>(&slop_storage.0);
    assert_eq!(
        slop,
        Err(PodCastError::OutputSliceWouldHaveSlop),
        "slop error"
    );

    let mut mutable_slop_storage = AlignedU16([1, 2, 3]);
    let slop_mut = try_cast_slice_mut::<u16, u32>(&mut mutable_slop_storage.0);
    assert_eq!(
        slop_mut,
        Err(PodCastError::OutputSliceWouldHaveSlop),
        "mutable slop error"
    );

    let length_error = try_pod_read_unaligned::<u32>(&[1u8, 2, 3]);
    assert_eq!(
        length_error,
        Err(PodCastError::SizeMismatch),
        "unaligned read length"
    );

    let display = format!("{}", PodCastError::SizeMismatch);
    assert_eq!(display, "size mismatch", "display text");
    return;
}

#[test]
fn from_bytes_and_unaligned_errors() {
    let storage = AlignedBytes([1, 2, 3, 4, 5]);
    let valid = try_from_bytes::<u32>(&storage.0[0..4]);
    match valid {
        Ok(value) => assert_eq!(*value, u32::from_ne_bytes([1, 2, 3, 4]), "value"),
        Err(error) => panic!("valid from_bytes failed: {}", error),
    }

    let bad_length = try_from_bytes::<u32>(&storage.0[0..3]);
    assert_eq!(
        bad_length,
        Err(PodCastError::SizeMismatch),
        "bad length error"
    );

    let bad_alignment = try_from_bytes::<u32>(&storage.0[1..5]);
    assert_eq!(
        bad_alignment,
        Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned),
        "bad alignment error"
    );

    let raw = [0x78u8, 0x56, 0x34, 0x12];
    let unaligned: u32 = pod_read_unaligned(&raw);
    assert_eq!(unaligned, u32::from_ne_bytes(raw), "unaligned read");

    let aligned = AlignedU32([0xdead_beef]);
    let bytes = bytes_of(&aligned.0);
    let via_from_bytes: &u32 = from_bytes(bytes);
    assert_eq!(*via_from_bytes, 0xdead_beef, "from_bytes aligned");
    return;
}

#[test]
fn zeroed_and_fill_functions() {
    let value: Vertex = zeroed();
    assert_eq!(value.position, [0.0, 0.0, 0.0], "zero position");
    assert_eq!(value.uv, [0.0, 0.0], "zero uv");
    let from_trait = Vertex::zeroed();
    assert_eq!(from_trait, value, "trait zeroed");

    let zero_result = try_zeroed::<u32>();
    assert_eq!(zero_result, Ok(0u32), "try_zeroed");

    let boxed = zeroed_box::<u32>();
    assert_eq!(*boxed, 0u32, "zeroed_box");
    let boxed_slice = zeroed_slice_box::<u16>(3);
    assert_eq!(boxed_slice.len(), 3, "zeroed slice length");
    let mut index = 0usize;
    while index < boxed_slice.len() {
        assert_eq!(boxed_slice[index], 0u16, "zeroed slice value");
        index += 1;
    }
    let zero_vec = zeroed_vec::<u32>(4);
    assert_eq!(zero_vec.len(), 4, "zeroed vec length");
    for value in &zero_vec {
        assert_eq!(*value, 0u32, "zeroed vec value");
    }

    let mut values = [5u32, 6, 7];
    let filled = fill_zeroed(&mut values);
    assert_eq!(filled.len(), 3, "fill_zeroed length");
    for value in &values {
        assert_eq!(*value, 0u32, "fill_zeroed value");
    }
    values[0] = 9;
    fill_zeroes(&mut values);
    assert_eq!(values[0], 0u32, "fill_zeroes value");
    return;
}

#[test]
fn wrap_generics_and_manual_pod() {
    let wrapped = Wrap {
        inner: 0x1122_3344u32,
    };
    let wrapped_bytes = bytes_of(&wrapped);
    assert_eq!(wrapped_bytes.len(), 4, "wrap byte length");
    let wrapped_back: &Wrap<u32> = from_bytes(wrapped_bytes);
    assert_eq!(*wrapped_back, wrapped, "wrap round trip");

    let bounded = Bounded {
        inner: 0x5566_7788u32,
    };
    let bounded_back: &Bounded<u32> = from_bytes(bytes_of(&bounded));
    assert_eq!(*bounded_back, bounded, "bounded round trip");

    let fixed = Fixed {
        values: [1u16, 2, 3],
    };
    let fixed_bytes = bytes_of(&fixed);
    assert_eq!(fixed_bytes.len(), 6, "fixed byte length");
    let fixed_back: &Fixed<u16, 3> = from_bytes(fixed_bytes);
    assert_eq!(*fixed_back, fixed, "fixed round trip");

    let manual = ManualPod { a: 1, b: 2 };
    let manual_bytes = bytes_of(&manual);
    assert_eq!(manual_bytes.len(), 4, "manual pod byte length");
    let manual_back: &ManualPod = from_bytes(manual_bytes);
    assert_eq!(*manual_back, manual, "manual pod round trip");
    return;
}

#[test]
fn pod_collect_works_across_sizes() {
    let source = [1u16, 2u16, 3u16];
    let bytes: Vec<u8> = pod_collect_to_vec(&source);
    let expected = bytes_of_slice(&source);
    assert_eq!(bytes.len(), expected.len(), "collected byte length");
    let mut index = 0usize;
    while index < expected.len() {
        assert_eq!(bytes[index], expected[index], "collected byte value");
        index += 1;
    }

    let words: Vec<u32> = pod_collect_to_vec(&source);
    assert_eq!(words.len(), 2, "padded word count");
    let word_bytes = bytes_of_slice(&words);
    assert_eq!(word_bytes[0], expected[0], "padded byte 0");
    assert_eq!(word_bytes[1], expected[1], "padded byte 1");
    assert_eq!(word_bytes[6], 0u8, "padding byte 6");
    assert_eq!(word_bytes[7], 0u8, "padding byte 7");

    let exact_source = [1u16, 2u16, 3u16, 4u16];
    let exact: Vec<u32> = pod_collect_to_vec(&exact_source);
    assert_eq!(exact.len(), 2, "exact word count");
    let exact_bytes = bytes_of_slice(&exact);
    let source_bytes = bytes_of_slice(&exact_source);
    let mut byte_index = 0usize;
    while byte_index < source_bytes.len() {
        assert_eq!(
            exact_bytes[byte_index], source_bytes[byte_index],
            "exact byte value"
        );
        byte_index += 1;
    }
    return;
}

#[test]
fn checked_bit_pattern_minimal() {
    let valid_char: bool = <char as CheckedBitPattern>::is_valid_bit_pattern(&65u32);
    let invalid_char: bool = <char as CheckedBitPattern>::is_valid_bit_pattern(&0x0011_0000u32);
    assert!(valid_char, "valid char bit pattern");
    assert!(!invalid_char, "invalid char bit pattern");

    let valid_bool: bool = <bool as CheckedBitPattern>::is_valid_bit_pattern(&1u8);
    let invalid_bool: bool = <bool as CheckedBitPattern>::is_valid_bit_pattern(&2u8);
    assert!(valid_bool, "valid bool bit pattern");
    assert!(!invalid_bool, "invalid bool bit pattern");
    return;
}
