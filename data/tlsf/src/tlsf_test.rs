//!

use crate::*;
use std::mem::size_of;
use std::ptr;

const EPS: f32 = 1e-4;

#[repr(align(16))]
struct Aligned_Buffer_64 {
    bytes: [u8; 64],
}

#[repr(align(16))]
struct Aligned_Buffer_4096 {
    bytes: [u8; 4096],
}

#[derive(Clone, Copy)]
enum Bitscan_Op {
    Ffs,
    Fls,
    Fls_Uint,
}

#[derive(Clone, Copy)]
struct Bitscan_Vector {
    op: Bitscan_Op,
    value: u64,
    expected: i32,
}

#[test]
fn test_tlsf_bitscan() {
    let half_shift = size_of::<usize>() * 4;
    let half_value = (1usize << half_shift) as u64;
    let max_value = usize::MAX as u64;
    let max_expected = (usize::BITS as i32) - 1;

    let tests = [
        Bitscan_Vector {
            op: Bitscan_Op::Ffs,
            value: 0x0000_0000,
            expected: -1,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Ffs,
            value: 0x0000_0000,
            expected: -1,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls,
            value: 0x0000_0000,
            expected: -1,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Ffs,
            value: 0x0000_0001,
            expected: 0,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls,
            value: 0x0000_0001,
            expected: 0,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Ffs,
            value: 0x8000_0000,
            expected: 31,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Ffs,
            value: 0x8000_8000,
            expected: 15,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls,
            value: 0x8000_0008,
            expected: 31,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls,
            value: 0x7FFF_FFFF,
            expected: 30,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls_Uint,
            value: 0x0000_0000_8000_0000,
            expected: 31,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls_Uint,
            value: half_value,
            expected: half_shift as i32,
        },
        Bitscan_Vector {
            op: Bitscan_Op::Fls_Uint,
            value: max_value,
            expected: max_expected,
        },
    ];

    let mut i = 0usize;
    while i < tests.len() {
        let vector = tests[i];
        match vector.op {
            Bitscan_Op::Ffs => {
                let got = ffs(vector.value as u32);
                assert!(
                    got == vector.expected,
                    "Expected tlsf.ffs(0x{:08x}) == {}, got {}",
                    vector.value as u32,
                    vector.expected,
                    got
                );
            }
            Bitscan_Op::Fls => {
                let got = fls(vector.value as u32);
                assert!(
                    got == vector.expected,
                    "Expected tlsf.fls(0x{:08x}) == {}, got {}",
                    vector.value as u32,
                    vector.expected,
                    got
                );
            }
            Bitscan_Op::Fls_Uint => {
                let got = fls_uint(vector.value as usize);
                assert!(
                    got == vector.expected,
                    "Expected tlsf.fls_uint(0x{:016x}) == {}, got {}",
                    vector.value,
                    vector.expected,
                    got
                );
            }
        }
        i += 1;
    }
    return;
}

