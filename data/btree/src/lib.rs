// Package btree implements in-memory B-Trees of arbitrary degree.
// btree implements an in-memory B-Tree for use as an ordered data structure. It is not meant for persistent storage solutions.
// It has a flatter structure than an equivalent red-black or other binary tree, which in some cases yields better memory usage and/or performance.
// The `Rc` clone count is memory liveness only; `Node.refs` is the authoritative reference count. - The `less` comparator and the vtable-ish handles become `Rc`; `Copy_On_Write_Context.refs`, `Free_List.refs` and the caller handles map onto `Rc` strong counts. - `btree_destroy` tears a tree down; `free_list_destroy` tears down a free list created with `free_list_new`.
#![allow(non_camel_case_types)]

pub mod btree;

#[cfg(test)]
mod btree_test;
