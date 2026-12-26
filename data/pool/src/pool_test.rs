// The only indirect assertions are in `tests/core/nbio`, which checks `num_outstanding` returns to 0 after get/put and reaches 1 or 2 while operations are detached; those counter transitions are covered by `test_outstanding_ready_and_cap_transitions` below. The remaining tests cover the package contract itself: init/destroy, zeroing, LIFO reuse, intrusive link offset storage, arena growth and thread safety.
use crate::{
    cap, destroy, get, init, init_with_block_size, num_outstanding, num_ready, put, Pool,
    Pool_Element, Pool_Error, Pooled,
};

#[repr(C)]
struct Elem {
    value: i32,
    link: *mut Elem,
    tag: u32,
}

// SAFETY: zero bytes form a valid Elem and the link field is pointer-aligned.
unsafe impl Pool_Element for Elem {
    const LINK_OFFSET: usize = std::mem::offset_of!(Elem, link);
}

// SAFETY: Elem is plain integer data plus a raw link pointer managed by the pool; moving it between threads has no thread-affine state.
unsafe impl Send for Elem {}

#[repr(C)]
struct Split_Elem {
    head: u64,
    link: *mut Split_Elem,
    tail: u32,
}

// SAFETY: zero bytes form a valid Split_Elem; the link field sits at a non-zero offset to exercise offset handling.
unsafe impl Pool_Element for Split_Elem {
    const LINK_OFFSET: usize = std::mem::offset_of!(Split_Elem, link);
}

#[repr(C)]
struct Thread_Elem {
    owner: u32,
    seq: u32,
    link: *mut Thread_Elem,
}

// SAFETY: zero bytes form a valid Thread_Elem and the link is a raw pointer.
unsafe impl Pool_Element for Thread_Elem {
    const LINK_OFFSET: usize = std::mem::offset_of!(Thread_Elem, link);
}

// SAFETY: Thread_Elem is plain integer data plus a raw link pointer managed by the pool; moving it between threads has no thread-affine state.
unsafe impl Send for Thread_Elem {}

#[repr(C)]
struct Too_Small {
    value: u8,
}

// SAFETY: zero bytes form a valid Too_Small; the deliberately invalid offset is rejected by init before any link writes happen.
unsafe impl Pool_Element for Too_Small {
    const LINK_OFFSET: usize = 0;
}

#[repr(C)]
struct Misaligned {
    bytes: [u8; 24],
}

// SAFETY: zero bytes form a valid Misaligned; offset 1 is rejected by init.
unsafe impl Pool_Element for Misaligned {
    const LINK_OFFSET: usize = 1;
}

#[repr(C)]
struct Too_Far {
    bytes: [u8; 24],
}

// SAFETY: zero bytes form a valid Too_Far; the overflow offset is rejected.
unsafe impl Pool_Element for Too_Far {
    const LINK_OFFSET: usize = usize::MAX;
}

#[repr(C)]
struct Unaligned_Base {
    bytes: [u8; 24],
}

// SAFETY: zero bytes form a valid Unaligned_Base; its alignment is lower than a pointer, so init rejects it before any link write.
unsafe impl Pool_Element for Unaligned_Base {
    const LINK_OFFSET: usize = 0;
}

#[repr(C)]
struct Zero_Sized;

// SAFETY: the unit type has a valid all-zero bit pattern; init rejects its missing link slot because size_of::<Zero_Sized>() is zero.
unsafe impl Pool_Element for Zero_Sized {
    const LINK_OFFSET: usize = 0;
}

fn assert_elem_zeroed(elem: &Elem) {
    assert_eq!(elem.value, 0, "value not zeroed");
    assert!(elem.link.is_null(), "link not null");
    assert_eq!(elem.tag, 0, "tag not zeroed");
    return;
}

fn expect_get_err<T: Pool_Element>(p: &Pool<T>, want: Pool_Error) {
    let got = get(p);
    match got {
        Ok(_) => panic!("get unexpectedly succeeded"),
        Err(err) => {
            assert_eq!(err, want, "wrong get error");
        }
    }
    return;
}