fn allocation_is_zeroed(allocation: Byte_Slice) -> bool {
    let mut i = 0usize;
    while i < allocation.len {
        let byte = unsafe { *allocation.data.add(i) };
        if byte != 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

unsafe fn fill_allocation(allocation: Byte_Slice, value: u8) {
    let mut i = 0usize;
    while i < allocation.len {
        unsafe {
            *allocation.data.add(i) = value;
        }
        i += 1;
    }
    return;
}

fn count_byte_range(allocation: Byte_Slice, start: usize, end: usize, value: u8) -> usize {
    let mut count = 0usize;
    let mut i = start;
    while i < end {
        let byte = unsafe { *allocation.data.add(i) };
        if byte == value {
            count += 1;
        }
        i += 1;
    }
    return count;
}

fn allocations_overlap(a: Byte_Slice, b: Byte_Slice) -> bool {
    let a_start = a.data as usize;
    let a_end = a_start + a.len;
    let b_start = b.data as usize;
    let b_end = b_start + b.len;
    return a_end > b_start && b_end > a_start;
}

fn allocations_less(a: Byte_Slice, b: Byte_Slice) -> bool {
    return (a.data as usize) < (b.data as usize);
}

fn sort_allocations(allocations: &mut [Byte_Slice]) {
    let mut i = 1usize;
    while i < allocations.len() {
        let mut j = i;
        while j > 0 && allocations_less(allocations[j], allocations[j - 1]) {
            allocations.swap(j, j - 1);
            j -= 1;
        }
        i += 1;
    }
    return;
}

fn assert_sorted_allocations_valid(allocations: &mut [Byte_Slice]) {
    sort_allocations(allocations);
    let mut i = 0usize;
    while i < allocations.len() {
        assert!(
            allocation_is_zeroed(allocations[i]),
            "Allocation wasn't zeroed"
        );
        if i + 1 < allocations.len() {
            assert!(
                !allocations_overlap(allocations[i], allocations[i + 1]),
                "Allocations overlapped"
            );
        }
        i += 1;
    }
    return;
}

#[test]
fn tlsf_test_overlap_and_zero() {
    let default_allocator = system_allocator();
    let mut alloc = allocator_new();

    const NUM_ALLOCATIONS: usize = 1_000;
    let backing_size = NUM_ALLOCATIONS * (1_000 + size_of::<usize>());

    match unsafe { init_from_allocator(&mut alloc, default_allocator, backing_size, 0) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF init error"),
    }

    let mut allocations: Vec<Byte_Slice> = Vec::with_capacity(NUM_ALLOCATIONS);
    let mut size = 1usize;
    while size <= NUM_ALLOCATIONS {
        match unsafe { alloc_bytes(&mut alloc, size, 1) } {
            Ok(allocation) => allocations.push(allocation),
            Err(_) => break,
        }
        size += 1;
    }

    assert!(
        allocations.len() == NUM_ALLOCATIONS,
        "Expected {} allocations, got {}",
        NUM_ALLOCATIONS,
        allocations.len()
    );
    assert_sorted_allocations_valid(&mut allocations);

    unsafe {
        destroy(&mut alloc);
    }
    return;
}

#[test]
fn tlsf_test_grow_pools() {
    let default_allocator = system_allocator();
    let mut alloc = allocator_new();

    const NUM_ALLOCATIONS: usize = 10;
    const ALLOC_SIZE: usize = 1024 * 1024;
    let backing_size_init = estimate_pool_size(1, ALLOC_SIZE, 64);
    let backing_size_grow = estimate_pool_size(1, ALLOC_SIZE, 64);

    let mut allocations: Vec<Byte_Slice> = Vec::with_capacity(NUM_ALLOCATIONS);

    match unsafe {
        init_from_allocator(
            &mut alloc,
            default_allocator,
            backing_size_init,
            backing_size_grow,
        )
    } {
        Ok(()) => {}
        Err(_) => panic!("TLSF init error"),
    }

    while allocations.len() < NUM_ALLOCATIONS {
        let allocation = match unsafe { alloc_bytes(&mut alloc, ALLOC_SIZE, 1) } {
            Ok(value) => value,
            Err(_) => break,
        };
        assert!(
            allocation.len == ALLOC_SIZE,
            "Expected allocation of {} bytes, got {}",
            ALLOC_SIZE,
            allocation.len
        );
        allocations.push(allocation);
    }

    assert!(
        allocations.len() == NUM_ALLOCATIONS,
        "Expected {} allocations, got {}",
        NUM_ALLOCATIONS,
        allocations.len()
    );
    assert_sorted_allocations_valid(&mut allocations);

    unsafe {
        destroy(&mut alloc);
    }
    return;
}

#[test]
fn tlsf_test_free_all() {
    let default_allocator = system_allocator();
    let mut alloc = allocator_new();

    const NUM_ALLOCATIONS: usize = 10;
    const ALLOCATION_SIZE: usize = 1024 * 1024;
    let backing_size = NUM_ALLOCATIONS * (ALLOCATION_SIZE + size_of::<usize>());

    match unsafe { init_from_allocator(&mut alloc, default_allocator, backing_size, 0) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF init error"),
    }

    let mut allocations_first: Vec<Byte_Slice> = Vec::new();
    let mut allocations_second: Vec<Byte_Slice> = Vec::new();

    loop {
        let allocation = match unsafe { alloc_bytes(&mut alloc, ALLOCATION_SIZE, 1) } {
            Ok(value) => value,
            Err(_) => break,
        };
        allocations_first.push(allocation);
    }
    assert!(
        allocations_first.len() >= 10,
        "Expected at least 10 allocations before free_all, got {}",
        allocations_first.len()
    );

    match unsafe { free_all(&mut alloc) } {
        Ok(()) => {}
        Err(_) => panic!("free_all failed"),
    }

    loop {
        let allocation = match unsafe { alloc_bytes(&mut alloc, ALLOCATION_SIZE, 1) } {
            Ok(value) => value,
            Err(_) => break,
        };
        allocations_second.push(allocation);
    }
    assert!(
        allocations_second.len() >= 10,
        "Expected at least 10 allocations after free_all, got {}",
        allocations_second.len()
    );

    assert!(
        allocations_second.len() >= allocations_first.len(),
        "free_all changed the number of allocatable blocks"
    );
    let mut i = 0usize;
    while i < allocations_first.len() {
        assert!(
            allocations_first[i].data == allocations_second[i].data,
            "Allocation {} did not reuse the same address after free_all",
            i
        );
        assert!(
            allocations_first[i].len == allocations_second[i].len,
            "Allocation {} changed size after free_all",
            i
        );
        i += 1;
    }

    unsafe {
        destroy(&mut alloc);
    }
    return;
}

fn expect_resize_keeps_bytes(alloc: &mut Allocator) {
    let data = match unsafe { alloc_bytes(alloc, 100, 16) } {
        Ok(value) => value,
        Err(_) => {
            panic!("resize test allocation failed");
        }
    };
    let mut data = data;
    data.len = 100;
    unsafe {
        fill_allocation(data, 0xAA);
    }

    let grown = match unsafe { resize(alloc, data.data, data.len, 150, 16) } {
        Ok(value) => value,
        Err(_) => {
            panic!("resize to 150 failed");
        }
    };
    assert!(grown.len == 150, "resize returned len {}", grown.len);
    assert!(
        count_byte_range(grown, 0, 100, 0xAA) == 100,
        "resize to 150 did not preserve the first 100 bytes"
    );
    assert!(
        count_byte_range(grown, 100, 150, 0) == 50,
        "resize to 150 did not zero the 50 new bytes"
    );

    let grown_non_zeroed = match unsafe { resize_non_zeroed(alloc, grown.data, grown.len, 200, 16) }
    {
        Ok(value) => value,
        Err(_) => {
            panic!("non-zeroed resize to 200 failed");
        }
    };
    assert!(
        grown_non_zeroed.len == 200,
        "non-zeroed resize returned len {}",
        grown_non_zeroed.len
    );
    assert!(
        count_byte_range(grown_non_zeroed, 0, 100, 0xAA) == 100,
        "non-zeroed resize changed the first 100 bytes"
    );
    assert!(
        count_byte_range(grown_non_zeroed, 100, 150, 0) == 50,
        "non-zeroed resize changed the original zero tail"
    );

    let shrunk = match unsafe { resize(alloc, grown_non_zeroed.data, grown_non_zeroed.len, 50, 16) }
    {
        Ok(value) => value,
        Err(_) => {
            panic!("resize to 50 failed");
        }
    };
    assert!(shrunk.len == 50, "shrink returned len {}", shrunk.len);
    assert!(
        count_byte_range(shrunk, 0, 50, 0xAA) == 50,
        "shrink lost bytes"
    );
    unsafe {
        free_with_size(alloc, shrunk.data, shrunk.len);
    }
    return;
}

fn alloc_off_64(alloc: &mut Allocator) -> Byte_Slice {
    let mut i = 0usize;
    while i < 8 {
        let data = match unsafe { alloc_bytes(alloc, 48, 16) } {
            Ok(value) => value,
            Err(_) => {
                return Byte_Slice {
                    data: ptr::null_mut(),
                    len: 0,
                };
            }
        };
        if !data.data.is_null() && !(data.data as usize).is_multiple_of(64) {
            let mut result = data;
            result.len = 48;
            let mut j = 0usize;
            while j < 48 {
                unsafe {
                    *result.data.add(j) = j as u8;
                }
                j += 1;
            }
            return result;
        }
        // Shift the next allocation along by a different amount each time.
        let shift = 16 * (i + 1);
        let _ = match unsafe { alloc_bytes(alloc, shift, 16) } {
            Ok(value) => value,
            Err(_) => {
                return Byte_Slice {
                    data: ptr::null_mut(),
                    len: 0,
                };
            }
        };
        i += 1;
    }
    panic!("found no allocation off a 64-byte boundary");
}

fn expect_resize_realigns(alloc: &mut Allocator) {
    let sizes = [48usize, 32, 96];
    let mut index = 0usize;
    while index < sizes.len() {
        let size = sizes[index];
        let data = alloc_off_64(alloc);
        assert!(
            !data.data.is_null(),
            "found no allocation off a 64-byte boundary"
        );

        let resized = match unsafe { resize(alloc, data.data, data.len, size, 64) } {
            Ok(value) => value,
            Err(_) => {
                panic!("resize to {} bytes with alignment 64 failed", size);
            }
        };
        assert!(
            (resized.data as usize).is_multiple_of(64),
            "resizing to {} bytes left pointer at {:p}",
            size,
            resized.data
        );

        let kept_limit = if size < 48 { size } else { 48 };
        let mut kept = 0usize;
        let mut i = 0usize;
        while i < kept_limit {
            let byte = unsafe { *resized.data.add(i) };
            if byte == i as u8 {
                kept += 1;
            }
            i += 1;
        }
        assert!(
            kept == kept_limit,
            "resizing to {} bytes kept {} of {} old bytes",
            size,
            kept,
            kept_limit
        );
        unsafe {
            free_with_size(alloc, resized.data, resized.len);
        }
        index += 1;
    }
    return;
}

#[test]
fn test_tlsf_resize() {
    let mut alloc = allocator_new();
    match unsafe { init_from_allocator(&mut alloc, system_allocator(), 1 << 16, 0) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF init error"),
    }

    expect_resize_keeps_bytes(&mut alloc);
    expect_resize_realigns(&mut alloc);

    unsafe {
        destroy(&mut alloc);
    }
    return;
}

#[test]
fn test_tlsf_estimate_pool_size() {
    assert!(
        estimate_pool_from_size_alignment(4, 32, 16) == 272,
        "estimate_pool_from_size_alignment(4, 32, 16) = {}",
        estimate_pool_from_size_alignment(4, 32, 16)
    );
    assert!(
        estimate_pool_size(0, 1024, 64) == INITIAL_POOL_OVERHEAD,
        "count zero estimate = {}",
        estimate_pool_size(0, 1024, 64)
    );
    assert!(
        estimate_pool_size(1, 1_000_000, 64) == 1_000_120,
        "1MB type estimate = {}",
        estimate_pool_size(1, 1_000_000, 64)
    );
    return;
}

unsafe fn failing_allocator_proc(
    _data: *mut u8,
    mode: Backing_Allocator_Mode,
    _size: usize,
    _alignment: usize,
    _old_memory: *mut u8,
    _old_size: usize,
) -> *mut u8 {
    match mode {
        Backing_Allocator_Mode::Alloc => return ptr::null_mut(),
        Backing_Allocator_Mode::Free => return ptr::null_mut(),
    }
}

#[test]
fn test_tlsf_init_errors() {
    let mut alloc = allocator_new();

    let mut small = Aligned_Buffer_64 { bytes: [0u8; 64] };
    match unsafe { init_from_buffer(&mut alloc, &mut small.bytes[..]) } {
        Ok(()) => panic!("too-small buffer accepted"),
        Err(err) => assert!(
            err == Error::Backing_Buffer_Too_Small,
            "expected Backing_Buffer_Too_Small, got {:?}",
            err
        ),
    }

    let mut memory = Aligned_Buffer_4096 { bytes: [0u8; 4096] };
    let unaligned_ptr = unsafe { memory.bytes.as_mut_ptr().add(1) };
    let unaligned = unsafe { std::slice::from_raw_parts_mut(unaligned_ptr, 4095) };
    match unsafe { init_from_buffer(&mut alloc, unaligned) } {
        Ok(()) => panic!("unaligned buffer accepted"),
        Err(err) => assert!(
            err == Error::Invalid_Alignment,
            "expected Invalid_Alignment, got {:?}",
            err
        ),
    }

    match unsafe { init_from_allocator(&mut alloc, no_backing_allocator(), 4096, 0) } {
        Ok(()) => panic!("missing backing allocator accepted"),
        Err(err) => assert!(
            err == Error::Invalid_Backing_Allocator,
            "expected Invalid_Backing_Allocator, got {:?}",
            err
        ),
    }

    let failing = Backing_Allocator {
        procedure: Some(failing_allocator_proc),
        data: ptr::null_mut(),
    };
    match unsafe { init_from_allocator(&mut alloc, failing, 4096, 0) } {
        Ok(()) => panic!("failing backing allocator accepted"),
        Err(err) => assert!(
            err == Error::Backing_Allocator_Error,
            "expected Backing_Allocator_Error, got {:?}",
            err
        ),
    }

    match unsafe { init_from_allocator(&mut alloc, system_allocator(), BLOCK_SIZE_MAX, 0) } {
        Ok(()) => panic!("oversized pool accepted"),
        Err(err) => assert!(
            err == Error::Backing_Buffer_Too_Large,
            "expected Backing_Buffer_Too_Large, got {:?}",
            err
        ),
    }
    return;
}

#[test]
fn test_tlsf_invalid_alloc_requests() {
    let mut alloc = allocator_new();
    match unsafe { init_from_allocator(&mut alloc, system_allocator(), 4096, 0) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF init error"),
    }

    let empty = match unsafe { alloc_bytes(&mut alloc, 0, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("zero-size allocation failed");
        }
    };
    assert!(
        empty.data.is_null() && empty.len == 0,
        "zero-size allocation returned a non-empty slice"
    );

    match unsafe { alloc_bytes(&mut alloc, 100, 0) } {
        Ok(_) => panic!("zero alignment accepted"),
        Err(err) => assert!(
            err == Allocator_Error::Invalid_Argument,
            "expected Invalid_Argument for zero alignment, got {:?}",
            err
        ),
    }
    match unsafe { alloc_bytes(&mut alloc, 100, 3) } {
        Ok(_) => panic!("non-power-of-two alignment accepted"),
        Err(err) => assert!(
            err == Allocator_Error::Invalid_Argument,
            "expected Invalid_Argument for bad alignment, got {:?}",
            err
        ),
    }
    match unsafe { alloc_bytes(&mut alloc, BLOCK_SIZE_MAX, 8) } {
        Ok(_) => panic!("oversized allocation accepted"),
        Err(err) => assert!(
            err == Allocator_Error::Out_Of_Memory,
            "expected Out_Of_Memory for oversized allocation, got {:?}",
            err
        ),
    }

    let allocation = match unsafe { resize(&mut alloc, ptr::null_mut(), 0, 64, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("resize of null failed");
        }
    };
    assert!(
        allocation.len == 64,
        "resize nil returned len {}",
        allocation.len
    );
    assert!(
        allocation_is_zeroed(allocation),
        "resize of null did not return zeroed bytes"
    );

    match unsafe { resize(&mut alloc, allocation.data, 64, BLOCK_SIZE_MAX, 8) } {
        Ok(_) => panic!("oversized resize accepted"),
        Err(err) => assert!(
            err == Allocator_Error::Out_Of_Memory,
            "expected Out_Of_Memory for oversized resize, got {:?}",
            err
        ),
    }

    match unsafe { resize(&mut alloc, allocation.data, 64, 32, 0) } {
        Ok(_) => panic!("resize with zero alignment accepted"),
        Err(err) => assert!(
            err == Allocator_Error::Invalid_Argument,
            "expected Invalid_Argument for resizing with zero alignment, got {:?}",
            err
        ),
    }

    let freed = match unsafe { resize(&mut alloc, allocation.data, 64, 0, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("resize to zero failed");
        }
    };
    assert!(
        freed.data.is_null() && freed.len == 0,
        "resize to zero did not return an empty slice"
    );

    unsafe {
        destroy(&mut alloc);
    }
    return;
}

#[test]
fn test_tlsf_stats_and_coalescing() {
    let mut memory = Aligned_Buffer_4096 {
        bytes: [0xCC; 4096],
    };
    let mut alloc = allocator_new();
    match unsafe { init_from_buffer(&mut alloc, &mut memory.bytes[..]) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF buffer init error"),
    }

    let initial = unsafe { stats(&alloc) };
    assert!(
        initial.pool_count == 1,
        "pool_count = {}",
        initial.pool_count
    );
    assert!(
        initial.total_bytes == 4096,
        "total_bytes = {}",
        initial.total_bytes
    );
    assert!(
        initial.used_blocks == 0,
        "used_blocks = {}",
        initial.used_blocks
    );
    assert!(
        initial.free_blocks == 1,
        "free_blocks = {}",
        initial.free_blocks
    );
    assert!(
        initial.largest_free_block == initial.free_bytes,
        "initial free block is fragmented"
    );
    assert!(
        (initial.fragmentation - 0.0).abs() < EPS,
        "initial fragmentation = {}",
        initial.fragmentation
    );

    let first = match unsafe { alloc_bytes(&mut alloc, 256, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("first allocation failed");
        }
    };
    assert!(
        allocation_is_zeroed(first),
        "allocation from 0xCC-filled buffer was not zeroed"
    );
    let second = match unsafe { alloc_bytes(&mut alloc, 256, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("second allocation failed");
        }
    };
    let third = match unsafe { alloc_bytes(&mut alloc, 256, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("third allocation failed");
        }
    };
    assert!(first.data != second.data, "first and second overlap");
    assert!(second.data != third.data, "second and third overlap");
    assert!(first.data != third.data, "first and third overlap");

    unsafe {
        free_with_size(&mut alloc, first.data, first.len);
        free_with_size(&mut alloc, third.data, third.len);
    }
    let fragmented = unsafe { stats(&alloc) };
    assert!(
        fragmented.used_blocks == 1,
        "fragmented used_blocks = {}",
        fragmented.used_blocks
    );
    assert!(
        fragmented.free_blocks == 2,
        "fragmented free_blocks = {}",
        fragmented.free_blocks
    );
    assert!(
        fragmented.largest_free_block < fragmented.free_bytes,
        "fragmented free bytes were not split"
    );
    assert!(
        fragmented.fragmentation > EPS,
        "fragmentation should be positive, got {}",
        fragmented.fragmentation
    );

    unsafe {
        free_with_size(&mut alloc, second.data, second.len);
    }
    let coalesced = unsafe { stats(&alloc) };
    assert!(
        coalesced.used_blocks == 0,
        "coalesced used_blocks = {}",
        coalesced.used_blocks
    );
    assert!(
        coalesced.free_blocks == 1,
        "coalesced free_blocks = {}",
        coalesced.free_blocks
    );
    assert!(
        coalesced.free_bytes == initial.free_bytes,
        "coalesced free_bytes {} != initial {}",
        coalesced.free_bytes,
        initial.free_bytes
    );
    assert!(
        coalesced.largest_free_block == coalesced.free_bytes,
        "coalesced free block is still fragmented"
    );
    assert!(
        (coalesced.fragmentation - 0.0).abs() < EPS,
        "coalesced fragmentation = {}",
        coalesced.fragmentation
    );

    let reused = match unsafe { alloc_bytes(&mut alloc, 3000, 8) } {
        Ok(value) => value,
        Err(_) => {
            panic!("large allocation after coalescing failed");
        }
    };
    assert!(
        reused.data == first.data,
        "coalesced block was not reused from the front"
    );
    assert!(allocation_is_zeroed(reused), "reused block was not zeroed");

    unsafe {
        free_with_size(&mut alloc, reused.data, reused.len);
        destroy(&mut alloc);
    }
    return;
}

struct Tracking_Context {
    alloc_count: usize,
    free_count: usize,
}

unsafe fn tracking_allocator_proc(
    data: *mut u8,
    mode: Backing_Allocator_Mode,
    size: usize,
    alignment: usize,
    old_memory: *mut u8,
    old_size: usize,
) -> *mut u8 {
    let context = data.cast::<Tracking_Context>();
    match mode {
        Backing_Allocator_Mode::Alloc => unsafe {
            (*context).alloc_count += 1;
            return system_allocator_proc(
                ptr::null_mut(),
                mode,
                size,
                alignment,
                old_memory,
                old_size,
            );
        },
        Backing_Allocator_Mode::Free => unsafe {
            (*context).free_count += 1;
            return system_allocator_proc(
                ptr::null_mut(),
                mode,
                size,
                alignment,
                old_memory,
                old_size,
            );
        },
    }
}

#[test]
fn test_tlsf_growth_backing_accounting() {
    let mut context = Tracking_Context {
        alloc_count: 0,
        free_count: 0,
    };
    let backing = Backing_Allocator {
        procedure: Some(tracking_allocator_proc),
        data: (&mut context as *mut Tracking_Context).cast::<u8>(),
    };

    let mut alloc = allocator_new();
    let grow_size = estimate_pool_size(1, 256, 8);
    match unsafe { init_from_allocator(&mut alloc, backing, 256, grow_size) } {
        Ok(()) => {}
        Err(_) => panic!("TLSF tracking init error"),
    }

    let mut allocations: Vec<Byte_Slice> = Vec::with_capacity(4);
    let mut i = 0usize;
    while i < 4 {
        let allocation = match unsafe { alloc_bytes(&mut alloc, 256, 8) } {
            Ok(value) => value,
            Err(_) => {
                panic!("allocation {} failed during growth test", i);
            }
        };
        allocations.push(allocation);
        i += 1;
    }
    assert_sorted_allocations_valid(&mut allocations);

    // One initial pool plus one backing buffer and one tracking node for each of three growth pools.
    assert!(
        context.alloc_count == 7,
        "expected 7 backing allocations, got {}",
        context.alloc_count
    );
    assert!(
        context.free_count == 0,
        "unexpected backing free before destroy: {}",
        context.free_count
    );

    unsafe {
        destroy(&mut alloc);
    }
    assert!(
        context.free_count == context.alloc_count,
        "destroy freed {} of {} backing allocations",
        context.free_count,
        context.alloc_count
    );
    return;
}
