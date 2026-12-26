//! Public TLSF allocator surface: configuration, backing allocator, lifecycle, allocation, resizing, freeing, and statistics.

use crate::tlsf_internal::*;
use std::mem::{align_of, size_of};
use std::ptr;

/// Errors produced while creating or managing a TLSF allocator.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None = 0,
    /// The backing allocator was not configured or rejected the pool.
    Invalid_Backing_Allocator = 1,
    /// A backing buffer's address was not aligned to [`ALIGN_SIZE`].
    Invalid_Alignment = 2,
    /// A backing buffer is too small to hold the allocator overhead and one minimum-size free block.
    Backing_Buffer_Too_Small = 3,
    /// A backing buffer exceeds [`BLOCK_SIZE_MAX`].
    Backing_Buffer_Too_Large = 4,
    /// The backing allocator failed to provide the requested pool memory.
    Backing_Allocator_Error = 5,
}

/// Errors produced by allocation, resize, and backing-allocator operations.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allocator_Error {
    ///
    None = 0,
    /// The pool is exhausted, growth failed, or the request is too large.
    Out_Of_Memory = 1,
    /// A pointer did not belong to this allocator (not currently emitted).
    Invalid_Pointer = 2,
    /// An argument such as the alignment was invalid.
    Invalid_Argument = 3,
    /// The requested operation mode is not implemented.
    Mode_Not_Implemented = 4,
}

/// Request mode passed to a [`Backing_Allocator_Proc`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backing_Allocator_Mode {
    /// Allocate `size` bytes aligned to `alignment`.
    Alloc,
    /// Free the allocation at `old_memory` whose size is `old_size` and whose alignment is `alignment`.
    Free,
}

/// Signature of a concrete backing allocator procedure.
/// For [`Backing_Allocator_Mode::Alloc`], `size` and `alignment` describe the requested allocation, `old_memory` is null, and `old_size` is zero. The procedure must return a pointer aligned to `alignment` or null on failure.
/// For [`Backing_Allocator_Mode::Free`], `size` is zero and the procedure must release `old_memory`, allocated with `old_size` bytes and `alignment`. Return value is ignored for `Free` (return null).
pub type Backing_Allocator_Proc = unsafe fn(
    data: *mut u8,
    mode: Backing_Allocator_Mode,
    size: usize,
    alignment: usize,
    old_memory: *mut u8,
    old_size: usize,
) -> *mut u8;

///
#[derive(Clone, Copy, Debug)]
pub struct Backing_Allocator {
    /// Allocation/free procedure, or `None` for a caller-owned buffer.
    pub procedure: Option<Backing_Allocator_Proc>,
    /// Opaque context passed back to `procedure`.
    pub data: *mut u8,
}

/// A raw pointer plus length returned by allocation and resize operations.
/// The pointer is null when the slice is empty.
#[derive(Clone, Copy, Debug)]
pub struct Byte_Slice {
    /// Start address of the allocation.
    pub data: *mut u8,
    /// Length in bytes of the allocation.
    pub len: usize,
}

/// The TLSF allocator control structure.
/// It owns intrusive block headers inside one or more backing pools and tracks every pool in a linked list headed by `pool`. Users normally create it with [`allocator_new`], initialize it with [`init_from_buffer`] or [`init_from_allocator`], and release it with [`destroy`].
#[repr(C)]
pub struct Allocator {
    /// Sentinel block used as the head/tail of empty free lists.
    pub block_null: Block_Header,
    /// Bitmap of non-empty first-level free lists.
    pub fl_bitmap: u32,
    /// Bitmaps of non-empty second-level free lists, one per first-level list.
    pub sl_bitmap: [u32; FL_INDEX_COUNT],
    /// Heads of the two-level segregated free lists.
    pub blocks: [[*mut Block_Header; SL_INDEX_COUNT]; FL_INDEX_COUNT],
    /// Head of the linked list of backing pools.
    pub pool: Pool,
    /// Size requested from the backing allocator when growing, or zero when the allocator must not grow.
    pub new_pool_size: usize,
}

