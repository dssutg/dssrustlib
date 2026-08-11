// Package btree implements in-memory B-Trees of arbitrary degree.
//
// btree implements an in-memory B-Tree for use as an ordered data structure.
// It is not meant for persistent storage solutions.
//
// It has a flatter structure than an equivalent red-black or other binary tree,
// which in some cases yields better memory usage and/or performance.
//
// This is an Odin port of the generic BTreeG implementation from
// github.com/google/btree. Only the generic variant is ported; the
// non-generic Item-interface version is not.
//
// Since Odin does not have a garbage collector, memory is managed
// explicitly:
//
//   - Nodes are reclaimed through a per-tree free list.
//   - Each node carries a reference count. A node is recycled (or freed) as
//     soon as the last reference to it is dropped. This makes the lazy
//     copy-on-write clone in btree_clone safe: a node shared between a tree
//     and its clones is only reclaimed once every referencing tree has
//     released it.
//   - Use btree_destroy to tear a tree down, and free_list_destroy to tear
//     down a free list created with free_list_new.
package btree

import "core:mem"
import "core:sync"

// Default_Free_List_Size is the default size of the free list created by
// btree_new.
Default_Free_List_Size :: 32

// Direction selects in-order (ascend) or reverse-order (descend) iteration.
Direction :: enum int {
	Descend = -1,
	Ascend  = +1,
}

// To_Remove details what item to remove in a node remove call.
To_Remove :: enum {
	Item, // removes the given item
	Min,  // removes the smallest item in the subtree
	Max,  // removes the largest item in the subtree
}

// Optional_Item wraps a value of type T, distinguishing a missing value from a
// valid zero value. It is used to represent optional range bounds during
// iteration.
Optional_Item :: struct($T: typeid) {
	item:  T,
	valid: bool,
}

