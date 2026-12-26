//! The LRU cache implementation and its free-function API.
//! Entries live in a node arena and are linked in recency order: `head` is the most recently used node and `tail` is the least recently used node. The lookup map holds the key and the arena slot for each live entry. On a full cache, `set` unlinks and reuses the tail slot (evicting it when no existing entry matches the key); otherwise it takes a slot from the free list or grows the arena.

use std::collections::HashMap;
use std::hash::Hash;

/// Callback type invoked when an entry leaves the cache.
/// The callback receives the removed key and value by reference and, when present, the cache's `on_remove_user_data`.
pub type On_Remove<Key, Value, User> = fn(&Key, &Value, Option<&mut User>);

/// Node is one entry in the recency list.
struct Node<Key, Value> {
    prev: Option<usize>,
    next: Option<usize>,
    key: Key,
    value: Value,
}

/// Cache is a least-recently-used (LRU) cache.
/// It automatically removes entries as new entries are added if the capacity is reached. Entries are removed based on how recently they were used: the least recently used entry is evicted first.
/// The third generic parameter is the type of the optional callback state used by `on_remove_user_data`; it defaults to `()`.
pub struct Cache<Key, Value, User = ()> {
    head: Option<usize>,
    tail: Option<usize>,
    entries: HashMap<Key, usize>,
    /// Number of entries currently stored in the cache.
    pub count: usize,
    /// Maximum number of entries kept before the least recently used one is evicted.
    pub capacity: usize,
    nodes: Vec<Option<Node<Key, Value>>>,
    free_nodes: Vec<usize>,
    /// Optional callback invoked whenever an entry is removed, evicted, or cleared with `call_on_remove` set to true.
    pub on_remove: Option<On_Remove<Key, Value, User>>,
    /// Optional state passed to `on_remove`.
    pub on_remove_user_data: Option<User>,
}

impl<Key, Value, User> Default for Cache<Key, Value, User> {
    ///
    fn default() -> Self {
        return Cache {
            head: None,
            tail: None,
            entries: HashMap::new(),
            count: 0,
            capacity: 0,
            nodes: Vec::new(),
            free_nodes: Vec::new(),
            on_remove: None,
            on_remove_user_data: None,
        };
    }
}

/// init initializes c with the given capacity.
pub fn init<Key, Value, User>(c: &mut Cache<Key, Value, User>, capacity: usize) {
    c.capacity = capacity;
    return;
}

/// destroy clears the cache and releases its backing allocations.
/// When `call_on_remove` is true, `on_remove` is invoked for every entry that was present before the cache is emptied.
pub fn destroy<Key, Value, User>(c: &mut Cache<Key, Value, User>, call_on_remove: bool)
where
    Key: Eq + Hash,
{
    clear(c, call_on_remove);
    c.entries = HashMap::new();
    c.nodes = Vec::new();
    c.free_nodes = Vec::new();
    return;
}

/// clear removes the contents of c while keeping the cache usable.
/// When `call_on_remove` is true, `on_remove` is invoked once for each removed entry. The cache's capacity and callback configuration are preserved, and the node arena is retained for reuse by later inserts.
pub fn clear<Key, Value, User>(c: &mut Cache<Key, Value, User>, call_on_remove: bool)
where
    Key: Eq + Hash,
{
    let mut current = c.head;
    while let Some(idx) = current {
        let next = match c.nodes[idx].as_ref() {
            Some(node) => node.next,
            None => None,
        };
        if call_on_remove {
            _call_on_remove(c, idx);
        }
        _free_node(c, idx);
        current = next;
    }
    c.entries.clear();
    c.head = None;
    c.tail = None;
    c.count = 0;
    return;
}

/// set inserts or updates the key/value pair.
/// If the key already exists, its value is replaced and it becomes the most recently used entry. Otherwise the new entry becomes the most recently used; if the cache is full, the least recently used entry is evicted first (invoking `on_remove` before the new entry is installed).
/// For capacity 0 the call is a no-op and no callback is invoked.
pub fn set<Key, Value, User>(c: &mut Cache<Key, Value, User>, key: Key, value: Value)
where
    Key: Eq + Hash + Clone,
{
    let mut idx: usize = 0;
    let mut found: bool = false;
    if let Some(index_ref) = c.entries.get(&key) {
        found = true;
        idx = *index_ref;
    }
    if found {
        if let Some(node) = c.nodes[idx].as_mut() {
            node.value = value;
        }
        _pop_node(c, idx);
        _push_front_node(c, idx);
        return;
    }

    assert!(
        c.count <= c.capacity,
        "lru: count {} exceeds capacity {}",
        c.count,
        c.capacity
    );
    if c.capacity == 0 {
        return;
    }

    idx = if c.count == c.capacity {
        let tail_idx: usize = match c.tail {
            Some(value) => value,
            None => return,
        };
        _remove_node(c, tail_idx);
        tail_idx
    } else {
        c.count += 1;
        match c.free_nodes.pop() {
            Some(free_idx) => free_idx,
            None => {
                let new_idx = c.nodes.len();
                c.nodes.push(None);
                new_idx
            }
        }
    };

    c.nodes[idx] = Some(Node {
        prev: None,
        next: None,
        key: key.clone(),
        value,
    });
    _push_front_node(c, idx);
    c.entries.insert(key, idx);
    return;
}