/// A snapshot of allocator pool and free-list usage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    /// Number of backing pools in the allocator's pool list.
    pub pool_count: usize,
    /// Total backing bytes across all pools (including internal overhead).
    pub total_bytes: usize,
    /// Number of used physical blocks.
    pub used_blocks: usize,
    /// Sum of used block payload sizes (excluding exposed headers).
    pub used_bytes: usize,
    /// Number of free physical blocks.
    pub free_blocks: usize,
    /// Sum of free block payload sizes (excluding exposed headers).
    pub free_bytes: usize,
    /// Largest free block payload size.
    pub largest_free_block: usize,
    /// Fragmentation ratio in `[0, 1]`: `1 - largest_free_block / free_bytes`, or zero when there are no free blocks.
    pub fragmentation: f32,
}

/// Returns a zero-initialized allocator control structure ready for [`init_from_buffer`] or [`init_from_allocator`].
pub fn allocator_new() -> Allocator {
    return Allocator {
        block_null: Block_Header {
            prev_phys_block: ptr::null_mut(),
            size: 0,
            next_free: ptr::null_mut(),
            prev_free: ptr::null_mut(),
        },
        fl_bitmap: 0,
        sl_bitmap: [0; FL_INDEX_COUNT],
        blocks: [[ptr::null_mut(); SL_INDEX_COUNT]; FL_INDEX_COUNT],
        pool: Pool {
            data: ptr::null_mut(),
            len: 0,
            allocator: no_backing_allocator(),
            next: ptr::null_mut(),
        },
        new_pool_size: 0,
    };
}

/// Estimates a pool size sufficient for `count` allocations of `size` bytes each with the requested `alignment`.
pub fn estimate_pool_from_size_alignment(count: usize, size: usize, alignment: usize) -> usize {
    let raw = size
        .saturating_add(alignment)
        .saturating_add(BLOCK_HEADER_OVERHEAD);
    let per_allocation = align_up(raw, ALIGN_SIZE);
    return count
        .saturating_mul(per_allocation)
        .saturating_add(INITIAL_POOL_OVERHEAD);
}

///
pub fn estimate_pool_size(count: usize, size: usize, alignment: usize) -> usize {
    return estimate_pool_from_size_alignment(count, size, alignment);
}

/// Returns the index of the least significant set bit of `word`, or `-1` when `word` is zero. Exported for testing.
pub fn ffs(word: u32) -> i32 {
    if word == 0 {
        return -1;
    }
    return word.trailing_zeros() as i32;
}

/// Returns the index of the most significant set bit of `word`, or `-1` when `word` is zero. Exported for testing.
pub fn fls(word: u32) -> i32 {
    if word == 0 {
        return -1;
    }
    const N: u32 = u32::BITS - 1;
    return (N - word.leading_zeros()) as i32;
}

/// Returns the index of the most significant set bit of `size`, or `-1` when `size` is zero. Exported for testing.
pub fn fls_uint(size: usize) -> i32 {
    if size == 0 {
        return -1;
    }
    let n: u32 = usize::BITS - 1;
    return (n - size.leading_zeros()) as i32;
}

/// Returns a backing allocator with no procedure (caller-owned memory only).
pub fn no_backing_allocator() -> Backing_Allocator {
    return Backing_Allocator {
        procedure: None,
        data: ptr::null_mut(),
    };
}

