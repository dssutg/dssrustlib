//! Byte-view helpers and POD marker traits.
//!
//! The crate provides marker traits for plain-old-data types, safe byte views
//! and casts between such types, and derive macros for the marker traits. All
//! casts check alignment and size at runtime unless they are the panicking
//! variants, which report the same failures as a panic.
#![allow(non_camel_case_types)]

extern crate self as podbytes;

use core::mem::size_of;
use core::mem::size_of_val;
use core::ptr;

pub use podbytes_derive::{AnyBitPattern, NoUninit, Pod, Zeroable};

/// Marker for types whose all-zero bit pattern is valid.
///
/// # Safety
///
/// All-zero bytes must be a valid value of the type.
pub unsafe trait Zeroable: Sized {
    /// Returns the all-zero value of the type.
    fn zeroed() -> Self {
        return unsafe { core::mem::zeroed() };
    }
}

/// Marker for plain-old-data types.
///
/// # Safety
///
/// The type must have no padding bytes, no uninitialized bytes, no interior
/// mutability, no pointer-like invariants, and every bit pattern must be a
/// valid value of the type. It must also be inhabited.
pub unsafe trait Pod: Zeroable + Copy + 'static {}

/// Marker for types where every bit pattern is a valid value.
pub unsafe trait AnyBitPattern: Zeroable + Sized + Copy + 'static {}

/// Marker for types with no uninitialized or padding bytes.
pub unsafe trait NoUninit: Sized + Copy + 'static {}

/// Minimal checked-bit-pattern trait.
///
/// # Safety
///
/// `Self` must have the same layout as `Self::Bits`, except that
/// `is_valid_bit_pattern` rejects the bit patterns that are not valid values.
pub unsafe trait CheckedBitPattern: Copy {
    /// The bit representation used for checking.
    type Bits: AnyBitPattern;

    /// Returns true when `bits` is a valid representation of `Self`.
    fn is_valid_bit_pattern(bits: &Self::Bits) -> bool;
}

unsafe impl<T: Pod> AnyBitPattern for T {}
unsafe impl<T: Pod> NoUninit for T {}

unsafe impl<T: AnyBitPattern> CheckedBitPattern for T {
    type Bits = T;

    fn is_valid_bit_pattern(bits: &T) -> bool {
        let _ = bits;
        return true;
    }
}

unsafe impl CheckedBitPattern for char {
    type Bits = u32;

    fn is_valid_bit_pattern(bits: &u32) -> bool {
        return core::char::from_u32(*bits).is_some();
    }
}

unsafe impl CheckedBitPattern for bool {
    type Bits = u8;

    fn is_valid_bit_pattern(bits: &u8) -> bool {
        return *bits == 0 || *bits == 1;
    }
}

/// The failures that can occur while casting between POD data forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PodCastError {
    /// The target type needs a stronger alignment than the input provides.
    TargetAlignmentGreaterAndInputNotAligned,
    /// The output slice length would not cover the input bytes evenly.
    OutputSliceWouldHaveSlop,
    /// The source and target types have different sizes.
    SizeMismatch,
    /// The source and target alignments differ where an exact match is needed.
    AlignmentMismatch,
}

impl core::fmt::Display for PodCastError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PodCastError::TargetAlignmentGreaterAndInputNotAligned => {
                return write!(f, "target alignment greater and input not aligned");
            }
            PodCastError::OutputSliceWouldHaveSlop => {
                return write!(f, "output slice would have slop");
            }
            PodCastError::SizeMismatch => {
                return write!(f, "size mismatch");
            }
            PodCastError::AlignmentMismatch => {
                return write!(f, "alignment mismatch");
            }
        }
    }
}

impl std::error::Error for PodCastError {}

macro_rules! impl_zeroable_and_pod {
    ($($type:ty),*) => {
        $(
            unsafe impl Zeroable for $type {}
            unsafe impl Pod for $type {}
        )*
    };
}

impl_zeroable_and_pod!(
    (),
    u8,
    i8,
    u16,
    i16,
    u32,
    i32,
    u64,
    i64,
    u128,
    i128,
    usize,
    isize,
    f32,
    f64
);