#[test]
fn test_init_destroy_and_default_counts() {
    let mut p: Pool<Elem> = Pool::default();
    assert_eq!(num_outstanding(&p), 0, "default outstanding");
    assert_eq!(num_ready(&p), 0, "default ready");
    assert_eq!(cap(&p), 0, "default cap");
    expect_get_err(&p, Pool_Error::Not_Initialized);

    // destroy on an uninitialized pool is a no-op.
    destroy(&mut p);
    expect_get_err(&p, Pool_Error::Not_Initialized);

    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    assert_eq!(num_outstanding(&p), 0, "initialized outstanding");
    assert_eq!(num_ready(&p), 0, "initialized ready");
    assert_eq!(cap(&p), 0, "initialized cap");

    let mut elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get failed: {err:?}"),
    };
    assert_elem_zeroed(&elem);
    elem.value = 123;
    elem.tag = 456;
    put(&p, elem);
    assert_eq!(num_outstanding(&p), 0, "after put outstanding");
    assert_eq!(num_ready(&p), 1, "after put ready");
    assert_eq!(cap(&p), 1, "after put cap");

    destroy(&mut p);
    assert_eq!(num_ready(&p), 0, "destroy clears ready");
    assert_eq!(num_outstanding(&p), 0, "destroy keeps returned outstanding");
    expect_get_err(&p, Pool_Error::Not_Initialized);

    // Re-initialization after destroy starts clean and can allocate again.
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("re-init failed: {err:?}"),
    }
    assert_eq!(cap(&p), 0, "re-init cap");
    let elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get after re-init failed: {err:?}"),
    };
    assert_elem_zeroed(&elem);
    put(&p, elem);
    destroy(&mut p);
    return;
}

#[test]
fn test_init_default_block_size() {
    let mut p: Pool<Elem> = Pool::default();
    match init(&mut p) {
        Ok(()) => {}
        Err(err) => panic!("default init failed: {err:?}"),
    }
    let elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get failed: {err:?}"),
    };
    assert_elem_zeroed(&elem);
    put(&p, elem);
    destroy(&mut p);
    return;
}

#[test]
fn test_double_init_is_rejected() {
    let mut p: Pool<Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    let elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get failed: {err:?}"),
    };
    put(&p, elem);
    assert_eq!(
        init_with_block_size(&mut p, 4096),
        Err(Pool_Error::Already_Initialized),
        "second init rejected"
    );
    assert_eq!(cap(&p), 1, "failed second init keeps existing pool");
    destroy(&mut p);
    return;
}

#[test]
fn test_invalid_link_offsets_are_rejected() {
    let mut small: Pool<Too_Small> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut small, 4096),
        Err(Pool_Error::Invalid_Link_Offset),
        "offset outside element rejected"
    );
    expect_get_err(&small, Pool_Error::Not_Initialized);

    let mut misaligned: Pool<Misaligned> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut misaligned, 4096),
        Err(Pool_Error::Invalid_Link_Offset),
        "misaligned link offset rejected"
    );

    let mut far: Pool<Too_Far> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut far, 4096),
        Err(Pool_Error::Invalid_Link_Offset),
        "overflowing link offset rejected"
    );

    let mut unaligned: Pool<Unaligned_Base> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut unaligned, 4096),
        Err(Pool_Error::Invalid_Link_Offset),
        "element alignment too small for a pointer link rejected"
    );

    let mut zero_sized: Pool<Zero_Sized> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut zero_sized, 4096),
        Err(Pool_Error::Invalid_Link_Offset),
        "zero-sized element cannot hold a link"
    );

    // The same rejected pool can still be initialized later once a valid element type is used (separate pool), and destroy on it is harmless.
    destroy(&mut small);
    return;
}

