// Package kvcfg implements the parser for the kv-format.
//
// The kv-format is a simple key-value file format like this:
//
//	# Player properties
//	name = John
//	age  = 23
//
//	# Navigation
//	KEY_UP    = moveUp
//	KEY_DOWN  = moveDown
//	KEY_LEFT  = moveLeft
//	KEY_RIGHT = moveRight
//	KEY_SPACE = shoot
//
//	...
//
// Each line contains a key-value pair separated by the equals (=) sign. Leading
// and trailing spaces in each line are ignored, as well as the spaces around
// the equals sign. Blank lines and comments are ignored. Comments start with
// the hash (#) sign, and can have any characters until the end of line.
// Comments can only be alone on a separate line.
//
// The semantics of both the key and value are not defined because it is meant
// to be up to the user of this package.
//
// The origin and one of the applications of this format is to store
// the localization strings. This is so common that the handy parse_to_map
// function is written exactly for that.
#![allow(non_camel_case_types)] // original-implementation-named enum variants (Expected_Key_Value_Pair, ...)

mod kvcfg;
mod marshal;

pub use kvcfg::{
    parse_to_map, parse_with_callback, Error, HandlerError, ParseError, ParseErrorMessage,
};
pub use marshal::marshal_string_map;

#[cfg(test)]
mod kvcfg_test;
