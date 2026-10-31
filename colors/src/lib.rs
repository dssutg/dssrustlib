// Package colors provides color types and routines for manipulating colors in
// the RGB, RGBA, CMYK and HSL/HSV color spaces, converting between them,
// blending RGBA colors, and applying basic photo-style filters.
#![allow(non_upper_case_globals)] // constants keep the original naming (White, Red, ...)

pub mod colors;
pub mod constants;
pub mod convert;
pub mod fx;

#[cfg(test)]
mod colors_test;
