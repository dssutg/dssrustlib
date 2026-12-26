//! A bump allocator backed by a lazily committed virtual-memory reservation.

use std::alloc::Layout;
use std::cell::Cell;
use std::fmt;
use std::io;
use std::marker::PhantomData;
use std::mem;
use std::ptr::{self, NonNull};
use std::slice;
use std::str;

use crate::sys;

/// Default amount of virtual address space reserved by [`Arena::new`].
/// Reserving address space does not commit physical memory; pages are only committed on demand as allocations cross into them. The 64-bit default is 4 GiB, and the 32-bit default is 128 MiB.
#[cfg(target_pointer_width = "64")]
pub const DEFAULT_RESERVE_SIZE: usize = 4 * 1024 * 1024 * 1024;

/// Default amount of virtual address space reserved by [`Arena::new`].
/// Reserving address space does not commit physical memory; pages are only committed on demand as allocations cross into them. The 64-bit default is 4 GiB, and the 32-bit default is 128 MiB.
#[cfg(not(target_pointer_width = "64"))]
pub const DEFAULT_RESERVE_SIZE: usize = 128 * 1024 * 1024;

/// Small reservation size used by [`Arena::small`] for short-lived local arenas.
/// This is 1 MiB on every target and is rounded up to the operating system page size when reserved.
pub const SMALL_RESERVE_SIZE: usize = 1 << 20;

/// Error returned when an arena allocation cannot be satisfied.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AllocErr;

/// Alias for [`AllocErr`].
pub type AllocError = AllocErr;

impl fmt::Display for AllocErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the arena is out of memory")
    }
}

impl std::error::Error for AllocErr {}

/// Error returned by fallible allocation-and-initialization helpers.
/// It distinguishes failure to reserve space in the arena from an error produced by the caller's initialization closure or iterator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocOrInitError<E> {
    /// The arena could not satisfy the allocation.
    Alloc(AllocErr),
    /// The allocation succeeded, but initialization returned an error.
    Init(E),
}

impl<E> From<AllocErr> for AllocOrInitError<E> {
    fn from(err: AllocErr) -> Self {
        AllocOrInitError::Alloc(err)
    }
}

impl<E: fmt::Display> fmt::Display for AllocOrInitError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllocOrInitError::Alloc(err) => err.fmt(f),
            AllocOrInitError::Init(err) => err.fmt(f),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for AllocOrInitError<E> {}

/// Error returned when creating an arena fails.
pub type ArenaError = io::Error;

/// Configuration for constructing an [`Arena`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArenaConfig {
    /// Number of virtual address-space bytes to reserve.
    /// The value is rounded up to the operating system's page size. Zero is allowed and creates an arena that can only serve zero-sized allocations.
    pub reserve_size: usize,
}

impl Default for ArenaConfig {
    fn default() -> Self {
        Self {
            reserve_size: DEFAULT_RESERVE_SIZE,
        }
    }
}

impl ArenaConfig {
    /// Creates a configuration with the default reservation size.
    pub const fn new() -> Self {
        return Self {
            reserve_size: DEFAULT_RESERVE_SIZE,
        };
    }

    /// Alias for [`ArenaConfig::new`], creating a configuration with the default reservation size.
    pub const fn with_default_size() -> Self {
        return Self {
            reserve_size: DEFAULT_RESERVE_SIZE,
        };
    }

    /// Creates a configuration for a small short-lived arena using [`SMALL_RESERVE_SIZE`].
    pub const fn small() -> Self {
        return Self {
            reserve_size: SMALL_RESERVE_SIZE,
        };
    }

    /// Creates a configuration that reserves `reserve_size` bytes of address space (rounded up to the page size).
    pub const fn with_reserve_size(reserve_size: usize) -> Self {
        return Self { reserve_size };
    }

    /// Alias for [`ArenaConfig::with_reserve_size`], naming the reservation as a memory budget.
    pub const fn with_budget(reserve_size: usize) -> Self {
        return Self { reserve_size };
    }

    /// Builds an arena from this configuration.
    pub fn build(self) -> Result<Arena, ArenaError> {
        return Arena::try_with_reserve(self.reserve_size);
    }
}

/// A snapshot of an arena's allocation and reservation statistics.
/// `allocated_bytes` and `remaining_bytes` describe the current epoch and drop back after a reset; `peak_allocated_bytes` is the high-water mark and persists across resets until the arena is dropped.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ArenaStats {
    /// Bytes handed out in the current epoch.
    pub current_allocated: usize,
    /// Bytes handed out in the current epoch.
    pub allocated_bytes: usize,
    /// Highest number of bytes ever handed out in one epoch.
    pub peak_allocated: usize,
    /// High-water mark of bytes handed out.
    pub peak: usize,
    /// High-water mark of bytes handed out (alias field for `peak_allocated`).
    pub high_water: usize,
    /// Highest number of bytes ever handed out in one epoch.
    pub peak_allocated_bytes: usize,
    /// Current committed physical pages in bytes.
    pub committed: usize,
    /// Current committed physical pages in bytes.
    pub committed_bytes: usize,
    /// Total reserved virtual address capacity in bytes, page aligned.
    pub capacity: usize,
    /// Total reserved virtual address capacity in bytes, page aligned.
    pub reserved: usize,
    /// Total reserved virtual address capacity in bytes, page aligned.
    pub reserved_capacity: usize,
    /// Unallocated bytes remaining in the current epoch.
    pub remaining: usize,
    /// Unallocated bytes remaining in the current epoch.
    pub remaining_bytes: usize,
}

