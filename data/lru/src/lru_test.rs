use crate::lru_cache::*;

struct Removed_Entry {
    key: String,
    value: i32,
}

struct Removal_Log {
    entries: Vec<Removed_Entry>,
}

fn key(name: &str) -> String {
    return name.to_string();
}

fn make_cache(capacity: usize) -> Cache<String, i32> {
    let mut cache: Cache<String, i32> = Cache::default();
    init(&mut cache, capacity);
    return cache;
}

#[allow(clippy::ptr_arg)]
fn record_remove(key: &String, value: &i32, state: Option<&mut Removal_Log>) {
    if let Some(log) = state {
        log.entries.push(Removed_Entry {
            key: key.clone(),
            value: *value,
        });
    }
    return;
}

fn log_has(log: &Removal_Log, key_name: &str, value: i32) -> bool {
    let mut i: usize = 0;
    while i < log.entries.len() {
        let entry = &log.entries[i];
        if entry.key.as_str() == key_name && entry.value == value {
            return true;
        }
        i += 1;
    }
    return false;
}

#[test]
fn test_init_and_basic_operations() {
    let mut cache = make_cache(3);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(cache.capacity == 3, "got {}, want 3", cache.capacity);

    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kz = key("z");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    set(&mut cache, kc.clone(), 3);
    assert!(cache.count == 3, "got {}, want 3", cache.count);
    assert!(exists(&cache, &ka), "a should exist");
    assert!(exists(&cache, &kb), "b should exist");
    assert!(exists(&cache, &kc), "c should exist");
    assert!(!exists(&cache, &kz), "z should not exist");

    let (got_a, ok_a) = get(&mut cache, &ka);
    assert!(
        ok_a && got_a == 1,
        "get a: got ({}, {}), want (1, true)",
        got_a,
        ok_a
    );
    let (got_z, ok_z) = get(&mut cache, &kz);
    assert!(
        !ok_z && got_z == 0,
        "get z: got ({}, {}), want (0, false)",
        got_z,
        ok_z
    );

    let (peeked_b, ok_b) = peek(&cache, &kb);
    assert!(
        ok_b && peeked_b == 2,
        "peek b: got ({}, {}), want (2, true)",
        peeked_b,
        ok_b
    );

    assert!(!remove(&mut cache, &kz), "remove z should fail");
    assert!(cache.count == 3, "got {}, want 3", cache.count);

    assert!(remove(&mut cache, &ka), "remove a should succeed");
    assert!(!exists(&cache, &ka), "a should be gone");
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    assert!(!remove(&mut cache, &ka), "second remove a should fail");
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    return;
}

#[test]
fn test_update_existing_moves_to_front_without_evicting() {
    let mut cache = make_cache(2);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);

    // Updating a keeps count at 2 and makes a the most recently used entry.
    set(&mut cache, ka.clone(), 10);
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    let (got_a, ok_a) = peek(&cache, &ka);
    assert!(
        ok_a && got_a == 10,
        "peek a: got ({}, {}), want (10, true)",
        got_a,
        ok_a
    );
    let (got_b, ok_b) = peek(&cache, &kb);
    assert!(
        ok_b && got_b == 2,
        "peek b: got ({}, {}), want (2, true)",
        got_b,
        ok_b
    );

    // b is now the least recently used entry and is evicted by c.
    set(&mut cache, kc.clone(), 3);
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    assert!(exists(&cache, &ka), "a should remain after updating");
    assert!(!exists(&cache, &kb), "b should be evicted");
    assert!(exists(&cache, &kc), "c should be inserted");
    let (got_a2, ok_a2) = peek(&cache, &ka);
    assert!(
        ok_a2 && got_a2 == 10,
        "peek a: got ({}, {}), want (10, true)",
        got_a2,
        ok_a2
    );
    return;
}

