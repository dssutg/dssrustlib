// Package btree implements in-memory B-Trees of arbitrary degree.
//
// (Rust port of the original btree package — the package header lives in lib.rs.)

use std::cell::{Cell, RefCell};
use std::rc::Rc;

// Default_Free_List_Size is the default size of the free list created by
// btree_new.
pub const Default_Free_List_Size: usize = 32;

// Direction selects in-order (ascend) or reverse-order (descend) iteration.
#[repr(isize)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Descend = -1,
    Ascend = 1,
}

// To_Remove details what item to remove in a node remove call.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum To_Remove {
    Item, // removes the given item
    Min,  // removes the smallest item in the subtree
    Max,  // removes the largest item in the subtree
}

// Optional_Item wraps a value of type T, distinguishing a missing value from a
// valid zero value. It is used to represent optional range bounds during
// iteration.
#[derive(Clone, Debug, Default)]
pub struct Optional_Item<T> {
    pub item: T,
    pub valid: bool,
}

// The tree family's ordering predicate. The original stores a plain function
// inside the copy-on-write context; `Rc<dyn Fn>` is the shared-value equivalent.
pub type Less<T> = Rc<dyn Fn(&T, &T) -> bool>;

// Node is an internal node in a tree.
//
// It must at all times maintain the invariant that either
//   - len(children) == 0, len(items) unconstrained
//   - len(children) == len(items) + 1
//
// refs counts the number of live references to the node (the tree root slot
// plus every parent child slot). When it reaches zero the node is recycled.
// node's recursion. `#[derive(Debug)]`s were dropped: they'd recursively pull
// Debug bounds through the whole node graph for no benefit.
pub struct Node<T> {
    pub items: Vec<T>,
    pub children: Vec<Node_Ref<T>>,
    pub cow: Option<Cow_Ref<T>>,
    pub refs: Cell<isize>,
}

// The original hands around raw node pointers shared between a tree, its clones
// and the free list; the reference count lives in `Node.refs`. `Node_Ref` is
// the Rust-land pointer stand-in: it is clonable and comparable by identity,
// while the authoritative refcount stays in `Node.refs`.
// Node_Ref is the Rust-land pointer stand-in (comments above); Clone never
// requires T: Clone — the raw-pointer copy the original does is a refcount bump.
pub struct Node_Ref<T>(pub Rc<RefCell<Node<T>>>);

impl<T> Clone for Node_Ref<T> {
    fn clone(&self) -> Self {
        Node_Ref(self.0.clone())
    }
}

impl<T> Node_Ref<T> {
    pub fn new() -> Node_Ref<T> {
        Node_Ref(Rc::new(RefCell::new(Node {
            items: Vec::new(),
            children: Vec::new(),
            cow: None,
            refs: Cell::new(0),
        })))
    }
}

// Copy_On_Write_Context pointers determine node ownership: a tree whose write
// context is equivalent to a node's write context is allowed to modify that
// node. A tree whose write context does not match a node's is not allowed to
// modify it, and must create a new, writable copy (IE: it's a Clone).
//
// refs counts the references to the context: the tree whose cow field points
// at it plus every live node whose cow field points at it. A tree family keeps
// three contexts alive (the shared original and one per live tree); a context
// is freed once its last reference is dropped.
//
// (The original's `refs` and `allocator` fields map onto the `Rc` strong count
// and Rust's ownership respectively.) Context identity is `Rc::ptr_eq`.
//
// (The original's `refs` and `allocator` fields map onto the `Rc` strong count
// and Rust's ownership respectively.) Context identity is `Rc::ptr_eq`.
pub struct Copy_On_Write_Context<T> {
    pub freelist: Free_List_Ref<T>,
    pub less: Less<T>,
}

pub type Cow_Ref<T> = Rc<Copy_On_Write_Context<T>>;

// Free_List represents a free list of btree nodes. By default each BTree has
// its own Free_List, but multiple BTrees can share the same Free_List, in
// particular when they're created with btree_clone.
// Two Btrees using the same freelist are safe for concurrent write access.
//
// refs counts the number of live BTree owners of this free list. A free list
// created by btree_new starts with one reference; btree_clone adds one. The
// free list is destroyed once its last owner calls btree_destroy.
//
// (The original guards the list with a mutex so trees sharing it may be written
// concurrently; `Rc<RefCell>` is single-thread, see the note on BTree. `refs`
// maps onto the `Rc` strong count. `max` is the capacity the original gave the
// backing array: the list never grows beyond it.)
pub struct Free_List<T> {
    pub freelist: RefCell<Vec<Node_Ref<T>>>,
    pub max: usize,
}

pub type Free_List_Ref<T> = Rc<Free_List<T>>;

// BTree is a generic implementation of a B-Tree.
//
// BTree stores items of type T in an ordered structure, allowing easy
// insertion, removal, and iteration.
//
// Write operations are not safe for concurrent mutation by multiple
// threads, but Read operations are.
//
// (Rust note: the Rc/RefCell representation is single-thread, so both of the
// concurrency properties the original offers are narrowed to the same
// thread. The original tests do not spawn threads.)
pub struct BTree<T> {
    pub degree: isize,
    pub length: isize,
    pub root: Option<Node_Ref<T>>,
    // Option so btree_destroy can take the tree's context handle out.
    pub cow: Option<Cow_Ref<T>>,
    pub owns_freelist: bool,
}

pub type BTree_Ref<T> = Rc<RefCell<BTree<T>>>;

// ---------------------------------------------------------------------------
// Slice helpers for the items/children arrays stored in a node.
// ---------------------------------------------------------------------------

// slice_insert_at inserts a value into the given index, pushing all subsequent
// values forward.
//
// (The original appends a zero placeholder and shift-copies; Vec::insert is the
// same net operation without the transient slot.)
fn slice_insert_at<T>(s: &mut Vec<T>, index: usize, item: T) {
    s.insert(index, item)
}

