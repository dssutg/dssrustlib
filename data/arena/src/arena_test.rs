use super::*;
use std::alloc::Layout;
use std::cell::Cell;
use std::mem;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

fn page_size() -> usize {
    Arena::new().page_size()
}

#[test]
fn test_basic_alloc_and_stats() {
    let arena = Arena::new();
    assert!(arena.page_size() > 0);
    assert_eq!(
        arena.page_size() & (arena.page_size() - 1),
        0,
        "page size power of two"
    );
    assert_eq!(arena.capacity(), arena.reserve_size());
    assert!(arena.capacity() >= Arena::DEFAULT_RESERVE_SIZE);
    assert_eq!(
        arena.capacity() % arena.page_size(),
        0,
        "capacity page aligned"
    );
    assert!(arena.is_empty());
    assert_eq!(arena.allocated_bytes(), 0);
    assert_eq!(arena.committed_bytes(), 0);

    let a = arena.alloc(42u32);
    assert_eq!(*a, 42);
    *a = 99;
    assert_eq!(*a, 99);

    let b = arena.alloc([1u8, 2, 3]);
    assert_eq!(*b, [1, 2, 3]);
    assert!(!arena.is_empty());
    assert!(arena.allocated_bytes() >= 7);
    assert!(arena.committed_bytes() >= arena.page_size());
    assert_eq!(
        arena.allocated_bytes_including_metadata(),
        arena.allocated_bytes()
    );
    assert_eq!(
        arena.remaining_bytes(),
        arena.capacity() - arena.allocated_bytes()
    );
    assert_eq!(arena.chunk_capacity(), arena.remaining_bytes());
}

#[test]
fn test_alloc_alignment() {
    let arena = Arena::with_reserve(1 << 20);
    let _ = arena.alloc(1u8);
    let _ = arena.alloc(2u16);
    let _ = arena.alloc(3u32);
    let _ = arena.alloc(4u64);
    let _ = arena.alloc(5u128);

    for &align in &[1usize, 2, 4, 8, 16, 32, 64, 256, 4096, 65536] {
        let layout = Layout::from_size_align(17, align).unwrap();
        let p = arena.alloc_layout(layout);
        assert_eq!(
            p.as_ptr() as usize % align,
            0,
            "allocation not aligned to {align}"
        );
        unsafe {
            ptr::write_bytes(p.as_ptr(), 0xA5, layout.size());
            assert_eq!(*p.as_ptr(), 0xA5);
            assert_eq!(*p.as_ptr().add(layout.size() - 1), 0xA5);
        }
    }
}

#[test]
fn test_alignment_larger_than_page() {
    let page = page_size();
    let arena = Arena::with_reserve(page * 512);
    let align = page * 64;
    let layout = Layout::from_size_align(32, align).unwrap();
    let p = arena.try_alloc_layout(layout).unwrap();
    assert_eq!(p.as_ptr() as usize % align, 0, "large alignment honored");
    unsafe {
        ptr::write_bytes(p.as_ptr(), 0x5A, layout.size());
        assert_eq!(*p.as_ptr(), 0x5A);
    }
}

#[test]
fn test_zero_sized_allocations() {
    let arena = Arena::with_reserve(0);
    assert_eq!(arena.capacity(), 0);

    let before = arena.allocated_bytes();
    let layout = Layout::from_size_align(0, 64).unwrap();
    let p = arena.try_alloc_layout(layout).unwrap();
    assert_eq!(p.as_ptr() as usize % 64, 0, "zero-sized pointer aligned");
    assert_eq!(
        arena.allocated_bytes(),
        before,
        "zero-sized allocation consumes nothing"
    );
    assert_eq!(arena.committed_bytes(), 0);

    let unit: &mut () = arena.alloc(());
    *unit = ();
    assert_eq!(arena.try_alloc(123u8).unwrap_err(), AllocErr);

    let empty = arena.alloc_slice_copy::<u32>(&[]);
    assert!(empty.is_empty());

    let empty_fill = arena.alloc_slice_fill_with::<u32, _>(0, |_| panic!("must not run"));
    assert!(empty_fill.is_empty());
}

