//! jsonfmt -- fast one-pass JSON formatter: reads values from the standard
//! input and prints them formatted to the standard output.
//!
//! Options:
//!
//! * `-i <indent>` -- set the indentation string (default: a tab)
//! * `-c` -- do not print newlines (compact output)
//! * `-e` -- escape ASCII control characters
//! * `-a` -- escape all non-ASCII characters with \\u using UTF-16
//! * `-u` -- escape with upper case hexadecimal digits
//! * `-sc` -- basic restriction on commas: no missing commas
//! * `-sC` -- all restrictions on commas: no optional commas
//! * `-ss` -- single-quoted strings not allowed
//! * `-sm` -- comments not allowed
//! * `-sb` -- extra closing braces and brackets are not skipped
//! * `-sn` -- `:' is required after every key

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */
// The coverage attribute (see AGENTS.md, Coverage) needs the nightly
// compiler; on stable this crate attribute is inert.
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

mod fmt;

use std::io::{self, Write};
use std::process;

use fmt::Formatter;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let mut formatter = Formatter::new(io::stdin(), io::stdout().lock());

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" => {
                i += 1;
                if i == args.len() {
                    eprintln!("jsonfmt: missing argument for {}", args[i - 1]);
                    process::exit(1);
                }
                formatter.indent = Some(args[i].clone());
            }
            "-c" => formatter.indent = None,
            "-e" => formatter.print_escctrl = true,
            "-a" => formatter.print_escnascii = true,
            "-u" => formatter.print_escupper = true,
            "-sc" => formatter.restricted_commas = true,
            "-sC" => formatter.very_restricted_commas = true,
            "-ss" => formatter.restricted_strings = true,
            "-sm" => formatter.comments_not_allowed = true,
            "-sb" => formatter.no_extra_closing_braces = true,
            "-sn" => formatter.restricted_colons = true,
            other => {
                eprintln!("jsonfmt: unknown flag {}", other);
                let _ = io::stdout().flush();
                process::exit(2);
            }
        }
        i += 1;
    }

    formatter.run();
}
