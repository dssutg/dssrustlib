//! Scratch-buffer arena and bit helpers shared by the diff algorithms.
//! Safe Rust cannot reinterpret bytes as typed slices, so the same alignment and size rules are reproduced here in one small `Scratch::take` helper. Every carved region is zeroed before it is exposed, which keeps all bit patterns valid for the small `Copy` types this crate stores there (integers, `u8`, `Intern_Slot`, `Prune_Class`).

/// Every array carved from scratch starts on this alignment.
pub(crate) const SCRATCH_ALIGN: isize = 8;

/// A bump allocator over the caller's scratch buffer.
pub(crate) struct Scratch<'a> {
    buf: &'a mut [u8],
    pos: isize,
}

impl<'a> Scratch<'a> {
    /// Makes a scratch arena over `buf`.
    pub(crate) fn new(buf: &'a mut [u8]) -> Scratch<'a> {
        return Scratch { buf, pos: 0 };
    }

    /// Returns the current byte offset into the scratch buffer.
    pub(crate) fn pos(&self) -> isize {
        return self.pos;
    }

    /// Restores a previously saved byte offset, making that region reusable.
    pub(crate) fn set_pos(&mut self, pos: isize) {
        self.pos = pos;
        return;
    }

    /// Returns the scratch bytes `take::<T>` uses for `count` values, rounded so the next array stays aligned.
    /// # Panics
    /// Panics when `T` needs more than `SCRATCH_ALIGN` bytes of alignment.
    pub(crate) fn bytes<T>(count: isize) -> isize {
        let align = std::mem::align_of::<T>() as isize;
        assert!(
            align <= SCRATCH_ALIGN,
            "scratch type needs more alignment than the scratch arena provides"
        );
        let raw = count * std::mem::size_of::<T>() as isize;
        return (raw + SCRATCH_ALIGN - 1) & !(SCRATCH_ALIGN - 1);
    }

    /// Carves `count` zeroed values of `T` from the scratch buffer.
    /// The returned slice is valid for the lifetime of the backing buffer.
    /// # Panics
    /// Panics when the scratch buffer is too small.
    pub(crate) fn take<T: Copy>(&mut self, count: isize) -> &'a mut [T] {
        let align = std::mem::align_of::<T>() as isize;
        assert!(
            align <= SCRATCH_ALIGN,
            "scratch type needs more alignment than the scratch arena provides"
        );
        assert!(count >= 0, "negative scratch count");
        let base = self.buf.as_mut_ptr() as usize;
        let start =
            ((base + self.pos as usize + align as usize - 1) & !(align as usize - 1)) - base;
        let size = count as usize * std::mem::size_of::<T>();
        let end = start + size;
        assert!(end <= self.buf.len(), "scratch buffer too small");
        self.pos = end as isize;
        if count == 0 {
            return &mut [];
        }
        let ptr = unsafe { self.buf.as_mut_ptr().add(start) };
        unsafe {
            std::ptr::write_bytes(ptr, 0, size);
            return std::slice::from_raw_parts_mut(ptr as *mut T, count as usize);
        }
    }

    /// Returns the unallocated tail of the scratch buffer starting at `pos`.
    pub(crate) fn remaining_mut(&mut self) -> &'a mut [u8] {
        let start = self.pos as usize;
        if start >= self.buf.len() {
            return &mut [];
        }
        let ptr = unsafe { self.buf.as_mut_ptr().add(start) };
        unsafe {
            return std::slice::from_raw_parts_mut(ptr, self.buf.len() - start);
        }
    }
}