#[test]
fn test_zero_reserve_rejects_nonzero_alloc() {
    let arena = Arena::with_reserve(0);
    assert_eq!(arena.try_alloc_layout(Layout::new::<u8>()), Err(AllocErr));
    assert_eq!(arena.try_alloc(1u32), Err(AllocErr));
    assert!(arena.try_alloc_str("").is_ok()); // zero-sized string still fits
    assert_eq!(arena.try_alloc_str("x"), Err(AllocErr));
}

#[test]
fn test_lazy_commit_and_page_crossing() {
    let page = page_size();
    let arena = Arena::with_reserve(page * 16);
    assert_eq!(arena.capacity(), page * 16);
    assert_eq!(arena.committed_bytes(), 0, "reservation starts uncommitted");

    let first = arena.alloc(1u8);
    assert_eq!(*first, 1);
    assert_eq!(arena.committed_bytes(), page, "only touched page committed");

    // Cross several pages in one allocation and write every byte.
    let len = page * 5 + 123;
    let bytes = arena.alloc_slice_fill_copy(len, 0u8);
    assert_eq!(bytes.len(), len);
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = (i % 251) as u8;
    }
    for (i, &byte) in bytes.iter().enumerate() {
        assert_eq!(byte, (i % 251) as u8, "byte {i} across pages");
    }
    assert!(arena.committed_bytes() > page * 5);
    assert_eq!(
        arena.committed_bytes() % page,
        0,
        "committed is page aligned"
    );
    assert!(arena.committed_bytes() <= arena.capacity());
}

#[test]
fn test_alloc_zeroed_layout() {
    let mut arena = Arena::with_reserve(1 << 16);
    // Dirty some reused memory first via rewind, then ensure zeroed alloc clears it.
    let dirty = arena.alloc_slice_fill_copy(4096, 0xFFu8);
    assert!(dirty.iter().all(|&b| b == 0xFF));
    arena.rewind();
    let layout = Layout::from_size_align(2048, 32).unwrap();
    let p = arena.alloc_zeroed_layout(layout);
    assert_eq!(p.as_ptr() as usize % 32, 0);
    let slice = unsafe { std::slice::from_raw_parts(p.as_ptr(), layout.size()) };
    assert!(
        slice.iter().all(|&b| b == 0),
        "alloc_zeroed_layout zero-fills"
    );
}

#[test]
fn test_alloc_with() {
    let arena = Arena::with_reserve(page_size());
    let called = Cell::new(0);
    let x = arena.alloc_with(|| {
        called.set(called.get() + 1);
        String::from("built")
    });
    assert_eq!(x.as_str(), "built");
    assert_eq!(called.get(), 1);
    // Explicitly drop the String because the arena does not run destructors.
    unsafe { ptr::drop_in_place(x as *mut String) };

    let tiny = Arena::with_reserve(0);
    let called_tiny = Cell::new(0);
    let result = tiny.try_alloc_with(|| {
        called_tiny.set(called_tiny.get() + 1);
        1u64
    });
    assert_eq!(result, Err(AllocErr));
    assert_eq!(
        called_tiny.get(),
        0,
        "closure not run when allocation fails"
    );
}