/// The process system allocator procedure, backed by `std::alloc`.
/// # Safety
/// For `Alloc`, `size` must be non-zero and `alignment` a valid power-of-two layout alignment. For `Free`, `old_memory` must have been returned by an `Alloc` call of this procedure with the same `old_size` and `alignment`, and must not have been freed already.
pub unsafe fn system_allocator_proc(
    _data: *mut u8,
    mode: Backing_Allocator_Mode,
    size: usize,
    alignment: usize,
    old_memory: *mut u8,
    old_size: usize,
) -> *mut u8 {
    match mode {
        Backing_Allocator_Mode::Alloc => {
            if size == 0 || alignment == 0 || !alignment.is_power_of_two() {
                return ptr::null_mut();
            }
            let layout = match std::alloc::Layout::from_size_align(size, alignment) {
                Ok(value) => value,
                Err(_) => return ptr::null_mut(),
            };
            return unsafe { std::alloc::alloc_zeroed(layout) };
        }
        Backing_Allocator_Mode::Free => {
            if old_memory.is_null() || old_size == 0 {
                return ptr::null_mut();
            }
            let layout = match std::alloc::Layout::from_size_align(old_size, alignment) {
                Ok(value) => value,
                Err(_) => return ptr::null_mut(),
            };
            unsafe {
                std::alloc::dealloc(old_memory, layout);
            }
            return ptr::null_mut();
        }
    }
}

/// Returns a ready-to-use [`Backing_Allocator`] backed by Rust's global allocator via [`system_allocator_proc`].
pub fn system_allocator() -> Backing_Allocator {
    return Backing_Allocator {
        procedure: Some(system_allocator_proc),
        data: ptr::null_mut(),
    };
}

/// Allocates `size` bytes aligned to `alignment` from `backing`, returning null when the backing allocator is missing or fails.
unsafe fn backing_alloc(
    backing: Backing_Allocator,
    size: usize,
    alignment: usize,
) -> Option<*mut u8> {
    let proc;
    if let Some(value) = backing.procedure {
        proc = value;
    } else {
        return None;
    }
    let ptr = unsafe {
        proc(
            backing.data,
            Backing_Allocator_Mode::Alloc,
            size,
            alignment,
            ptr::null_mut(),
            0,
        )
    };
    if ptr.is_null() {
        return None;
    }
    return Some(ptr);
}

/// Frees `ptr` through `backing` if a procedure is configured.
unsafe fn backing_free(backing: Backing_Allocator, ptr: *mut u8, size: usize, alignment: usize) {
    let proc;
    if let Some(value) = backing.procedure {
        proc = value;
    } else {
        return;
    }
    if ptr.is_null() {
        return;
    }
    let _ = unsafe {
        proc(
            backing.data,
            Backing_Allocator_Mode::Free,
            0,
            alignment,
            ptr,
            size,
        )
    };
    return;
}

/// Adds one aligned backing pool to `control`, creating its main free block and zero-size sentinel block.
/// `pool` must be aligned to [`ALIGN_SIZE`] and point to `pool_len` valid bytes owned by the caller until the allocator is destroyed.
pub(crate) unsafe fn pool_add(
    control: &mut Allocator,
    pool: *mut u8,
    pool_len: usize,
) -> Result<(), Error> {
    assert!(
        (pool as usize).is_multiple_of(ALIGN_SIZE),
        "Added memory must be aligned"
    );

    let pool_overhead = POOL_OVERHEAD;
    if pool_len < pool_overhead {
        return Err(Error::Backing_Buffer_Too_Small);
    }
    let pool_bytes = align_down(pool_len - pool_overhead, ALIGN_SIZE);

    if pool_bytes < BLOCK_SIZE_MIN {
        return Err(Error::Backing_Buffer_Too_Small);
    } else if pool_bytes > BLOCK_SIZE_MAX {
        return Err(Error::Backing_Buffer_Too_Large);
    }

    // Offset the start of the block slightly so that its `prev_phys_block` field falls outside the pool and is never used.
    let block = unsafe { offset_to_block_backwards(pool, BLOCK_HEADER_OVERHEAD) };
    unsafe {
        block_set_size(block, pool_bytes);
        block_set_free(block);
        block_set_prev_used(block);
        block_insert(control, block);
    }

    // Split off the zero-size sentinel block at the end of the pool.
    let next = unsafe { block_link_next(block) };
    unsafe {
        block_set_size(next, 0);
        block_set_used(next);
        block_set_prev_free(next);
    }
    return Ok(());
}