// slice_remove_at removes a value at a given index, pulling all subsequent
// values back.
fn slice_remove_at<T>(s: &mut Vec<T>, index: usize) -> T {
    s.remove(index)
}

// slice_pop removes and returns the last element in the list.
fn slice_pop<T>(s: &mut Vec<T>) -> T {
    s.pop().expect("slice_pop on empty slice")
}

// slice_truncate truncates this instance at index so that it contains only the
// first index items. index must be less than or equal to length.
//
// (The original zeroes each dropped element before resizing — GC hygiene; Rust drops.)
fn slice_truncate<T>(s: &mut Vec<T>, index: usize) {
    s.drain(index..);
}

// slice_find returns the index where the given item should be inserted into
// this list. 'found' is true if the item already exists in the list at the
// given index.
fn slice_find<T>(s: &[T], item: &T, less: &Less<T>) -> (usize, bool) {
    let (mut lo, mut hi) = (0usize, s.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if less(item, &s[mid]) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    if lo > 0 && !less(&s[lo - 1], item) {
        return (lo - 1, true);
    }
    (lo, false)
}

// slice_copy_cap copies src into dst, growing dst's backing array if needed.
//
// (The original resizes in place when capacity suffices; Vec keeps capacity
// through clear, so the extend below behaves identically.)
fn slice_copy_cap<T: Clone>(dst: &mut Vec<T>, src: &[T]) {
    dst.clear();
    dst.extend(src.iter().cloned());
}

// ---------------------------------------------------------------------------
// Free list.
// ---------------------------------------------------------------------------

// free_list_new creates a new free list. size is the maximum size of the
// returned free list.
//
// (The original allocates a fresh free list with refs == 1 and a backing
// array of capacity `size` on its own allocator. The initial owner reference
// is the returned Rc handle.)
pub fn free_list_new<T>(size: usize) -> Free_List_Ref<T> {
    Rc::new(Free_List {
        freelist: RefCell::new(Vec::new()),
        max: size,
    })
}

// free_list_ref / free_list_unref add and drop an owner reference to the free
// list (used when a clone starts sharing a tree's free list). With `Rc` this
// is a handle clone / handle drop at the call sites.

// free_list_new_node returns a node, reusing one from the free list if
// possible. The returned node has refs == 0 and its cow cleared; the caller is
// responsible for establishing a reference to it.
//
// (The original takes a mutex around this; Rc<RefCell> is single-thread.)
pub fn free_list_new_node<T>(f: &Free_List_Ref<T>) -> Node_Ref<T> {
    let mut fl = f.freelist.borrow_mut();
    let index: isize = fl.len() as isize - 1;
    if index < 0 {
        drop(fl);
        // n := new(Node(T)); n.items.allocator / n.children.allocator — Vec
        // owns its backing storage.
        return Node_Ref::new();
    }
    // f.freelist[index] = nil; pop(&f.freelist) — the slot is nilled and the
    // node handle moves to the caller.
    fl.pop().expect("free list node slot")
}

// free_list_free_node adds the given node to the list, returning true if it
// was added and false if it was discarded.
pub fn free_list_free_node<T>(f: &Free_List_Ref<T>, n: Node_Ref<T>) -> bool {
    // len(f.freelist) < cap(f.freelist) — cap is `max`.
    if f.freelist.borrow().len() < f.max {
        f.freelist.borrow_mut().push(n);
        return true;
    }
    false
}

// free_list_destroy releases all nodes still held by the free list and the
// free list itself. The free list must not be shared with any other BTree and
// must not be in use when this is called.
//
// (The original deletes each node's arrays and frees it; Rust drops the node
// handles, releasing memory when the last Rc goes. The list itself dies with
// the caller's handle.)
pub fn free_list_destroy<T>(f: &Free_List_Ref<T>) {
    let _ = f.freelist.borrow_mut().drain(..);
}

// ---------------------------------------------------------------------------
// Node reference counting and recycling.
// ---------------------------------------------------------------------------

// node_ref adds a reference to the node.
pub fn node_ref<T>(n: &Node_Ref<T>) {
    let r = n.0.borrow().refs.get();
    n.0.borrow().refs.set(r + 1);
}

// node_unref drops a reference to the node, recycling it once the last
// reference is gone.
pub fn node_unref<T>(n: &Node_Ref<T>, fl: &Free_List_Ref<T>) {
    let r = n.0.borrow().refs.get() - 1;
    if r == 0 {
        node_free(n, fl);
    } else {
        n.0.borrow().refs.set(r);
    }
}

// node_free releases the subtree rooted at n: it drops the reference to every
// child (recursively reclaiming them) and then recycles n itself.
fn node_free<T>(n: &Node_Ref<T>, fl: &Free_List_Ref<T>) {
    let cow: Option<Cow_Ref<T>> = n.0.borrow().cow.clone(); // cow := n.cow
    {
        // for child in n.children { node_unref(child, fl) } … then
        // slice_truncate(&n.children, 0): the child slots release their
        // references below and the slot vector is emptied.
        let children = std::mem::take(&mut n.0.borrow_mut().children);
        for child in &children {
            node_unref(child, fl);
        }
        drop(children);
    }
    {
        let mut nb = n.0.borrow_mut();
        slice_truncate(&mut nb.items, 0); // slice_truncate(&n.items, 0)
        nb.cow = None; // n.cow = nil
        nb.refs.set(0); // n.refs = 0
    }
    if !free_list_free_node(fl, n.clone()) {
        // delete(n.items); delete(n.children); free(n) — the node's memory is
        // released when the last Rc handle (the caller's) drops instead.
    }
    drop(cow); // cow_unref(cow): the node's context reference is released
}

// cow_ref adds a reference to the copy-on-write context, and cow_unref drops
// one — with `Rc` these are handle clone / handle drop at the call sites.

// copy_on_write_new_node allocates a node that is owned by the given context.
// The returned node has refs == 0.
fn copy_on_write_new_node<T>(c: &Cow_Ref<T>) -> Node_Ref<T> {
    let n = free_list_new_node(&c.freelist);
    // n.cow = c; cow_ref(c) — the node holds a context handle.
    n.0.borrow_mut().cow = Some(c.clone());
    n
}

// root_set points t's root at n, maintaining reference counts. If n is nil the
// tree becomes empty.
pub fn root_set<T>(t: &BTree_Ref<T>, n: Option<Node_Ref<T>>) {
    let same = {
        let tb = t.borrow();
        match (&n, &tb.root) {
            (Some(a), Some(b)) => Rc::ptr_eq(&a.0, &b.0),
            (None, None) => true,
            _ => false,
        }
    };
    if same {
        return;
    }
    let old = t.borrow_mut().root.take(); // old := t.root; t.root = n
    t.borrow_mut().root = n.clone();
    if let Some(ref nn) = n {
        node_ref(nn); // if n != nil { node_ref(n) }
    }
    if let Some(old) = old {
        let fl = t.borrow().cow.as_ref().expect("tree cow").freelist.clone();
        node_unref(&old, &fl); // node_unref(old, t.cow.freelist)
    }
}

// ---------------------------------------------------------------------------
// Node operations.
// ---------------------------------------------------------------------------

// node_mutable_for returns a writable copy of n owned by cow, or n itself if n
// is already owned by cow.
fn node_mutable_for<T: Clone>(n: &Node_Ref<T>, cow: &Cow_Ref<T>) -> Node_Ref<T> {
    {
        let nb = n.0.borrow();
        // if n.cow == cow
        if nb.cow.as_ref().map_or(false, |c| Rc::ptr_eq(c, cow)) {
            return n.clone();
        }
    }
    let out = copy_on_write_new_node(cow);
    {
        // slice_copy_cap(&out.items, n.items, …)
        // slice_copy_cap(&out.children, n.children, …)
        let src = n.0.borrow();
        let mut dst = out.0.borrow_mut();
        slice_copy_cap(&mut dst.items, &src.items);
        slice_copy_cap(&mut dst.children, &src.children);
    }
    {
        // for c in out.children { node_ref(c) }
        let dst = out.0.borrow();
        for c in &dst.children {
            node_ref(c);
        }
    }
    out
}

// node_mutable_child returns a writable child at index i, installing it into
// the children array of n.
fn node_mutable_child<T: Clone>(n: &Node_Ref<T>, i: usize) -> Node_Ref<T> {
    let old = n.0.borrow().children[i].clone(); // old := n.children[i]
    let cow: Cow_Ref<T> = n.0.borrow().cow.as_ref().expect("node cow").clone();
    let c = node_mutable_for(&old, &cow);
    // if c != old
    if !Rc::ptr_eq(&c.0, &old.0) {
        n.0.borrow_mut().children[i] = c.clone(); // n.children[i] = c
        node_ref(&c);
        let fl = cow.freelist.clone();
        node_unref(&old, &fl); // node_unref(old, n.cow.freelist)
    }
    c
}

// node_split splits the given node at the given index. The current node
// shrinks, and this function returns the item that existed at that index and a
// new node containing all items/children after it.
fn node_split<T: Clone>(n: &Node_Ref<T>, i: usize) -> (T, Node_Ref<T>) {
    let cow: Cow_Ref<T> = n.0.borrow().cow.as_ref().expect("node cow").clone();
    let next = copy_on_write_new_node(&cow);
    let item;
    {
        let mut nb = n.0.borrow_mut();
        item = nb.items.remove(i); // item := n.items[i]
                                   // append(&next.items, ..n.items[i + 1:]); slice_truncate(&n.items, i) —
                                   // the tail items move into next.
        next.0.borrow_mut().items.extend(nb.items.drain(i..));
        if !nb.children.is_empty() {
            // append(&next.children, ..n.children[i + 1:])
            // slice_truncate(&n.children, i + 1) — the child slots move; their
            // reference counts stay as they were (pointer move, not copy).
            next.0
                .borrow_mut()
                .children
                .extend(nb.children.drain(i + 1..));
        }
    }
    (item, next)
}

// node_maybe_split_child checks if a child should be split, and if so splits
// it. Returns whether or not a split occurred.
fn node_maybe_split_child<T: Clone>(n: &Node_Ref<T>, i: usize, max_items: isize) -> bool {
    // if len(n.children[i].items) < max_items { return false }
    let should_split = {
        let c = n.0.borrow().children[i].clone();
        let big_enough = (c.0.borrow().items.len() as isize) >= max_items;
        big_enough
    };
    if !should_split {
        return false;
    }
    let first = node_mutable_child(n, i);
    let (item, second) = node_split(&first, (max_items / 2) as usize);
    slice_insert_at(&mut n.0.borrow_mut().items, i, item);
    slice_insert_at(&mut n.0.borrow_mut().children, i + 1, second.clone());
    node_ref(&second);
    true
}

// node_insert inserts an item into the subtree rooted at this node, making sure
// no nodes in the subtree exceed max_items items. Should an equivalent item be
// found/replaced by insert, it will be returned.
fn node_insert<T: Clone + Default>(n: &Node_Ref<T>, item: T, max_items: isize) -> (T, bool) {
    let less: Less<T> = n.0.borrow().cow.as_ref().expect("node cow").less.clone();
    // i, found := slice_find(n.items, item, n.cow.less)
    let (mut i, found) = {
        let nb = n.0.borrow();
        slice_find(&nb.items, &item, &less)
    };
    if found {
        let out = n.0.borrow().items[i].clone(); // out := n.items[i]
        n.0.borrow_mut().items[i] = item; // n.items[i] = item
        return (out, true);
    }
    if n.0.borrow().children.is_empty() {
        slice_insert_at(&mut n.0.borrow_mut().items, i, item);
        return (T::default(), false);
    }
    if node_maybe_split_child(n, i, max_items) {
        let in_tree = n.0.borrow().items[i].clone(); // in_tree := n.items[i]
        if less(&item, &in_tree) {
            // no change, we want the first split node
        } else if less(&in_tree, &item) {
            i += 1; // we want the second split node
        } else {
            let out = n.0.borrow().items[i].clone();
            n.0.borrow_mut().items[i] = item;
            return (out, true);
        }
    }
    let child = node_mutable_child(n, i);
    node_insert(&child, item, max_items)
}

// node_get finds the given key in the subtree and returns it.
fn node_get<T: Clone + Default>(n: &Node_Ref<T>, key: &T) -> (T, bool) {
    let less: Less<T> = n.0.borrow().cow.as_ref().expect("node cow").less.clone();
    let (i, found) = {
        let nb = n.0.borrow();
        slice_find(&nb.items, key, &less)
    };
    if found {
        return (n.0.borrow().items[i].clone(), true);
    }
    let child = {
        let nb = n.0.borrow();
        if nb.children.is_empty() {
            None
        } else {
            Some(nb.children[i].clone())
        }
    };
    if let Some(ref c) = child {
        return node_get(c, key);
    }
    (T::default(), false)
}

// node_min returns the first item in the subtree.
fn node_min<T: Clone + Default>(n: Option<&Node_Ref<T>>) -> (T, bool) {
    let n = match n {
        None => return (T::default(), false), // if c == nil
        Some(r) => r.clone(),
    };
    let mut c = n;
    loop {
        let next = {
            let cb = c.0.borrow();
            if cb.children.is_empty() {
                None
            } else {
                Some(cb.children[0].clone()) // c = c.children[0]
            }
        };
        match next {
            Some(ch) => c = ch,
            None => break,
        }
    }
    let (empty, first) = {
        let cb = c.0.borrow();
        let first = cb.items.is_empty();
        let v = if first {
            T::default()
        } else {
            cb.items[0].clone()
        };
        (first, v)
    };
    if empty {
        return (T::default(), false);
    }
    (first, true)
}

// node_max returns the last item in the subtree.
fn node_max<T: Clone + Default>(n: Option<&Node_Ref<T>>) -> (T, bool) {
    let n = match n {
        None => return (T::default(), false), // if c == nil
        Some(r) => r.clone(),
    };
    let mut c = n;
    loop {
        let next = {
            let cb = c.0.borrow();
            if cb.children.is_empty() {
                None
            } else {
                Some(cb.children[cb.children.len() - 1].clone())
            }
        };
        match next {
            Some(ch) => c = ch,
            None => break,
        }
    }
    let (empty, last) = {
        let cb = c.0.borrow();
        let empty = cb.items.is_empty();
        let last = cb.items[cb.items.len() - 1].clone();
        (empty, last)
    };
    if empty {
        return (T::default(), false);
    }
    (last, true)
}

// node_remove removes an item from the subtree rooted at this node.
fn node_remove<T: Clone + Default>(
    n: &Node_Ref<T>,
    item: &T,
    min_items: isize,
    typ: To_Remove,
) -> (T, bool) {
    #[allow(unused_assignments)] // mirrors the original's `i` / `found` decls
    let mut i: usize = 0;
    let mut found: bool = false;
    match typ {
        To_Remove::Max => {
            if n.0.borrow().children.is_empty() {
                return (slice_pop(&mut n.0.borrow_mut().items), true);
            }
            i = n.0.borrow().items.len();
        }
        To_Remove::Min => {
            if n.0.borrow().children.is_empty() {
                return (slice_remove_at(&mut n.0.borrow_mut().items, 0), true);
            }
            i = 0;
        }
        To_Remove::Item => {
            let less: Less<T> = n.0.borrow().cow.as_ref().expect("node cow").less.clone();
            let (ii, ff) = {
                let nb = n.0.borrow();
                slice_find(&nb.items, item, &less)
            };
            i = ii;
            found = ff;
            if n.0.borrow().children.is_empty() {
                if found {
                    return (slice_remove_at(&mut n.0.borrow_mut().items, i), true);
                }
                return (T::default(), false);
            }
        }
    }
    // If we get to here, we have children.
    let grow = {
        let c = n.0.borrow().children[i].clone();
        // if len(n.children[i].items) <= min_items
        let small = (c.0.borrow().items.len() as isize) <= min_items;
        small
    };
    if grow {
        return node_grow_child_and_remove(n, i, item, min_items, typ);
    }
    let child = node_mutable_child(n, i);
    // Either we had enough items to begin with, or we've done some
    // merging/stealing, because we've got enough now and we're ready to return
    // stuff.
    if found {
        // The item exists at index 'i', and the child we've selected can give
        // us a predecessor, since if we've gotten here it's got > min_items
        // items in it.
        let out = n.0.borrow().items[i].clone();
        // We use our special-case 'remove' call with typ=.Max to pull the
        // predecessor of item i (the rightmost leaf of our immediate left
        // child) and set it into where we pulled the item from.
        // n.items[i], _ = node_remove(child, T{}, min_items, .Max)
        let (pred, _) = node_remove(&child, &T::default(), min_items, To_Remove::Max);
        n.0.borrow_mut().items[i] = pred;
        return (out, true);
    }
    // Final recursive call. Once we're here, we know that the item isn't in
    // this node and that the child is big enough to remove from.
    node_remove(&child, item, min_items, typ)
}

// node_grow_child_and_remove grows child 'i' to make sure it's possible to
// remove an item from it while keeping it at min_items, then calls remove to
// actually remove it.
//
// Most documentation says we have to do two sets of special casing:
//   1) item is in this node
//   2) item is in child
// In both cases, we need to handle the two subcases:
//   A) node has enough values that it can spare one
//   B) node doesn't have enough values
// For the latter, we have to check:
//   a) left sibling has node to spare
//   b) right sibling has node to spare
//   c) we must merge
// To simplify our code here, we handle cases #1 and #2 the same:
// If a node doesn't have enough items, we make sure it does (using a,b,c).
// We then simply redo our remove call, and the second time (regardless of
// whether we're in case 1 or 2), we'll have enough items and can guarantee
// that we hit case A.
fn node_grow_child_and_remove<T: Clone + Default>(
    n: &Node_Ref<T>,
    i: usize,
    item: &T,
    min_items: isize,
    typ: To_Remove,
) -> (T, bool) {
    let mut idx = i;
    // if idx > 0 && len(n.children[idx - 1].items) > min_items
    let steal_left = idx > 0 && {
        let c = n.0.borrow().children[idx - 1].clone();
        let fat = (c.0.borrow().items.len() as isize) > min_items;
        fat
    };
    if steal_left {
        // Steal from left child
        let child = node_mutable_child(n, idx);
        let steal_from = node_mutable_child(n, idx - 1);
        {
            let mut cf = child.0.borrow_mut();
            let mut sf = steal_from.0.borrow_mut();
            let stolen_item = slice_pop(&mut sf.items);
            slice_insert_at(&mut cf.items, 0, n.0.borrow().items[idx - 1].clone());
            n.0.borrow_mut().items[idx - 1] = stolen_item;
            if !sf.children.is_empty() {
                // slice_insert_at(&child.children, 0, slice_pop(&steal_from.children))
                // — a child slot moves; its reference count stays.
                let moved = slice_pop(&mut sf.children);
                slice_insert_at(&mut cf.children, 0, moved);
            }
        }
    } else {
        // else if idx < len(n.items) && len(n.children[idx + 1].items) > min_items
        let steal_right = (idx < n.0.borrow().items.len()) && {
            let c = n.0.borrow().children[idx + 1].clone();
            let fat = (c.0.borrow().items.len() as isize) > min_items;
            fat
        };
        if steal_right {
            // steal from right child
            let child = node_mutable_child(n, idx);
            let steal_from = node_mutable_child(n, idx + 1);
            {
                let mut cf = child.0.borrow_mut();
                let mut sf = steal_from.0.borrow_mut();
                let stolen_item = slice_remove_at(&mut sf.items, 0);
                let spare = n.0.borrow().items[idx].clone();
                cf.items.push(spare); // append(&child.items, n.items[idx])
                n.0.borrow_mut().items[idx] = stolen_item;
                if !sf.children.is_empty() {
                    // append(&child.children, slice_remove_at(&steal_from.children, 0))
                    let moved = slice_remove_at(&mut sf.children, 0);
                    cf.children.push(moved);
                }
            }
        } else {
            if idx >= n.0.borrow().items.len() {
                idx -= 1;
            }
            let child = node_mutable_child(n, idx);
            // merge with right child
            let merge_item = n.0.borrow_mut().items.remove(idx);
            // merge_child := slice_remove_at(&n.children, idx + 1)
            let merge_child = n.0.borrow_mut().children.remove(idx + 1);
            {
                let mut cf = child.0.borrow_mut();
                let mc = merge_child.0.borrow();
                cf.items.push(merge_item); // append(&child.items, merge_item)
                                           // append(&child.items, ..merge_child.items[:])
                cf.items.extend(mc.items.iter().cloned());
                // Share merge_child's children into child; merge_child itself
                // is then released below.
                for gc in &mc.children {
                    node_ref(gc); // for gc in merge_child.children { node_ref(gc) }
                }
                // append(&child.children, ..merge_child.children[:])
                cf.children.extend(mc.children.iter().cloned());
            }
            let fl =
                n.0.borrow()
                    .cow
                    .as_ref()
                    .expect("node cow")
                    .freelist
                    .clone();
            node_unref(&merge_child, &fl); // node_unref(merge_child, n.cow.freelist)
        }
    }
    node_remove(n, item, min_items, typ)
}

// node_iterate provides a simple method for iterating over elements in the
// tree.
//
// When ascending, the 'start' should be less than 'stop' and when descending,
// the 'start' should be greater than 'stop'. Setting 'include_start' to true
// will force the iterator to include the first item when it equals 'start',
// thus creating a "greaterOrEqual" or "lessThanEqual" rather than just a
// "greaterThan" or "lessThan" queries.
//
// (Traversal is read-only, so holding a shared borrow on the node across the
// recursive calls is safe.)
fn node_iterate<T: Clone + Default>(
    n: &Node_Ref<T>,
    dir: Direction,
    start: Optional_Item<T>,
    stop: Optional_Item<T>,
    include_start: bool,
    hit_param: bool,
    iter: &mut dyn FnMut(T) -> bool,
) -> (bool, bool) {
    let mut hit = hit_param; // hit := hit_param
    let nb = n.0.borrow();
    let less: Less<T> = nb.cow.as_ref().expect("node cow").less.clone();
    match dir {
        Direction::Ascend => {
            let mut index: usize = 0;
            if start.valid {
                // index, _ = slice_find(n.items, start.item, n.cow.less)
                let (ii, _) = slice_find(&nb.items, &start.item, &less);
                index = ii;
            }
            let mut i = index;
            while i < nb.items.len() {
                if !nb.children.is_empty() {
                    // if hit, ok = node_iterate(n.children[i], …); !ok { return hit, false }
                    let c = nb.children[i].clone();
                    let (h2, ok) = node_iterate(
                        &c,
                        dir,
                        start.clone(),
                        stop.clone(),
                        include_start,
                        hit,
                        iter,
                    );
                    hit = h2;
                    if !ok {
                        return (hit, false);
                    }
                }
                if !include_start && !hit && start.valid && !less(&start.item, &nb.items[i]) {
                    hit = true;
                    i += 1;
                    continue;
                }
                hit = true;
                if stop.valid && !less(&nb.items[i], &stop.item) {
                    return (hit, false);
                }
                if !iter(nb.items[i].clone()) {
                    return (hit, false);
                }
                i += 1;
            }
            if !nb.children.is_empty() {
                // node_iterate(n.children[len(n.children) - 1], …)
                let c = nb.children[nb.children.len() - 1].clone();
                let (h2, ok) = node_iterate(
                    &c,
                    dir,
                    start.clone(),
                    stop.clone(),
                    include_start,
                    hit,
                    iter,
                );
                hit = h2;
                if !ok {
                    return (hit, false);
                }
            }
            (hit, true)
        }
        Direction::Descend => {
            let index: isize = if start.valid {
                let (ii, found) = slice_find(&nb.items, &start.item, &less);
                if found {
                    ii as isize
                } else {
                    // index = index - 1
                    ii as isize - 1
                }
            } else {
                nb.items.len() as isize - 1
            };
            let mut i = index;
            while i >= 0 {
                let ui = i as usize;
                if start.valid && !less(&nb.items[ui], &start.item) {
                    if !include_start || hit || less(&start.item, &nb.items[ui]) {
                        i -= 1;
                        continue;
                    }
                }
                if !nb.children.is_empty() {
                    // node_iterate(n.children[i + 1], …)
                    let c = nb.children[ui + 1].clone();
                    let (h2, ok) = node_iterate(
                        &c,
                        dir,
                        start.clone(),
                        stop.clone(),
                        include_start,
                        hit,
                        iter,
                    );
                    hit = h2;
                    if !ok {
                        return (hit, false);
                    }
                }
                if stop.valid && !less(&stop.item, &nb.items[ui]) {
                    return (hit, false);
                }
                hit = true;
                if !iter(nb.items[ui].clone()) {
                    return (hit, false);
                }
                i -= 1;
            }
            if !nb.children.is_empty() {
                // node_iterate(n.children[0], …)
                let c = nb.children[0].clone();
                let (h2, ok) = node_iterate(
                    &c,
                    dir,
                    start.clone(),
                    stop.clone(),
                    include_start,
                    hit,
                    iter,
                );
                hit = h2;
                if !ok {
                    return (hit, false);
                }
            }
            (hit, true)
        }
    }
}

// ---------------------------------------------------------------------------
// Optional item helpers.
// ---------------------------------------------------------------------------

pub fn optional_item<T>(item: T) -> Optional_Item<T> {
    Optional_Item { item, valid: true }
}

pub fn empty_optional_item<T: Default>() -> Optional_Item<T> {
    Optional_Item {
        item: T::default(),
        valid: false,
    }
}

// ---------------------------------------------------------------------------
// BTree operations.
// ---------------------------------------------------------------------------

// btree_max_items returns the max number of items to allow per node.
pub fn btree_max_items<T>(t: &BTree_Ref<T>) -> isize {
    t.borrow().degree * 2 - 1
}

// btree_min_items returns the min number of items to allow per node (ignored
// for the root node).
pub fn btree_min_items<T>(t: &BTree_Ref<T>) -> isize {
    t.borrow().degree - 1
}

// btree_new creates a new B-Tree with the given degree.
//
// btree_new(2), for example, will create a 2-3-4 tree (each node contains 1-3
// items and 2-4 children).
//
// The passed-in less procedure determines how objects of type T are ordered.
pub fn btree_new<T: Clone + Default>(degree: isize, less: Less<T>) -> BTree_Ref<T> {
    let fl = free_list_new::<T>(Default_Free_List_Size);
    let t = btree_new_with_free_list(degree, less, fl);
    t.borrow_mut().owns_freelist = true;
    t
}

// btree_new_ordered creates a new B-Tree for types that support the '<'
// operator (such as integers, floats and strings).
pub fn btree_new_ordered<T: Clone + Default + PartialOrd>(degree: isize) -> BTree_Ref<T> {
    let less: Less<T> = Rc::new(|a: &T, b: &T| a < b);
    btree_new(degree, less)
}

// btree_new_with_free_list creates a new B-Tree that uses the given node free
// list. The free list must be destroyed with free_list_destroy once the tree
// (and any clones) are done with it; btree_destroy will not destroy it.
pub fn btree_new_with_free_list<T: Clone + Default>(
    degree: isize,
    less: Less<T>,
    f: Free_List_Ref<T>,
) -> BTree_Ref<T> {
    if degree <= 1 {
        panic!("bad degree");
    }
    let cow: Cow_Ref<T> = Rc::new(Copy_On_Write_Context { freelist: f, less });
    Rc::new(RefCell::new(BTree {
        degree,
        length: 0,
        root: None,
        cow: Some(cow),
        owns_freelist: false,
    }))
}

// btree_destroy releases the tree and all of its remaining nodes. A tree
// created with btree_new takes its free list down with it; a tree created with
// btree_new_with_free_list keeps its free list (destroy that separately). Trees
// that share nodes through btree_clone are safe to destroy in any order: nodes
// are reference counted and only reclaimed once every referencing tree has
// released them.
//
// (The tree struct itself is released when the caller's BTree_Ref handle
// drops — Rust's stand-in for free(t, t.allocator).)
pub fn btree_destroy<T: Clone + Default>(t: &BTree_Ref<T>) {
    btree_clear(t, true);
    // if t.owns_freelist { free_list_unref(t.cow.freelist) } and
    // cow_unref(t.cow): both references live in the context handle inside the
    // tree; taking and dropping it releases them (and, through the context,
    // the free-list owner reference the tree held).
    let cow = t.borrow_mut().cow.take();
    drop(cow);
}

// btree_clone clones the btree, lazily. btree_clone should not be called
// concurrently, but the original tree (t) and the new tree (t2) can be used
// concurrently once the call completes.
//
// The internal tree structure of t is marked read-only and shared between t
// and t2. Writes to both t and t2 use copy-on-write logic, creating new nodes
// whenever one of t's original nodes would have been modified. Read operations
// should have no performance degradation.
//
// The clone and the original share one free list, and shared nodes are
// reference counted so they are only reclaimed once every referencing tree has
// released them.
pub fn btree_clone<T: Clone + Default>(t: &BTree_Ref<T>) -> BTree_Ref<T> {
    let (t_cow, t_root, t_degree, t_length) = {
        let tb = t.borrow();
        (
            tb.cow.clone().expect("tree cow"),
            tb.root.clone(),
            tb.degree,
            tb.length,
        )
    };
    // Create two entirely new copy-on-write contexts. Both share t's free
    // list. The original nodes keep the old context, so neither tree can
    // modify them in place.
    let new_cow: Cow_Ref<T> = Rc::new(Copy_On_Write_Context {
        freelist: t_cow.freelist.clone(),
        less: t_cow.less.clone(),
    });
    let out_cow: Cow_Ref<T> = Rc::new(Copy_On_Write_Context {
        freelist: t_cow.freelist.clone(),
        less: t_cow.less.clone(),
    });

    // out := new(BTree(T)); out.degree/length/root from t; out.cow = out_cow;
    // out.owns_freelist = true. (root shares the node; node_ref comes below.)
    let out: BTree_Ref<T> = Rc::new(RefCell::new(BTree {
        degree: t_degree,
        length: t_length,
        root: t_root.clone(),
        cow: Some(out_cow.clone()),
        owns_freelist: true,
    }));

    // old_cow := t.cow; t.cow = new_cow; cow_ref(new_cow); cow_ref(out_cow);
    // free_list_ref(t.cow.freelist); cow_unref(old_cow).
    //
    // With Rc: assigning the tree's context drops the old handle, the local
    // t_cow still pins it until dropped (cow_unref), and every context holds a
    // free-list handle (free_list_ref per share).
    t.borrow_mut().cow = Some(new_cow);
    drop(t_cow);

    if let Some(ref r) = t_root {
        node_ref(r); // if out.root != nil { node_ref(out.root) }
    }
    out
}

// btree_replace_or_insert adds the given item to the tree. If an item in the
// tree already equals the given one, it is removed from the tree and returned,
// and the second return value is true. Otherwise, (zero_value, false).
pub fn btree_replace_or_insert<T: Clone + Default>(t: &BTree_Ref<T>, item: T) -> (T, bool) {
    if t.borrow().root.is_none() {
        // t.root == nil
        let cow = t.borrow().cow.clone().expect("tree cow");
        let n = copy_on_write_new_node(&cow);
        n.0.borrow_mut().items.push(item); // append(&n.items, item)
        root_set(t, Some(n));
        t.borrow_mut().length += 1;
        return (T::default(), false);
    }
    {
        let root = t.borrow().root.clone().expect("tree root");
        let cow = t.borrow().cow.clone().expect("tree cow");
        let r = node_mutable_for(&root, &cow);
        root_set(t, Some(r)); // root_set(t, node_mutable_for(t.root, t.cow))
    }
    let max = btree_max_items(t);
    let needs_split = {
        let root = t.borrow().root.clone().expect("tree root");
        let full = (root.0.borrow().items.len() as isize) >= max;
        full
    };
    if needs_split {
        let root = t.borrow().root.clone().expect("tree root");
        // item2, second := node_split(t.root, btree_max_items(t) / 2)
        let (item2, second) = node_split(&root, (max / 2) as usize);
        let oldroot = t.borrow().root.clone().expect("tree root");
        let cow = t.borrow().cow.clone().expect("tree cow");
        let newroot = copy_on_write_new_node(&cow);
        newroot.0.borrow_mut().items.push(item2); // append(&newroot.items, item2)
        newroot.0.borrow_mut().children.push(oldroot.clone()); // append(&newroot.children, oldroot)
        node_ref(&oldroot); // node_ref(oldroot)
        newroot.0.borrow_mut().children.push(second.clone()); // append(&newroot.children, second)
        node_ref(&second); // node_ref(second)
        root_set(t, Some(newroot));
    }
    let root = t.borrow().root.clone().expect("tree root");
    let (out, outb) = node_insert(&root, item, btree_max_items(t));
    if !outb {
        t.borrow_mut().length += 1;
    }
    (out, outb)
}

// btree_delete removes an item equal to the passed in item from the tree,
// returning it. If no such item exists, returns (zero_value, false).
pub fn btree_delete<T: Clone + Default>(t: &BTree_Ref<T>, item: T) -> (T, bool) {
    btree_delete_item(t, &item, To_Remove::Item)
}

// btree_delete_min removes the smallest item in the tree and returns it.
// If no such item exists, returns (zero_value, false).
pub fn btree_delete_min<T: Clone + Default>(t: &BTree_Ref<T>) -> (T, bool) {
    btree_delete_item(t, &T::default(), To_Remove::Min)
}

// btree_delete_max removes the largest item in the tree and returns it.
// If no such item exists, returns (zero_value, false).
pub fn btree_delete_max<T: Clone + Default>(t: &BTree_Ref<T>) -> (T, bool) {
    btree_delete_item(t, &T::default(), To_Remove::Max)
}

fn btree_delete_item<T: Clone + Default>(t: &BTree_Ref<T>, item: &T, typ: To_Remove) -> (T, bool) {
    // if t.root == nil || len(t.root.items) == 0
    let empty = match t.borrow().root.clone() {
        None => true,
        Some(ref r) => r.0.borrow().items.is_empty(),
    };
    if empty {
        return (T::default(), false);
    }
    {
        let root = t.borrow().root.clone().expect("tree root");
        let cow = t.borrow().cow.clone().expect("tree cow");
        let r = node_mutable_for(&root, &cow);
        root_set(t, Some(r)); // root_set(t, node_mutable_for(t.root, t.cow))
    }
    let root = t.borrow().root.clone().expect("tree root");
    let (out, outb) = node_remove(&root, item, btree_min_items(t), typ);
    {
        let root = t.borrow().root.clone().expect("tree root");
        let collapse = {
            let rb = root.0.borrow();
            rb.items.is_empty() && !rb.children.is_empty()
        };
        if collapse {
            // root_set(t, t.root.children[0])
            let first = root.0.borrow().children[0].clone();
            root_set(t, Some(first));
        }
    }
    if outb {
        t.borrow_mut().length -= 1;
    }
    (out, outb)
}

// btree_ascend_range calls the iterator for every value in the tree within the
// range [greater_or_equal, less_than), until iterator returns false.
pub fn btree_ascend_range<T: Clone + Default>(
    t: &BTree_Ref<T>,
    greater_or_equal: T,
    less_than: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Ascend,
        optional_item(greater_or_equal),
        optional_item(less_than),
        true,
        false,
        &mut iterator,
    );
}

