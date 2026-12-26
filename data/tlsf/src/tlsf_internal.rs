//! Internal TLSF constants, on-memory block/pool records, and block-list mechanics.

use crate::tlsf::fls_uint;
use crate::{Allocator, Backing_Allocator, Byte_Slice};
use std::mem::size_of;
use std::ptr;

///
pub const TLSF_SL_INDEX_COUNT_LOG2: usize = 5;

/// log2 of the allocation/address alignment: 3 (8 bytes) on 64-bit, 2 (4 bytes) on 32-bit.
pub const ALIGN_SIZE_LOG2: usize = if size_of::<usize>() == 8 { 3 } else { 2 };

/// Maximum first-level index exponent: 32 on 64-bit, 30 on 32-bit.
pub const FL_INDEX_MAX: usize = if size_of::<usize>() == 8 { 32 } else { 30 };

/// All allocation sizes and addresses are aligned to this many bytes.
pub const ALIGN_SIZE: usize = 1 << ALIGN_SIZE_LOG2;

/// Number of second-level (linear subdivision) free lists per first-level list.
pub const SL_INDEX_COUNT: usize = 1 << TLSF_SL_INDEX_COUNT_LOG2;

/// Number of bits of a block size consumed by the first- and second-level index widths.
pub const FL_INDEX_SHIFT: usize = TLSF_SL_INDEX_COUNT_LOG2 + ALIGN_SIZE_LOG2;

/// Number of first-level segregated free lists.
pub const FL_INDEX_COUNT: usize = FL_INDEX_MAX - FL_INDEX_SHIFT + 1;

/// Blocks smaller than this are placed in the first-level list 0.
pub const SMALL_BLOCK_SIZE: usize = 1 << FL_INDEX_SHIFT;

/// Status bit in `Block_Header::size`: block is free.
pub const BLOCK_HEADER_FREE: usize = 1 << 0;

/// Status bit in `Block_Header::size`: physical previous block is free.
pub const BLOCK_HEADER_PREV_FREE: usize = 1 << 1;

/// Size of the block header exposed to a used block: just the `size` field. The `prev_phys_block` field is stored inside the previous free block.
pub const BLOCK_HEADER_OVERHEAD: usize = size_of::<usize>();

/// Fixed bookkeeping overhead of a pool (the leading size field and trailing sentinel size field).
pub const POOL_OVERHEAD: usize = 2 * BLOCK_HEADER_OVERHEAD;

/// Extra margin reserved when validating an externally supplied backing buffer.
pub const INITIAL_POOL_OVERHEAD: usize = 48;

/// Offset from the start of a block header to the user pointer.
pub const BLOCK_START_OFFSET: usize = size_of::<usize>() + size_of::<usize>();

/// Minimum free block size: enough for the size field and the free-list links (the leading `prev_phys_block` field lives in the previous block).
pub const BLOCK_SIZE_MIN: usize = size_of::<Block_Header>() - size_of::<*mut Block_Header>();

/// Maximum block size representable by the first-level index.
pub const BLOCK_SIZE_MAX: usize = 1usize << FL_INDEX_MAX;

/// Intrusive block header laid directly over pool memory.
/// Subtleties: - `prev_phys_block` is valid only if the previous physical block is free. - `prev_phys_block` is physically stored at the end of the previous block; it appears at the beginning here to simplify addressing. - `next_free`/`prev_free` are valid only while this block is free.
#[repr(C)]
pub struct Block_Header {
    /// Previous physical block; valid when [`BLOCK_HEADER_PREV_FREE`] is set in this block's `size` field.
    pub prev_phys_block: *mut Block_Header,
    /// Block size excluding the exposed header overhead, with the two low status bits shared with [`BLOCK_HEADER_FREE`] and [`BLOCK_HEADER_PREV_FREE`].
    pub size: usize,
    /// Next block in the same free list, valid only while this block is free.
    pub next_free: *mut Block_Header,
    /// Previous block in the same free list, valid only while this block is free.
    pub prev_free: *mut Block_Header,
}