#[test]
fn test_slices_and_str() {
    let arena = Arena::with_reserve(1 << 16);

    let copy = arena.alloc_slice_copy(&[1u32, 2, 3]);
    assert_eq!(copy, &[1, 2, 3]);
    copy[1] = 20;
    assert_eq!(copy, &[1, 20, 3]);

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Pair(u32, u32);
    let src = [Pair(1, 2), Pair(3, 4)];
    let cloned = arena.alloc_slice_clone(&src);
    assert_eq!(cloned, &src);
    cloned[0].0 = 9;
    assert_eq!(cloned, &[Pair(9, 2), Pair(3, 4)]);
    assert_eq!(src, [Pair(1, 2), Pair(3, 4)]);

    assert_eq!(arena.alloc_slice_fill(4, 7u8), &[7, 7, 7, 7]);
    assert_eq!(arena.alloc_slice_fill_copy(3, 42u16), &[42, 42, 42]);
    // The cloned Strings live in arena memory; drop them explicitly.
    let template = String::from("y");
    let strings = arena.alloc_slice_fill_clone(3, &template);
    assert_eq!(strings[2], "y");
    for s in strings.iter_mut() {
        unsafe { ptr::drop_in_place(s as *mut String) };
    }
    drop(template);

    assert_eq!(arena.alloc_slice_fill_with(5, |i| i * 3), &[0, 3, 6, 9, 12]);
    assert_eq!(arena.alloc_slice_fill_default::<u32>(5), &[0; 5]);
    assert_eq!(arena.alloc_slice_fill_iter(vec![10, 20, 30]), &[10, 20, 30]);

    let text = arena.alloc_str("hello, arena");
    assert_eq!(text, "hello, arena");
    text.make_ascii_uppercase();
    assert_eq!(text, "HELLO, ARENA");

    assert_eq!(arena.alloc_str(""), "");
}

#[test]
fn test_try_with_rewinds_on_init_error() {
    let arena = Arena::with_reserve(1 << 16);
    let before = arena.allocated_bytes();
    let result: Result<&mut u64, &str> = arena.alloc_try_with(|| Err("nope"));
    assert_eq!(result, Err("nope"));
    assert_eq!(arena.allocated_bytes(), before, "failed init rewinds bump");

    let result: Result<&mut u64, &str> = arena.alloc_try_with(|| Ok(7));
    assert_eq!(result.as_deref(), Ok(&7));
    let allocated = arena.allocated_bytes();
    assert!(allocated > before);

    let count = Cell::new(0);
    let result = arena.alloc_slice_try_fill_with::<u32, _, _>(4, |i| {
        count.set(count.get() + 1);
        if i == 2 {
            Err("stop")
        } else {
            Ok(i as u32)
        }
    });
    assert_eq!(result, Err("stop"));
    assert_eq!(count.get(), 3);
    assert_eq!(
        arena.allocated_bytes(),
        allocated,
        "failed slice init rewinds bump"
    );

    let result = arena.alloc_slice_try_fill_iter(vec![Ok(1u32), Err("e"), Ok(3)]);
    assert_eq!(result, Err("e"));
    assert_eq!(arena.allocated_bytes(), allocated);
}

#[test]
fn test_failed_init_keeps_nested_allocations_valid() {
    use std::cell::RefCell;
    let arena = Arena::with_reserve(1 << 16);
    let nested = RefCell::new(None);
    let result: Result<&mut u64, &str> = arena.alloc_try_with(|| {
        let inner = arena.alloc(123u32);
        *nested.borrow_mut() = Some(inner);
        Err("outer failed")
    });
    assert_eq!(result, Err("outer failed"));
    assert_eq!(
        **nested.borrow().as_ref().unwrap(),
        123,
        "nested allocation stays valid when outer init fails"
    );
}

#[test]
fn test_slice_iter_length_lies() {
    struct Liar {
        left: usize,
    }
    impl Iterator for Liar {
        type Item = u8;
        fn next(&mut self) -> Option<u8> {
            if self.left == 0 {
                None
            } else {
                self.left -= 1;
                Some(1)
            }
        }
    }
    impl ExactSizeIterator for Liar {
        fn len(&self) -> usize {
            self.left + 2
        }
    }

    let arena = Arena::with_reserve(1 << 16);
    let result = arena.try_alloc_slice_fill_iter(Liar { left: 0 });
    assert_eq!(result, Err(AllocErr));
    let result = arena.try_alloc_slice_fill_iter(Liar { left: 5 });
    assert_eq!(result, Err(AllocErr));
}