/// Initializes `control` from a caller-owned aligned backing buffer.
/// # Safety
/// `control` must be a fresh or reset allocator with no live pools or allocations. `buf` must stay at its current address and remain live and unmodified by other owners until [`destroy`] has been called on `control`.
pub unsafe fn init_from_buffer(control: &mut Allocator, buf: &mut [u8]) -> Result<(), Error> {
    let data = buf.as_mut_ptr();
    if !(data as usize).is_multiple_of(ALIGN_SIZE) {
        return Err(Error::Invalid_Alignment);
    }

    let available = if buf.len() > INITIAL_POOL_OVERHEAD {
        buf.len() - INITIAL_POOL_OVERHEAD
    } else {
        0
    };
    let pool_bytes = align_down(available, ALIGN_SIZE);
    if pool_bytes < BLOCK_SIZE_MIN {
        return Err(Error::Backing_Buffer_Too_Small);
    } else if pool_bytes > BLOCK_SIZE_MAX {
        return Err(Error::Backing_Buffer_Too_Large);
    }

    control.pool = Pool {
        data,
        len: buf.len(),
        allocator: no_backing_allocator(),
        next: ptr::null_mut(),
    };
    control.new_pool_size = 0;

    return unsafe { free_all(control) };
}

/// Initializes `control` with a first pool obtained from `backing`.
/// When `new_pool_size` is non-zero, allocations that run out of space ask `backing` for a new pool of that many bytes and retry.
/// # Safety
/// `control` must be a fresh or reset allocator. If `backing.procedure` is present, it must follow the [`Backing_Allocator_Proc`] contract for every call made by this allocator; its `data` pointer must remain valid for the lifetime of `control`.
pub unsafe fn init_from_allocator(
    control: &mut Allocator,
    backing: Backing_Allocator,
    initial_pool_size: usize,
    new_pool_size: usize,
) -> Result<(), Error> {
    match backing.procedure {
        Some(_) => {}
        None => return Err(Error::Invalid_Backing_Allocator),
    }

    let pool_bytes = estimate_pool_size(1, initial_pool_size, ALIGN_SIZE);
    if pool_bytes < BLOCK_SIZE_MIN {
        return Err(Error::Backing_Buffer_Too_Small);
    } else if pool_bytes > BLOCK_SIZE_MAX {
        return Err(Error::Backing_Buffer_Too_Large);
    }

    let buf = match unsafe { backing_alloc(backing, pool_bytes, ALIGN_SIZE) } {
        Some(value) => value,
        None => return Err(Error::Backing_Allocator_Error),
    };
    if !(buf as usize).is_multiple_of(ALIGN_SIZE) {
        unsafe {
            backing_free(backing, buf, pool_bytes, ALIGN_SIZE);
        }
        return Err(Error::Backing_Allocator_Error);
    }

    control.pool = Pool {
        data: buf,
        len: pool_bytes,
        allocator: backing,
        next: ptr::null_mut(),
    };
    control.new_pool_size = new_pool_size;

    return unsafe { free_all(control) };
}