// Node is an internal node in a tree.
//
// It must at all times maintain the invariant that either
//   - len(children) == 0, len(items) unconstrained
//   - len(children) == len(items) + 1
//
// refs counts the number of live references to the node (the tree root slot
// plus every parent child slot). When it reaches zero the node is recycled.
Node :: struct($T: typeid) {
	items:    [dynamic]T,
	children: [dynamic]^Node(T),
	cow:      ^Copy_On_Write_Context(T),
	refs:     int,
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
Copy_On_Write_Context :: struct($T: typeid) {
	freelist:  ^Free_List(T),
	less:      proc(a, b: T) -> bool,
	refs:      int,
	allocator: mem.Allocator,
}

// Free_List represents a free list of btree nodes. By default each BTree has
// its own Free_List, but multiple BTrees can share the same Free_List, in
// particular when they're created with btree_clone.
// Two Btrees using the same freelist are safe for concurrent write access.
//
// refs counts the number of live BTree owners of this free list. A free list
// created by btree_new starts with one reference; btree_clone adds one. The
// free list is destroyed once its last owner calls btree_destroy.
Free_List :: struct($T: typeid) {
	mu:        sync.Mutex,
	freelist:  [dynamic]^Node(T),
	allocator: mem.Allocator,
	refs:      int,
}

// BTree is a generic implementation of a B-Tree.
//
// BTree stores items of type T in an ordered structure, allowing easy
// insertion, removal, and iteration.
//
// Write operations are not safe for concurrent mutation by multiple
// threads, but Read operations are.
BTree :: struct($T: typeid) {
	degree:        int,
	length:        int,
	root:          ^Node(T),
	cow:           ^Copy_On_Write_Context(T),
	owns_freelist: bool,
	allocator:     mem.Allocator,
}

// ---------------------------------------------------------------------------
// Slice helpers for the items/children arrays stored in a node.
// ---------------------------------------------------------------------------

// slice_insert_at inserts a value into the given index, pushing all subsequent
// values forward.
slice_insert_at :: proc(s: ^[dynamic]$T, index: int, item: T) {
	append(s, T{})
	if index < len(s) {
		copy(s[index + 1:], s[index:])
	}
	s[index] = item
}

// slice_remove_at removes a value at a given index, pulling all subsequent
// values back.
slice_remove_at :: proc(s: ^[dynamic]$T, index: int) -> T {
	item := s[index]
	copy(s[index:], s[index + 1:])
	s[len(s) - 1] = T{}
	pop(s)
	return item
}

// slice_pop removes and returns the last element in the list.
slice_pop :: proc(s: ^[dynamic]$T) -> T {
	out := s[len(s) - 1]
	s[len(s) - 1] = T{}
	pop(s)
	return out
}

// slice_truncate truncates this instance at index so that it contains only the
// first index items. index must be less than or equal to length.
slice_truncate :: proc(s: ^[dynamic]$T, index: int) {
	for i := index; i < len(s); i += 1 {
		s[i] = T{}
	}
	resize(s, index)
}

// slice_find returns the index where the given item should be inserted into
// this list. 'found' is true if the item already exists in the list at the
// given index.
slice_find :: proc(s: [dynamic]$T, item: T, less: proc(a, b: T) -> bool) -> (index: int, found: bool) {
	lo, hi := 0, len(s)
	for lo < hi {
		mid := (lo + hi) / 2
		if less(item, s[mid]) {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	if lo > 0 && !less(s[lo - 1], item) {
		return lo - 1, true
	}
	return lo, false
}

// slice_copy_cap copies src into dst, growing dst's backing array if needed.
slice_copy_cap :: proc(dst: ^[dynamic]$T, src: [dynamic]T, allocator := context.allocator) {
	if cap(dst) >= len(src) {
		resize(dst, len(src))
	} else {
		delete(dst^)
		dst^ = make([dynamic]T, len(src), cap(src), allocator)
	}
	copy(dst[:], src[:])
}

// ---------------------------------------------------------------------------
// Free list.
// ---------------------------------------------------------------------------

// free_list_new creates a new free list. size is the maximum size of the
// returned free list.
free_list_new :: proc(
	$T: typeid,
	size: int = Default_Free_List_Size,
	allocator := context.allocator,
) -> ^Free_List(T) {
	f := new(Free_List(T), allocator)
	f.allocator = allocator
	f.refs = 1
	f.freelist = make([dynamic]^Node(T), 0, size, allocator)
	return f
}

// free_list_ref adds an owner reference to the free list. Used when a clone
// starts sharing a tree's free list.
free_list_ref :: proc(f: ^Free_List($T)) {
	f.refs += 1
}

// free_list_unref drops an owner reference from the free list, destroying it
// once the last owner releases it.
free_list_unref :: proc(f: ^Free_List($T)) {
	f.refs -= 1
	if f.refs == 0 {
		free_list_destroy(f)
	}
}

// free_list_new_node returns a node, reusing one from the free list if
// possible. The returned node has refs == 0 and its cow cleared; the caller is
// responsible for establishing a reference to it.
free_list_new_node :: proc(f: ^Free_List($T)) -> ^Node(T) {
	sync.lock(&f.mu)
	defer sync.unlock(&f.mu)
	index := len(f.freelist) - 1
	if index < 0 {
		n := new(Node(T), f.allocator)
		n.items.allocator = f.allocator
		n.children.allocator = f.allocator
		return n
	}
	n := f.freelist[index]
	f.freelist[index] = nil
	pop(&f.freelist)
	return n
}

// free_list_free_node adds the given node to the list, returning true if it
// was added and false if it was discarded.
free_list_free_node :: proc(f: ^Free_List($T), n: ^Node(T)) -> bool {
	sync.lock(&f.mu)
	defer sync.unlock(&f.mu)
	if len(f.freelist) < cap(f.freelist) {
		append(&f.freelist, n)
		return true
	}
	return false
}

// free_list_destroy releases all nodes still held by the free list and the
// free list itself. The free list must not be shared with any other BTree and
// must not be in use when this is called.
free_list_destroy :: proc(f: ^Free_List($T)) {
	sync.lock(&f.mu)
	defer sync.unlock(&f.mu)
	for n in f.freelist {
		delete(n.items)
		delete(n.children)
		free(n, f.allocator)
	}
	delete(f.freelist)
	free(f, f.allocator)
}

// ---------------------------------------------------------------------------
// Node reference counting and recycling.
// ---------------------------------------------------------------------------

// node_ref adds a reference to the node.
node_ref :: proc(n: ^Node($T)) {
	n.refs += 1
}

// node_unref drops a reference to the node, recycling it once the last
// reference is gone.
node_unref :: proc(n: ^Node($T), fl: ^Free_List(T)) {
	n.refs -= 1
	if n.refs == 0 {
		node_free(n, fl)
	}
}

// node_free releases the subtree rooted at n: it drops the reference to every
// child (recursively reclaiming them) and then recycles n itself.
node_free :: proc(n: ^Node($T), fl: ^Free_List(T)) {
	cow := n.cow
	for child in n.children {
		node_unref(child, fl)
	}
	slice_truncate(&n.items, 0)
	slice_truncate(&n.children, 0)
	n.cow = nil
	n.refs = 0
	if !free_list_free_node(fl, n) {
		delete(n.items)
		delete(n.children)
		free(n, fl.allocator)
	}
	cow_unref(cow)
}

// cow_ref adds a reference to the copy-on-write context.
cow_ref :: proc(c: ^Copy_On_Write_Context($T)) {
	c.refs += 1
}

// cow_unref drops a reference from the copy-on-write context, freeing it once
// the last reference is gone.
cow_unref :: proc(c: ^Copy_On_Write_Context($T)) {
	c.refs -= 1
	if c.refs == 0 {
		free(c, c.allocator)
	}
}

// copy_on_write_new_node allocates a node that is owned by the given context.
// The returned node has refs == 0.
copy_on_write_new_node :: proc(c: ^Copy_On_Write_Context($T)) -> ^Node(T) {
	n := free_list_new_node(c.freelist)
	n.cow = c
	cow_ref(c)
	return n
}

// root_set points t's root at n, maintaining reference counts. If n is nil the
// tree becomes empty.
root_set :: proc(t: ^BTree($T), n: ^Node(T)) {
	if n == t.root {
		return
	}
	old := t.root
	t.root = n
	if n != nil {
		node_ref(n)
	}
	if old != nil {
		node_unref(old, t.cow.freelist)
	}
}

// ---------------------------------------------------------------------------
// Node operations.
// ---------------------------------------------------------------------------

// node_mutable_for returns a writable copy of n owned by cow, or n itself if n
// is already owned by cow.
node_mutable_for :: proc(n: ^Node($T), cow: ^Copy_On_Write_Context(T)) -> ^Node(T) {
	if n.cow == cow {
		return n
	}
	out := copy_on_write_new_node(cow)
	slice_copy_cap(&out.items, n.items, cow.freelist.allocator)
	slice_copy_cap(&out.children, n.children, cow.freelist.allocator)
	for c in out.children {
		node_ref(c)
	}
	return out
}

// node_mutable_child returns a writable child at index i, installing it into
// the children array of n.
node_mutable_child :: proc(n: ^Node($T), i: int) -> ^Node(T) {
	old := n.children[i]
	c := node_mutable_for(old, n.cow)
	if c != old {
		n.children[i] = c
		node_ref(c)
		node_unref(old, n.cow.freelist)
	}
	return c
}

// node_split splits the given node at the given index. The current node
// shrinks, and this function returns the item that existed at that index and a
// new node containing all items/children after it.
node_split :: proc(n: ^Node($T), i: int) -> (T, ^Node(T)) {
	item := n.items[i]
	next := copy_on_write_new_node(n.cow)
	append(&next.items, ..n.items[i + 1:])
	slice_truncate(&n.items, i)
	if len(n.children) > 0 {
		append(&next.children, ..n.children[i + 1:])
		slice_truncate(&n.children, i + 1)
	}
	return item, next
}

// node_maybe_split_child checks if a child should be split, and if so splits
// it. Returns whether or not a split occurred.
node_maybe_split_child :: proc(n: ^Node($T), i, max_items: int) -> bool {
	if len(n.children[i].items) < max_items {
		return false
	}
	first := node_mutable_child(n, i)
	item, second := node_split(first, max_items / 2)
	slice_insert_at(&n.items, i, item)
	slice_insert_at(&n.children, i + 1, second)
	node_ref(second)
	return true
}

// node_insert inserts an item into the subtree rooted at this node, making sure
// no nodes in the subtree exceed max_items items. Should an equivalent item be
// found/replaced by insert, it will be returned.
node_insert :: proc(n: ^Node($T), item: T, max_items: int) -> (T, bool) {
	i, found := slice_find(n.items, item, n.cow.less)
	if found {
		out := n.items[i]
		n.items[i] = item
		return out, true
	}
	if len(n.children) == 0 {
		slice_insert_at(&n.items, i, item)
		return T{}, false
	}
	if node_maybe_split_child(n, i, max_items) {
		in_tree := n.items[i]
		switch {
		case n.cow.less(item, in_tree):
			// no change, we want the first split node
		case n.cow.less(in_tree, item):
			i += 1 // we want the second split node
		case:
			out := n.items[i]
			n.items[i] = item
			return out, true
		}
	}
	return node_insert(node_mutable_child(n, i), item, max_items)
}

// node_get finds the given key in the subtree and returns it.
node_get :: proc(n: ^Node($T), key: T) -> (T, bool) {
	i, found := slice_find(n.items, key, n.cow.less)
	if found {
		return n.items[i], true
	} else if len(n.children) > 0 {
		return node_get(n.children[i], key)
	}
	return T{}, false
}

// node_min returns the first item in the subtree.
node_min :: proc(n: ^Node($T)) -> (T, bool) {
	c := n
	if c == nil {
		return T{}, false
	}
	for len(c.children) > 0 {
		c = c.children[0]
	}
	if len(c.items) == 0 {
		return T{}, false
	}
	return c.items[0], true
}

// node_max returns the last item in the subtree.
node_max :: proc(n: ^Node($T)) -> (T, bool) {
	c := n
	if c == nil {
		return T{}, false
	}
	for len(c.children) > 0 {
		c = c.children[len(c.children) - 1]
	}
	if len(c.items) == 0 {
		return T{}, false
	}
	return c.items[len(c.items) - 1], true
}

// node_remove removes an item from the subtree rooted at this node.
node_remove :: proc(n: ^Node($T), item: T, min_items: int, typ: To_Remove) -> (T, bool) {
	i: int
	found: bool
	switch typ {
	case .Max:
		if len(n.children) == 0 {
			return slice_pop(&n.items), true
		}
		i = len(n.items)
	case .Min:
		if len(n.children) == 0 {
			return slice_remove_at(&n.items, 0), true
		}
		i = 0
	case .Item:
		i, found = slice_find(n.items, item, n.cow.less)
		if len(n.children) == 0 {
			if found {
				return slice_remove_at(&n.items, i), true
			}
			return T{}, false
		}
	case:
		panic("invalid type")
	}
	// If we get to here, we have children.
	if len(n.children[i].items) <= min_items {
		return node_grow_child_and_remove(n, i, item, min_items, typ)
	}
	child := node_mutable_child(n, i)
	// Either we had enough items to begin with, or we've done some
	// merging/stealing, because we've got enough now and we're ready to return
	// stuff.
	if found {
		// The item exists at index 'i', and the child we've selected can give
		// us a predecessor, since if we've gotten here it's got > min_items
		// items in it.
		out := n.items[i]
		// We use our special-case 'remove' call with typ=.Max to pull the
		// predecessor of item i (the rightmost leaf of our immediate left
		// child) and set it into where we pulled the item from.
		n.items[i], _ = node_remove(child, T{}, min_items, .Max)
		return out, true
	}
	// Final recursive call. Once we're here, we know that the item isn't in
	// this node and that the child is big enough to remove from.
	return node_remove(child, item, min_items, typ)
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
node_grow_child_and_remove :: proc(n: ^Node($T), i: int, item: T, min_items: int, typ: To_Remove) -> (T, bool) {
	idx := i
	if idx > 0 && len(n.children[idx - 1].items) > min_items {
		// Steal from left child
		child := node_mutable_child(n, idx)
		steal_from := node_mutable_child(n, idx - 1)
		stolen_item := slice_pop(&steal_from.items)
		slice_insert_at(&child.items, 0, n.items[idx - 1])
		n.items[idx - 1] = stolen_item
		if len(steal_from.children) > 0 {
			slice_insert_at(&child.children, 0, slice_pop(&steal_from.children))
		}
	} else if idx < len(n.items) && len(n.children[idx + 1].items) > min_items {
		// steal from right child
		child := node_mutable_child(n, idx)
		steal_from := node_mutable_child(n, idx + 1)
		stolen_item := slice_remove_at(&steal_from.items, 0)
		append(&child.items, n.items[idx])
		n.items[idx] = stolen_item
		if len(steal_from.children) > 0 {
			append(&child.children, slice_remove_at(&steal_from.children, 0))
		}
	} else {
		if idx >= len(n.items) {
			idx -= 1
		}
		child := node_mutable_child(n, idx)
		// merge with right child
		merge_item := slice_remove_at(&n.items, idx)
		merge_child := slice_remove_at(&n.children, idx + 1)
		append(&child.items, merge_item)
		append(&child.items, ..merge_child.items[:])
		// Share merge_child's children into child; merge_child itself is then
		// released below.
		for gc in merge_child.children {
			node_ref(gc)
		}
		append(&child.children, ..merge_child.children[:])
		node_unref(merge_child, n.cow.freelist)
	}
	return node_remove(n, item, min_items, typ)
}

// node_iterate provides a simple method for iterating over elements in the
// tree.
//
// When ascending, the 'start' should be less than 'stop' and when descending,
// the 'start' should be greater than 'stop'. Setting 'include_start' to true
// will force the iterator to include the first item when it equals 'start',
// thus creating a "greaterOrEqual" or "lessThanEqual" rather than just a
// "greaterThan" or "lessThan" queries.
node_iterate :: proc(
	n: ^Node($T),
	dir: Direction,
	start, stop: Optional_Item(T),
	include_start: bool,
	hit_param: bool,
	iter: proc(item: T) -> bool,
) -> (bool, bool) {
	hit := hit_param
	ok, found: bool
	index: int
	switch dir {
	case .Ascend:
		if start.valid {
			index, _ = slice_find(n.items, start.item, n.cow.less)
		}
		for i := index; i < len(n.items); i += 1 {
			if len(n.children) > 0 {
				if hit, ok = node_iterate(n.children[i], dir, start, stop, include_start, hit, iter); !ok {
					return hit, false
				}
			}
			if !include_start && !hit && start.valid && !n.cow.less(start.item, n.items[i]) {
				hit = true
				continue
			}
			hit = true
			if stop.valid && !n.cow.less(n.items[i], stop.item) {
				return hit, false
			}
			if !iter(n.items[i]) {
				return hit, false
			}
		}
		if len(n.children) > 0 {
			if hit, ok = node_iterate(n.children[len(n.children) - 1], dir, start, stop, include_start, hit, iter); !ok {
				return hit, false
			}
		}
	case .Descend:
		if start.valid {
			index, found = slice_find(n.items, start.item, n.cow.less)
			if !found {
				index = index - 1
			}
		} else {
			index = len(n.items) - 1
		}
		for i := index; i >= 0; i -= 1 {
			if start.valid && !n.cow.less(n.items[i], start.item) {
				if !include_start || hit || n.cow.less(start.item, n.items[i]) {
					continue
				}
			}
			if len(n.children) > 0 {
				if hit, ok = node_iterate(n.children[i + 1], dir, start, stop, include_start, hit, iter); !ok {
					return hit, false
				}
			}
			if stop.valid && !n.cow.less(stop.item, n.items[i]) {
				return hit, false
			}
			hit = true
			if !iter(n.items[i]) {
				return hit, false
			}
		}
		if len(n.children) > 0 {
			if hit, ok = node_iterate(n.children[0], dir, start, stop, include_start, hit, iter); !ok {
				return hit, false
			}
		}
	}
	return hit, true
}

// ---------------------------------------------------------------------------
// Optional item helpers.
// ---------------------------------------------------------------------------

optional_item :: proc(item: $T) -> Optional_Item(T) {
	return Optional_Item(T){item = item, valid = true}
}

empty_optional_item :: proc($T: typeid) -> Optional_Item(T) {
	return Optional_Item(T){}
}

// ---------------------------------------------------------------------------
// BTree operations.
// ---------------------------------------------------------------------------

// btree_max_items returns the max number of items to allow per node.
btree_max_items :: proc(t: ^BTree($T)) -> int {
	return t.degree * 2 - 1
}

// btree_min_items returns the min number of items to allow per node (ignored
// for the root node).
btree_min_items :: proc(t: ^BTree($T)) -> int {
	return t.degree - 1
}

// btree_new creates a new B-Tree with the given degree.
//
// btree_new(2), for example, will create a 2-3-4 tree (each node contains 1-3
// items and 2-4 children).
//
// The passed-in less procedure determines how objects of type T are ordered.
btree_new :: proc(
	degree: int,
	less: proc(a, b: $T) -> bool,
	allocator := context.allocator,
) -> ^BTree(T) {
	fl := free_list_new(T, Default_Free_List_Size, allocator)
	t := btree_new_with_free_list(degree, less, fl, allocator)
	t.owns_freelist = true
	return t
}

// btree_new_ordered creates a new B-Tree for types that support the '<'
// operator (such as integers, floats and strings).
btree_new_ordered :: proc(
	$T: typeid,
	degree: int,
	allocator := context.allocator,
) -> ^BTree(T) {
	return btree_new(degree, proc(a, b: T) -> bool {
		return a < b
	}, allocator)
}

// btree_new_with_free_list creates a new B-Tree that uses the given node free
// list. The free list must be destroyed with free_list_destroy once the tree
// (and any clones) are done with it; btree_destroy will not destroy it.
btree_new_with_free_list :: proc(
	degree: int,
	less: proc(a, b: $T) -> bool,
	f: ^Free_List(T),
	allocator := context.allocator,
) -> ^BTree(T) {
	if degree <= 1 {
		panic("bad degree")
	}
	t := new(BTree(T), allocator)
	t.degree = degree
	t.allocator = allocator
	t.cow = new(Copy_On_Write_Context(T), allocator)
	t.cow.freelist = f
	t.cow.less = less
	t.cow.allocator = allocator
	cow_ref(t.cow)
	t.owns_freelist = false
	return t
}

// btree_destroy releases the tree and all of its remaining nodes. A tree
// created with btree_new takes its free list down with it; a tree created with
// btree_new_with_free_list keeps its free list (destroy that separately). Trees
// that share nodes through btree_clone are safe to destroy in any order: nodes
// are reference counted and only reclaimed once every referencing tree has
// released them.
btree_destroy :: proc(t: ^BTree($T)) {
	btree_clear(t, true)
	if t.owns_freelist {
		free_list_unref(t.cow.freelist)
	}
	cow_unref(t.cow)
	free(t, t.allocator)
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
btree_clone :: proc(t: ^BTree($T), allocator := context.allocator) -> ^BTree(T) {
	// Create two entirely new copy-on-write contexts. Both share t's free
	// list. The original nodes keep the old context, so neither tree can
	// modify them in place.
	new_cow := new(Copy_On_Write_Context(T), allocator)
	new_cow.freelist = t.cow.freelist
	new_cow.less = t.cow.less
	new_cow.allocator = allocator

	out_cow := new(Copy_On_Write_Context(T), allocator)
	out_cow.freelist = t.cow.freelist
	out_cow.less = t.cow.less
	out_cow.allocator = allocator

	out := new(BTree(T), allocator)
	out.degree = t.degree
	out.length = t.length
	out.root = t.root
	out.cow = out_cow
	out.owns_freelist = true
	out.allocator = allocator

	old_cow := t.cow
	t.cow = new_cow
	cow_ref(new_cow)
	cow_ref(out_cow)
	free_list_ref(t.cow.freelist)
	cow_unref(old_cow)

	if out.root != nil {
		node_ref(out.root)
	}
	return out
}

// btree_replace_or_insert adds the given item to the tree. If an item in the
// tree already equals the given one, it is removed from the tree and returned,
// and the second return value is true. Otherwise, (zero_value, false).
btree_replace_or_insert :: proc(t: ^BTree($T), item: T) -> (T, bool) {
	if t.root == nil {
		n := copy_on_write_new_node(t.cow)
		append(&n.items, item)
		root_set(t, n)
		t.length += 1
		return T{}, false
	}
	root_set(t, node_mutable_for(t.root, t.cow))
	if len(t.root.items) >= btree_max_items(t) {
		item2, second := node_split(t.root, btree_max_items(t) / 2)
		oldroot := t.root
		newroot := copy_on_write_new_node(t.cow)
		append(&newroot.items, item2)
		append(&newroot.children, oldroot)
		node_ref(oldroot)
		append(&newroot.children, second)
		node_ref(second)
		root_set(t, newroot)
	}
	out, outb := node_insert(t.root, item, btree_max_items(t))
	if !outb {
		t.length += 1
	}
	return out, outb
}

// btree_delete removes an item equal to the passed in item from the tree,
// returning it. If no such item exists, returns (zero_value, false).
btree_delete :: proc(t: ^BTree($T), item: T) -> (T, bool) {
	return btree_delete_item(t, item, .Item)
}

// btree_delete_min removes the smallest item in the tree and returns it.
// If no such item exists, returns (zero_value, false).
btree_delete_min :: proc(t: ^BTree($T)) -> (T, bool) {
	return btree_delete_item(t, T{}, .Min)
}

// btree_delete_max removes the largest item in the tree and returns it.
// If no such item exists, returns (zero_value, false).
btree_delete_max :: proc(t: ^BTree($T)) -> (T, bool) {
	return btree_delete_item(t, T{}, .Max)
}

btree_delete_item :: proc(t: ^BTree($T), item: T, typ: To_Remove) -> (T, bool) {
	if t.root == nil || len(t.root.items) == 0 {
		return T{}, false
	}
	root_set(t, node_mutable_for(t.root, t.cow))
	out, outb := node_remove(t.root, item, btree_min_items(t), typ)
	if len(t.root.items) == 0 && len(t.root.children) > 0 {
		root_set(t, t.root.children[0])
	}
	if outb {
		t.length -= 1
	}
	return out, outb
}

// btree_ascend_range calls the iterator for every value in the tree within the
// range [greater_or_equal, less_than), until iterator returns false.
btree_ascend_range :: proc(t: ^BTree($T), greater_or_equal, less_than: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Ascend, optional_item(greater_or_equal), optional_item(less_than), true, false, iterator)
}

// btree_ascend_less_than calls the iterator for every value in the tree within
// the range [first, pivot), until iterator returns false.
btree_ascend_less_than :: proc(t: ^BTree($T), pivot: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Ascend, empty_optional_item(T), optional_item(pivot), false, false, iterator)
}

// btree_ascend_greater_or_equal calls the iterator for every value in the tree
// within the range [pivot, last], until iterator returns false.
btree_ascend_greater_or_equal :: proc(t: ^BTree($T), pivot: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Ascend, optional_item(pivot), empty_optional_item(T), true, false, iterator)
}

// btree_ascend calls the iterator for every value in the tree within the range
// [first, last], until iterator returns false.
btree_ascend :: proc(t: ^BTree($T), iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Ascend, empty_optional_item(T), empty_optional_item(T), false, false, iterator)
}

// btree_descend_range calls the iterator for every value in the tree within
// the range [less_or_equal, greater_than), until iterator returns false.
btree_descend_range :: proc(t: ^BTree($T), less_or_equal, greater_than: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Descend, optional_item(less_or_equal), optional_item(greater_than), true, false, iterator)
}