static CLONE_DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
struct DropOnClone(u32);
impl Clone for DropOnClone {
    fn clone(&self) -> Self {
        if self.0 == 3 {
            panic!("clone panic");
        }
        DropOnClone(self.0)
    }
}
impl Drop for DropOnClone {
    fn drop(&mut self) {
        CLONE_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn test_clone_panic_drops_initialized_prefix() {
    CLONE_DROPS.store(0, Ordering::SeqCst);
    let arena = Arena::with_reserve(1 << 16);
    let src = [
        DropOnClone(1),
        DropOnClone(2),
        DropOnClone(3),
        DropOnClone(4),
    ];
    let result = catch_unwind(AssertUnwindSafe(|| arena.alloc_slice_clone(&src)));
    assert!(result.is_err(), "clone panic propagates");
    assert_eq!(
        CLONE_DROPS.load(Ordering::SeqCst),
        2,
        "already-initialized clones dropped on panic"
    );
    drop(src);
}

#[test]
fn test_fill_with_panic_drops_initialized_prefix() {
    struct D;
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    impl Drop for D {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    DROPS.store(0, Ordering::SeqCst);
    let arena = Arena::with_reserve(1 << 16);
    let result = catch_unwind(AssertUnwindSafe(|| {
        arena.alloc_slice_fill_with(5, |i| {
            if i == 3 {
                panic!("closure panic");
            }
            D
        })
    }));
    assert!(result.is_err());
    assert_eq!(
        DROPS.load(Ordering::SeqCst),
        3,
        "initialized prefix dropped"
    );
}

#[test]
fn test_out_of_memory_and_try_alloc() {
    let page = page_size();
    let arena = Arena::with_reserve(page);
    assert_eq!(arena.capacity(), page);

    let _full = arena
        .try_alloc_layout(Layout::from_size_align(page, 1).unwrap())
        .unwrap();
    assert_eq!(arena.committed_bytes(), page);
    assert_eq!(arena.try_alloc(1u8), Err(AllocErr));
    assert_eq!(
        arena.try_alloc_layout(Layout::from_size_align(page + 1, 1).unwrap()),
        Err(AllocErr)
    );

    let other = Arena::with_reserve(page * 2);
    let too_big = Layout::from_size_align(page * 2 + 1, 1).unwrap();
    assert_eq!(other.try_alloc_layout(too_big), Err(AllocErr));
    // A failed allocation must not consume capacity or commit pages.
    assert_eq!(other.allocated_bytes(), 0);
    assert_eq!(other.committed_bytes(), 0);
}

#[test]
fn test_try_alloc_drops_value_on_failure() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct D(#[allow(dead_code)] u8);
    impl Drop for D {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }
    DROPS.store(0, Ordering::SeqCst);
    let arena = Arena::with_reserve(0);
    let result = arena.try_alloc(D(5));
    assert!(result.is_err());
    assert_eq!(
        DROPS.load(Ordering::SeqCst),
        1,
        "value dropped when allocation fails"
    );
}

#[test]
#[should_panic]
fn test_alloc_panics_on_oom() {
    let arena = Arena::with_reserve(0);
    let _ = arena.alloc(1u8);
}

#[test]
fn test_reset_and_reuse() {
    let page = page_size();
    let arena_outer = Arena::with_reserve(page * 8);
    let addr = arena_outer.alloc(111u32) as *mut u32 as usize;
    assert_eq!(*arena_outer.alloc(222u32), 222);
    assert!(arena_outer.committed_bytes() > 0);

    let mut arena = arena_outer;
    arena.reset();
    assert!(arena.is_empty());
    assert_eq!(arena.allocated_bytes(), 0);
    assert_eq!(arena.committed_bytes(), 0, "reset decommits pages");
    assert_eq!(arena.capacity(), page * 8, "reservation kept across reset");

    let reused = arena.alloc(333u32);
    assert_eq!(*reused, 333);
    assert_eq!(
        reused as *mut u32 as usize, addr,
        "first allocation reuses the reservation base"
    );
    assert_eq!(arena.committed_bytes(), page);

    // Allocate enough to commit several pages again, then reset.
    let big = arena.alloc_slice_fill_copy(page * 3, 9u8);
    assert!(big.iter().all(|&b| b == 9));
    assert!(arena.committed_bytes() >= page * 3);
    arena.reset();
    assert_eq!(arena.committed_bytes(), 0);
    let next = arena.alloc(444u64);
    assert_eq!(*next, 444);
}

#[test]
fn test_rewind_keeps_pages_committed() {
    let page = page_size();
    let mut arena = Arena::with_reserve(page * 4);
    let p = arena.alloc_slice_fill_copy(page, 7u8);
    let addr = p.as_ptr() as usize;
    let committed = arena.committed_bytes();
    assert_eq!(committed, page);

    arena.rewind();
    assert!(arena.is_empty());
    assert_eq!(
        arena.committed_bytes(),
        committed,
        "rewind keeps committed pages"
    );

    let q = arena.alloc_slice_fill_copy(16, 8u8);
    assert_eq!(q.as_ptr() as usize, addr, "rewind reuses same address");
    assert_eq!(arena.committed_bytes(), committed, "no extra commit needed");
}

#[test]
fn test_reset_and_drop_do_not_run_destructors() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct D;
    impl Drop for D {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }
    DROPS.store(0, Ordering::SeqCst);
    {
        let mut arena = Arena::with_reserve(page_size());
        let _d: &mut D = arena.alloc(D);
        arena.reset();
        assert_eq!(DROPS.load(Ordering::SeqCst), 0, "reset runs no destructors");
    }
    assert_eq!(DROPS.load(Ordering::SeqCst), 0, "drop runs no destructors");
}

#[test]
fn test_config_and_constructors() {
    let page = page_size();
    let cfg = ArenaConfig::default();
    assert_eq!(cfg.reserve_size, DEFAULT_RESERVE_SIZE);
    assert_eq!(ArenaConfig::new(), cfg);

    let cfg = ArenaConfig::with_reserve_size(1);
    let arena = cfg.build().unwrap();
    assert_eq!(arena.capacity(), page, "reserve rounded up to page");
    assert_eq!(arena.page_size(), page);
    assert!(arena.try_alloc(1u8).is_ok());

    let arena = Arena::with_config(ArenaConfig::with_reserve_size(page + 1));
    assert_eq!(arena.capacity(), page * 2);

    let arena = Arena::try_with_capacity(page * 2).unwrap();
    assert_eq!(arena.capacity(), page * 2);
    assert_eq!(arena.chunk_capacity(), page * 2);

    let err = Arena::try_with_reserve(usize::MAX).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);

    let arena = Arena::with_reserve(0);
    assert_eq!(arena.reserve_size(), 0);
    assert_eq!(arena.committed_bytes(), 0);
    // Reset and drop on a zero-capacity arena are no-ops.
    let mut arena = arena;
    arena.reset();
    drop(arena);
}

#[test]
fn test_many_allocations_preserve_data_and_alignment() {
    let arena = Arena::with_reserve(1 << 20);
    let mut ranges = Vec::new();
    let mut i = 0usize;
    while arena.remaining_bytes() > 1024 {
        let align = 1usize << (i % 7); // 1..64
        let size = 1 + (i * 13) % 48;
        let layout = Layout::from_size_align(size, align).unwrap();
        let p = arena.try_alloc_layout(layout).unwrap();
        assert_eq!(p.as_ptr() as usize % align, 0, "alloc {i} align {align}");
        let start = p.as_ptr() as usize;
        let end = start + size;
        if let Some(&(prev_start, prev_end)) = ranges.last() {
            assert!(
                start >= prev_end,
                "allocations do not overlap or move backwards"
            );
            let _ = prev_start;
        }
        ranges.push((start, end));
        unsafe {
            for j in 0..size {
                *p.as_ptr().add(j) = i as u8;
            }
        }
        i += 1;
        if i >= 2000 {
            break;
        }
    }
    assert!(i > 100, "made a meaningful number of allocations: {i}");
    for (idx, &(start, end)) in ranges.iter().enumerate() {
        let expected = idx as u8;
        for addr in start..end {
            let got = unsafe { *(addr as *const u8) };
            assert_eq!(got, expected, "data at {addr:#x} preserved");
        }
    }
}

#[test]
fn test_arena_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Arena>();
}

