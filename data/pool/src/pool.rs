//! Thread-safe object pool backed by a lazy virtual-memory arena.
//! Rust has no runtime struct reflection, so the link offset is supplied through the [`Pool_Element`] marker trait (`offset_of!` in its implementation).

use std::marker::PhantomData;
use std::mem;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::arena::Pool_Arena;

/// Default minimum virtual block size for the pool's backing arena.
/// Address space is reserved lazily; physical pages are only committed as elements are allocated.
#[cfg(target_pointer_width = "64")]
pub const DEFAULT_BLOCK_SIZE: usize = 1024 * 1024 * 1024;

/// Default minimum virtual block size for the pool's backing arena.
/// Address space is reserved lazily; physical pages are only committed as elements are allocated.
#[cfg(not(target_pointer_width = "64"))]
pub const DEFAULT_BLOCK_SIZE: usize = 16 * 1024 * 1024;

/// Errors returned by pool initialization and element acquisition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pool_Error {
    /// [`init`] was called on a pool that is already initialized.
    Already_Initialized,
    /// The element's link offset is out of bounds or not pointer-aligned.
    Invalid_Link_Offset,
    /// The operation requires an initialized pool.
    Not_Initialized,
    /// The backing arena could not reserve or commit virtual memory.
    Out_Of_Memory,
}

impl std::fmt::Display for Pool_Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Pool_Error::Already_Initialized => return f.write_str("pool is already initialized"),
            Pool_Error::Invalid_Link_Offset => return f.write_str("invalid pool link offset"),
            Pool_Error::Not_Initialized => return f.write_str("pool is not initialized"),
            Pool_Error::Out_Of_Memory => return f.write_str("pool arena is out of memory"),
        }
    }
}

impl std::error::Error for Pool_Error {}

/// Element type that can be stored in a [`Pool`].
/// # Safety
/// Implementations must guarantee that an all-zero byte pattern is a valid value of `Self`. The pool overwrites the `*mut Self`-sized bytes at [`Pool_Element::LINK_OFFSET`] while an element sits on the free list and zeroes them again before returning it; `init` validates that the offset is pointer-aligned and within `size_of::<Self>()` and that `Self` has pointer alignment before the pool ever writes the link.
pub unsafe trait Pool_Element: Sized {
    /// Byte offset of the intrusive free-list link field, normally `std::mem::offset_of!(Self, link)`.
    const LINK_OFFSET: usize;
}

/// Thread-safe object pool opening on a lazily committed virtual arena.
/// `Pool` is a generic data structure; its elements are plain old data with an intrusive link field at [`Pool_Element::LINK_OFFSET`]. A pool is safe to share between threads between [`init`] and [`destroy`] when `T: Send`: acquisition and release synchronize through internal locks and atomics.
/// `Pool` is zero-initialized with `Pool::default()` and becomes usable after [`init`].
pub struct Pool<T> {
    arena: Mutex<Pool_Arena>,
    num_outstanding: AtomicI64,
    num_ready: AtomicI64,
    link_off: usize,
    // Guards the intrusive free list.
    free_list: Mutex<*mut T>,
    initialized: bool,
    _marker: PhantomData<T>,
}

// SAFETY: Pool owns all elements stored in its arena and transfers exclusive access to elements only through affine Pooled handles. Sharing a Pool across threads is safe when T itself can be sent between threads.
unsafe impl<T: Send> Send for Pool<T> {}
// SAFETY: See the Send impl; both internal locks serialize free-list and arena mutation, while the counters are atomics.
unsafe impl<T: Send> Sync for Pool<T> {}

/// Affine handle to an element checked out from a [`Pool`].
/// The handle dereferences to the pooled `T` and borrows the pool, preventing [`init`] or [`destroy`] from invalidating the element while it is held.
pub struct Pooled<'a, T> {
    ptr: NonNull<T>,
    pool: &'a Pool<T>,
}

// SAFETY: Moving the exclusive handle to another thread moves exclusive access to the element, which is valid when T: Send. The handle stays tied to the pool borrow and is not cloneable.
unsafe impl<T: Send> Send for Pooled<'_, T> {}

impl<T> Default for Pool<T> {
    fn default() -> Self {
        return Pool {
            arena: Mutex::new(Pool_Arena::empty()),
            num_outstanding: AtomicI64::new(0),
            num_ready: AtomicI64::new(0),
            link_off: 0,
            free_list: Mutex::new(std::ptr::null_mut()),
            initialized: false,
            _marker: PhantomData,
        };
    }
}