// btree_descend_less_or_equal calls the iterator for every value in the tree
// within the range [pivot, first], until iterator returns false.
btree_descend_less_or_equal :: proc(t: ^BTree($T), pivot: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Descend, optional_item(pivot), empty_optional_item(T), true, false, iterator)
}

// btree_descend_greater_than calls the iterator for every value in the tree
// within the range [last, pivot), until iterator returns false.
btree_descend_greater_than :: proc(t: ^BTree($T), pivot: T, iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Descend, empty_optional_item(T), optional_item(pivot), false, false, iterator)
}

// btree_descend calls the iterator for every value in the tree within the
// range [last, first], until iterator returns false.
btree_descend :: proc(t: ^BTree($T), iterator: proc(item: T) -> bool) {
	if t.root == nil {
		return
	}
	node_iterate(t.root, .Descend, empty_optional_item(T), empty_optional_item(T), false, false, iterator)
}

// btree_get looks for the key item in the tree, returning it. It returns
// (zero_value, false) if unable to find that item.
btree_get :: proc(t: ^BTree($T), key: T) -> (T, bool) {
	if t.root == nil {
		return T{}, false
	}
	return node_get(t.root, key)
}

// btree_min returns the smallest item in the tree, or (zero_value, false) if
// the tree is empty.
btree_min :: proc(t: ^BTree($T)) -> (T, bool) {
	return node_min(t.root)
}

// btree_max returns the largest item in the tree, or (zero_value, false) if
// the tree is empty.
btree_max :: proc(t: ^BTree($T)) -> (T, bool) {
	return node_max(t.root)
}

// btree_has returns true if the given key is in the tree.
btree_has :: proc(t: ^BTree($T), key: T) -> bool {
	_, ok := btree_get(t, key)
	return ok
}

// btree_len returns the number of items currently in the tree.
btree_len :: proc(t: ^BTree($T)) -> int {
	return t.length
}

// btree_clear removes all items from the btree. In Odin, unlike in the Go
// original, owned nodes are recycled into the free list (or freed when it is
// full), and nodes still shared with a clone of the tree are left for that
// clone to release through the reference count.
btree_clear :: proc(t: ^BTree($T), add_nodes_to_freelist: bool) {
	root_set(t, nil)
	t.length = 0
}