#[test]
fn test_eviction_follows_lru_order_and_get_refreshes_recency() {
    let mut cache = make_cache(3);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kd = key("d");
    let ke = key("e");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    set(&mut cache, kc.clone(), 3);
    // Recency list: c, b, a (a is least recently used).
    let (got_a, ok_a) = get(&mut cache, &ka);
    assert!(
        ok_a && got_a == 1,
        "get a: got ({}, {}), want (1, true)",
        got_a,
        ok_a
    );
    // Recency list: a, c, b (b is now least recently used).
    set(&mut cache, kd.clone(), 4);
    assert!(!exists(&cache, &kb), "b should be evicted");
    assert!(exists(&cache, &ka), "a should remain");
    assert!(exists(&cache, &kc), "c should remain");
    assert!(exists(&cache, &kd), "d should be inserted");
    assert!(cache.count == 3, "got {}, want 3", cache.count);

    // Recency list after inserting d: d, a, c (c is least recently used).
    set(&mut cache, ke.clone(), 5);
    assert!(!exists(&cache, &kc), "c should be evicted");
    assert!(exists(&cache, &kd), "d should remain");
    assert!(exists(&cache, &ka), "a should remain");
    assert!(exists(&cache, &ke), "e should be inserted");
    assert!(cache.count == 3, "got {}, want 3", cache.count);
    return;
}

#[test]
fn test_peek_and_exists_do_not_refresh_recency() {
    let mut cache = make_cache(2);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kz = key("z");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    // Recency list: b, a; a is the least recently used.
    let (peek_a, ok_a) = peek(&cache, &ka);
    assert!(
        ok_a && peek_a == 1,
        "peek a: got ({}, {}), want (1, true)",
        peek_a,
        ok_a
    );
    assert!(exists(&cache, &ka), "a should exist");
    let (peek_z, ok_z) = peek(&cache, &kz);
    assert!(
        !ok_z && peek_z == 0,
        "peek z: got ({}, {}), want (0, false)",
        peek_z,
        ok_z
    );

    set(&mut cache, kc.clone(), 3);
    assert!(
        !exists(&cache, &ka),
        "a should still be evicted after peek/exists"
    );
    assert!(exists(&cache, &kb), "b should remain");
    assert!(exists(&cache, &kc), "c should be inserted");
    return;
}

#[test]
fn test_get_ptr_mutates_value_and_refreshes_recency() {
    let mut cache = make_cache(2);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kz = key("z");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);

    match get_ptr(&mut cache, &ka) {
        Some(ptr) => {
            *ptr = 11;
        }
        None => {
            panic!("get_ptr a returned None");
        }
    }
    // get_ptr refreshed a, so b is the least recently used entry.
    let (got_a, ok_a) = get(&mut cache, &ka);
    assert!(
        ok_a && got_a == 11,
        "get a: got ({}, {}), want (11, true)",
        got_a,
        ok_a
    );
    let missing = match get_ptr(&mut cache, &kz) {
        Some(_ptr) => false,
        None => true,
    };
    assert!(missing, "get_ptr z should return None");

    set(&mut cache, kc.clone(), 3);
    assert!(exists(&cache, &ka), "a should remain");
    assert!(!exists(&cache, &kb), "b should be evicted");
    assert!(exists(&cache, &kc), "c should be inserted");
    let (got_a2, ok_a2) = peek(&cache, &ka);
    assert!(
        ok_a2 && got_a2 == 11,
        "peek a: got ({}, {}), want (11, true)",
        got_a2,
        ok_a2
    );
    return;
}

