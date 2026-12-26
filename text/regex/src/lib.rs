//! A complete suite for using regular expressions to match and capture text.
//! Regular expressions describe how a piece of text can match another using a pattern language. The supported features are:
//! - Alternation: `apple|cherry` - Classes: `[0-9_]`, negated classes: `[^0-9_]` - Shorthands: `\d\s\w`, negated shorthands: `\D\S\W` - Wildcards: `.` - Repetition: `a*`, `a+`, `a{1,2}`, `a?` - Capturing groups: `([0-9])`, non-capturing groups: `(?:[0-9])` - Start and end anchors: `^hello$` - Word boundaries: `\bhello\b`, non-word boundaries: `hello\B`
//! - `\d`: `[0-9]` - `\s`: `[\t\n\f\r ]` - `\w`: `[0-9A-Z_a-z]`
//! The Rust API therefore takes `&[u8]` patterns and haystacks and returns captured groups as `Vec<u8>`, preserving malformed-UTF-8 test behaviour. Captured strings are the only part of a capture that copies haystack slices.

#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit returns; standard clippy recommends the opposite, so that style lint is silenced here.
#![allow(clippy::needless_return, clippy::question_mark)]

mod utf8;

pub mod common;
pub mod compiler;
pub mod optimizer;
pub mod parser;
pub mod tokenizer;
pub mod virtual_machine;

pub use common::{Flag, Flags};
pub use compiler::Error as Compiler_Error;
pub use parser::Error as Parser_Error;

use crate::common::MAX_CAPTURE_GROUPS;

/// Errors that can occur only in [`create_by_user`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Creation_Error {
    /// No error.
    None,
    /// A `\` was supplied as the delimiter to `create_by_user`.
    Bad_Delimiter,
    /// A pair of delimiters for `create_by_user` was not found.
    Expected_Delimiter,
    /// An unknown letter was supplied to `create_by_user` after the last delimiter.
    Unknown_Flag,
}

/// Any error that can occur while creating a regular expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// An error that occurred in the pattern parsing phase.
    Parser_Error(Parser_Error),
    /// An error that occurred in the pattern compiling phase.
    Compiler_Error(Compiler_Error),
    /// An error that occurs only for [`create_by_user`].
    Creation_Error(Creation_Error),
}

/// A set of string captures from a regular expression match.
/// `pos` contains the start and end byte positions for each entry in `groups` such that `haystack[pos[i][0]..pos[i][1]] == groups[i]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capture {
    /// Start and end byte positions for each capture group.
    pub pos: Vec<[usize; 2]>,
    /// Captured text for each group.
    pub groups: Vec<Vec<u8>>,
}

/// A compiled regular expression.
#[derive(Debug)]
pub struct Regular_Expression {
    /// The flags the expression was compiled with.
    pub flags: Flags,
    /// Distinct rune class table referenced by the program.
    pub class_data: Vec<virtual_machine::Rune_Class_Data>,
    /// Compiled bytecode program.
    pub program: Vec<u8>,
}

/// An iterator that repeatedly matches a pattern against a string.
pub struct Match_Iterator<'a> {
    /// Compiled regular expression.
    pub regex: Regular_Expression,
    /// Preallocated capture buffers reused across iterations.
    pub capture: Capture,
    /// Virtual machine state.
    pub vm: virtual_machine::Machine<'a>,
    /// Number of successful match iterations so far.
    pub idx: usize,
    /// Number of preallocated thread slots.
    pub threads: usize,
    /// Whether the iterator has reached a terminal state.
    pub done: bool,
}

