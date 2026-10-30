pub mod diamond_square;
pub mod rand;

#[cfg(test)]
mod diamond_square_test;

pub use diamond_square::{
    default_config, generate, generate_with_config, make_layer, Config, Element,
};