#[test]
fn test_arena_moves_across_thread() {
    let arena = Arena::with_reserve(1 << 16);
    let handle = std::thread::spawn(move || {
        let x = arena.alloc_slice_copy(&[1u32, 2, 3, 4]);
        assert_eq!(x, &[1, 2, 3, 4]);
        arena.capacity()
    });
    let cap = handle.join().unwrap();
    assert!(cap >= 1 << 16);
}

#[test]
fn test_create_and_drop_many_arenas() {
    let page = page_size();
    for i in 0..64 {
        let arena = Arena::with_reserve(page * (i + 1));
        let slice = arena.alloc_slice_fill_copy(128, i as u8);
        assert_eq!(slice[0], i as u8);
        drop(arena);
    }
}

#[test]
fn test_alloc_layout_roundtrip() {
    let arena = Arena::with_reserve(1 << 16);
    let layout =
        Layout::from_size_align(mem::size_of::<u64>() * 3, mem::align_of::<u64>()).unwrap();
    let p = arena.alloc_layout(layout);
    assert_eq!(p.as_ptr() as usize % mem::align_of::<u64>(), 0);
    unsafe {
        let vals = p.as_ptr() as *mut u64;
        vals.add(0).write(10);
        vals.add(1).write(20);
        vals.add(2).write(30);
        assert_eq!(ptr::read(vals.add(2)), 30);
    }
    return;
}

