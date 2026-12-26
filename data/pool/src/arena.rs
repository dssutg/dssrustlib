//! Private growing virtual-memory arena for the pool.
//! Each block is a lazily committed, inaccessible virtual reservation; blocks are appended when the current reservation is full. Allocations are bump-only and never reused until the arena is destroyed, so every returned address stays valid for the arena's lifetime.

use crate::sys;
use crate::Pool_Error;

/// One lazily committed virtual-memory block.
#[derive(Clone, Copy)]
struct Block {
    base: *mut u8,
    reserved: usize,
    committed: usize,
    used: usize,
}

// SAFETY: A Block uniquely owns its virtual reservation. Shared access is serialized by the Mutex that holds the arena.
unsafe impl Send for Block {}

/// Growable virtual-memory reservation used as the pool's backing store.
pub(crate) struct Pool_Arena {
    blocks: Vec<Block>,
    page_size: usize,
    block_size: usize,
}

// SAFETY: Pool_Arena exclusively owns all its blocks and raw mappings.
unsafe impl Send for Pool_Arena {}

fn round_up_size(value: usize, align: usize) -> Option<usize> {
    if align == 0 || (align & (align - 1)) != 0 {
        return None;
    }
    let remainder = value % align;
    if remainder == 0 {
        return Some(value);
    }
    let padding = align - remainder;
    match value.checked_add(padding) {
        Some(rounded) => return Some(rounded),
        None => return None,
    }
}

impl Pool_Arena {
    /// Creates an empty arena value before [`Pool_Arena::init`] is called.
    pub(crate) fn empty() -> Pool_Arena {
        return Pool_Arena {
            blocks: Vec::new(),
            page_size: 0,
            block_size: 0,
        };
    }

    /// Reserves the first virtual block, preferring to fail at init time.
    pub(crate) fn init(block_size: usize) -> Result<Pool_Arena, Pool_Error> {
        let page_size = match sys::page_size() {
            Ok(value) => value,
            Err(_) => return Err(Pool_Error::Out_Of_Memory),
        };
        let rounded_block = match round_up_size(block_size, page_size) {
            Some(value) => value,
            None => return Err(Pool_Error::Out_Of_Memory),
        };
        // A single page is the smallest valid virtual reservation and grows on demand.
        let minimum = if rounded_block == 0 {
            page_size
        } else {
            rounded_block
        };
        let first = match Pool_Arena::new_block(minimum) {
            Ok(block) => block,
            Err(err) => return Err(err),
        };
        let mut blocks = Vec::with_capacity(1);
        blocks.push(first);
        return Ok(Pool_Arena {
            blocks,
            page_size,
            block_size: minimum,
        });
    }

    fn new_block(reserved: usize) -> Result<Block, Pool_Error> {
        let base = match unsafe { sys::reserve(reserved) } {
            Ok(value) => value,
            Err(_) => return Err(Pool_Error::Out_Of_Memory),
        };
        return Ok(Block {
            base,
            reserved,
            committed: 0,
            used: 0,
        });
    }

    fn try_alloc_in_block(
        &mut self,
        index: usize,
        size: usize,
        align: usize,
    ) -> Result<Option<*mut u8>, Pool_Error> {
        let base = self.blocks[index].base;
        let used = self.blocks[index].used;
        let reserved = self.blocks[index].reserved;
        let base_address = base as usize;
        let current_address = match base_address.checked_add(used) {
            Some(value) => value,
            None => return Ok(None),
        };
        let misalignment = current_address & (align - 1);
        let padding = if misalignment == 0 {
            0
        } else {
            align - misalignment
        };
        let padded = match used.checked_add(padding) {
            Some(value) => value,
            None => return Ok(None),
        };
        let end = match padded.checked_add(size) {
            Some(value) => value,
            None => return Ok(None),
        };
        if end > reserved {
            return Ok(None);
        }
        let commit_end = match round_up_size(end, self.page_size) {
            Some(value) => value,
            None => return Err(Pool_Error::Out_Of_Memory),
        };
        if commit_end > self.blocks[index].committed {
            let commit_start = self.blocks[index].committed;
            let commit_len = commit_end - commit_start;
            // SAFETY: the range is inside this block's live reservation and was reserved inaccessible above.
            match unsafe { sys::commit(base.add(commit_start), commit_len) } {
                Ok(()) => {
                    self.blocks[index].committed = commit_end;
                }
                Err(_) => return Err(Pool_Error::Out_Of_Memory),
            }
        }
        self.blocks[index].used = end;
        // SAFETY: base is non-null, end <= reserved, and the bytes covering [padded, end) are committed.
        return Ok(Some(unsafe { base.add(padded) }));
    }

    /// Allocates `size` bytes aligned to `align` from the arena.
    pub(crate) fn alloc(&mut self, size: usize, align: usize) -> Result<*mut u8, Pool_Error> {
        if align == 0 || (align & (align - 1)) != 0 {
            return Err(Pool_Error::Invalid_Link_Offset);
        }
        if size == 0 {
            return Err(Pool_Error::Out_Of_Memory);
        }
        let last = match self.blocks.len().checked_sub(1) {
            Some(value) => value,
            None => return Err(Pool_Error::Out_Of_Memory),
        };
        let first_try = match self.try_alloc_in_block(last, size, align) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match first_try {
            Some(ptr) => return Ok(ptr),
            None => {}
        }

        let alignment_extra = align - 1;
        let needed = match size.checked_add(alignment_extra) {
            Some(value) => value,
            None => return Err(Pool_Error::Out_Of_Memory),
        };
        let rounded_needed = match round_up_size(needed, self.page_size) {
            Some(value) => value,
            None => return Err(Pool_Error::Out_Of_Memory),
        };
        let reserved = if rounded_needed > self.block_size {
            rounded_needed
        } else {
            self.block_size
        };
        let block = match Pool_Arena::new_block(reserved) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.blocks.push(block);
        let new_index = self.blocks.len() - 1;
        let new_try = match self.try_alloc_in_block(new_index, size, align) {
            Ok(value) => value,
            Err(err) => {
                self.discard_last_block();
                return Err(err);
            }
        };
        match new_try {
            Some(ptr) => return Ok(ptr),
            None => {
                self.discard_last_block();
                return Err(Pool_Error::Out_Of_Memory);
            }
        }
    }

    fn discard_last_block(&mut self) {
        let index = self.blocks.len() - 1;
        let block = self.blocks[index];
        // SAFETY: block is the live reservation just appended above.
        unsafe { sys::release(block.base, block.reserved) };
        self.blocks.pop();
        return;
    }

    /// Releases every virtual reservation held by the arena.
    pub(crate) fn destroy(&mut self) {
        let mut index = self.blocks.len();
        while index > 0 {
            index -= 1;
            let block = self.blocks[index];
            // SAFETY: each block is a live reservation owned by this arena.
            unsafe { sys::release(block.base, block.reserved) };
        }
        self.blocks.clear();
        return;
    }
}

impl Drop for Pool_Arena {
    fn drop(&mut self) {
        self.destroy();
        return;
    }
}
