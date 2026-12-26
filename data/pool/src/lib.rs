//! Thread-safe object pool backed by a virtual-memory arena.
//! `init_with_block_size` takes the defaulted block size explicitly because Rust has no default arguments. The handle dereferences to `T`, keeps the pool borrowed, and is consumed by [`put`], so safe code cannot double-return an element or destroy a pool while an element is checked out. A failed `get` does not increment `num_outstanding`. Public allocations remain stable for the pool's lifetime, blocks are appended on growth, and the arena is released by `destroy`/drop.
//! # Example
//! ```
//! use pool::{cap, destroy, get, init, num_outstanding, num_ready, put, Pool, Pool_Element};
//! #[repr(C)]
//! struct Elem {
//!     value: i32,
//!     link: *mut Elem,
//! }
//! // SAFETY: all-zero bytes are a valid Elem and `link` is pointer-aligned.
//! unsafe impl Pool_Element for Elem {
//!     const LINK_OFFSET: usize = std::mem::offset_of!(Elem, link);
//! }
//! let mut p: Pool<Elem> = Pool::default();
//! init(&mut p).unwrap();
//! let mut elem = get(&p).unwrap();
//! elem.value = 42;
//! assert_eq!(num_outstanding(&p), 1);
//! put(&p, elem);
//! assert_eq!(num_ready(&p), 1);
//! assert_eq!(cap(&p), 1);
//! destroy(&mut p);
//! ```
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::single_match,
    clippy::vec_init_then_push
)]
#![deny(missing_docs)]

mod arena;
mod pool;
mod sys;

pub use pool::{
    cap, destroy, get, init, init_with_block_size, num_outstanding, num_ready, put, Pool,
    Pool_Element, Pool_Error, Pooled, DEFAULT_BLOCK_SIZE,
};

#[cfg(test)]
mod pool_test;