// btree_ascend_less_than calls the iterator for every value in the tree within
// the range [first, pivot), until iterator returns false.
pub fn btree_ascend_less_than<T: Clone + Default>(
    t: &BTree_Ref<T>,
    pivot: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Ascend,
        empty_optional_item(),
        optional_item(pivot),
        false,
        false,
        &mut iterator,
    );
}

// btree_ascend_greater_or_equal calls the iterator for every value in the tree
// within the range [pivot, last], until iterator returns false.
pub fn btree_ascend_greater_or_equal<T: Clone + Default>(
    t: &BTree_Ref<T>,
    pivot: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Ascend,
        optional_item(pivot),
        empty_optional_item(),
        true,
        false,
        &mut iterator,
    );
}

// btree_ascend calls the iterator for every value in the tree within the range
// [first, last], until iterator returns false.
pub fn btree_ascend<T: Clone + Default>(t: &BTree_Ref<T>, mut iterator: impl FnMut(T) -> bool) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Ascend,
        empty_optional_item(),
        empty_optional_item(),
        false,
        false,
        &mut iterator,
    );
}

// btree_descend_range calls the iterator for every value in the tree within
// the range [less_or_equal, greater_than), until iterator returns false.
pub fn btree_descend_range<T: Clone + Default>(
    t: &BTree_Ref<T>,
    less_or_equal: T,
    greater_than: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Descend,
        optional_item(less_or_equal),
        optional_item(greater_than),
        true,
        false,
        &mut iterator,
    );
}