/// Releases every backing pool owned by `control` and clears its root pool pointer so repeated calls are harmless.
/// # Safety
/// `control` must have been initialized by this crate and must not have live allocations that will be accessed after this call. For allocators created with [`init_from_allocator`], the backing procedure must still be valid.
pub unsafe fn destroy(control: &mut Allocator) {
    let root_allocator = control.pool.allocator;
    let root_data = control.pool.data;
    let root_len = control.pool.len;
    unsafe {
        backing_free(root_allocator, root_data, root_len, ALIGN_SIZE);
    }

    let mut pool = control.pool.next;
    while !pool.is_null() {
        let next = unsafe { (*pool).next };
        let data = unsafe { (*pool).data };
        let len = unsafe { (*pool).len };
        let allocator = unsafe { (*pool).allocator };

        unsafe {
            backing_free(allocator, data, len, ALIGN_SIZE);
        }
        unsafe {
            ptr::drop_in_place(pool);
            backing_free(
                allocator,
                pool as *mut u8,
                size_of::<Pool>(),
                align_of::<Pool>(),
            );
        }
        pool = next;
    }

    control.pool.data = ptr::null_mut();
    control.pool.len = 0;
    control.pool.allocator = no_backing_allocator();
    control.pool.next = ptr::null_mut();
    return;
}

/// Clears all free lists and re-adds every tracked pool as fresh free memory.
/// This frees every allocation made through `control` without releasing the backing pools themselves.
/// # Safety
/// `control` must be initialized by this crate and all pointers previously returned from it must be treated as dangling after this call. Backing pool pointers in the pool list must still be valid.
pub unsafe fn free_all(control: &mut Allocator) -> Result<(), Error> {
    // Clear internal free-list structures.
    let null_block = unsafe { block_null_ptr(control) };
    unsafe {
        (*null_block).next_free = null_block;
        (*null_block).prev_free = null_block;
    }
    control.fl_bitmap = 0;
    let mut i = 0usize;
    while i < FL_INDEX_COUNT {
        control.sl_bitmap[i] = 0;
        let mut j = 0usize;
        while j < SL_INDEX_COUNT {
            control.blocks[i][j] = null_block;
            j += 1;
        }
        i += 1;
    }

    // Add backing pool(s).
    let mut pool: *mut Pool = &mut control.pool as *mut Pool;
    while !pool.is_null() {
        let data = unsafe { (*pool).data };
        let len = unsafe { (*pool).len };
        match unsafe { pool_add(control, data, len) } {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        pool = unsafe { (*pool).next };
    }
    return Ok(());
}

/// Allocates `size` bytes aligned to `alignment`, returning whatever the trimmable block exposes without zeroing it.
/// # Safety
/// `control` must be initialized by [`init_from_buffer`] or [`init_from_allocator`] and remain valid. `alignment` must be a non-zero power of two (otherwise [`Allocator_Error::Invalid_Argument`] is returned). The returned pointer is valid until freed or the allocator is reset; its memory is uninitialized.
pub unsafe fn alloc_bytes_non_zeroed(
    control: &mut Allocator,
    size: usize,
    alignment: usize,
) -> Result<Byte_Slice, Allocator_Error> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(Allocator_Error::Invalid_Argument);
    }
    if size == 0 {
        return Ok(Byte_Slice {
            data: ptr::null_mut(),
            len: 0,
        });
    }

    let adjust = adjust_request_size(size, ALIGN_SIZE);
    let gap_minimum = size_of::<Block_Header>();
    let size_with_gap = adjust_request_size(
        adjust.saturating_add(alignment).saturating_add(gap_minimum),
        alignment,
    );

    let aligned_size = if adjust != 0 && alignment > ALIGN_SIZE {
        size_with_gap
    } else {
        adjust
    };
    if aligned_size == 0 && size > 0 {
        return Err(Allocator_Error::Out_Of_Memory);
    }

    let mut block = unsafe { block_locate_free(control, aligned_size) };
    if block.is_null() {
        // Out of memory: grow by requesting a new backing pool if configured.
        let can_grow = control.new_pool_size > 0 && control.pool.allocator.procedure.is_some();
        if can_grow {
            if aligned_size > control.new_pool_size {
                return Err(Allocator_Error::Out_Of_Memory);
            }

            let new_pool_size = control.new_pool_size;
            let backing = control.pool.allocator;
            let new_pool_buf = match unsafe { backing_alloc(backing, new_pool_size, ALIGN_SIZE) } {
                Some(value) => value,
                None => return Err(Allocator_Error::Out_Of_Memory),
            };

            // Allocate the tracking link from the same backing allocator.
            let new_pool =
                match unsafe { backing_alloc(backing, size_of::<Pool>(), align_of::<Pool>()) } {
                    Some(value) => value,
                    None => {
                        unsafe {
                            backing_free(backing, new_pool_buf, new_pool_size, ALIGN_SIZE);
                        }
                        return Err(Allocator_Error::Out_Of_Memory);
                    }
                };
            unsafe {
                ptr::write(
                    new_pool.cast::<Pool>(),
                    Pool {
                        data: new_pool_buf,
                        len: new_pool_size,
                        allocator: backing,
                        next: ptr::null_mut(),
                    },
                );
            }

            match unsafe { pool_add(control, new_pool_buf, new_pool_size) } {
                Ok(()) => {}
                Err(_) => {
                    unsafe {
                        ptr::drop_in_place(new_pool.cast::<Pool>());
                        backing_free(backing, new_pool_buf, new_pool_size, ALIGN_SIZE);
                        backing_free(backing, new_pool, size_of::<Pool>(), align_of::<Pool>());
                    }
                    return Err(Allocator_Error::Out_Of_Memory);
                }
            }

            let mut tail: *mut Pool = &mut control.pool as *mut Pool;
            while !(unsafe { (*tail).next }).is_null() {
                tail = unsafe { (*tail).next };
            }
            unsafe {
                (*tail).next = new_pool.cast::<Pool>();
            }

            // Retry locating a free block in the expanded pool list.
            block = unsafe { block_locate_free(control, aligned_size) };
            if block.is_null() {
                return Err(Allocator_Error::Out_Of_Memory);
            }
        } else {
            // Non-growing allocator: memory is exhausted.
            return Err(Allocator_Error::Out_Of_Memory);
        }
    }

    let block_ptr = unsafe { block_to_ptr(block) };
    let mut aligned = align_ptr(block_ptr, alignment);
    let mut gap = (aligned as usize) - (block_ptr as usize);

    if gap != 0 && gap < gap_minimum {
        let gap_remain = gap_minimum - gap;
        let offset = if gap_remain > alignment {
            gap_remain
        } else {
            alignment
        };
        let next_aligned = aligned.wrapping_add(offset);
        aligned = align_ptr(next_aligned, alignment);
        gap = (aligned as usize) - (block_ptr as usize);
    }

    if gap != 0 {
        assert!(gap >= gap_minimum, "gap size too small");
        block = unsafe { block_trim_free_leading(control, block, gap) };
    }

    return Ok(unsafe { block_prepare_used(control, block, adjust) });
}