/// One backing pool tracked in an [`Allocator`]'s linked list.
#[repr(C)]
pub struct Pool {
    /// Start of the backing memory for this pool.
    pub data: *mut u8,
    /// Length in bytes of the backing memory for this pool.
    pub len: usize,
    /// Backing allocator that owns `data`; a missing procedure means the memory is caller-owned and must not be freed by [`crate::destroy`].
    pub allocator: Backing_Allocator,
    /// Next pool in the allocator's pool list.
    pub next: *mut Pool,
}

const _: () = assert!(size_of::<Allocator>().is_multiple_of(ALIGN_SIZE));
const _: () = assert!(usize::BITS as usize >= SL_INDEX_COUNT);
const _: () = assert!(ALIGN_SIZE == SMALL_BLOCK_SIZE / SL_INDEX_COUNT);
const _: () = assert!(FL_INDEX_MAX < 36);
const _: () = assert!(core::mem::offset_of!(Block_Header, prev_phys_block) == 0);

/// Rounds `x` up to a multiple of `align`, which must be a power of two.
pub(crate) fn align_up(x: usize, align: usize) -> usize {
    assert!(
        align != 0 && (align & (align - 1)) == 0,
        "must align to a power of two"
    );
    return x.saturating_add(align - 1) & !(align - 1);
}

/// Rounds `x` down to a multiple of `align`, which must be a power of two.
pub(crate) fn align_down(x: usize, align: usize) -> usize {
    assert!(
        align != 0 && (align & (align - 1)) == 0,
        "must align to a power of two"
    );
    return x - (x & (align - 1));
}

/// Rounds a pointer address up to a multiple of `align`, preserving pointer provenance via a wrapping offset.
pub(crate) fn align_ptr(ptr: *mut u8, align: usize) -> *mut u8 {
    assert!(
        align != 0 && (align & (align - 1)) == 0,
        "must align to a power of two"
    );
    let align_mask = align - 1;
    let address = ptr as usize;
    let aligned = address.saturating_add(align_mask) & !align_mask;
    return ptr.wrapping_add(aligned - address);
}

/// Adjusts an allocation size to be aligned to `align` and no smaller than the internal minimum block size.
pub(crate) fn adjust_request_size(size: usize, align: usize) -> usize {
    if size == 0 {
        return 0;
    }
    let aligned = align_up(size, align);
    if aligned < BLOCK_SIZE_MAX {
        if aligned < BLOCK_SIZE_MIN {
            return BLOCK_SIZE_MIN;
        }
        return aligned;
    }
    return 0;
}

/// Maps a block size to its first- and second-level free-list indices.
pub(crate) fn mapping_insert(size: usize) -> (i32, i32) {
    let fl: i32;
    let sl: i32;
    if size < SMALL_BLOCK_SIZE {
        // Store small blocks in the first list.
        fl = 0;
        sl = (size / (SMALL_BLOCK_SIZE / SL_INDEX_COUNT)) as i32;
    } else {
        let raw_fl = fls_uint(size);
        let shift = (raw_fl as usize) - TLSF_SL_INDEX_COUNT_LOG2;
        sl = ((size >> shift) as i32) ^ (1 << TLSF_SL_INDEX_COUNT_LOG2);
        fl = raw_fl - ((FL_INDEX_SHIFT as i32) - 1);
    }
    return (fl, sl);
}

/// Rounds a block size up within its second-level class so that the resulting free block is guaranteed large enough.
pub(crate) fn mapping_round(size: usize) -> usize {
    let mut rounded = size;
    if size >= SMALL_BLOCK_SIZE {
        let round = (1usize << ((fls_uint(size) as usize) - TLSF_SL_INDEX_COUNT_LOG2)) - 1;
        rounded = rounded.wrapping_add(round);
    }
    return rounded;
}

