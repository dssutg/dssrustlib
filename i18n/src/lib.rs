// Package i18n contains routines for internationalization.
#![allow(non_upper_case_globals)] // original-implementation-named constants (EnglishDateLocale, Minute_Secs, ...)

pub mod english;
pub mod langs;
pub mod relative_date;
pub mod russian;

#[cfg(test)]
mod i18n_test;