impl ArenaStats {
    /// Bytes handed out in the current epoch, including alignment padding.
    pub fn current_allocated(&self) -> usize {
        return self.current_allocated;
    }

    /// Bytes handed out in the current epoch, including alignment padding.
    pub fn allocated_bytes(&self) -> usize {
        return self.allocated_bytes;
    }

    /// Highest number of bytes ever handed out in one epoch.
    pub fn peak_allocated(&self) -> usize {
        return self.peak_allocated;
    }

    /// Highest number of bytes ever handed out in one epoch.
    pub fn peak_allocated_bytes(&self) -> usize {
        return self.peak_allocated_bytes;
    }

    /// Alias for [`ArenaStats::peak_allocated_bytes`].
    pub fn peak(&self) -> usize {
        return self.peak_allocated_bytes;
    }

    /// Alias for [`ArenaStats::peak_allocated_bytes`].
    pub fn high_water_bytes(&self) -> usize {
        return self.peak_allocated_bytes;
    }

    /// Alias for [`ArenaStats::peak_allocated_bytes`].
    pub fn total_allocated_bytes(&self) -> usize {
        return self.peak_allocated_bytes;
    }

    /// Alias for [`ArenaStats::peak_allocated_bytes`].
    pub fn grows(&self) -> usize {
        return self.peak_allocated_bytes;
    }

    /// Current committed physical pages in bytes.
    pub fn committed(&self) -> usize {
        return self.committed;
    }

    /// Current committed physical pages in bytes.
    pub fn committed_bytes(&self) -> usize {
        return self.committed_bytes;
    }

    /// Total reserved virtual address capacity in bytes, page aligned.
    pub fn capacity(&self) -> usize {
        return self.capacity;
    }

    /// Alias for [`ArenaStats::capacity`].
    pub fn reserved_capacity(&self) -> usize {
        return self.reserved_capacity;
    }

    /// Unallocated bytes remaining in the current epoch.
    pub fn remaining(&self) -> usize {
        return self.remaining;
    }

    /// Unallocated bytes remaining in the current epoch.
    pub fn remaining_bytes(&self) -> usize {
        return self.remaining_bytes;
    }
}

/// Short alias for [`ArenaStats`].
pub type Stats = ArenaStats;

/// A bump allocator backed by a virtual-memory reservation.
/// The arena reserves a contiguous range of virtual address space up front, inaccessible and without committing physical memory. Each allocation advances a bump pointer and commits the pages it touches. It is the virtual-memory-only equivalent of a bump arena: there is no chunk list and no fallback to the system heap.
/// Allocations return references tied to the borrow of the arena, and values are never dropped by the arena itself: [`Arena::reset`] and dropping the arena invalidate allocations without running destructors. If a type needs `Drop`, either store it outside the arena or drop it explicitly before resetting.
/// The type is `Send` (it owns its reservation) but not `Sync`: allocation mutates the bump and committed counters through interior mutability, just like `bumpalo::Bump`.
/// # Example
/// ``` use arena::Arena;
/// let arena = Arena::with_reserve(1 << 20); let n = arena.alloc(42u32); let text = arena.alloc_str("hello"); assert_eq!(*n, 42); assert_eq!(text, "hello"); ```
pub struct Arena {
    base: *mut u8,
    reserve_size: usize,
    page_size: usize,
    offset: Cell<usize>,
    peak: Cell<usize>,
    committed: Cell<usize>,
    // !Sync like bumpalo; PhantomData<Cell<()>> documents the interior mutability explicitly even though Cell fields already make it !Sync.
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: Arena owns its virtual reservation exclusively. Moving it to another thread moves that ownership; shared access is prevented by !Sync, and the borrow checker prevents moving the arena while references into it exist.
unsafe impl Send for Arena {}

impl Arena {
    /// Default reservation size used by [`Arena::new`].
    pub const DEFAULT_RESERVE_SIZE: usize = DEFAULT_RESERVE_SIZE;

    /// Small reservation size used by [`Arena::small`].
    pub const SMALL_RESERVE_SIZE: usize = SMALL_RESERVE_SIZE;

    /// Creates an arena with the default reservation size.
    /// # Panics
    /// Panics if the operating system cannot reserve the virtual address range. Use [`Arena::try_new`] to handle that failure.
    pub fn new() -> Self {
        return Self::with_reserve(DEFAULT_RESERVE_SIZE);
    }

    /// Creates an arena with the default reservation size, returning an error if the address space cannot be reserved.
    pub fn try_new() -> Result<Self, ArenaError> {
        return Self::try_with_reserve(DEFAULT_RESERVE_SIZE);
    }