/// Rounds a request size for the free-list search.
pub(crate) fn mapping_search(size: usize) -> (i32, i32) {
    return mapping_insert(mapping_round(size));
}

/// Largest block size a free block can expose without touching the status bits.
pub(crate) unsafe fn block_size(block: *mut Block_Header) -> usize {
    return unsafe { (*block).size & !(BLOCK_HEADER_FREE | BLOCK_HEADER_PREV_FREE) };
}

/// Stores the block size while preserving the two status bits.
pub(crate) unsafe fn block_set_size(block: *mut Block_Header, size: usize) {
    let old_size = unsafe { (*block).size };
    unsafe {
        (*block).size = size | (old_size & (BLOCK_HEADER_FREE | BLOCK_HEADER_PREV_FREE));
    }
    return;
}

/// Returns true for the zero-sized sentinel block at the end of a pool.
pub(crate) unsafe fn block_is_last(block: *mut Block_Header) -> bool {
    return unsafe { block_size(block) } == 0;
}

/// Returns true when the block is marked free.
pub(crate) unsafe fn block_is_free(block: *mut Block_Header) -> bool {
    return (unsafe { (*block).size } & BLOCK_HEADER_FREE) == BLOCK_HEADER_FREE;
}

/// Marks the block itself free.
pub(crate) unsafe fn block_set_free(block: *mut Block_Header) {
    unsafe {
        (*block).size |= BLOCK_HEADER_FREE;
    }
    return;
}

/// Marks the block itself used.
pub(crate) unsafe fn block_set_used(block: *mut Block_Header) {
    unsafe {
        (*block).size &= !BLOCK_HEADER_FREE;
    }
    return;
}

/// Returns true when the physical predecessor is marked free.
pub(crate) unsafe fn block_is_prev_free(block: *mut Block_Header) -> bool {
    return (unsafe { (*block).size } & BLOCK_HEADER_PREV_FREE) == BLOCK_HEADER_PREV_FREE;
}

/// Marks the physical predecessor as free in this block's status bits.
pub(crate) unsafe fn block_set_prev_free(block: *mut Block_Header) {
    unsafe {
        (*block).size |= BLOCK_HEADER_PREV_FREE;
    }
    return;
}

/// Marks the physical predecessor as used in this block's status bits.
pub(crate) unsafe fn block_set_prev_used(block: *mut Block_Header) {
    unsafe {
        (*block).size &= !BLOCK_HEADER_PREV_FREE;
    }
    return;
}

/// Recovers the block header from a user pointer.
pub(crate) unsafe fn block_from_ptr(ptr: *mut u8) -> *mut Block_Header {
    return ptr.wrapping_sub(BLOCK_START_OFFSET).cast::<Block_Header>();
}

/// Computes the user pointer exposed by a block header.
pub(crate) unsafe fn block_to_ptr(block: *mut Block_Header) -> *mut u8 {
    return (block as *mut u8).wrapping_add(BLOCK_START_OFFSET);
}

/// Computes a block header address at `ptr + size`.
pub(crate) unsafe fn offset_to_block(ptr: *mut u8, size: usize) -> *mut Block_Header {
    return ptr.wrapping_add(size).cast::<Block_Header>();
}

/// Computes a block header address at `ptr - size`.
pub(crate) unsafe fn offset_to_block_backwards(ptr: *mut u8, size: usize) -> *mut Block_Header {
    return ptr.wrapping_sub(size).cast::<Block_Header>();
}

/// Returns the previous physical block; it must be free.
pub(crate) unsafe fn block_prev(block: *mut Block_Header) -> *mut Block_Header {
    assert!(
        unsafe { block_is_prev_free(block) },
        "previous block must be free"
    );
    return unsafe { (*block).prev_phys_block };
}