#[test]
fn test_string_values_and_update() {
    let mut cache: Cache<String, String> = Cache::default();
    init(&mut cache, 2);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    set(&mut cache, ka.clone(), key("one"));
    set(&mut cache, kb.clone(), key("two"));

    let (got_a, ok_a) = get(&mut cache, &ka);
    assert!(
        ok_a && got_a == "one",
        "get a: got ({}, {}), want (one, true)",
        got_a,
        ok_a
    );
    // get refreshed a, so b is the least recently used entry.
    match get_ptr(&mut cache, &ka) {
        Some(ptr) => {
            ptr.push('!');
        }
        None => {
            panic!("get_ptr a returned None");
        }
    }
    let (got_a2, ok_a2) = peek(&cache, &ka);
    assert!(
        ok_a2 && got_a2 == "one!",
        "peek a: got ({}, {}), want (one!, true)",
        got_a2,
        ok_a2
    );

    set(&mut cache, ka.clone(), key("updated"));
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    set(&mut cache, kc.clone(), key("three"));
    assert!(exists(&cache, &ka), "a should remain");
    assert!(!exists(&cache, &kb), "b should be evicted");
    assert!(exists(&cache, &kc), "c should be inserted");
    let (got_a3, ok_a3) = peek(&cache, &ka);
    assert!(
        ok_a3 && got_a3 == "updated",
        "peek a: got ({}, {}), want (updated, true)",
        got_a3,
        ok_a3
    );
    return;
}

#[test]
fn test_remove_head_middle_tail_and_clear() {
    let mut cache = make_cache(3);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kd = key("d");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    set(&mut cache, kc.clone(), 3);
    // Recency list: c, b, a.

    // Remove the middle node b.
    assert!(remove(&mut cache, &kb), "remove middle b should succeed");
    assert!(cache.count == 2, "got {}, want 2", cache.count);
    assert!(exists(&cache, &ka), "a should remain");
    assert!(!exists(&cache, &kb), "b should be gone");
    assert!(exists(&cache, &kc), "c should remain");

    // Replace with d; the remaining order must still be c, a.
    set(&mut cache, kd.clone(), 4);
    assert!(cache.count == 3, "got {}, want 3", cache.count);
    // Remove c (head at this point: d, c, a -> c is middle).
    assert!(remove(&mut cache, &kc), "remove c should succeed");
    // Remove d (head: d, a).
    assert!(remove(&mut cache, &kd), "remove head d should succeed");
    assert!(cache.count == 1, "got {}, want 1", cache.count);
    assert!(exists(&cache, &ka), "a should remain");
    // Reinsert b so a is the tail, then remove the tail.
    set(&mut cache, kb.clone(), 5);
    assert!(remove(&mut cache, &ka), "remove tail a should succeed");
    assert!(cache.count == 1, "got {}, want 1", cache.count);
    assert!(exists(&cache, &kb), "b should remain");
    assert!(!exists(&cache, &ka), "a should be gone");

    clear(&mut cache, false);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(!exists(&cache, &kb), "b should be gone after clear");
    assert!(cache.capacity == 3, "got {}, want 3", cache.capacity);

    // Clearing again is harmless, and the cache remains usable.
    clear(&mut cache, false);
    set(&mut cache, ka.clone(), 6);
    set(&mut cache, kb.clone(), 7);
    set(&mut cache, kc.clone(), 8);
    assert!(cache.count == 3, "got {}, want 3", cache.count);
    set(&mut cache, kd.clone(), 9);
    assert!(
        !exists(&cache, &ka),
        "a should be evicted first after clear"
    );
    assert!(exists(&cache, &kb), "b should remain");
    assert!(exists(&cache, &kc), "c should remain");
    assert!(exists(&cache, &kd), "d should be inserted");
    return;
}