/// Allocates `size` bytes aligned to `alignment` and zero-initializes the returned block.
/// # Safety
/// Same requirements as [`alloc_bytes_non_zeroed`]. The returned pointer is valid until freed or the allocator is reset.
pub unsafe fn alloc_bytes(
    control: &mut Allocator,
    size: usize,
    alignment: usize,
) -> Result<Byte_Slice, Allocator_Error> {
    let result = match unsafe { alloc_bytes_non_zeroed(control, size, alignment) } {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if result.len != 0 && !result.data.is_null() {
        unsafe {
            ptr::write_bytes(result.data, 0, result.len);
        }
    }
    return Ok(result);
}

/// Frees the allocation starting at `ptr`.
/// # Safety
/// `control` must be initialized, and `ptr` must be either null or a pointer previously returned by [`alloc_bytes`]/[`alloc_bytes_non_zeroed`] for this allocator that has not yet been freed or invalidated.
pub unsafe fn free_with_size(control: &mut Allocator, ptr: *mut u8, _size: usize) {
    if ptr.is_null() {
        return;
    }

    let block = unsafe { block_from_ptr(ptr) };
    assert!(
        unsafe { !block_is_free(block) },
        "block already marked as free"
    );
    unsafe {
        block_mark_as_free(block);
    }
    let mut merged = unsafe { block_merge_prev(control, block) };
    merged = unsafe { block_merge_next(control, merged) };
    unsafe {
        block_insert(control, merged);
    }
    return;
}

/// Resizes the allocation at `ptr` from `old_size` to `new_size` bytes with the requested `alignment`, zeroing bytes added beyond the previous length.
/// Null `ptr` behaves like [`alloc_bytes`], and `new_size == 0` behaves like [`free_with_size`]. A stricter alignment than the block currently has forces relocation; otherwise the block grows or shrinks in place when space permits.
/// # Safety
/// `control` must be initialized. `ptr` must be null or a live allocation from this allocator with the given `old_size`. `alignment` must be a non-zero power of two (otherwise [`Allocator_Error::Invalid_Argument`] is returned).
pub unsafe fn resize(
    control: &mut Allocator,
    ptr: *mut u8,
    old_size: usize,
    new_size: usize,
    alignment: usize,
) -> Result<Byte_Slice, Allocator_Error> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(Allocator_Error::Invalid_Argument);
    }
    if !ptr.is_null() && new_size == 0 {
        unsafe {
            free_with_size(control, ptr, old_size);
        }
        return Ok(Byte_Slice {
            data: ptr::null_mut(),
            len: 0,
        });
    } else if ptr.is_null() {
        return unsafe { alloc_bytes(control, new_size, alignment) };
    }

    let block = unsafe { block_from_ptr(ptr) };
    let next = unsafe { block_next(block) };
    let curr_size = unsafe { block_size(block) };
    let combined = curr_size + unsafe { block_size(next) } + BLOCK_HEADER_OVERHEAD;

    let max_align = if ALIGN_SIZE > alignment {
        ALIGN_SIZE
    } else {
        alignment
    };
    let adjust = adjust_request_size(new_size, max_align);
    if adjust == 0 && new_size > 0 {
        return Err(Allocator_Error::Out_Of_Memory);
    }

    assert!(
        unsafe { !block_is_free(block) },
        "block already marked as free"
    );

    let mut min_size = curr_size;
    if new_size < min_size {
        min_size = new_size;
    }
    if old_size < min_size {
        min_size = old_size;
    }

    // A stricter alignment than the block has cannot be met in place.
    let misaligned = !(ptr as usize).is_multiple_of(max_align);
    let next_free = unsafe { block_is_free(next) };
    if misaligned || (adjust > curr_size && (!next_free || adjust > combined)) {
        let res = match unsafe { alloc_bytes(control, new_size, alignment) } {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if !res.data.is_null() && min_size != 0 {
            unsafe {
                ptr::copy_nonoverlapping(ptr, res.data, min_size);
                free_with_size(control, ptr, curr_size);
            }
        }
        return Ok(res);
    }

    if adjust > curr_size {
        let _ = unsafe { block_merge_next(control, block) };
        unsafe {
            block_mark_as_used(block);
        }
    }
    unsafe {
        block_trim_used(control, block, adjust);
    }
    let res = Byte_Slice {
        data: ptr,
        len: new_size,
    };
    if min_size < new_size && !ptr.is_null() {
        unsafe {
            let tail = ptr.add(min_size);
            ptr::write_bytes(tail, 0, new_size - min_size);
        }
    }
    return Ok(res);
}