/// Creates a regular expression from a pattern and flags.
pub fn create(pattern: &[u8], flags: Flags) -> Result<Regular_Expression, Error> {
    let ast = match parser::parse(pattern, flags) {
        Ok(node) => node,
        Err(err) => return Err(Error::Parser_Error(err)),
    };

    let optimized = if !flags.has(Flag::No_Optimization) {
        let result = optimizer::optimize(ast, flags);
        result.0
    } else {
        ast
    };

    let compiled = match compiler::compile(&optimized, flags) {
        Ok(result) => result,
        Err(err) => return Err(Error::Compiler_Error(err)),
    };

    let program = compiled.0;
    let class_data = compiled.1;

    return Ok(Regular_Expression {
        flags,
        class_data,
        program,
    });
}

/// Creates a regular expression from a delimited user-provided pattern.
/// The pattern is in the form:
/// ```text [DELIMITER] [regular expression] [DELIMITER] [flags] ```
/// For example `/hellope/i`, `#hellope#i` or `•hellope•i`. The delimiter is the first rune and cannot be `\`. Flags after the closing delimiter are: `m` (Multiline), `i` (Case_Insensitive), `x` (Ignore_Whitespace), `u` (Unicode), `n` (No_Capture) and `-` (No_Optimization).
pub fn create_by_user(pattern: &[u8]) -> Result<Regular_Expression, Error> {
    if pattern.is_empty() {
        return Err(Error::Creation_Error(Creation_Error::Expected_Delimiter));
    }

    let mut delimiter: i32 = 0;
    let mut start: isize = -1;
    let mut end: isize = -1;
    let mut flags = Flags::NONE;
    let mut escaping = false;
    let len = pattern.len();
    let mut i = 0usize;

    'parse_loop: while i < len {
        let decoded = utf8::decode_rune(&pattern[i..]);
        let r = decoded.0;
        let width = decoded.1;
        let index = i;
        if width == 0 {
            break;
        }
        i += width;

        if delimiter == 0 {
            if r == b'\\' as i32 {
                return Err(Error::Creation_Error(Creation_Error::Bad_Delimiter));
            }
            delimiter = r;
            continue 'parse_loop;
        }

        if start == -1 {
            start = index as isize;
        }

        if escaping {
            escaping = false;
            continue 'parse_loop;
        }

        if r == b'\\' as i32 {
            escaping = true;
        } else if r == delimiter {
            end = index as isize;
            break 'parse_loop;
        }
    }

    if end == -1 {
        return Err(Error::Creation_Error(Creation_Error::Expected_Delimiter));
    }

    // `start` is also the byte size of the delimiter in the common case, which is why it is added to `end` here.
    let flags_start = (start + end) as usize;
    if flags_start > len {
        return Err(Error::Creation_Error(Creation_Error::Expected_Delimiter));
    }
    let mut fi = flags_start;
    while fi < len {
        let decoded = utf8::decode_rune(&pattern[fi..]);
        let r = decoded.0;
        let width = decoded.1;
        if width == 0 {
            break;
        }
        fi += width;
        if r == b'm' as i32 {
            flags.insert(Flag::Multiline);
        } else if r == b'i' as i32 {
            flags.insert(Flag::Case_Insensitive);
        } else if r == b'x' as i32 {
            flags.insert(Flag::Ignore_Whitespace);
        } else if r == b'u' as i32 {
            flags.insert(Flag::Unicode);
        } else if r == b'n' as i32 {
            flags.insert(Flag::No_Capture);
        } else if r == b'-' as i32 {
            flags.insert(Flag::No_Optimization);
        } else {
            return Err(Error::Creation_Error(Creation_Error::Unknown_Flag));
        }
    }

    let start_usize = start as usize;
    let end_usize = end as usize;
    return create(&pattern[start_usize..end_usize], flags);
}

/// Creates a match iterator over `str` with the given pattern and flags.
pub fn create_iterator<'a>(
    str: &'a [u8],
    pattern: &[u8],
    flags: Flags,
) -> Result<Match_Iterator<'a>, Error> {
    let regex = match create(pattern, flags) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };

    let capture = preallocate_capture();
    let mut vm = virtual_machine::create(&regex.program, str);
    vm.class_data = regex.class_data.clone();

    let mut thread_count = virtual_machine::opcode_count(&regex.program).saturating_sub(1);
    if thread_count < 1 {
        thread_count = 1;
    }

    return Ok(Match_Iterator {
        regex,
        capture,
        vm,
        idx: 0,
        threads: thread_count,
        done: false,
    });
}