/// Returns the next physical block after `block`.
pub(crate) unsafe fn block_next(block: *mut Block_Header) -> *mut Block_Header {
    let next_ptr = unsafe { block_to_ptr(block) };
    let size = unsafe { block_size(block) };
    return unsafe { offset_to_block(next_ptr, size.wrapping_sub(BLOCK_HEADER_OVERHEAD)) };
}

/// Links a new block with its physical successor and returns that successor.
pub(crate) unsafe fn block_link_next(block: *mut Block_Header) -> *mut Block_Header {
    let next = unsafe { block_next(block) };
    unsafe {
        (*next).prev_phys_block = block;
    }
    return next;
}

/// Marks a block free and updates the successor's previous-free status.
pub(crate) unsafe fn block_mark_as_free(block: *mut Block_Header) {
    let next = unsafe { block_link_next(block) };
    unsafe {
        block_set_prev_free(next);
        block_set_free(block);
    }
    return;
}

/// Marks a block used and updates the successor's previous-used status.
pub(crate) unsafe fn block_mark_as_used(block: *mut Block_Header) {
    let next = unsafe { block_next(block) };
    unsafe {
        block_set_prev_used(next);
        block_set_used(block);
    }
    return;
}

/// Returns true when a block can be split into a used part of `size` and a remaining free block.
pub(crate) unsafe fn block_can_split(block: *mut Block_Header, size: usize) -> bool {
    return unsafe { block_size(block) } >= size_of::<Block_Header>() + size;
}

/// Splits `block` into a leading block of `size` and a trailing remaining block, returning the trailing block.
pub(crate) unsafe fn block_split(block: *mut Block_Header, size: usize) -> *mut Block_Header {
    let block_ptr = unsafe { block_to_ptr(block) };
    let remaining = unsafe { offset_to_block(block_ptr, size - BLOCK_HEADER_OVERHEAD) };
    let remain_size = unsafe { block_size(block) } - (size + BLOCK_HEADER_OVERHEAD);

    assert!(
        unsafe { block_to_ptr(remaining) }
            == align_ptr(unsafe { block_to_ptr(remaining) }, ALIGN_SIZE),
        "remaining block not aligned properly"
    );
    assert!(
        unsafe { block_size(block) } == remain_size + size + BLOCK_HEADER_OVERHEAD,
        "block split size mismatch"
    );
    unsafe {
        block_set_size(remaining, remain_size);
    }
    assert!(
        unsafe { block_size(remaining) } >= BLOCK_SIZE_MIN,
        "block split with invalid size"
    );
    unsafe {
        block_set_size(block, size);
        block_mark_as_free(remaining);
    }
    return remaining;
}

/// Absorbs a free block's storage into the adjacent previous free block.
pub(crate) unsafe fn block_absorb(
    prev: *mut Block_Header,
    block: *mut Block_Header,
) -> *mut Block_Header {
    assert!(
        unsafe { !block_is_last(prev) },
        "previous block can't be last"
    );
    // Leaves the status bits untouched.
    unsafe {
        (*prev).size += block_size(block) + BLOCK_HEADER_OVERHEAD;
    }
    let _ = unsafe { block_link_next(prev) };
    return prev;
}

/// Merges a just-freed block with its previous physical neighbor if free.
pub(crate) unsafe fn block_merge_prev(
    control: &mut Allocator,
    block: *mut Block_Header,
) -> *mut Block_Header {
    let mut merged = block;
    if unsafe { block_is_prev_free(block) } {
        let prev = unsafe { block_prev(block) };
        assert!(!prev.is_null(), "prev physical block can't be nil");
        assert!(
            unsafe { block_is_free(prev) },
            "prev block is not free though marked as such"
        );
        unsafe {
            block_remove(control, prev);
        }
        merged = unsafe { block_absorb(prev, block) };
    }
    return merged;
}