#[test]
fn test_get_put_zeroes_and_reuses_lifo() {
    let mut p: Pool<Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }

    let mut a = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get a failed: {err:?}"),
    };
    let mut b = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get b failed: {err:?}"),
    };
    assert_elem_zeroed(&a);
    assert_elem_zeroed(&b);
    let addr_a = a.as_ref() as *const Elem as usize;
    let addr_b = b.as_ref() as *const Elem as usize;
    assert!(
        addr_a != addr_b,
        "fresh elements have stable distinct addresses"
    );
    assert_eq!(cap(&p), 2, "two fresh elements");

    a.value = 11;
    a.tag = 21;
    b.value = 12;
    b.tag = 22;
    // Exercise as_mut/ref paths through the handle.
    {
        let b_mut = b.as_mut();
        b_mut.value = 13;
    }
    assert_eq!(b.as_ref().value, 13, "as_mut updated element");

    put(&p, a);
    put(&p, b);
    assert_eq!(num_outstanding(&p), 0, "all returned");
    assert_eq!(num_ready(&p), 2, "two ready");
    assert_eq!(cap(&p), 2, "cap unchanged");

    // Free list is LIFO: b was returned last and must come back first.
    let mut reused_b = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get reused b failed: {err:?}"),
    };
    assert_elem_zeroed(&reused_b);
    assert_eq!(
        reused_b.as_ref() as *const Elem as usize,
        addr_b,
        "b reused first"
    );
    assert_eq!(num_outstanding(&p), 1, "outstanding after reuse");
    assert_eq!(num_ready(&p), 1, "ready after reuse");
    assert_eq!(cap(&p), 2, "cap still two");

    let reused_a = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get reused a failed: {err:?}"),
    };
    assert_elem_zeroed(&reused_a);
    assert_eq!(
        reused_a.as_ref() as *const Elem as usize,
        addr_a,
        "a reused second"
    );
    assert_eq!(num_ready(&p), 0, "no ready left");

    reused_b.value = 99;
    put(&p, reused_b);
    put(&p, reused_a);
    destroy(&mut p);
    return;
}

#[test]
fn test_nonzero_link_offset_and_link_storage() {
    let mut p: Pool<Split_Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    assert!(
        std::mem::offset_of!(Split_Elem, link) > 0,
        "link is not offset zero"
    );

    let mut a = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get a failed: {err:?}"),
    };
    let b = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get b failed: {err:?}"),
    };
    let addr_a = a.as_ref() as *const Split_Elem as usize;
    let addr_b = b.as_ref() as *const Split_Elem as usize;
    assert!(addr_a != addr_b, "two distinct elements");

    a.head = 0xAAAA_AAAA_AAAA_AAAA;
    a.tail = 0x5555_5555;
    a.link = addr_b as *mut Split_Elem;

    put(&p, a);

    // Inspect the raw link slot at the declared offset while the element is on the free list: it must hold the previous head (null) and the rest of the element must have been zeroed.
    let link_slot_a = (addr_a as *const u8)
        .wrapping_add(std::mem::offset_of!(Split_Elem, link))
        .cast::<*mut Split_Elem>();
    let stored_a = unsafe { std::ptr::read(link_slot_a) };
    assert!(stored_a.is_null(), "first freed element links to null head");
    unsafe {
        let raw_a = addr_a as *const Split_Elem;
        assert_eq!((*raw_a).head, 0, "head zeroed before free-list use");
        assert_eq!((*raw_a).tail, 0, "tail zeroed before free-list use");
    }

    put(&p, b);

    let link_slot_b = (addr_b as *const u8)
        .wrapping_add(std::mem::offset_of!(Split_Elem, link))
        .cast::<*mut Split_Elem>();
    let stored_b = unsafe { std::ptr::read(link_slot_b) };
    assert_eq!(stored_b as usize, addr_a, "second freed element links to a");

    let mut b_again = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get b again failed: {err:?}"),
    };
    assert_eq!(
        b_again.as_ref() as *const Split_Elem as usize,
        addr_b,
        "b reused"
    );
    assert_eq!(b_again.head, 0, "head zeroed on fresh get");
    assert_eq!(b_again.tail, 0, "tail zeroed on fresh get");
    assert!(b_again.link.is_null(), "link cleared on get");
    let stored_b_after_get = unsafe { std::ptr::read(link_slot_b) };
    assert!(stored_b_after_get.is_null(), "raw link cleared on get");

    let a_again = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get a again failed: {err:?}"),
    };
    assert_eq!(
        a_again.as_ref() as *const Split_Elem as usize,
        addr_a,
        "a reused"
    );
    assert!(a_again.link.is_null(), "a link cleared on get");

    b_again.head = 7;
    put(&p, b_again);
    put(&p, a_again);
    destroy(&mut p);
    return;
}