#[test]
fn test_reset_reuse_and_release_split() {
    let page = page_size();
    let mut arena = Arena::with_reserve(page * 4);
    let first = arena.alloc_slice_fill_copy(page, 7u8);
    let addr = first.as_ptr() as usize;
    let committed = arena.committed_bytes();
    assert_eq!(committed, page, "first page committed");

    arena.reset_reuse();
    assert!(arena.is_empty(), "reset_reuse clears bump pointer");
    assert_eq!(
        arena.allocated_bytes(),
        0,
        "reset_reuse clears current bytes"
    );
    assert_eq!(
        arena.committed_bytes(),
        committed,
        "reset_reuse keeps committed pages"
    );
    assert_eq!(arena.capacity(), page * 4, "reservation kept");

    let second = arena.alloc_slice_fill_copy(16, 9u8);
    assert_eq!(second.as_ptr() as usize, addr, "reset_reuse reuses address");
    assert_eq!(
        arena.committed_bytes(),
        committed,
        "reset_reuse needs no recommit"
    );

    let big = arena.alloc_slice_fill_copy(page * 2, 5u8);
    assert_eq!(big[0], 5);
    assert!(arena.committed_bytes() >= page * 2);

    arena.reset_release();
    assert!(arena.is_empty(), "reset_release clears bump pointer");
    assert_eq!(
        arena.allocated_bytes(),
        0,
        "reset_release clears current bytes"
    );
    assert_eq!(arena.committed_bytes(), 0, "reset_release decommits pages");
    assert_eq!(
        arena.capacity(),
        page * 4,
        "reservation kept across release"
    );

    let third = arena.alloc_slice_fill_copy(8, 3u8);
    assert_eq!(
        third.as_ptr() as usize,
        addr,
        "reset_release reuses address"
    );
    assert_eq!(arena.committed_bytes(), page, "pages recommitted on demand");

    arena.rewind();
    assert!(arena.is_empty(), "rewind still clears bump pointer");
    assert_eq!(
        arena.committed_bytes(),
        page,
        "rewind still keeps committed pages"
    );

    arena.reset();
    assert!(arena.is_empty(), "reset still clears bump pointer");
    assert_eq!(arena.committed_bytes(), 0, "reset still decommits pages");
    return;
}