/// Matches a regular expression against a string and allocates capture results.
/// Capture strings are copied byte slices of `str`.
pub fn match_and_allocate_capture(regex: &Regular_Expression, str: &[u8]) -> (Capture, bool) {
    let mut vm = virtual_machine::create(&regex.program, str);
    vm.class_data = regex.class_data.clone();

    let saved_result = if regex.flags.has(Flag::Unicode) {
        virtual_machine::run(&mut vm, true)
    } else {
        virtual_machine::run(&mut vm, false)
    };

    let mut capture = Capture {
        pos: Vec::new(),
        groups: Vec::new(),
    };
    let success = saved_result.1;

    if let Some(saved) = saved_result.0 {
        let mut num_groups = 0usize;
        let mut i = 0usize;
        while i < saved.len() {
            let a = saved[i];
            let b = saved[i + 1];
            if a == -1 || b == -1 {
                i += 2;
                continue;
            }
            num_groups += 1;
            i += 2;
        }

        if num_groups > 0 {
            capture.groups = Vec::with_capacity(num_groups);
            capture.pos = Vec::with_capacity(num_groups);
            i = 0;
            while i < saved.len() {
                let a = saved[i];
                let b = saved[i + 1];
                if a == -1 || b == -1 {
                    i += 2;
                    continue;
                }
                let start = a as usize;
                let end = b as usize;
                capture.groups.push(str[start..end].to_vec());
                capture.pos.push([start, end]);
                i += 2;
            }
        }
    }

    return (capture, success);
}

/// Matches a regular expression against a string using a preallocated capture.
/// The capture must have at least [`common::MAX_CAPTURE_GROUPS`] slots.
pub fn match_with_preallocated_capture(
    regex: &Regular_Expression,
    str: &[u8],
    capture: &mut Capture,
) -> (usize, bool) {
    assert!(
        capture.groups.len() >= MAX_CAPTURE_GROUPS,
        "Pre-allocated RegEx capture `groups` must be at least 10 elements long."
    );
    assert!(
        capture.pos.len() >= MAX_CAPTURE_GROUPS,
        "Pre-allocated RegEx capture `pos` must be at least 10 elements long."
    );

    let mut vm = virtual_machine::create(&regex.program, str);
    vm.class_data = regex.class_data.clone();

    let saved_result = if regex.flags.has(Flag::Unicode) {
        virtual_machine::run(&mut vm, true)
    } else {
        virtual_machine::run(&mut vm, false)
    };

    let mut num_groups = 0usize;
    let success = saved_result.1;

    if let Some(saved) = saved_result.0 {
        let mut n = 0usize;
        let mut i = 0usize;
        while i < saved.len() {
            let a = saved[i];
            let b = saved[i + 1];
            if a == -1 || b == -1 {
                i += 2;
                continue;
            }
            let start = a as usize;
            let end = b as usize;
            capture.groups[n] = str[start..end].to_vec();
            capture.pos[n] = [start, end];
            n += 1;
            i += 2;
        }
        num_groups = n;
    }

    return (num_groups, success);
}