/// Merges a just-freed block with its next physical neighbor if free.
pub(crate) unsafe fn block_merge_next(
    control: &mut Allocator,
    block: *mut Block_Header,
) -> *mut Block_Header {
    let mut merged = block;
    let next = unsafe { block_next(block) };
    assert!(!next.is_null(), "next physical block can't be nil");
    if unsafe { block_is_free(next) } {
        assert!(
            unsafe { !block_is_last(block) },
            "previous block can't be last"
        );
        unsafe {
            block_remove(control, next);
        }
        merged = unsafe { block_absorb(block, next) };
    }
    return merged;
}

/// Trims trailing space from a free block, returning the tail to the pool.
pub(crate) unsafe fn block_trim_free(
    control: &mut Allocator,
    block: *mut Block_Header,
    size: usize,
) {
    assert!(unsafe { block_is_free(block) }, "block must be free");
    if unsafe { block_can_split(block, size) } {
        let remaining_block = unsafe { block_split(block, size) };
        let _ = unsafe { block_link_next(block) };
        unsafe {
            block_set_prev_free(remaining_block);
            block_insert(control, remaining_block);
        }
    }
    return;
}

/// Trims trailing space from a used block, returning the tail to the pool.
pub(crate) unsafe fn block_trim_used(
    control: &mut Allocator,
    block: *mut Block_Header,
    size: usize,
) {
    assert!(unsafe { !block_is_free(block) }, "Block must be used");
    if unsafe { block_can_split(block, size) } {
        // If the next block is free it must be coalesced with the tail.
        let mut remaining_block = unsafe { block_split(block, size) };
        unsafe {
            block_set_prev_used(remaining_block);
            remaining_block = block_merge_next(control, remaining_block);
            block_insert(control, remaining_block);
        }
    }
    return;
}

/// Trims leading space from a free block to satisfy an alignment gap and returns the aligned remaining block.
pub(crate) unsafe fn block_trim_free_leading(
    control: &mut Allocator,
    block: *mut Block_Header,
    size: usize,
) -> *mut Block_Header {
    let mut remaining = block;
    if unsafe { block_can_split(block, size) } {
        // The returned block is the second (aligned) half.
        remaining = unsafe { block_split(block, size - BLOCK_HEADER_OVERHEAD) };
        unsafe {
            block_set_prev_free(remaining);
            let _ = block_link_next(block);
            block_insert(control, block);
        }
    }
    return remaining;
}

/// Returns the free-list head for a first/second-level index pair.
pub(crate) unsafe fn block_null_ptr(control: &mut Allocator) -> *mut Block_Header {
    return &mut control.block_null as *mut Block_Header;
}

/// Searches the free lists for a block at least as large as the rounded request and removes it from its list. `fli`/`sli` are updated to the found bin.
pub(crate) unsafe fn search_suitable_block(
    control: &mut Allocator,
    fli: &mut i32,
    sli: &mut i32,
) -> *mut Block_Header {
    let mut fl = *fli;
    let mut sl = *sli;

    let mut sl_map = control.sl_bitmap[fl as usize] & (!0u32 << (sl as u32));
    if sl_map == 0 {
        // No block exists in this list; search the next larger first-level list.
        let fl_map = control.fl_bitmap & (!0u32 << ((fl + 1) as u32));
        if fl_map == 0 {
            // No free blocks available; memory exhausted.
            return ptr::null_mut();
        }
        fl = crate::ffs(fl_map);
        *fli = fl;
        sl_map = control.sl_bitmap[fl as usize];
    }
    assert!(sl_map != 0, "internal error - second level bitmap is null");
    sl = crate::ffs(sl_map);
    *sli = sl;
    return control.blocks[fl as usize][sl as usize];
}