impl<T> Drop for Pool<T> {
    fn drop(&mut self) {
        self.destroy_internal();
        return;
    }
}

impl<T> Pool<T> {
    fn destroy_internal(&mut self) {
        if !self.initialized {
            return;
        }
        let mut head_guard = match self.free_list.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *head_guard = std::ptr::null_mut();
        drop(head_guard);
        self.num_ready.store(0, Ordering::Relaxed);
        let mut arena_guard = match self.arena.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        arena_guard.destroy();
        drop(arena_guard);
        self.initialized = false;
        return;
    }
}

impl<'a, T> Pooled<'a, T> {
    fn into_ptr(self) -> NonNull<T> {
        return self.ptr;
    }

    fn pool_ref(&self) -> &'a Pool<T> {
        return self.pool;
    }
}

impl<T> std::convert::AsRef<T> for Pooled<'_, T> {
    fn as_ref(&self) -> &T {
        // SAFETY: the element was returned by get from an allocated slot and the borrow of the pool keeps that slot alive.
        return unsafe { self.ptr.as_ref() };
    }
}

impl<T> std::convert::AsMut<T> for Pooled<'_, T> {
    fn as_mut(&mut self) -> &mut T {
        // SAFETY: the handle is affine and its &mut borrow guarantees unique access to the element.
        return unsafe { self.ptr.as_mut() };
    }
}

impl<T> std::ops::Deref for Pooled<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        return std::convert::AsRef::as_ref(self);
    }
}

impl<T> std::ops::DerefMut for Pooled<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        return std::convert::AsMut::as_mut(self);
    }
}

fn lock_free_list<T>(p: &Pool<T>) -> MutexGuard<'_, *mut T> {
    match p.free_list.lock() {
        Ok(guard) => return guard,
        Err(poisoned) => return poisoned.into_inner(),
    }
}

fn lock_arena<T>(p: &Pool<T>) -> MutexGuard<'_, Pool_Arena> {
    match p.arena.lock() {
        Ok(guard) => return guard,
        Err(poisoned) => return poisoned.into_inner(),
    }
}

// Reads the intrusive next pointer from an element's link field.
unsafe fn get_next<T>(p: &Pool<T>, elem: *mut T) -> *mut T {
    let slot = (elem as *mut u8).add(p.link_off).cast::<*mut T>();
    return unsafe { std::ptr::read(slot) };
}

// Writes the intrusive next pointer into an element's link field.
unsafe fn set_next<T>(p: &Pool<T>, elem: *mut T, next: *mut T) {
    let slot = (elem as *mut u8).add(p.link_off).cast::<*mut T>();
    unsafe { std::ptr::write(slot, next) };
    return;
}

// Rust has no equivalent of base:sanitizer's address_poison_rawptr here, so those hooks are omitted; the zeroing on put and link clearing on get are kept.

fn alloc_new<T: Pool_Element>(p: &Pool<T>) -> Result<NonNull<T>, Pool_Error> {
    let size = mem::size_of::<T>();
    let align = mem::align_of::<T>();
    let mut arena_guard = lock_arena(p);
    let raw = match arena_guard.alloc(size, align) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    drop(arena_guard);
    match NonNull::new(raw.cast::<T>()) {
        Some(ptr) => return Ok(ptr),
        None => return Err(Pool_Error::Out_Of_Memory),
    }
}

/// Initializes `p` with the default block size and `T`'s link offset.
/// The pool must not already be initialized. After a successful call the pool owns its arena until [`destroy`] or drop.
pub fn init<T: Pool_Element>(p: &mut Pool<T>) -> Result<(), Pool_Error> {
    return init_with_block_size(p, DEFAULT_BLOCK_SIZE);
}