unsafe impl Zeroable for bool {}
unsafe impl Zeroable for char {}
unsafe impl NoUninit for bool {}
unsafe impl NoUninit for char {}

unsafe impl<T: Zeroable, const N: usize> Zeroable for [T; N] {}
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}

unsafe impl<T: ?Sized> Zeroable for core::marker::PhantomData<T> {}
unsafe impl<T: ?Sized + 'static> Pod for core::marker::PhantomData<T> {}
unsafe impl Zeroable for core::marker::PhantomPinned {}
unsafe impl Pod for core::marker::PhantomPinned {}

unsafe impl<T: Zeroable> Zeroable for core::num::Wrapping<T> {}
unsafe impl<T: Pod> Pod for core::num::Wrapping<T> {}
unsafe impl<T: Zeroable> Zeroable for core::mem::ManuallyDrop<T> {}
unsafe impl<T: Pod> Pod for core::mem::ManuallyDrop<T> {}
unsafe impl<T> Zeroable for core::mem::MaybeUninit<T> {}
unsafe impl<T: AnyBitPattern> AnyBitPattern for core::mem::MaybeUninit<T> {}

macro_rules! impl_tuple_markers {
    ($($name:ident),+) => {
        unsafe impl<$($name: Zeroable),+> Zeroable for ($($name,)+) {}
        unsafe impl<$($name: Pod),+> Pod for ($($name,)+) {}
    };
}

impl_tuple_markers!(A);
impl_tuple_markers!(A, B);
impl_tuple_markers!(A, B, C);
impl_tuple_markers!(A, B, C, D);
impl_tuple_markers!(A, B, C, D, E);
impl_tuple_markers!(A, B, C, D, E, F);
impl_tuple_markers!(A, B, C, D, E, F, G);
impl_tuple_markers!(A, B, C, D, E, F, G, H);
impl_tuple_markers!(A, B, C, D, E, F, G, H, I);
impl_tuple_markers!(A, B, C, D, E, F, G, H, I, J);
impl_tuple_markers!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple_markers!(A, B, C, D, E, F, G, H, I, J, K, L);

fn is_aligned_to(address: *const (), align: usize) -> bool {
    return (address as usize) % align == 0;
}

/// Re-interprets `&T` as `&[u8]`.
pub fn bytes_of<T: NoUninit>(value: &T) -> &[u8] {
    let length = size_of::<T>();
    if length == 0 {
        return &[];
    }
    return unsafe { core::slice::from_raw_parts(value as *const T as *const u8, length) };
}

/// Re-interprets `&mut T` as `&mut [u8]`.
pub fn bytes_of_mut<T: NoUninit + AnyBitPattern>(value: &mut T) -> &mut [u8] {
    let length = size_of::<T>();
    if length == 0 {
        return &mut [];
    }
    return unsafe { core::slice::from_raw_parts_mut(value as *mut T as *mut u8, length) };
}

/// Re-interprets `&[T]` as `&[u8]`.
pub fn bytes_of_slice<T: NoUninit>(values: &[T]) -> &[u8] {
    let length = size_of_val(values);
    if length == 0 {
        return &[];
    }
    return unsafe { core::slice::from_raw_parts(values.as_ptr() as *const u8, length) };
}

/// Re-interprets `&mut [T]` as `&mut [u8]`.
pub fn bytes_of_slice_mut<T: NoUninit + AnyBitPattern>(values: &mut [T]) -> &mut [u8] {
    let length = size_of_val(values);
    if length == 0 {
        return &mut [];
    }
    return unsafe { core::slice::from_raw_parts_mut(values.as_mut_ptr() as *mut u8, length) };
}

/// Re-interprets `&[u8]` as `&T`.
///
/// Panics when the slice has the wrong length or is not aligned for `T`.
pub fn from_bytes<T: AnyBitPattern>(bytes: &[u8]) -> &T {
    match try_from_bytes(bytes) {
        Ok(value) => return value,
        Err(error) => panic!("from_bytes failed: {}", error),
    }
}