/// Resizes the allocation at `ptr` like [`resize`] but does not zero bytes added beyond the previous length.
/// # Safety
/// Same requirements as [`resize`].
pub unsafe fn resize_non_zeroed(
    control: &mut Allocator,
    ptr: *mut u8,
    old_size: usize,
    new_size: usize,
    alignment: usize,
) -> Result<Byte_Slice, Allocator_Error> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(Allocator_Error::Invalid_Argument);
    }
    if !ptr.is_null() && new_size == 0 {
        unsafe {
            free_with_size(control, ptr, old_size);
        }
        return Ok(Byte_Slice {
            data: ptr::null_mut(),
            len: 0,
        });
    } else if ptr.is_null() {
        return unsafe { alloc_bytes_non_zeroed(control, new_size, alignment) };
    }

    let block = unsafe { block_from_ptr(ptr) };
    let next = unsafe { block_next(block) };
    let curr_size = unsafe { block_size(block) };
    let combined = curr_size + unsafe { block_size(next) } + BLOCK_HEADER_OVERHEAD;

    let max_align = if ALIGN_SIZE > alignment {
        ALIGN_SIZE
    } else {
        alignment
    };
    let adjust = adjust_request_size(new_size, max_align);
    if adjust == 0 && new_size > 0 {
        return Err(Allocator_Error::Out_Of_Memory);
    }

    assert!(
        unsafe { !block_is_free(block) },
        "block already marked as free"
    );

    let mut min_size = curr_size;
    if new_size < min_size {
        min_size = new_size;
    }
    if old_size < min_size {
        min_size = old_size;
    }

    let misaligned = !(ptr as usize).is_multiple_of(max_align);
    let next_free = unsafe { block_is_free(next) };
    if misaligned || (adjust > curr_size && (!next_free || adjust > combined)) {
        let res = match unsafe { alloc_bytes_non_zeroed(control, new_size, alignment) } {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if !res.data.is_null() && min_size != 0 {
            unsafe {
                ptr::copy_nonoverlapping(ptr, res.data, min_size);
                free_with_size(control, ptr, old_size);
            }
        }
        return Ok(res);
    }

    if adjust > curr_size {
        let _ = unsafe { block_merge_next(control, block) };
        unsafe {
            block_mark_as_used(block);
        }
    }
    unsafe {
        block_trim_used(control, block, adjust);
    }
    return Ok(Byte_Slice {
        data: ptr,
        len: new_size,
    });
}