#[test]
fn test_peak_stats_persist_across_resets() {
    let page = page_size();
    let arena = Arena::with_reserve(page * 8);
    let initial = arena.stats();
    assert_eq!(initial.allocated_bytes, 0, "fresh allocated field");
    assert_eq!(initial.current_allocated, 0, "fresh current field");
    assert_eq!(initial.peak_allocated_bytes, 0, "fresh peak field");
    assert_eq!(initial.high_water, 0, "fresh high water field");
    assert_eq!(initial.committed_bytes, 0, "fresh committed field");
    assert_eq!(initial.capacity, page * 8, "fresh capacity field");
    assert_eq!(initial.reserved_capacity, page * 8, "fresh reserved field");
    assert_eq!(initial.remaining_bytes, page * 8, "fresh remaining field");
    assert_eq!(arena.peak_allocated_bytes(), 0, "fresh peak accessor");
    assert_eq!(arena.high_water_bytes(), 0, "fresh high water accessor");

    let a = arena.alloc_slice_fill_copy(100, 1u8);
    assert_eq!(a.len(), 100);
    assert_eq!(arena.allocated_bytes(), 100);
    assert_eq!(arena.peak_allocated_bytes(), 100);
    assert_eq!(arena.high_water_bytes(), 100);

    let b = arena.alloc_slice_fill_copy(200, 2u8);
    assert_eq!(b.len(), 200);
    assert_eq!(arena.allocated_bytes(), 300);
    assert_eq!(arena.peak_allocated_bytes(), 300);
    assert_eq!(arena.high_water_bytes(), 300);
    assert_eq!(arena.total_allocated_bytes(), 300);
    assert_eq!(arena.grows(), 300);

    let mut arena = arena;
    arena.reset_reuse();
    assert_eq!(arena.allocated_bytes(), 0, "reuse resets current bytes");
    assert_eq!(
        arena.peak_allocated_bytes(),
        300,
        "reuse must not clear peak"
    );
    assert_eq!(arena.high_water_bytes(), 300, "high water persists");
    assert_eq!(arena.total_allocated_bytes(), 300, "total alias persists");
    assert!(arena.committed_bytes() >= page);

    let c = arena.alloc_slice_fill_copy(50, 3u8);
    assert_eq!(c.len(), 50);
    assert_eq!(arena.allocated_bytes(), 50);
    assert_eq!(arena.peak_allocated_bytes(), 300, "smaller bump keeps peak");

    arena.reset_release();
    assert_eq!(arena.allocated_bytes(), 0, "release resets current bytes");
    assert_eq!(
        arena.peak_allocated_bytes(),
        300,
        "release must not clear peak"
    );
    assert_eq!(arena.committed_bytes(), 0, "release decommits");

    let d = arena.alloc_slice_fill_copy(400, 4u8);
    assert_eq!(d.len(), 400);
    assert_eq!(arena.allocated_bytes(), 400);
    assert_eq!(arena.peak_allocated_bytes(), 400, "peak grows to new high");

    let stats = arena.stats();
    assert_eq!(stats.allocated_bytes(), 400);
    assert_eq!(stats.current_allocated(), 400);
    assert_eq!(stats.peak_allocated_bytes(), 400);
    assert_eq!(stats.peak_allocated(), 400);
    assert_eq!(stats.high_water_bytes(), 400);
    assert_eq!(stats.total_allocated_bytes(), 400);
    assert_eq!(stats.committed_bytes(), page);
    assert_eq!(stats.committed(), page);
    assert_eq!(stats.capacity(), page * 8);
    assert_eq!(stats.reserved_capacity(), page * 8);
    assert_eq!(stats.remaining_bytes(), page * 8 - 400);
    assert_eq!(stats.remaining(), page * 8 - 400);
    return;
}