/// Iterates over a match iterator and returns successive captures.
/// Returns `(capture, index, ok)`. When `ok` is false the iteration should stop. `index` is the iteration count before this call.
pub fn match_iterator(it: &mut Match_Iterator) -> (Capture, usize, bool) {
    assert!(
        it.capture.groups.len() >= MAX_CAPTURE_GROUPS,
        "Pre-allocated RegEx capture `groups` must be at least 10 elements long."
    );
    assert!(
        it.capture.pos.len() >= MAX_CAPTURE_GROUPS,
        "Pre-allocated RegEx capture `pos` must be at least 10 elements long."
    );

    if it.done {
        return (Capture::default(), 0, false);
    }

    if it.idx > 0 {
        // Reset the state needed to run the virtual machine again.
        it.vm.top_thread = 0;
        it.vm.current_rune = 0;
        it.vm.current_rune_size = 0;
        let mut i = 0usize;
        while i < it.threads {
            let empty = virtual_machine::Thread {
                pc: 0,
                saved: [0; 2 * MAX_CAPTURE_GROUPS],
            };
            it.vm.threads[i] = empty;
            it.vm.next_threads[i] = empty;
            i += 1;
        }
    }

    let sp_before = it.vm.string_pointer;
    let saved_result = if it.regex.flags.has(Flag::Unicode) {
        virtual_machine::run(&mut it.vm, true)
    } else {
        virtual_machine::run(&mut it.vm, false)
    };

    if !saved_result.1 {
        return (Capture::default(), 0, false);
    }

    if it.vm.string_pointer == sp_before {
        // The string pointer did not move, but there was a match. Without intervention the iterator would loop infinitely.
        it.done = true;
    }
    if it.vm.string_pointer == it.vm.memory.len() {
        // The VM reached the end of the string.
        it.done = true;
    }

    let str: &[u8] = it.vm.memory;
    let mut num_groups = 0usize;

    if let Some(saved) = saved_result.0 {
        let mut n = 0usize;
        let mut i = 0usize;
        while i < saved.len() {
            let a = saved[i];
            let b = saved[i + 1];
            if a == -1 || b == -1 {
                i += 2;
                continue;
            }
            let start = a as usize;
            let end = b as usize;
            it.capture.groups[n] = str[start..end].to_vec();
            it.capture.pos[n] = [start, end];
            n += 1;
            i += 2;
        }
        num_groups = n;
    }

    let index = it.idx;
    it.idx += 1;

    let mut result = Capture::default();
    if num_groups > 0 {
        result = Capture {
            pos: it.capture.pos[..num_groups].to_vec(),
            groups: it.capture.groups[..num_groups].to_vec(),
        };
    }

    return (result, index, saved_result.1);
}

/// Resets an iterator so it can be run again from the beginning.
pub fn reset(it: &mut Match_Iterator) {
    it.done = false;
    it.idx = 0;
    it.vm.string_pointer = 0;
    it.vm.top_thread = 0;
    it.vm.current_rune = 0;
    it.vm.current_rune_size = 0;
    it.vm.last_rune = 0;

    let empty = virtual_machine::Thread {
        pc: 0,
        saved: [0; 2 * MAX_CAPTURE_GROUPS],
    };
    let mut i = 0usize;
    while i < it.threads {
        it.vm.threads[i] = empty;
        it.vm.next_threads[i] = empty;
        i += 1;
    }
    return;
}

/// Allocates a capture buffer with the maximum number of empty groups.
pub fn preallocate_capture() -> Capture {
    let mut pos: Vec<[usize; 2]> = Vec::with_capacity(MAX_CAPTURE_GROUPS);
    let mut groups: Vec<Vec<u8>> = Vec::with_capacity(MAX_CAPTURE_GROUPS);
    let mut i = 0usize;
    while i < MAX_CAPTURE_GROUPS {
        pos.push([0, 0]);
        groups.push(Vec::new());
        i += 1;
    }
    return Capture { pos, groups };
}

/// Disposes of a regular expression.
pub fn destroy_regex(regex: Regular_Expression) {
    let _ = regex;
    return;
}

/// Disposes of a capture.
pub fn destroy_capture(capture: Capture) {
    let _ = capture;
    return;
}

/// Disposes of a match iterator.
pub fn destroy_iterator(it: Match_Iterator) {
    let _ = it;
    return;
}

#[cfg(test)]
mod regex_test;
