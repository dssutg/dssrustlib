//! Two Level Segregated Fit (TLSF) general-purpose dynamic memory allocator.
//! TLSF achieves O(1) `alloc` and `free` by mapping block sizes into a two-level segregated free-list index and using bitmaps (`fl_bitmap`/`sl_bitmap`) to locate a suitable free block without searching every bin. Each backing pool is split into intrusive block headers laid out directly inside the pool's memory; free blocks are coalesced with their physical neighbors on free, and large free blocks are trimmed on allocation.
//! Attribution and license:
//! Copyright (c) 2006-2016, Matthew Conte. BSD 3-clause; the full notice is in this crate's `LICENSE` file. Made available under the same BSD 3-clause license.
//! This is a concrete allocator boundary, not a trait abstraction. - Because the allocator owns raw intrusive headers inside caller-provided or backing-allocated memory, the functions that create, mutate, traverse, or destroy an [`Allocator`] are `unsafe`. Their safety contracts are documented on each function; all raw pointer arithmetic is contained in this crate. A non-power-of-two or zero alignment returns [`Allocator_Error::Invalid_Argument`] rather than asserting. - [`init_from_allocator`] reports a missing backing procedure as [`Error::Invalid_Backing_Allocator`], and [`init_from_buffer`] reports a buffer shorter than `INITIAL_POOL_OVERHEAD` as [`Error::Backing_Buffer_Too_Small`] instead of underflowing. - Oversized `resize` requests return [`Allocator_Error::Out_Of_Memory`] instead of trimming with a zero adjusted size.
#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit trailing returns; standard clippy prefers the opposite, so that style lint is silenced here.
#![allow(clippy::needless_return)]
// ORTHODOX-RUST forbids `?` in favor of explicit `match` returns.
#![allow(clippy::question_mark)]
// ORTHODOX-RUST limits `while let` to a simple `Some(value)`; Result loops use `loop`/`match` instead.
#![allow(clippy::while_let_loop)]

mod tlsf;
mod tlsf_internal;

pub use tlsf::*;
pub use tlsf_internal::*;

#[cfg(test)]
mod tlsf_test;