/// Walks every physical block in every tracked pool and returns usage and fragmentation statistics.
/// `fragmentation` is computed from the amount of free memory outside the largest free block: `1 - largest_free_block / free_bytes` (zero when no free memory exists).
/// # Safety
/// `control` must be initialized by this crate and its pool and block headers must be intact (not concurrently mutated or externally corrupted).
pub unsafe fn stats(control: &Allocator) -> Stats {
    let mut total = Stats {
        pool_count: 0,
        total_bytes: 0,
        used_blocks: 0,
        used_bytes: 0,
        free_blocks: 0,
        free_bytes: 0,
        largest_free_block: 0,
        fragmentation: 0.0,
    };

    let mut pool: *const Pool = &control.pool as *const Pool;
    while !pool.is_null() {
        total.pool_count += 1;
        let data = unsafe { (*pool).data };
        let len = unsafe { (*pool).len };
        total.total_bytes = total.total_bytes.saturating_add(len);

        if !data.is_null() && len >= BLOCK_HEADER_OVERHEAD {
            let mut block = unsafe { offset_to_block_backwards(data, BLOCK_HEADER_OVERHEAD) };
            loop {
                let size = unsafe { block_size(block) };
                if size == 0 {
                    break;
                }
                if unsafe { block_is_free(block) } {
                    total.free_blocks += 1;
                    total.free_bytes = total.free_bytes.saturating_add(size);
                    if size > total.largest_free_block {
                        total.largest_free_block = size;
                    }
                } else {
                    total.used_blocks += 1;
                    total.used_bytes = total.used_bytes.saturating_add(size);
                }
                block = unsafe { block_next(block) };
            }
        }

        pool = unsafe { (*pool).next as *const Pool };
    }

    if total.free_bytes != 0 {
        let ratio = (total.largest_free_block as f32) / (total.free_bytes as f32);
        let mut fragmentation = 1.0 - ratio;
        fragmentation = fragmentation.clamp(0.0, 1.0);
        total.fragmentation = fragmentation;
    }
    return total;
}
