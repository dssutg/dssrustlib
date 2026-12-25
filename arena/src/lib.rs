//! A virtual-memory bump arena.
//!
//! The crate provides [`Arena`], a bump allocator with an API shaped like
//! `bumpalo::Bump`, but backed exclusively by a virtual-memory reservation.
//! Instead of acquiring chunks from the system heap, the arena reserves one
//! large inaccessible address range and commits readable/writable pages on
//! demand as the bump pointer advances. Resetting the arena releases those
//! physical pages while keeping the reservation for reuse.
//!
//! Supported platforms are POSIX (`mmap`/`mprotect`/`munmap`, covering Linux,
//! Android, macOS/iOS, FreeBSD, DragonFly, NetBSD, and OpenBSD) and Windows
//! (`VirtualAlloc`/`VirtualFree`). The crate has no dependencies beyond `std`.
//!
//! ```
//! use arena::Arena;
//!
//! let arena = Arena::with_reserve(1 << 20);
//! let x = arena.alloc(123u64);
//! let s = arena.alloc_str("hello");
//! assert_eq!(*x, 123);
//! assert_eq!(s, "hello");
//! assert!(arena.committed_bytes() <= arena.capacity());
//! ```
//!
//! Values stored in the arena are not dropped when the arena is reset or
//! dropped. See [`Arena`] for details.

mod arena;
mod sys;

pub use arena::{
    AllocErr, AllocError, AllocOrInitError, Arena, ArenaConfig, ArenaError, DEFAULT_RESERVE_SIZE,
};

/// Compatibility alias for [`Arena`].
pub type Bump = Arena;

/// Descriptive alias for [`Arena`].
pub type VirtualArena = Arena;

#[cfg(test)]
mod arena_test;