#[test]
fn test_with_capacity_stats_do_not_precommit() {
    let page = page_size();
    let requested = page + 1;
    let arena = Arena::with_capacity(requested);
    let stats = arena.stats();
    assert_eq!(arena.capacity(), page * 2, "capacity rounded up to page");
    assert_eq!(stats.capacity, page * 2, "stats capacity matches");
    assert_eq!(
        stats.reserved_capacity,
        page * 2,
        "stats reserved capacity matches"
    );
    assert_eq!(arena.committed_bytes(), 0, "reservation starts uncommitted");
    assert_eq!(stats.committed_bytes, 0, "stats starts uncommitted");
    assert_eq!(arena.allocated_bytes(), 0, "no allocation yet");
    assert_eq!(stats.allocated_bytes, 0, "stats reports no allocation yet");
    assert_eq!(
        arena.peak_allocated_bytes(),
        0,
        "reservation alone is not an allocation"
    );
    assert_eq!(stats.remaining_bytes, page * 2, "all capacity remaining");
    return;
}

#[test]
fn test_small_arena_constructors_and_budget() {
    let page = page_size();
    assert_eq!(SMALL_RESERVE_SIZE, Arena::SMALL_RESERVE_SIZE);
    assert!(SMALL_RESERVE_SIZE > 0, "small reserve size positive");
    assert!(
        SMALL_RESERVE_SIZE < DEFAULT_RESERVE_SIZE,
        "small reserve size smaller than default"
    );

    let arena = Arena::small();
    assert!(
        arena.capacity() >= SMALL_RESERVE_SIZE,
        "small capacity at least small size"
    );
    assert_eq!(arena.capacity() % page, 0, "small capacity is page aligned");
    assert!(
        arena.capacity() < DEFAULT_RESERVE_SIZE,
        "small capacity is smaller than default"
    );
    assert_eq!(arena.committed_bytes(), 0, "small arena starts uncommitted");
    assert_eq!(arena.allocated_bytes(), 0, "small arena starts empty");
    assert_eq!(
        arena.peak_allocated_bytes(),
        0,
        "small arena peak starts zero"
    );
    let value = arena.alloc(123u32);
    assert_eq!(*value, 123);
    assert_eq!(arena.peak_allocated_bytes(), 4, "small arena tracks peak");

    let fallible = Arena::try_small();
    match fallible {
        Ok(fallback_arena) => {
            assert_eq!(fallback_arena.capacity() % page, 0);
            assert!(fallback_arena.capacity() >= SMALL_RESERVE_SIZE);
        }
        Err(err) => {
            panic!("Arena::try_small failed unexpectedly: {err}");
        }
    }

    let cfg = ArenaConfig::small();
    assert_eq!(cfg.reserve_size, SMALL_RESERVE_SIZE);
    let built = cfg.build();
    match built {
        Ok(built_arena) => {
            assert!(built_arena.capacity() >= SMALL_RESERVE_SIZE);
            assert_eq!(built_arena.capacity() % page, 0);
        }
        Err(err) => {
            panic!("ArenaConfig::small build failed unexpectedly: {err}");
        }
    }

    let default_cfg = ArenaConfig::with_default_size();
    assert_eq!(default_cfg.reserve_size, DEFAULT_RESERVE_SIZE);
    let budget_cfg = ArenaConfig::with_budget(page * 3);
    assert_eq!(budget_cfg.reserve_size, page * 3);

    let budget = Arena::with_budget(page * 3);
    assert_eq!(budget.capacity(), page * 3, "budget sets reservation");
    assert_eq!(budget.committed_bytes(), 0, "budget does not precommit");

    let fallible_budget = Arena::try_with_budget(page * 5);
    match fallible_budget {
        Ok(ok_budget) => {
            assert_eq!(ok_budget.capacity(), page * 5);
        }
        Err(err) => {
            panic!("Arena::try_with_budget failed unexpectedly: {err}");
        }
    }
    return;
}