#[test]
fn test_clear_destroy_and_on_remove_callback() {
    let mut cache: Cache<String, i32, Removal_Log> = Cache::default();
    init(&mut cache, 2);
    cache.on_remove = Some(record_remove);
    cache.on_remove_user_data = Some(Removal_Log {
        entries: Vec::with_capacity(6),
    });

    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kd = key("d");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    // Updating a replaces its value without invoking on_remove.
    set(&mut cache, ka.clone(), 10);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.is_empty(),
                "got {}, want 0 callbacks",
                log.entries.len()
            );
        }
        None => {
            panic!("user log missing");
        }
    }

    // Inserting c evicts b (value 2), invoking on_remove.
    set(&mut cache, kc.clone(), 3);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.len() == 1,
                "got {}, want 1 callback",
                log.entries.len()
            );
            assert!(log_has(log, "b", 2), "expected removal of b=2");
        }
        None => {
            panic!("user log missing");
        }
    }

    // remove invokes on_remove; removing a missing key does not.
    assert!(remove(&mut cache, &kc), "remove c should succeed");
    assert!(!remove(&mut cache, &kc), "second remove c should fail");
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.len() == 2,
                "got {}, want 2 callbacks",
                log.entries.len()
            );
            assert!(log_has(log, "c", 3), "expected removal of c=3");
        }
        None => {
            panic!("user log missing");
        }
    }

    // clear with call_on_remove false drops a=10 without reporting it.
    clear(&mut cache, false);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.len() == 2,
                "got {}, want 2 callbacks",
                log.entries.len()
            );
        }
        None => {
            panic!("user log missing");
        }
    }

    // clear with call_on_remove true reports each remaining entry.
    set(&mut cache, ka.clone(), 4);
    set(&mut cache, kb.clone(), 5);
    clear(&mut cache, true);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.len() == 4,
                "got {}, want 4 callbacks",
                log.entries.len()
            );
            assert!(log_has(log, "a", 4), "expected removal of a=4");
            assert!(log_has(log, "b", 5), "expected removal of b=5");
        }
        None => {
            panic!("user log missing");
        }
    }

    // destroy with call_on_remove true reports present entries, and a second destroy with false is harmless.
    set(&mut cache, kc.clone(), 6);
    set(&mut cache, kd.clone(), 7);
    destroy(&mut cache, true);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(cache.capacity == 2, "got {}, want 2", cache.capacity);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.len() == 6,
                "got {}, want 6 callbacks",
                log.entries.len()
            );
            assert!(log_has(log, "c", 6), "expected removal of c=6");
            assert!(log_has(log, "d", 7), "expected removal of d=7");
        }
        None => {
            panic!("user log missing");
        }
    }
    destroy(&mut cache, false);
    assert!(cache.count == 0, "got {}, want 0", cache.count);

    // destroy with call_on_remove false drops a non-empty cache silently.
    let mut quiet: Cache<String, i32, Removal_Log> = Cache::default();
    init(&mut quiet, 1);
    quiet.on_remove = Some(record_remove);
    quiet.on_remove_user_data = Some(Removal_Log {
        entries: Vec::with_capacity(1),
    });
    set(&mut quiet, key("q"), 9);
    destroy(&mut quiet, false);
    assert!(quiet.count == 0, "got {}, want 0", quiet.count);
    match quiet.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.is_empty(),
                "got {}, want 0 callbacks",
                log.entries.len()
            );
        }
        None => {
            panic!("quiet user log missing");
        }
    }
    return;
}