// btree_descend_less_or_equal calls the iterator for every value in the tree
// within the range [pivot, first], until iterator returns false.
pub fn btree_descend_less_or_equal<T: Clone + Default>(
    t: &BTree_Ref<T>,
    pivot: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Descend,
        optional_item(pivot),
        empty_optional_item(),
        true,
        false,
        &mut iterator,
    );
}

// btree_descend_greater_than calls the iterator for every value in the tree
// within the range [last, pivot), until iterator returns false.
pub fn btree_descend_greater_than<T: Clone + Default>(
    t: &BTree_Ref<T>,
    pivot: T,
    mut iterator: impl FnMut(T) -> bool,
) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Descend,
        empty_optional_item(),
        optional_item(pivot),
        false,
        false,
        &mut iterator,
    );
}

// btree_descend calls the iterator for every value in the tree within the
// range [last, first], until iterator returns false.
pub fn btree_descend<T: Clone + Default>(t: &BTree_Ref<T>, mut iterator: impl FnMut(T) -> bool) {
    if t.borrow().root.is_none() {
        return;
    }
    let root = t.borrow().root.clone().expect("tree root");
    node_iterate(
        &root,
        Direction::Descend,
        empty_optional_item(),
        empty_optional_item(),
        false,
        false,
        &mut iterator,
    );
}