#[test]
fn test_outstanding_ready_and_cap_transitions() {
    let mut p: Pool<Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    assert_eq!(num_outstanding(&p), 0, "start outstanding");
    assert_eq!(num_ready(&p), 0, "start ready");
    assert_eq!(cap(&p), 0, "start cap");

    let a = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get a failed: {err:?}"),
    };
    assert_eq!(num_outstanding(&p), 1, "after get a outstanding");
    assert_eq!(num_ready(&p), 0, "after get a ready");
    assert_eq!(cap(&p), 1, "after get a cap");

    let b = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get b failed: {err:?}"),
    };
    assert_eq!(num_outstanding(&p), 2, "after get b outstanding");
    assert_eq!(num_ready(&p), 0, "after get b ready");
    assert_eq!(cap(&p), 2, "after get b cap");

    put(&p, a);
    assert_eq!(num_outstanding(&p), 1, "after put a outstanding");
    assert_eq!(num_ready(&p), 1, "after put a ready");
    assert_eq!(cap(&p), 2, "after put a cap");

    put(&p, b);
    assert_eq!(num_outstanding(&p), 0, "after put b outstanding");
    assert_eq!(num_ready(&p), 2, "after put b ready");
    assert_eq!(cap(&p), 2, "after put b cap");

    let c = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get c failed: {err:?}"),
    };
    let d = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get d failed: {err:?}"),
    };
    assert_eq!(num_outstanding(&p), 2, "reused outstanding");
    assert_eq!(num_ready(&p), 0, "reused ready");
    assert_eq!(cap(&p), 2, "reused cap unchanged");
    put(&p, c);
    put(&p, d);
    destroy(&mut p);
    return;
}

#[test]
fn test_growth_across_blocks_and_stable_addresses() {
    const COUNT: usize = 600;
    let mut p: Pool<Elem> = Pool::default();
    // 4096-byte blocks force many block appends for 600 24-byte elements.
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    let mut handles = Vec::with_capacity(COUNT);
    let mut addresses = Vec::with_capacity(COUNT);
    let mut i = 0usize;
    while i < COUNT {
        let mut elem = match get(&p) {
            Ok(value) => value,
            Err(err) => panic!("get {i} failed: {err:?}"),
        };
        assert_elem_zeroed(&elem);
        elem.value = i as i32;
        elem.tag = (i * 3) as u32;
        let addr = elem.as_ref() as *const Elem as usize;
        addresses.push(addr);
        handles.push(elem);
        i += 1;
    }
    assert_eq!(num_outstanding(&p), COUNT as i64, "all outstanding");
    assert_eq!(num_ready(&p), 0, "none ready");
    assert_eq!(cap(&p), COUNT as i64, "capacity grew to count");

    // Every address must be distinct and data still intact after growth.
    i = 0;
    while i < COUNT {
        assert_eq!(
            handles[i].as_ref() as *const Elem as usize,
            addresses[i],
            "stable address for element {i}"
        );
        assert_eq!(handles[i].value, i as i32, "value intact for element {i}");
        assert_eq!(handles[i].tag, (i * 3) as u32, "tag intact for element {i}");
        let mut j = 0;
        while j < i {
            assert!(
                addresses[j] != addresses[i],
                "distinct addresses {j} and {i}"
            );
            j += 1;
        }
        i += 1;
    }

    // Return all in pop order; LIFO means element 0 becomes the free-list head.
    loop {
        let popped = handles.pop();
        match popped {
            Some(elem) => {
                put(&p, elem);
            }
            None => {
                break;
            }
        }
    }
    assert_eq!(num_outstanding(&p), 0, "all returned");
    assert_eq!(num_ready(&p), COUNT as i64, "all ready");
    assert_eq!(cap(&p), COUNT as i64, "cap unchanged after return");

    let reused = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get reused failed: {err:?}"),
    };
    assert_elem_zeroed(&reused);
    assert_eq!(
        reused.as_ref() as *const Elem as usize,
        addresses[0],
        "first element reused first"
    );
    assert_eq!(cap(&p), COUNT as i64, "no new allocation on reuse");
    put(&p, reused);
    destroy(&mut p);
    return;
}

