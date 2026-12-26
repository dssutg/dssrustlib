//! The cache keeps a bounded number of key/value entries. Reading an entry (`get`, `get_ptr`) or writing it (`set`) makes it the most recently used; inserting a new key when the cache is full evicts the least recently used entry first. `peek` and `exists` inspect entries without changing recency.
//! No `unsafe` is used. `get_ptr` returns `Option<&mut Value>` instead of a nullable pointer plus bool. `User` is a generic parameter of [`Cache`], defaulting to `()`.

#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::needless_return, clippy::question_mark)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod lru_cache;

pub use lru_cache::*;

#[cfg(test)]
mod lru_test;