#[test]
fn test_capacity_changes() {
    let mut cache = make_cache(2);
    let ka = key("a");
    let kb = key("b");
    let kc = key("c");
    let kd = key("d");
    let ke = key("e");
    let kf = key("f");
    set(&mut cache, ka.clone(), 1);
    set(&mut cache, kb.clone(), 2);
    set(&mut cache, kc.clone(), 3);
    assert!(!exists(&cache, &ka), "a should be evicted at capacity 2");
    assert!(exists(&cache, &kb), "b should remain");
    assert!(exists(&cache, &kc), "c should remain");

    // Growing capacity allows more entries before eviction.
    cache.capacity = 4;
    set(&mut cache, kd.clone(), 4);
    set(&mut cache, ke.clone(), 5);
    assert!(cache.count == 4, "got {}, want 4", cache.count);
    assert!(exists(&cache, &kb), "b should remain after growth");
    assert!(exists(&cache, &kc), "c should remain after growth");
    assert!(exists(&cache, &kd), "d should remain after growth");
    assert!(exists(&cache, &ke), "e should remain after growth");
    set(&mut cache, kf.clone(), 6);
    assert!(cache.count == 4, "got {}, want 4", cache.count);
    assert!(!exists(&cache, &kb), "b should be evicted at capacity 4");
    assert!(exists(&cache, &kc), "c should remain");
    assert!(exists(&cache, &kd), "d should remain");
    assert!(exists(&cache, &ke), "e should remain");
    assert!(exists(&cache, &kf), "f should be inserted");

    // Shrinking capacity to the current count is allowed and evicts on the next new insert.
    let mut cache2 = make_cache(4);
    let kx = key("x");
    let ky = key("y");
    let kz = key("z");
    let kw = key("w");
    let kv = key("v");
    set(&mut cache2, kx.clone(), 1);
    set(&mut cache2, ky.clone(), 2);
    cache2.capacity = 2;
    set(&mut cache2, kz.clone(), 3);
    assert!(cache2.count == 2, "got {}, want 2", cache2.count);
    assert!(!exists(&cache2, &kx), "x should be evicted after shrink");
    assert!(exists(&cache2, &ky), "y should remain after shrink");
    assert!(exists(&cache2, &kz), "z should be inserted after shrink");

    init(&mut cache2, 3);
    set(&mut cache2, kw.clone(), 4);
    assert!(cache2.count == 3, "got {}, want 3", cache2.count);
    set(&mut cache2, kv.clone(), 5);
    assert!(cache2.count == 3, "got {}, want 3", cache2.count);
    assert!(!exists(&cache2, &ky), "y should be evicted at capacity 3");
    assert!(exists(&cache2, &kz), "z should remain");
    assert!(exists(&cache2, &kw), "w should remain");
    assert!(exists(&cache2, &kv), "v should be inserted");
    return;
}

#[test]
fn test_zero_capacity() {
    let mut cache = make_cache(0);
    let ka = key("a");
    let kb = key("b");
    let kz = key("z");
    set(&mut cache, ka.clone(), 1);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(!exists(&cache, &ka), "a must not be stored at capacity 0");

    let (got_a, ok_a) = get(&mut cache, &ka);
    assert!(
        !ok_a && got_a == 0,
        "get a: got ({}, {}), want (0, false)",
        got_a,
        ok_a
    );
    let (peek_a, ok_peek) = peek(&cache, &ka);
    assert!(
        !ok_peek && peek_a == 0,
        "peek a: got ({}, {}), want (0, false)",
        peek_a,
        ok_peek
    );
    let ptr_present = match get_ptr(&mut cache, &ka) {
        Some(_ptr) => true,
        None => false,
    };
    assert!(!ptr_present, "get_ptr a should return None");
    assert!(!remove(&mut cache, &ka), "remove a should fail");

    set(&mut cache, kb.clone(), 2);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(!exists(&cache, &kb), "b must not be stored at capacity 0");
    clear(&mut cache, true);
    destroy(&mut cache, true);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    assert!(!exists(&cache, &kz), "z must not exist");
    return;
}

#[test]
fn test_zero_capacity_does_not_invoke_callback() {
    let mut cache: Cache<String, i32, Removal_Log> = Cache::default();
    init(&mut cache, 0);
    cache.on_remove = Some(record_remove);
    cache.on_remove_user_data = Some(Removal_Log {
        entries: Vec::with_capacity(1),
    });
    set(&mut cache, key("a"), 1);
    assert!(cache.count == 0, "got {}, want 0", cache.count);
    match cache.on_remove_user_data.as_ref() {
        Some(log) => {
            assert!(
                log.entries.is_empty(),
                "got {}, want 0 callbacks",
                log.entries.len()
            );
        }
        None => {
            panic!("user log missing");
        }
    }
    return;
}

#[test]
#[should_panic(expected = "exceeds capacity")]
fn test_set_asserts_count_within_capacity() {
    let mut cache = make_cache(2);
    set(&mut cache, key("a"), 1);
    set(&mut cache, key("b"), 2);
    cache.capacity = 1;
    set(&mut cache, key("c"), 3);
    return;
}