fn thread_worker(p: &Pool<Thread_Elem>, id: u32, rounds: usize) {
    const HOLD: usize = 64;
    let mut handles = Vec::with_capacity(HOLD);
    let mut round = 0usize;
    while round < rounds {
        let mut i = 0usize;
        while i < HOLD {
            let mut elem = match get(p) {
                Ok(value) => value,
                Err(err) => panic!("worker get failed: {err:?}"),
            };
            assert_eq!(elem.owner, 0, "worker received non-zero owner");
            assert_eq!(elem.seq, 0, "worker received non-zero seq");
            assert!(elem.link.is_null(), "worker received non-clear link");
            elem.owner = id;
            elem.seq = (round * HOLD + i) as u32;
            handles.push(elem);
            i += 1;
        }
        std::thread::yield_now();
        let mut j = HOLD;
        while j > 0 {
            let elem = match handles.pop() {
                Some(value) => value,
                None => panic!("worker handle stack empty"),
            };
            assert_eq!(elem.owner, id, "element stolen or overwritten");
            assert_eq!(
                elem.seq,
                (round * HOLD + (j - 1)) as u32,
                "element data changed"
            );
            put(p, elem);
            j -= 1;
        }
        round += 1;
    }
    return;
}

#[test]
fn test_thread_safe_get_put_and_growth() {
    const THREADS: usize = 8;
    const ROUNDS: usize = 4;
    let mut p: Pool<Thread_Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    let pool_ref = &p;
    std::thread::scope(|scope| {
        let mut t = 0usize;
        while t < THREADS {
            let worker_id = (t + 1) as u32;
            scope.spawn(move || thread_worker(pool_ref, worker_id, ROUNDS));
            t += 1;
        }
        return;
    });
    assert_eq!(num_outstanding(&p), 0, "no outstanding after threads");
    assert_eq!(num_ready(&p), cap(&p), "all allocated elements ready");
    assert!(cap(&p) > 0, "pool allocated some elements");
    assert!(
        cap(&p) <= (THREADS * 64) as i64,
        "pool did not exceed concurrent allocation ceiling"
    );

    // After concurrent use the free list is still intact and reusable.
    let elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("post-thread get failed: {err:?}"),
    };
    assert_eq!(elem.owner, 0, "post-thread element zeroed");
    assert_eq!(elem.seq, 0, "post-thread seq zeroed");
    assert!(elem.link.is_null(), "post-thread link clear");
    put(&p, elem);
    destroy(&mut p);
    return;
}

fn return_on_thread(p: &Pool<Elem>, elem: Pooled<'_, Elem>) {
    assert_eq!(elem.value, 7, "handle moved across thread keeps data");
    put(p, elem);
    return;
}

#[test]
fn test_pooled_handle_is_send_between_threads() {
    let mut p: Pool<Elem> = Pool::default();
    match init_with_block_size(&mut p, 4096) {
        Ok(()) => {}
        Err(err) => panic!("init failed: {err:?}"),
    }
    let mut elem = match get(&p) {
        Ok(value) => value,
        Err(err) => panic!("get failed: {err:?}"),
    };
    elem.value = 7;
    let pool_ref = &p;
    std::thread::scope(|scope| {
        scope.spawn(move || return_on_thread(pool_ref, elem));
        return;
    });
    assert_eq!(num_outstanding(&p), 0, "returned on worker thread");
    assert_eq!(num_ready(&p), 1, "ready after cross-thread put");
    destroy(&mut p);
    return;
}

#[test]
fn test_block_size_overflow_and_drop_without_destroy() {
    let mut p: Pool<Elem> = Pool::default();
    assert_eq!(
        init_with_block_size(&mut p, usize::MAX),
        Err(Pool_Error::Out_Of_Memory),
        "overflowing block size is out of memory"
    );
    expect_get_err(&p, Pool_Error::Not_Initialized);

    // Dropping an initialized pool without calling destroy still releases the backing arena through Drop.
    {
        let mut dropped: Pool<Elem> = Pool::default();
        match init_with_block_size(&mut dropped, 4096) {
            Ok(()) => {}
            Err(err) => panic!("init dropped pool failed: {err:?}"),
        }
        let elem = match get(&dropped) {
            Ok(value) => value,
            Err(err) => panic!("get dropped pool failed: {err:?}"),
        };
        put(&dropped, elem);
    }
    return;
}