// btree_get looks for the key item in the tree, returning it. It returns
// (zero_value, false) if unable to find that item.
pub fn btree_get<T: Clone + Default>(t: &BTree_Ref<T>, key: T) -> (T, bool) {
    let root = t.borrow().root.clone();
    match root {
        None => (T::default(), false), // if t.root == nil
        Some(ref r) => node_get(r, &key),
    }
}

// btree_min returns the smallest item in the tree, or (zero_value, false) if
// the tree is empty.
pub fn btree_min<T: Clone + Default>(t: &BTree_Ref<T>) -> (T, bool) {
    let root = t.borrow().root.clone();
    node_min(root.as_ref())
}

// btree_max returns the largest item in the tree, or (zero_value, false) if
// the tree is empty.
pub fn btree_max<T: Clone + Default>(t: &BTree_Ref<T>) -> (T, bool) {
    let root = t.borrow().root.clone();
    node_max(root.as_ref())
}

// btree_has returns true if the given key is in the tree.
pub fn btree_has<T: Clone + Default>(t: &BTree_Ref<T>, key: T) -> bool {
    let (_, ok) = btree_get(t, key); // _, ok := btree_get(t, key)
    ok
}

// btree_len returns the number of items currently in the tree.
pub fn btree_len<T>(t: &BTree_Ref<T>) -> isize {
    t.borrow().length
}

// btree_clear removes all items from the btree. In the original, unlike in the
// Go original from github.com/google/btree, owned nodes are recycled into the
// free list (or freed when it is full), and nodes still shared with a clone of
// the tree are left for that clone to release through the reference count.
pub fn btree_clear<T: Clone + Default>(t: &BTree_Ref<T>, add_nodes_to_freelist: bool) {
    let _ = add_nodes_to_freelist; // unused in the original body too
    root_set(t, None);
    t.borrow_mut().length = 0;
}