/// Re-interprets `&mut [u8]` as `&mut T`.
///
/// Panics when the slice has the wrong length or is not aligned for `T`.
pub fn from_bytes_mut<T: NoUninit + AnyBitPattern>(bytes: &mut [u8]) -> &mut T {
    match try_from_bytes_mut(bytes) {
        Ok(value) => return value,
        Err(error) => panic!("from_bytes_mut failed: {}", error),
    }
}

/// Re-interprets `&[u8]` as `&T`.
pub fn try_from_bytes<T: AnyBitPattern>(bytes: &[u8]) -> Result<&T, PodCastError> {
    if bytes.len() != size_of::<T>() {
        return Err(PodCastError::SizeMismatch);
    }
    if !is_aligned_to(bytes.as_ptr() as *const (), core::mem::align_of::<T>()) {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    return Ok(unsafe { &*(bytes.as_ptr() as *const T) });
}

/// Re-interprets `&mut [u8]` as `&mut T`.
pub fn try_from_bytes_mut<T: NoUninit + AnyBitPattern>(
    bytes: &mut [u8],
) -> Result<&mut T, PodCastError> {
    if bytes.len() != size_of::<T>() {
        return Err(PodCastError::SizeMismatch);
    }
    if !is_aligned_to(bytes.as_ptr() as *const (), core::mem::align_of::<T>()) {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    return Ok(unsafe { &mut *(bytes.as_mut_ptr() as *mut T) });
}

/// Reads a `T` from bytes without requiring the input alignment.
pub fn pod_read_unaligned<T: AnyBitPattern>(bytes: &[u8]) -> T {
    match try_pod_read_unaligned(bytes) {
        Ok(value) => return value,
        Err(error) => panic!("pod_read_unaligned failed: {}", error),
    }
}

/// Reads a `T` from bytes without requiring the input alignment.
pub fn try_pod_read_unaligned<T: AnyBitPattern>(bytes: &[u8]) -> Result<T, PodCastError> {
    if bytes.len() != size_of::<T>() {
        return Err(PodCastError::SizeMismatch);
    }
    return Ok(unsafe { (bytes.as_ptr() as *const T).read_unaligned() });
}

/// Casts `A` into `B` by value.
///
/// Panics when the types have different sizes.
pub fn cast<A: NoUninit, B: AnyBitPattern>(value: A) -> B {
    match try_cast(value) {
        Ok(result) => return result,
        Err(error) => panic!("cast failed: {}", error),
    }
}

/// Casts `A` into `B` by value.
pub fn try_cast<A: NoUninit, B: AnyBitPattern>(value: A) -> Result<B, PodCastError> {
    if size_of::<A>() != size_of::<B>() {
        return Err(PodCastError::SizeMismatch);
    }
    return Ok(unsafe { ptr::read_unaligned(&value as *const A as *const B) });
}

/// Casts `&A` into `&B`.
///
/// Panics when the size or alignment does not match.
pub fn cast_ref<A: NoUninit, B: AnyBitPattern>(value: &A) -> &B {
    match try_cast_ref(value) {
        Ok(result) => return result,
        Err(error) => panic!("cast_ref failed: {}", error),
    }
}

/// Casts `&A` into `&B`.
pub fn try_cast_ref<A: NoUninit, B: AnyBitPattern>(value: &A) -> Result<&B, PodCastError> {
    if core::mem::align_of::<B>() > core::mem::align_of::<A>()
        && !is_aligned_to(value as *const A as *const (), core::mem::align_of::<B>())
    {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    if size_of::<A>() != size_of::<B>() {
        return Err(PodCastError::SizeMismatch);
    }
    return Ok(unsafe { &*(value as *const A as *const B) });
}

/// Casts `&mut A` into `&mut B`.
///
/// Panics when the size or alignment does not match.
pub fn cast_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern>(value: &mut A) -> &mut B {
    match try_cast_mut(value) {
        Ok(result) => return result,
        Err(error) => panic!("cast_mut failed: {}", error),
    }
}

/// Casts `&mut A` into `&mut B`.
pub fn try_cast_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern>(
    value: &mut A,
) -> Result<&mut B, PodCastError> {
    if core::mem::align_of::<B>() > core::mem::align_of::<A>()
        && !is_aligned_to(value as *const A as *const (), core::mem::align_of::<B>())
    {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    if size_of::<A>() != size_of::<B>() {
        return Err(PodCastError::SizeMismatch);
    }
    return Ok(unsafe { &mut *(value as *mut A as *mut B) });
}

/// Casts `&[A]` into `&[B]`.
///
/// Panics when the alignment or total byte length does not fit.
pub fn cast_slice<A: NoUninit, B: AnyBitPattern>(values: &[A]) -> &[B] {
    match try_cast_slice(values) {
        Ok(result) => return result,
        Err(error) => panic!("cast_slice failed: {}", error),
    }
}

/// Casts `&mut [A]` into `&mut [B]`.
///
/// Panics when the alignment or total byte length does not fit.
pub fn cast_slice_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern>(
    values: &mut [A],
) -> &mut [B] {
    match try_cast_slice_mut(values) {
        Ok(result) => return result,
        Err(error) => panic!("cast_slice_mut failed: {}", error),
    }
}

/// Casts `&[A]` into `&[B]`, possibly changing the length.
pub fn try_cast_slice<A: NoUninit, B: AnyBitPattern>(values: &[A]) -> Result<&[B], PodCastError> {
    if core::mem::align_of::<B>() > core::mem::align_of::<A>()
        && !is_aligned_to(values.as_ptr() as *const (), core::mem::align_of::<B>())
    {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    let input_bytes = size_of_val(values);
    let size_a = size_of::<A>();
    let size_b = size_of::<B>();
    if size_a == size_b {
        return Ok(unsafe {
            core::slice::from_raw_parts(values.as_ptr() as *const B, values.len())
        });
    }
    if (size_b != 0 && input_bytes % size_b == 0) || (size_b == 0 && input_bytes == 0) {
        let new_len = if size_b != 0 { input_bytes / size_b } else { 0 };
        return Ok(unsafe { core::slice::from_raw_parts(values.as_ptr() as *const B, new_len) });
    }
    return Err(PodCastError::OutputSliceWouldHaveSlop);
}

/// Casts `&mut [A]` into `&mut [B]`, possibly changing the length.
pub fn try_cast_slice_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern>(
    values: &mut [A],
) -> Result<&mut [B], PodCastError> {
    if core::mem::align_of::<B>() > core::mem::align_of::<A>()
        && !is_aligned_to(values.as_ptr() as *const (), core::mem::align_of::<B>())
    {
        return Err(PodCastError::TargetAlignmentGreaterAndInputNotAligned);
    }
    let input_bytes = size_of_val(values);
    let input_len = values.len();
    let pointer = values.as_mut_ptr();
    let size_a = size_of::<A>();
    let size_b = size_of::<B>();
    if size_a == size_b {
        return Ok(unsafe { core::slice::from_raw_parts_mut(pointer as *mut B, input_len) });
    }
    if (size_b != 0 && input_bytes % size_b == 0) || (size_b == 0 && input_bytes == 0) {
        let new_len = if size_b != 0 { input_bytes / size_b } else { 0 };
        return Ok(unsafe { core::slice::from_raw_parts_mut(pointer as *mut B, new_len) });
    }
    return Err(PodCastError::OutputSliceWouldHaveSlop);
}

/// Aligns a slice to `U` and returns the prefix, middle and suffix parts.
pub fn pod_align_to<T: NoUninit, U: AnyBitPattern>(values: &[T]) -> (&[T], &[U], &[T]) {
    return unsafe { values.align_to::<U>() };
}

/// Aligns a mutable slice to `U` and returns the prefix, middle and suffix.
pub fn pod_align_to_mut<T: NoUninit + AnyBitPattern, U: NoUninit + AnyBitPattern>(
    values: &mut [T],
) -> (&mut [T], &mut [U], &mut [T]) {
    return unsafe { values.align_to_mut::<U>() };
}

/// Returns the all-zero value of `T`.
pub fn zeroed<T: Zeroable>() -> T {
    return unsafe { core::mem::zeroed() };
}

/// Returns the all-zero value of `T`, or a cast error.
pub fn try_zeroed<T: Zeroable>() -> Result<T, PodCastError> {
    return Ok(zeroed::<T>());
}

/// Allocates a boxed all-zero value of `T`.
pub fn zeroed_box<T: Zeroable>() -> Box<T> {
    return Box::new(zeroed::<T>());
}

/// Allocates a boxed all-zero value of `T`.
pub fn try_zeroed_box<T: Zeroable>() -> Result<Box<T>, ()> {
    return Ok(Box::new(zeroed::<T>()));
}

/// Allocates a zeroed vector with exactly `length` elements.
pub fn zeroed_vec<T: Zeroable>(length: usize) -> Vec<T> {
    let mut values: Vec<T> = Vec::with_capacity(length);
    let mut index = 0usize;
    while index < length {
        values.push(zeroed::<T>());
        index += 1;
    }
    return values;
}

/// Allocates a zeroed vector with exactly `length` elements.
pub fn try_zeroed_vec<T: Zeroable>(length: usize) -> Result<Vec<T>, ()> {
    let mut values: Vec<T> = Vec::with_capacity(length);
    let mut index = 0usize;
    while index < length {
        values.push(zeroed::<T>());
        index += 1;
    }
    return Ok(values);
}

/// Allocates a boxed zeroed slice with exactly `length` elements.
pub fn zeroed_slice_box<T: Zeroable>(length: usize) -> Box<[T]> {
    return zeroed_vec::<T>(length).into_boxed_slice();
}

/// Allocates a boxed zeroed slice with exactly `length` elements.
pub fn try_zeroed_slice_box<T: Zeroable>(length: usize) -> Result<Box<[T]>, ()> {
    return Ok(zeroed_vec::<T>(length).into_boxed_slice());
}

/// Writes all-zero bytes over a single value.
pub fn write_zeroes<T: Zeroable>(target: &mut T) {
    if core::mem::needs_drop::<T>() {
        unsafe {
            ptr::drop_in_place(target as *mut T);
            ptr::write_bytes(target as *mut T, 0u8, 1);
        }
        return;
    }
    unsafe {
        ptr::write_bytes(target as *mut T, 0u8, 1);
    }
    return;
}

/// Fills a slice with zeroed values and returns the same slice.
pub fn fill_zeroed<T: Zeroable>(slice: &mut [T]) -> &mut [T] {
    if core::mem::needs_drop::<T>() {
        for value in slice.iter_mut() {
            write_zeroes(value);
        }
        return slice;
    }
    unsafe {
        ptr::write_bytes(slice.as_mut_ptr(), 0u8, slice.len());
    }
    return slice;
}

/// Fills a slice with zeroed values.
pub fn fill_zeroes<T: Zeroable>(slice: &mut [T]) {
    let _ = fill_zeroed(slice);
    return;
}

/// Collects a slice of POD data into a vector of another POD type.
///
/// The result is padded with zero bytes when the source is not a whole number
/// of target elements.
pub fn pod_collect_to_vec<A: NoUninit, B: NoUninit + AnyBitPattern>(src: &[A]) -> Vec<B> {
    let src_size = size_of_val(src);
    let dst_size = size_of::<B>();
    if src_size == 0 || dst_size == 0 {
        return Vec::new();
    }
    let mut dst_count = src_size / dst_size;
    if src_size % dst_size != 0 {
        dst_count += 1;
    }
    let mut dst: Vec<B> = Vec::with_capacity(dst_count);
    let mut index = 0usize;
    while index < dst_count {
        dst.push(zeroed::<B>());
        index += 1;
    }
    let src_bytes: &[u8] = cast_slice(src);
    let dst_bytes: &mut [u8] = cast_slice_mut(&mut dst[..]);
    dst_bytes[..src_size].copy_from_slice(src_bytes);
    return dst;
}

#[cfg(test)]
mod lib_test;