/// Initializes `p` with an explicit minimum block size.
/// `block_size` is rounded up to the operating system page size; additional blocks of at least this size are reserved when the arena grows. The pool must not already be initialized.
pub fn init_with_block_size<T: Pool_Element>(
    p: &mut Pool<T>,
    block_size: usize,
) -> Result<(), Pool_Error> {
    if p.initialized {
        return Err(Pool_Error::Already_Initialized);
    }
    let link_off = T::LINK_OFFSET;
    let pointer_align = mem::align_of::<*mut T>();
    if mem::align_of::<T>() < pointer_align || link_off % pointer_align != 0 {
        return Err(Pool_Error::Invalid_Link_Offset);
    }
    let link_end = match link_off.checked_add(mem::size_of::<*mut T>()) {
        Some(value) => value,
        None => return Err(Pool_Error::Invalid_Link_Offset),
    };
    if link_end > mem::size_of::<T>() {
        return Err(Pool_Error::Invalid_Link_Offset);
    }
    let arena = match Pool_Arena::init(block_size) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    p.arena = Mutex::new(arena);
    p.free_list = Mutex::new(std::ptr::null_mut());
    p.link_off = link_off;
    p.num_outstanding.store(0, Ordering::Relaxed);
    p.num_ready.store(0, Ordering::Relaxed);
    p.initialized = true;
    return Ok(());
}

/// Releases the pool's free list and backing virtual arena.
/// Calling `destroy` on an uninitialized or already destroyed pool is a no-op.
pub fn destroy<T>(p: &mut Pool<T>) {
    p.destroy_internal();
    return;
}

/// Checks out an element, allocating a zeroed slot if the free list is empty.
/// A recycled element has been zeroed when it was returned with [`put`], so both fresh and reused elements start with zero bytes (including a null link field). The returned handle keeps the pool borrowed until it is passed back to [`put`].
pub fn get<T: Pool_Element>(p: &Pool<T>) -> Result<Pooled<'_, T>, Pool_Error> {
    if !p.initialized {
        return Err(Pool_Error::Not_Initialized);
    }
    let mut head_guard = lock_free_list(p);
    let head = *head_guard;
    if !head.is_null() {
        let next = unsafe { get_next(p, head) };
        *head_guard = next;
        drop(head_guard);
        // Clear the recycled element's link field before exposing it.
        unsafe { set_next(p, head, std::ptr::null_mut()) };
        p.num_ready.fetch_sub(1, Ordering::Relaxed);
        p.num_outstanding.fetch_add(1, Ordering::Relaxed);
        // SAFETY: head came from the free list and was checked non-null.
        let ptr = unsafe { NonNull::new_unchecked(head) };
        return Ok(Pooled { ptr, pool: p });
    }
    drop(head_guard);
    let ptr = match alloc_new(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    // SAFETY: the arena returned room for one T, aligned and writable. New virtual pages are zero, and explicit zeroing keeps this deterministic.
    unsafe { std::ptr::write_bytes(ptr.as_ptr(), 0, 1) };
    p.num_outstanding.fetch_add(1, Ordering::Relaxed);
    return Ok(Pooled { ptr, pool: p });
}

/// Returns an element to the pool for reuse.
/// The element's bytes are zeroed, then the free-list link is stored in its link field. The pool must be the same pool that produced `elem`; a mismatch panics rather than corrupting another pool.
pub fn put<T: Pool_Element>(p: &Pool<T>, elem: Pooled<'_, T>) {
    if !p.initialized {
        panic!("pool is not initialized");
    }
    if !std::ptr::eq(p, elem.pool_ref()) {
        panic!("pooled element belongs to a different pool");
    }
    let ptr = elem.into_ptr();
    let elem_raw = ptr.as_ptr();
    // SAFETY: elem_raw points to a live slot owned by this pool; the handle has been consumed so no reference aliases it.
    unsafe { std::ptr::write_bytes(elem_raw, 0, 1) };
    let mut head_guard = lock_free_list(p);
    let old_head = *head_guard;
    unsafe { set_next(p, elem_raw, old_head) };
    *head_guard = elem_raw;
    drop(head_guard);
    p.num_ready.fetch_add(1, Ordering::Relaxed);
    p.num_outstanding.fetch_sub(1, Ordering::Relaxed);
    return;
}

/// Returns the number of elements currently checked out of the pool.
pub fn num_outstanding<T>(p: &Pool<T>) -> i64 {
    return p.num_outstanding.load(Ordering::Relaxed);
}

/// Returns the number of elements currently sitting on the free list.
pub fn num_ready<T>(p: &Pool<T>) -> i64 {
    return p.num_ready.load(Ordering::Relaxed);
}

/// Returns the total number of elements currently owned by the pool.
pub fn cap<T>(p: &Pool<T>) -> i64 {
    let ready = p.num_ready.load(Ordering::Relaxed);
    let outstanding = p.num_outstanding.load(Ordering::Relaxed);
    return ready + outstanding;
}
