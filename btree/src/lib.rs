// Package btree implements in-memory B-Trees of arbitrary degree.
//
// btree implements an in-memory B-Tree for use as an ordered data structure.
// It is not meant for persistent storage solutions.
//
// It has a flatter structure than an equivalent red-black or other binary tree,
// which in some cases yields better memory usage and/or performance.
//
// This is a Rust port of the generic BTreeG implementation
// from github.com/google/btree. Only the generic variant is ported; the
// non-generic Item-interface version is not.
//
// The original manages memory explicitly (no GC): nodes are reclaimed
// through a per-tree free list, and nodes / copy-on-write contexts carry
// reference counts so the lazy copy-on-write clone in btree_clone is safe.
// This port reproduces that scheme:
//
//   - The original's raw node pointer becomes `Node_Ref<T>` (an
//     `Rc<RefCell<Node<T>>>`) and the
//     node's reference count is still tracked explicitly in `Node.refs`
//     (`Cell<isize>`): when it reaches zero the node is recycled into the
//     tree's free list exactly as in the original (which is what makes
//     the clone path free-list-reuse observable). The `Rc` clone count is
//     memory liveness only; `Node.refs` is the authoritative reference count.
//   - The `less` comparator and the vtable-ish handles become `Rc`; `Copy_On_Write_Context.refs`,
//     `Free_List.refs` and the caller handles map onto `Rc` strong counts.
//   - `btree_destroy` tears a tree down; `free_list_destroy` tears down a
//     free list created with `free_list_new`.
#![allow(non_camel_case_types)]

pub mod btree;

#[cfg(test)]
mod btree_test;