/// Removes a free block from its free list and updates both bitmaps when the list becomes empty.
pub(crate) unsafe fn remove_free_block(
    control: &mut Allocator,
    block: *mut Block_Header,
    fl: i32,
    sl: i32,
) {
    let prev = unsafe { (*block).prev_free };
    let next = unsafe { (*block).next_free };
    assert!(!prev.is_null(), "prev_free can not be nil");
    assert!(!next.is_null(), "next_free can not be nil");
    unsafe {
        (*next).prev_free = prev;
        (*prev).next_free = next;
    }

    // If this block is the head of the free list, set the new head.
    if control.blocks[fl as usize][sl as usize] == block {
        control.blocks[fl as usize][sl as usize] = next;
        let null_block = unsafe { block_null_ptr(control) };
        if next == null_block {
            control.sl_bitmap[fl as usize] &= !(1u32 << (sl as u32));
            // If the second-level list is now empty, clear the first-level bit.
            if control.sl_bitmap[fl as usize] == 0 {
                control.fl_bitmap &= !(1u32 << (fl as u32));
            }
        }
    }
    return;
}

/// Inserts a free block at the head of its free list and sets the bitmap bits.
pub(crate) unsafe fn insert_free_block(
    control: &mut Allocator,
    block: *mut Block_Header,
    fl: i32,
    sl: i32,
) {
    let current = control.blocks[fl as usize][sl as usize];
    assert!(!current.is_null(), "free lists cannot have a nil entry");
    assert!(
        !block.is_null(),
        "cannot insert a nil entry into the free list"
    );
    let null_block = unsafe { block_null_ptr(control) };
    unsafe {
        (*block).next_free = current;
        (*block).prev_free = null_block;
        (*current).prev_free = block;
    }

    assert!(
        unsafe { block_to_ptr(block) } == align_ptr(unsafe { block_to_ptr(block) }, ALIGN_SIZE),
        "block not properly aligned"
    );

    // Insert at the head and mark the first- and second-level bitmaps.
    control.blocks[fl as usize][sl as usize] = block;
    control.fl_bitmap |= 1u32 << (fl as u32);
    control.sl_bitmap[fl as usize] |= 1u32 << (sl as u32);
    return;
}

/// Removes a block from the free list selected by its current size.
pub(crate) unsafe fn block_remove(control: &mut Allocator, block: *mut Block_Header) {
    let size = unsafe { block_size(block) };
    let mapping = mapping_insert(size);
    unsafe {
        remove_free_block(control, block, mapping.0, mapping.1);
    }
    return;
}

/// Inserts a block into the free list selected by its current size.
pub(crate) unsafe fn block_insert(control: &mut Allocator, block: *mut Block_Header) {
    let size = unsafe { block_size(block) };
    let mapping = mapping_insert(size);
    unsafe {
        insert_free_block(control, block, mapping.0, mapping.1);
    }
    return;
}

/// Locates and removes a free block large enough for `size`.
pub(crate) unsafe fn block_locate_free(control: &mut Allocator, size: usize) -> *mut Block_Header {
    let mut block = ptr::null_mut::<Block_Header>();
    if size != 0 {
        let mapping = mapping_search(size);
        let mut fl = mapping.0;
        let mut sl = mapping.1;

        // `mapping_search` can round past the block array; protect the array index here (the only call site). `sl` is always in range.
        if fl < FL_INDEX_COUNT as i32 {
            block = unsafe { search_suitable_block(control, &mut fl, &mut sl) };
        }

        if !block.is_null() {
            assert!(
                unsafe { block_size(block) } >= size,
                "located block too small"
            );
            unsafe {
                remove_free_block(control, block, fl, sl);
            }
        }
    }
    return block;
}

/// Prepares a located free block as a used allocation of `size` bytes and returns the exposed slice.
pub(crate) unsafe fn block_prepare_used(
    control: &mut Allocator,
    block: *mut Block_Header,
    size: usize,
) -> Byte_Slice {
    if !block.is_null() {
        assert!(size != 0, "Size must be non-zero");
        unsafe {
            block_trim_free(control, block, size);
            block_mark_as_used(block);
        }
        return Byte_Slice {
            data: unsafe { block_to_ptr(block) },
            len: size,
        };
    }
    return Byte_Slice {
        data: ptr::null_mut(),
        len: 0,
    };
}