    /// Creates an arena with a small reservation intended for short-lived local scopes.
    /// The reservation uses [`SMALL_RESERVE_SIZE`] (rounded up to the page size) and commits no pages until allocation. [`Arena::new`] keeps its larger default reservation; this constructor is a compact alternative.
    /// # Panics
    /// Panics if the operating system cannot reserve the virtual address range. Use [`Arena::try_small`] to handle that failure.
    pub fn small() -> Self {
        return Self::with_reserve(SMALL_RESERVE_SIZE);
    }

    /// Creates an arena with a small reservation, returning an error if the address space cannot be reserved.
    pub fn try_small() -> Result<Self, ArenaError> {
        return Self::try_with_reserve(SMALL_RESERVE_SIZE);
    }

    /// Creates an arena that reserves `reserve_size` bytes of virtual address space (rounded up to the page size).
    /// # Panics
    /// Panics if the operating system cannot reserve the range or the size overflows the address space. Use [`Arena::try_with_reserve`] to handle failure.
    pub fn with_reserve(reserve_size: usize) -> Self {
        Self::try_with_reserve(reserve_size)
            .unwrap_or_else(|err| panic!("failed to reserve virtual memory for arena: {err}"))
    }

    /// Creates an arena that reserves `reserve_size` bytes of virtual address space (rounded up to the page size), returning an error on failure.
    pub fn try_with_reserve(reserve_size: usize) -> Result<Self, ArenaError> {
        let page_size = sys::page_size()?;
        if reserve_size == 0 {
            return Ok(Self {
                base: ptr::null_mut(),
                reserve_size: 0,
                page_size,
                offset: Cell::new(0),
                peak: Cell::new(0),
                committed: Cell::new(0),
                _not_sync: PhantomData,
            });
        }

        let mapped_size = round_up_size(reserve_size, page_size).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "arena reserve size overflows the address space",
            )
        })?;
        // SAFETY: mapped_size is non-zero and page-aligned.
        let base = unsafe { sys::reserve(mapped_size)? };
        Ok(Self {
            base,
            reserve_size: mapped_size,
            page_size,
            offset: Cell::new(0),
            peak: Cell::new(0),
            committed: Cell::new(0),
            _not_sync: PhantomData,
        })
    }

    /// Alias for [`Arena::with_reserve`], matching bumpalo's constructor.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_reserve(capacity)
    }

    /// Alias for [`Arena::try_with_reserve`], matching bumpalo's constructor.
    pub fn try_with_capacity(capacity: usize) -> Result<Self, ArenaError> {
        return Self::try_with_reserve(capacity);
    }

    /// Alias for [`Arena::with_reserve`], naming the reservation as a memory budget.
    /// This reserves virtual address space and does not commit physical pages or count as allocated bytes until allocations occur.
    pub fn with_budget(budget: usize) -> Self {
        return Self::with_reserve(budget);
    }

    /// Fallible alias for [`Arena::with_budget`].
    pub fn try_with_budget(budget: usize) -> Result<Self, ArenaError> {
        return Self::try_with_reserve(budget);
    }

    /// Creates an arena from a configuration.
    /// # Panics
    /// Panics if the virtual reservation fails.
    pub fn with_config(config: ArenaConfig) -> Self {
        Self::with_reserve(config.reserve_size)
    }

    /// Creates an arena from a configuration, returning an error on failure.
    pub fn try_with_config(config: ArenaConfig) -> Result<Self, ArenaError> {
        Self::try_with_reserve(config.reserve_size)
    }

    /// Returns the total capacity in bytes of the virtual reservation.
    /// This is the requested reserve size rounded up to a page boundary.
    pub fn capacity(&self) -> usize {
        self.reserve_size
    }

    /// Returns the total capacity in bytes of the virtual reservation.
    pub fn reserve_size(&self) -> usize {
        self.reserve_size
    }

    /// Returns the operating system page size used for committing pages.
    pub fn page_size(&self) -> usize {
        self.page_size
    }

    /// Returns the number of bytes handed out so far in the current epoch, including alignment padding between allocations.
    /// This drops back to zero after [`Arena::reset`], [`Arena::reset_release`], [`Arena::reset_reuse`], or [`Arena::rewind`].
    pub fn allocated_bytes(&self) -> usize {
        return self.offset.get();
    }

    /// Returns the highest number of bytes ever handed out in one epoch.
    /// The high-water mark persists across resets and rewinds until the arena is dropped.
    pub fn peak_allocated_bytes(&self) -> usize {
        return self.peak.get();
    }

    /// Alias for [`Arena::peak_allocated_bytes`].
    pub fn high_water_bytes(&self) -> usize {
        return self.peak_allocated_bytes();
    }

    /// Alias for [`Arena::peak_allocated_bytes`].
    pub fn total_allocated_bytes(&self) -> usize {
        return self.peak_allocated_bytes();
    }

    /// Alias for [`Arena::peak_allocated_bytes`].
    pub fn grows(&self) -> usize {
        return self.peak_allocated_bytes();
    }

    /// Returns the number of bytes currently committed by this arena.
    pub fn committed_bytes(&self) -> usize {
        return self.committed.get();
    }

    /// Returns the number of unallocated bytes left in the reservation.
    pub fn remaining_bytes(&self) -> usize {
        return self.reserve_size.saturating_sub(self.offset.get());
    }

    /// Returns a snapshot of the arena's allocation, high-water, commitment, capacity, and remaining statistics.
    pub fn stats(&self) -> ArenaStats {
        let allocated = self.offset.get();
        let peak = self.peak.get();
        let committed = self.committed.get();
        let capacity = self.reserve_size;
        let remaining = self.reserve_size.saturating_sub(allocated);
        return ArenaStats {
            current_allocated: allocated,
            allocated_bytes: allocated,
            peak_allocated: peak,
            peak,
            high_water: peak,
            peak_allocated_bytes: peak,
            committed,
            committed_bytes: committed,
            capacity,
            reserved: capacity,
            reserved_capacity: capacity,
            remaining,
            remaining_bytes: remaining,
        };
    }

    /// Returns the remaining bump capacity in bytes.
    /// This is the virtual-arena analogue of `bumpalo::Bump::chunk_capacity`.
    pub fn chunk_capacity(&self) -> usize {
        self.remaining_bytes()
    }

    /// Returns the allocated bytes including allocator metadata.
    /// Arena metadata lives in the `Arena` value itself rather than inside the reservation, so this equals [`Arena::allocated_bytes`].
    pub fn allocated_bytes_including_metadata(&self) -> usize {
        self.allocated_bytes()
    }

    /// Returns `true` if no allocation has been made since construction or the last reset.
    pub fn is_empty(&self) -> bool {
        self.offset.get() == 0
    }

    /// Allocates memory described by `layout`.
    /// The returned memory is aligned and writable for as long as the arena is borrowed. It is not initialized or zeroed.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation. Use [`Arena::try_alloc_layout`] for a fallible version.
    pub fn alloc_layout(&self, layout: Layout) -> NonNull<u8> {
        match self.try_alloc_layout(layout) {
            Ok(ptr) => ptr,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Attempts to allocate memory described by `layout`.
    /// Zero-sized layouts do not consume capacity and return a non-null, properly aligned dangling pointer.
    pub fn try_alloc_layout(&self, layout: Layout) -> Result<NonNull<u8>, AllocErr> {
        let size = layout.size();
        let align = layout.align();

        if size == 0 {
            // A zero-sized allocation still has to be non-null and aligned. The requested alignment itself is a suitable dangling address. SAFETY: align is a non-zero power of two, hence non-null.
            return Ok(unsafe { NonNull::new_unchecked(align as *mut u8) });
        }

        if self.base.is_null() {
            return Err(AllocErr);
        }

        let current = self.offset.get();
        let base_addr = self.base as usize;

        // Compute padding so that base + offset + padding is aligned to `align`. Works even when `align` exceeds the page size, in which case the reservation base itself may not be aligned to `align`.
        let address = base_addr.checked_add(current).ok_or(AllocErr)?;
        let misalignment = address & (align - 1);
        let padding = if misalignment == 0 {
            0
        } else {
            align - misalignment
        };
        let start = current.checked_add(padding).ok_or(AllocErr)?;
        let end = start.checked_add(size).ok_or(AllocErr)?;
        if end > self.reserve_size {
            return Err(AllocErr);
        }

        let commit_end = round_up_size(end, self.page_size).ok_or(AllocErr)?;
        let committed = self.committed.get();
        if commit_end > committed {
            let len = commit_end - committed;
            // SAFETY: committed and len are page-aligned and within the reserved range, which is owned exclusively by this arena.
            unsafe { sys::commit(self.base.add(committed), len) }.map_err(|_| AllocErr)?;
            self.committed.set(commit_end);
        }

        self.offset.set(end);
        if end > self.peak.get() {
            self.peak.set(end);
        }
        // SAFETY: base is non-null, end <= reserve_size and the pages covering [start, end) were just committed.
        Ok(unsafe { NonNull::new_unchecked(self.base.add(start)) })
    }

    /// Allocates memory described by `layout` and zero-fills it.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_zeroed_layout(&self, layout: Layout) -> NonNull<u8> {
        match self.try_alloc_zeroed_layout(layout) {
            Ok(ptr) => ptr,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Attempts to allocate zero-filled memory described by `layout`.
    pub fn try_alloc_zeroed_layout(&self, layout: Layout) -> Result<NonNull<u8>, AllocErr> {
        let ptr = self.try_alloc_layout(layout)?;
        if layout.size() != 0 {
            // SAFETY: try_alloc_layout returned `size` writable bytes.
            unsafe { ptr::write_bytes(ptr.as_ptr(), 0, layout.size()) };
        }
        Ok(ptr)
    }

    /// Moves `value` into the arena and returns a mutable reference to it.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc<'a, T>(&'a self, value: T) -> &'a mut T {
        match self.try_alloc(value) {
            Ok(value) => value,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Moves `value` into the arena, returning an error if the allocation cannot be satisfied. On failure, `value` is dropped normally.
    pub fn try_alloc<'a, T>(&'a self, value: T) -> Result<&'a mut T, AllocErr> {
        let layout = Layout::new::<T>();
        // If this returns Err, `value` is dropped normally on return.
        let ptr = self.try_alloc_layout(layout)?;
        // SAFETY: ptr is aligned for T and has room for T.
        let ptr = ptr.cast::<T>().as_ptr();
        unsafe {
            ptr::write(ptr, value);
            Ok(&mut *ptr)
        }
    }

    /// Allocates a `T` by evaluating `f`, returning a mutable reference.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_with<'a, T, F>(&'a self, f: F) -> &'a mut T
    where
        F: FnOnce() -> T,
    {
        match self.try_alloc_with(f) {
            Ok(value) => value,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_with`].
    pub fn try_alloc_with<'a, T, F>(&'a self, f: F) -> Result<&'a mut T, AllocErr>
    where
        F: FnOnce() -> T,
    {
        let layout = Layout::new::<T>();
        let ptr = self.try_alloc_layout(layout)?;
        let ptr = ptr.cast::<T>().as_ptr();
        // Evaluate `f` only after allocation succeeds, so no value is created to leak or drop on allocation failure. SAFETY: ptr is aligned for T and has room for T.
        unsafe {
            ptr::write(ptr, f());
            Ok(&mut *ptr)
        }
    }

    /// Pre-allocates space for a `T`, then initializes it with a fallible closure.
    /// If the closure returns `Err(e)`, the bump pointer is rewound to where it was before this call and `e` is returned. If the arena cannot reserve the space, the closure is not run and this panics.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_try_with<'a, F, T, E>(&'a self, f: F) -> Result<&'a mut T, E>
    where
        F: FnOnce() -> Result<T, E>,
    {
        let layout = Layout::new::<T>();
        let saved = self.offset.get();
        let ptr = self.alloc_layout(layout);
        let expected_end = self.offset.get();
        match f() {
            Ok(value) => {
                let ptr = ptr.cast::<T>().as_ptr();
                // SAFETY: ptr is aligned for T and has room for T.
                unsafe {
                    ptr::write(ptr, value);
                    Ok(&mut *ptr)
                }
            }
            Err(err) => {
                self.rewind_if_untouched(saved, expected_end);
                Err(err)
            }
        }
    }

    /// Fallible version of [`Arena::alloc_try_with`].
    pub fn try_alloc_try_with<'a, F, T, E>(&'a self, f: F) -> Result<&'a mut T, AllocOrInitError<E>>
    where
        F: FnOnce() -> Result<T, E>,
    {
        let layout = Layout::new::<T>();
        let saved = self.offset.get();
        let ptr = self
            .try_alloc_layout(layout)
            .map_err(AllocOrInitError::Alloc)?;
        let expected_end = self.offset.get();
        match f() {
            Ok(value) => {
                let ptr = ptr.cast::<T>().as_ptr();
                // SAFETY: ptr is aligned for T and has room for T.
                unsafe {
                    ptr::write(ptr, value);
                    Ok(&mut *ptr)
                }
            }
            Err(err) => {
                self.rewind_if_untouched(saved, expected_end);
                Err(AllocOrInitError::Init(err))
            }
        }
    }

    /// Copies `src` into the arena and returns a mutable slice over the copy.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_copy<'a, T: Copy>(&'a self, src: &[T]) -> &'a mut [T] {
        match self.try_alloc_slice_copy(src) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_copy`].
    pub fn try_alloc_slice_copy<'a, T: Copy>(&'a self, src: &[T]) -> Result<&'a mut [T], AllocErr> {
        let layout = Layout::array::<T>(src.len()).map_err(|_| AllocErr)?;
        let ptr = self.try_alloc_layout(layout)?.cast::<T>().as_ptr();
        // SAFETY: layout has room for src.len() Ts and src does not overlap the arena's freshly allocated range.
        unsafe {
            ptr::copy_nonoverlapping(src.as_ptr(), ptr, src.len());
            Ok(slice::from_raw_parts_mut(ptr, src.len()))
        }
    }

    /// Clones `src` into the arena and returns a mutable slice over the copy.
    /// If cloning an element panics, the elements already cloned are dropped.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_clone<'a, T: Clone>(&'a self, src: &[T]) -> &'a mut [T] {
        match self.try_alloc_slice_clone(src) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_clone`].
    pub fn try_alloc_slice_clone<'a, T: Clone>(
        &'a self,
        src: &[T],
    ) -> Result<&'a mut [T], AllocErr> {
        let layout = Layout::array::<T>(src.len()).map_err(|_| AllocErr)?;
        let ptr = self.try_alloc_layout(layout)?.cast::<T>().as_ptr();
        let mut guard = InitGuard { ptr, len: 0 };
        for (i, item) in src.iter().enumerate() {
            let cloned = item.clone();
            // SAFETY: ptr has room for src.len() Ts and element i has not been initialized yet.
            unsafe { ptr.add(i).write(cloned) };
            guard.len = i + 1;
        }
        mem::forget(guard);
        // SAFETY: all elements were initialized and the memory is valid for the borrow of the arena.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, src.len()) })
    }

    /// Allocates a slice of `len` clones of `value`.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill<'a, T: Clone>(&'a self, len: usize, value: T) -> &'a mut [T] {
        match self.try_alloc_slice_fill(len, value) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_fill`].
    pub fn try_alloc_slice_fill<'a, T: Clone>(
        &'a self,
        len: usize,
        value: T,
    ) -> Result<&'a mut [T], AllocErr> {
        self.try_alloc_slice_fill_with(len, |_| value.clone())
    }

    /// Allocates a slice of `len` copies of `value`; alias matching `Copy` call sites.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill_copy<'a, T: Copy>(&'a self, len: usize, value: T) -> &'a mut [T] {
        self.alloc_slice_fill(len, value)
    }

    /// Fallible version of [`Arena::alloc_slice_fill_copy`].
    pub fn try_alloc_slice_fill_copy<'a, T: Copy>(
        &'a self,
        len: usize,
        value: T,
    ) -> Result<&'a mut [T], AllocErr> {
        self.try_alloc_slice_fill(len, value)
    }

    /// Allocates a slice of `len` clones of `value`.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill_clone<'a, T: Clone>(&'a self, len: usize, value: &T) -> &'a mut [T] {
        self.alloc_slice_fill(len, value.clone())
    }

    /// Fallible version of [`Arena::alloc_slice_fill_clone`].
    pub fn try_alloc_slice_fill_clone<'a, T: Clone>(
        &'a self,
        len: usize,
        value: &T,
    ) -> Result<&'a mut [T], AllocErr> {
        self.try_alloc_slice_fill(len, value.clone())
    }

    /// Allocates a slice of `len` values produced by repeatedly calling `f`.
    /// The closure receives the element index. If `f` panics, elements already initialized are dropped.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill_with<'a, T, F>(&'a self, len: usize, f: F) -> &'a mut [T]
    where
        F: FnMut(usize) -> T,
    {
        match self.try_alloc_slice_fill_with(len, f) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_fill_with`].
    pub fn try_alloc_slice_fill_with<'a, T, F>(
        &'a self,
        len: usize,
        mut f: F,
    ) -> Result<&'a mut [T], AllocErr>
    where
        F: FnMut(usize) -> T,
    {
        let layout = Layout::array::<T>(len).map_err(|_| AllocErr)?;
        let ptr = self.try_alloc_layout(layout)?.cast::<T>().as_ptr();
        let mut guard = InitGuard { ptr, len: 0 };
        for i in 0..len {
            let value = f(i);
            // SAFETY: ptr has room for len Ts and element i is uninitialized.
            unsafe { ptr.add(i).write(value) };
            guard.len = i + 1;
        }
        mem::forget(guard);
        // SAFETY: all elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Allocates a slice of `len` values produced by a fallible closure.
    /// If the closure returns `Err(e)`, elements already initialized are dropped, the bump pointer is rewound, and `e` is returned.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_try_fill_with<'a, T, F, E>(
        &'a self,
        len: usize,
        mut f: F,
    ) -> Result<&'a mut [T], E>
    where
        F: FnMut(usize) -> Result<T, E>,
    {
        let layout = Layout::array::<T>(len)
            .unwrap_or_else(|_| panic!("arena allocation failed: {AllocErr}"));
        let saved = self.offset.get();
        let ptr = self.alloc_layout(layout).cast::<T>().as_ptr();
        let expected_end = self.offset.get();
        let mut guard = InitGuard { ptr, len: 0 };
        for i in 0..len {
            match f(i) {
                Ok(value) => {
                    // SAFETY: ptr has room for len Ts and i is uninitialized.
                    unsafe { ptr.add(i).write(value) };
                    guard.len = i + 1;
                }
                Err(err) => {
                    let drop_len = guard.len;
                    guard.len = 0;
                    // Drop initialized prefix before rewinding the bump.
                    if drop_len != 0 {
                        // SAFETY: first drop_len elements were initialized.
                        unsafe {
                            ptr::drop_in_place(slice::from_raw_parts_mut(ptr, drop_len));
                        }
                    }
                    self.rewind_if_untouched(saved, expected_end);
                    return Err(err);
                }
            }
        }
        mem::forget(guard);
        // SAFETY: all elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Fallible version of [`Arena::alloc_slice_try_fill_with`].
    pub fn try_alloc_slice_try_fill_with<'a, T, F, E>(
        &'a self,
        len: usize,
        mut f: F,
    ) -> Result<&'a mut [T], AllocOrInitError<E>>
    where
        F: FnMut(usize) -> Result<T, E>,
    {
        let layout = Layout::array::<T>(len).map_err(|_| AllocOrInitError::Alloc(AllocErr))?;
        let saved = self.offset.get();
        let ptr = self
            .try_alloc_layout(layout)
            .map_err(AllocOrInitError::Alloc)?
            .cast::<T>()
            .as_ptr();
        let expected_end = self.offset.get();
        let mut guard = InitGuard { ptr, len: 0 };
        for i in 0..len {
            match f(i) {
                Ok(value) => {
                    // SAFETY: ptr has room for len Ts and i is uninitialized.
                    unsafe { ptr.add(i).write(value) };
                    guard.len = i + 1;
                }
                Err(err) => {
                    let drop_len = guard.len;
                    guard.len = 0;
                    if drop_len != 0 {
                        // SAFETY: first drop_len elements were initialized.
                        unsafe {
                            ptr::drop_in_place(slice::from_raw_parts_mut(ptr, drop_len));
                        }
                    }
                    self.rewind_if_untouched(saved, expected_end);
                    return Err(AllocOrInitError::Init(err));
                }
            }
        }
        mem::forget(guard);
        // SAFETY: all elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Allocates a slice of `len` `Default` values.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill_default<'a, T: Default>(&'a self, len: usize) -> &'a mut [T] {
        match self.try_alloc_slice_fill_default(len) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_fill_default`].
    pub fn try_alloc_slice_fill_default<'a, T: Default>(
        &'a self,
        len: usize,
    ) -> Result<&'a mut [T], AllocErr> {
        self.try_alloc_slice_fill_with(len, |_| T::default())
    }

    /// Allocates a slice by consuming an iterator with a known exact length.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_slice_fill_iter<'a, T, I>(&'a self, iter: I) -> &'a mut [T]
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: ExactSizeIterator,
    {
        match self.try_alloc_slice_fill_iter(iter) {
            Ok(slice) => slice,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_slice_fill_iter`].
    pub fn try_alloc_slice_fill_iter<'a, T, I>(&'a self, iter: I) -> Result<&'a mut [T], AllocErr>
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: ExactSizeIterator,
    {
        let iter = iter.into_iter();
        let len = iter.len();
        let layout = Layout::array::<T>(len).map_err(|_| AllocErr)?;
        let ptr = self.try_alloc_layout(layout)?.cast::<T>().as_ptr();
        let mut guard = InitGuard { ptr, len: 0 };
        let mut actual = 0usize;
        for item in iter {
            if actual == len {
                // The iterator lied about its length; do not write out of bounds. Dropping the guard drops the prefix we initialized.
                drop(item);
                drop(guard);
                return Err(AllocErr);
            }
            // SAFETY: ptr has room for len Ts and element actual is uninit.
            unsafe { ptr.add(actual).write(item) };
            actual += 1;
            guard.len = actual;
        }
        if actual != len {
            drop(guard);
            return Err(AllocErr);
        }
        mem::forget(guard);
        // SAFETY: all `len` elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Allocates a slice from an iterator of `Result`s.
    /// If any item is `Err(e)`, elements already initialized are dropped, the bump pointer is rewound, and `e` is returned. The iterator must yield exactly the number of elements promised by `ExactSizeIterator::len`.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation or the iterator's length changes.
    pub fn alloc_slice_try_fill_iter<'a, T, I, E>(&'a self, iter: I) -> Result<&'a mut [T], E>
    where
        I: IntoIterator<Item = Result<T, E>>,
        I::IntoIter: ExactSizeIterator,
    {
        let iter = iter.into_iter();
        let len = iter.len();
        let layout = Layout::array::<T>(len)
            .map_err(|_| AllocErr)
            .unwrap_or_else(|_| panic!("arena allocation failed: {AllocErr}"));
        let saved = self.offset.get();
        let ptr = self.alloc_layout(layout).cast::<T>().as_ptr();
        let expected_end = self.offset.get();
        let mut guard = InitGuard { ptr, len: 0 };
        let mut actual = 0usize;
        for item in iter {
            assert!(actual < len, "iterator yielded more items than promised");
            match item {
                Ok(value) => {
                    // SAFETY: ptr has room for len Ts and actual is uninit.
                    unsafe { ptr.add(actual).write(value) };
                    actual += 1;
                    guard.len = actual;
                }
                Err(err) => {
                    let drop_len = guard.len;
                    guard.len = 0;
                    if drop_len != 0 {
                        // SAFETY: first drop_len elements were initialized.
                        unsafe {
                            ptr::drop_in_place(slice::from_raw_parts_mut(ptr, drop_len));
                        }
                    }
                    self.rewind_if_untouched(saved, expected_end);
                    return Err(err);
                }
            }
        }
        assert_eq!(actual, len, "iterator returned fewer items than promised");
        mem::forget(guard);
        // SAFETY: all elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Fallible version of [`Arena::alloc_slice_try_fill_iter`].
    pub fn try_alloc_slice_try_fill_iter<'a, T, I, E>(
        &'a self,
        iter: I,
    ) -> Result<&'a mut [T], AllocOrInitError<E>>
    where
        I: IntoIterator<Item = Result<T, E>>,
        I::IntoIter: ExactSizeIterator,
    {
        let iter = iter.into_iter();
        let len = iter.len();
        let layout = Layout::array::<T>(len).map_err(|_| AllocOrInitError::Alloc(AllocErr))?;
        let saved = self.offset.get();
        let ptr = self
            .try_alloc_layout(layout)
            .map_err(AllocOrInitError::Alloc)?
            .cast::<T>()
            .as_ptr();
        let expected_end = self.offset.get();
        let mut guard = InitGuard { ptr, len: 0 };
        let mut actual = 0usize;
        for item in iter {
            assert!(actual < len, "iterator yielded more items than promised");
            match item {
                Ok(value) => {
                    // SAFETY: ptr has room for len Ts and actual is uninit.
                    unsafe { ptr.add(actual).write(value) };
                    actual += 1;
                    guard.len = actual;
                }
                Err(err) => {
                    let drop_len = guard.len;
                    guard.len = 0;
                    if drop_len != 0 {
                        // SAFETY: first drop_len elements were initialized.
                        unsafe {
                            ptr::drop_in_place(slice::from_raw_parts_mut(ptr, drop_len));
                        }
                    }
                    self.rewind_if_untouched(saved, expected_end);
                    return Err(AllocOrInitError::Init(err));
                }
            }
        }
        assert_eq!(actual, len, "iterator returned fewer items than promised");
        mem::forget(guard);
        // SAFETY: all elements were initialized.
        Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
    }

    /// Copies a string into the arena and returns a mutable string slice.
    /// # Panics
    /// Panics if the arena cannot satisfy the allocation.
    pub fn alloc_str<'a>(&'a self, src: &str) -> &'a mut str {
        match self.try_alloc_str(src) {
            Ok(s) => s,
            Err(err) => panic!("arena allocation failed: {err}"),
        }
    }

    /// Fallible version of [`Arena::alloc_str`].
    pub fn try_alloc_str<'a>(&'a self, src: &str) -> Result<&'a mut str, AllocErr> {
        let bytes = self.try_alloc_slice_copy(src.as_bytes())?;
        // SAFETY: the bytes were copied from a valid UTF-8 str.
        Ok(unsafe { str::from_utf8_unchecked_mut(bytes) })
    }

    /// Rewinds the bump pointer after a failed initialization only when the initialization did not allocate anything else from this arena. If the closure/iterator/destructor did allocate, those allocations must stay valid and we merely leak the aborted slot instead of invalidating them.
    fn rewind_if_untouched(&self, saved: usize, expected_end: usize) {
        if self.offset.get() == expected_end {
            self.offset.set(saved);
        }
    }

    /// Rewinds the bump pointer to the start and releases all committed physical pages back to the operating system.
    /// No destructors are run for values allocated in the arena. The arena's virtual reservation is kept, so subsequent allocations reuse the same address range. The peak allocation statistics persist across the reset.
    /// If the platform refuses to decommit a range, the arena falls back to simply rewinding the bump pointer while keeping those pages committed.
    pub fn reset(&mut self) {
        self.reset_release();
        return;
    }

    /// Releases committed physical pages and rewinds the bump pointer, matching [`Arena::reset`].
    /// No destructors are run. The virtual reservation and peak statistics are kept, so subsequent allocations reuse the same address range but must commit pages again.
    pub fn reset_release(&mut self) {
        let committed = self.committed.get();
        if committed != 0 && !self.base.is_null() {
            // SAFETY: base..base+committed is the committed part of our reservation and no references into it can exist because we hold &mut self.
            let decommitted = unsafe { sys::decommit(self.base, committed) }.is_ok();
            if decommitted {
                self.committed.set(0);
            }
        }
        self.offset.set(0);
        return;
    }

    /// Rewinds the bump pointer without releasing committed physical pages, matching [`Arena::rewind`].
    /// This is the cheap reuse path: the same virtual pages stay committed and a subsequent allocation in the same range avoids recommitment. No destructors are run. The peak allocation statistics persist across the reset.
    pub fn reset_reuse(&mut self) {
        self.rewind();
        return;
    }

    /// Rewinds the bump pointer without decommitting pages.
    /// This is cheaper than [`Arena::reset`] when the same pages will be reused immediately, but it keeps the committed physical memory around. No destructors are run. The peak allocation statistics persist across the rewind.
    pub fn rewind(&mut self) {
        self.offset.set(0);
        return;
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        if !self.base.is_null() && self.reserve_size != 0 {
            // SAFETY: base was returned by sys::reserve with this size and is exclusively owned by this arena.
            unsafe { sys::release(self.base, self.reserve_size) };
        }
    }
}

impl fmt::Debug for Arena {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arena")
            .field("base", &self.base)
            .field("reserve_size", &self.reserve_size)
            .field("page_size", &self.page_size)
            .field("allocated_bytes", &self.offset.get())
            .field("peak_allocated_bytes", &self.peak.get())
            .field("committed_bytes", &self.committed.get())
            .finish()
    }
}

/// Drops an initialized prefix of a slice if construction panics or aborts.
struct InitGuard<T> {
    ptr: *mut T,
    len: usize,
}

impl<T> Drop for InitGuard<T> {
    fn drop(&mut self) {
        if self.len != 0 {
            // SAFETY: the first `len` elements were initialized.
            unsafe { ptr::drop_in_place(slice::from_raw_parts_mut(self.ptr, self.len)) };
        }
    }
}

/// Rounds `size` up to a multiple of `align` (a power of two), returning `None` on overflow.
fn round_up_size(size: usize, align: usize) -> Option<usize> {
    debug_assert!(align.is_power_of_two());
    let mask = align - 1;
    let rounded = size.checked_add(mask)? & !mask;
    Some(rounded)
}
