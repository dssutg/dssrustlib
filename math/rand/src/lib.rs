//! Random number generators and distributions.
//! In Rust the generator is an explicit [`Random_Generator`] trait object passed to every routine, and the default generator state must be supplied by the caller.
//! `create`/`reset` overload sets are exposed as `create_u64`/`create_bytes` and `reset_u64`/`reset_bytes`. `choice_enum` uses the [`Enum_Choice`] helper trait because Rust has no runtime enum reflection, and `choice_bit_set` takes the set's values as a slice because Rust has no built-in `bit_set` type.
#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

pub mod default;
pub mod distributions;
pub mod exp;
pub mod normal;
pub mod rand;
pub mod rand_pcg;
pub mod rand_xoshiro256;

pub use default::*;
pub use distributions::*;
pub use exp::*;
pub use normal::*;
pub use rand::*;
pub use rand_pcg::*;
pub use rand_xoshiro256::*;

#[cfg(test)]
mod rand_test;