/// get gets a value from the cache for the given key and marks it as most recently used.
/// Returns `(value, true)` when found and `(Value::default(), false)` when the key is absent.
pub fn get<Key, Value, User>(c: &mut Cache<Key, Value, User>, key: &Key) -> (Value, bool)
where
    Key: Eq + Hash,
    Value: Clone + Default,
{
    let idx: usize = match c.entries.get(key) {
        Some(index_ref) => *index_ref,
        None => return (Value::default(), false),
    };
    _pop_node(c, idx);
    _push_front_node(c, idx);
    let value: Value = match c.nodes[idx].as_ref() {
        Some(node) => node.value.clone(),
        None => return (Value::default(), false),
    };
    return (value, true);
}

/// get_ptr gets a mutable reference to the value for the given key and marks it as most recently used.
pub fn get_ptr<'a, Key, Value, User>(
    c: &'a mut Cache<Key, Value, User>,
    key: &Key,
) -> Option<&'a mut Value>
where
    Key: Eq + Hash,
{
    let idx: usize = match c.entries.get(key) {
        Some(index_ref) => *index_ref,
        None => return None,
    };
    _pop_node(c, idx);
    _push_front_node(c, idx);
    let value_ref: &'a mut Value = match c.nodes[idx].as_mut() {
        Some(node) => &mut node.value,
        None => return None,
    };
    return Some(value_ref);
}

/// peek gets the value for the given key without updating its recent usage.
/// Returns `(value, true)` when found and `(Value::default(), false)` when the key is absent.
pub fn peek<Key, Value, User>(c: &Cache<Key, Value, User>, key: &Key) -> (Value, bool)
where
    Key: Eq + Hash,
    Value: Clone + Default,
{
    let idx: usize = match c.entries.get(key) {
        Some(index_ref) => *index_ref,
        None => return (Value::default(), false),
    };
    let value: Value = match c.nodes[idx].as_ref() {
        Some(node) => node.value.clone(),
        None => return (Value::default(), false),
    };
    return (value, true);
}

/// exists checks whether a key is present without updating its recent usage.
pub fn exists<Key, Value, User>(c: &Cache<Key, Value, User>, key: &Key) -> bool
where
    Key: Eq + Hash,
{
    return c.entries.contains_key(key);
}

/// remove removes the entry for the given key.
/// Returns true when an entry was removed and false when the key was absent. Removing an entry invokes `on_remove` when a callback is configured.
pub fn remove<Key, Value, User>(c: &mut Cache<Key, Value, User>, key: &Key) -> bool
where
    Key: Eq + Hash,
{
    let idx: usize = match c.entries.get(key) {
        Some(index_ref) => *index_ref,
        None => return false,
    };
    _remove_node(c, idx);
    _free_node(c, idx);
    c.count -= 1;
    return true;
}

// _unlink_node removes idx from the recency list and clears its links.
fn _unlink_node<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize) -> bool {
    let prev: Option<usize>;
    let next: Option<usize>;
    match c.nodes[idx].as_mut() {
        Some(node) => {
            prev = node.prev;
            next = node.next;
            node.prev = None;
            node.next = None;
        }
        None => return false,
    }

    if c.head == Some(idx) {
        c.head = next;
    }
    if c.tail == Some(idx) {
        c.tail = prev;
    }
    if let Some(prev_idx) = prev {
        _set_node_next(c, prev_idx, next);
    }
    if let Some(next_idx) = next {
        _set_node_prev(c, next_idx, prev);
    }
    return true;
}

// _remove_node unlinks a node, removes its key from the lookup map, and calls on_remove. The slot stays allocated so set can reuse an evicted node.
fn _remove_node<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize)
where
    Key: Eq + Hash,
{
    if !_unlink_node(c, idx) {
        return;
    }
    if let Some(node) = c.nodes[idx].as_ref() {
        c.entries.remove(&node.key);
    }
    _call_on_remove(c, idx);
    return;
}

// _call_on_remove invokes the configured callback for the node in idx.
fn _call_on_remove<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize) {
    let callback: On_Remove<Key, Value, User> = match c.on_remove {
        Some(function) => function,
        None => return,
    };
    let user_ref: Option<&mut User> = c.on_remove_user_data.as_mut();
    if let Some(node) = c.nodes[idx].as_ref() {
        callback(&node.key, &node.value, user_ref);
    }
    return;
}

// _push_front_node inserts an unlinked node at the head of the recency list.
fn _push_front_node<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize) {
    let old_head: Option<usize> = c.head;
    _set_node_prev(c, idx, None);
    _set_node_next(c, idx, old_head);
    if let Some(head_idx) = old_head {
        _set_node_prev(c, head_idx, Some(idx));
    }
    c.head = Some(idx);
    if c.tail.is_none() {
        c.tail = Some(idx);
    }
    return;
}

// _pop_node unlinks a node from the recency list without removing its map key or invoking on_remove. A missing slot is ignored.
fn _pop_node<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize) {
    let _ = _unlink_node(c, idx);
    return;
}

// _free_node returns a node arena slot to the free list.
fn _free_node<Key, Value, User>(c: &mut Cache<Key, Value, User>, idx: usize) {
    if c.nodes[idx].is_some() {
        c.nodes[idx] = None;
        c.free_nodes.push(idx);
    }
    return;
}

// _set_node_prev updates the prev link of an existing slot.
fn _set_node_prev<Key, Value, User>(
    c: &mut Cache<Key, Value, User>,
    idx: usize,
    prev: Option<usize>,
) {
    if let Some(node) = c.nodes[idx].as_mut() {
        node.prev = prev;
    }
    return;
}

// _set_node_next updates the next link of an existing slot.
fn _set_node_next<Key, Value, User>(
    c: &mut Cache<Key, Value, User>,
    idx: usize,
    next: Option<usize>,
) {
    if let Some(node) = c.nodes[idx].as_mut() {
        node.next = next;
    }
    return;
}
