//! Unified diff output: hunk headers, context lines, and styled writes.

use std::io::Write;

use crate::edit::{
    edit_iterate, edit_iterator_make_hunk, hunk_iterate, hunk_iterator_make, Edit, Edit_Iterator,
    Hunk, Hunk_Iterator, Op,
};
use crate::emphasis::{emphasis_block_make, write_emphasized};
use crate::text::{_skip_tokens, _token_end, Text_Diff, Token};

/// The kind of one line of unified output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unified_Kind {
    /// `"@@ -a,b +c,d @@"`; the ranges are in `Unified_Line.hunk`.
    Hunk_Header,
    /// `" line"`.
    Equal,
    /// `"-line"`.
    Delete,
    /// `"+line"`.
    Insert,
    /// `"\ No newline at end of file"`, after the line it applies to.
    No_Newline,
}

/// One line of unified output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unified_Line<'a> {
    /// The kind of this output line.
    pub kind: Unified_Kind,
    /// The line without its prefix or newline; empty for `.Hunk_Header` and `.No_Newline`.
    pub text: &'a [u8],
    /// Only set for `.Hunk_Header`.
    pub hunk: Hunk,
    /// 1-based line number in `a`; 0 when the line is not on that side.
    pub a_line: isize,
    /// 1-based line number in `b`; 0 when the line is not on that side.
    pub b_line: isize,
}

/// Iterator over the lines of unified output.
pub struct Unified_Iterator<'a> {
    /// The line diff being rendered.
    pub d: &'a Text_Diff<'a>,
    /// Iterator over the hunks.
    pub hunks: Hunk_Iterator<'a>,
    /// Iterator over the edits within the current hunk.
    pub edits: Edit_Iterator<'a>,
    /// The edit whose lines are being given.
    pub edit: Edit,
    /// The next line on the `a` side.
    pub a_index: isize,
    /// The next line on the `b` side.
    pub b_index: isize,
    /// Byte offset of the next line on the `a` side.
    pub a_pos: isize,
    /// Byte offset of the next line on the `b` side.
    pub b_pos: isize,
    /// Whether a hunk is currently being emitted.
    pub in_hunk: bool,
    /// A `.No_Newline` line is due.
    pub no_newline: bool,
}

/// Escape sequences written before each kind of output, and `reset` after it. All empty means no colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style<'a> {
    /// Style for the `"---"` and `"+++"` file headers.
    pub file_header: &'a [u8],
    /// Style for hunk headers.
    pub hunk_header: &'a [u8],
    /// Style for context lines.
    pub equal: &'a [u8],
    /// Style for deleted lines.
    pub delete: &'a [u8],
    /// Style for inserted lines.
    pub insert: &'a [u8],
    /// Style for the changed part within a deleted line.
    pub delete_emphasis: &'a [u8],
    /// Style for the changed part within an inserted line.
    pub insert_emphasis: &'a [u8],
    /// Sequence written after a styled piece.
    pub reset: &'a [u8],
}

/// No colours.
pub const STYLE_NONE: Style<'static> = Style {
    file_header: b"",
    hunk_header: b"",
    equal: b"",
    delete: b"",
    insert: b"",
    delete_emphasis: b"",
    insert_emphasis: b"",
    reset: b"",
};

/// Colours similar to git's defaults.
pub const STYLE_ANSI: Style<'static> = Style {
    file_header: b"\x1b[1m",
    hunk_header: b"\x1b[36m",
    equal: b"",
    delete: b"\x1b[31m",
    insert: b"\x1b[32m",
    delete_emphasis: b"\x1b[31;7m",
    insert_emphasis: b"\x1b[32;7m",
    reset: b"\x1b[0m",
};

/// How the changed part within a changed line is highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    /// No emphasis.
    None,
    /// Trim the common prefix and suffix of paired deleted and inserted lines; needs no scratch.
    Prefix_Suffix,
    /// Word diff of each block of deleted and inserted lines; needs `emphasis_scratch_size` bytes of scratch.
    Words,
}

impl Default for Emphasis {
    /// Returns [`Emphasis::None`].
    fn default() -> Emphasis {
        return Emphasis::None;
    }
}

/// How `unified` and `write_unified_to_builder` make room for the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sizing {
    /// Write the diff twice: once to count its bytes, then into one allocation of exactly that size.
    Exact,
    /// Write the diff once into growing memory.
    Grow,
}

impl Default for Sizing {
    /// Returns [`Sizing::Exact`].
    fn default() -> Sizing {
        return Sizing::Exact;
    }
}

/// Makes an iterator over the lines of unified output, without the `"---"` and `"+++"` file headers. `d` must be a line diff.
/// # Panics
/// Panics when `d` is not a line diff.
pub fn unified_iterator_make<'a>(d: &'a Text_Diff<'a>, context_len: isize) -> Unified_Iterator<'a> {
    assert!(d.token == Token::Line, "unified output needs a line diff");
    return Unified_Iterator {
        d,
        hunks: hunk_iterator_make(&d.changes, context_len),
        edits: edit_iterator_make_hunk(
            &d.changes,
            Hunk {
                a_lo: 0,
                a_hi: 0,
                b_lo: 0,
                b_hi: 0,
            },
        ),
        edit: Edit {
            op: Op::Equal,
            a_lo: 0,
            a_hi: 0,
            b_lo: 0,
            b_hi: 0,
        },
        a_index: 0,
        b_index: 0,
        a_pos: 0,
        b_pos: 0,
        in_hunk: false,
        no_newline: false,
    };
}

/// Returns the next line, advancing `pos` and `index`.
fn next_line<'a>(s: &'a [u8], pos: &mut isize, index: &mut isize) -> (&'a [u8], bool) {
    let start = *pos;
    *pos = _token_end(s, start, Token::Line);
    *index += 1;
    let text = &s[start as usize..*pos as usize];
    if !text.is_empty() && text[text.len() - 1] == b'\n' {
        return (&text[..text.len() - 1], false);
    }
    return (text, true);
}

/// Returns an empty unified line for iterator exhaustion.
fn empty_unified_line<'a>() -> Unified_Line<'a> {
    return Unified_Line {
        kind: Unified_Kind::Equal,
        text: b"",
        hunk: Hunk::default(),
        a_line: 0,
        b_line: 0,
    };
}

/// Iterates over the lines of unified output in order. Never allocates.
/// Returns `(line, true)` for each line, then `(empty, false)` once exhausted.
pub fn unified_iterate<'a>(it: &mut Unified_Iterator<'a>) -> (Unified_Line<'a>, bool) {
    if it.no_newline {
        it.no_newline = false;
        return (
            Unified_Line {
                kind: Unified_Kind::No_Newline,
                text: b"",
                hunk: Hunk::default(),
                a_line: 0,
                b_line: 0,
            },
            true,
        );
    }

    let d = it.d;
    loop {
        if !it.in_hunk {
            let (h, ok) = hunk_iterate(&mut it.hunks);
            if !ok {
                return (empty_unified_line(), false);
            }
            it.a_pos = _skip_tokens(d.a, it.a_pos, h.a_lo - it.a_index, Token::Line);
            it.b_pos = _skip_tokens(d.b, it.b_pos, h.b_lo - it.b_index, Token::Line);
            it.a_index = h.a_lo;
            it.b_index = h.b_lo;
            it.edits = edit_iterator_make_hunk(&d.changes, h);
            it.edit = Edit {
                op: Op::Equal,
                a_lo: 0,
                a_hi: 0,
                b_lo: 0,
                b_hi: 0,
            };
            it.in_hunk = true;
            return (
                Unified_Line {
                    kind: Unified_Kind::Hunk_Header,
                    text: b"",
                    hunk: h,
                    a_line: 0,
                    b_line: 0,
                },
                true,
            );
        }

        let e = it.edit;
        match e.op {
            Op::Equal => {
                if it.a_index < e.a_hi {
                    let mut line = Unified_Line {
                        kind: Unified_Kind::Equal,
                        text: b"",
                        hunk: Hunk::default(),
                        a_line: it.a_index + 1,
                        b_line: it.b_index + 1,
                    };
                    let (text, no_nl) = next_line(d.a, &mut it.a_pos, &mut it.a_index);
                    line.text = text;
                    it.no_newline = no_nl;
                    let (_bt, _bn) = next_line(d.b, &mut it.b_pos, &mut it.b_index);
                    return (line, true);
                }
            }
            Op::Delete => {
                if it.a_index < e.a_hi {
                    let mut line = Unified_Line {
                        kind: Unified_Kind::Delete,
                        text: b"",
                        hunk: Hunk::default(),
                        a_line: it.a_index + 1,
                        b_line: 0,
                    };
                    let (text, no_nl) = next_line(d.a, &mut it.a_pos, &mut it.a_index);
                    line.text = text;
                    it.no_newline = no_nl;
                    return (line, true);
                }
            }
            Op::Insert => {
                if it.b_index < e.b_hi {
                    let mut line = Unified_Line {
                        kind: Unified_Kind::Insert,
                        text: b"",
                        hunk: Hunk::default(),
                        a_line: 0,
                        b_line: it.b_index + 1,
                    };
                    let (text, no_nl) = next_line(d.b, &mut it.b_pos, &mut it.b_index);
                    line.text = text;
                    it.no_newline = no_nl;
                    return (line, true);
                }
            }
        }

        // This edit is used up: move on to the next, or out of the hunk.
        let (next, has_next) = edit_iterate(&mut it.edits);
        if !has_next {
            it.in_hunk = false;
            continue;
        }
        it.edit = next;
    }
}

/// Writes raw bytes to a writer.
fn write_bytes(w: &mut dyn Write, bytes: &[u8]) -> std::io::Result<()> {
    return w.write_all(bytes);
}

/// Writes a non-negative integer in decimal to a writer.
fn write_int(w: &mut dyn Write, value: isize) -> std::io::Result<()> {
    if value == 0 {
        return write_bytes(w, b"0");
    }
    let mut buf = [0u8; 32];
    let mut n: usize = 0;
    let mut v = value;
    while v > 0 {
        buf[31 - n] = b'0' + (v % 10) as u8;
        n += 1;
        v /= 10;
    }
    return write_bytes(w, &buf[32 - n..]);
}

/// Writes styled text plus a newline.
fn write_styled(
    w: &mut dyn Write,
    color: &[u8],
    reset: &[u8],
    prefix: &[u8],
    text: &[u8],
) -> std::io::Result<()> {
    if !color.is_empty() {
        match write_bytes(w, color) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
    }
    match write_bytes(w, prefix) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }
    match write_bytes(w, text) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }
    if !color.is_empty() {
        match write_bytes(w, reset) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
    }
    return write_bytes(w, b"\n");
}

/// Writes a GNU-style range `"start[,count]"`.
fn write_range(w: &mut dyn Write, lo: isize, hi: isize) -> std::io::Result<()> {
    let count = hi - lo;
    let start = if count == 0 { lo } else { lo + 1 };
    match write_int(w, start) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }
    if count != 1 {
        match write_bytes(w, b",") {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
        match write_int(w, count) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
    }
    return Ok(());
}

/// Writes `d` as a unified diff, file headers included. Writes nothing without changes. `d` must be a line diff. Never allocates.
/// # Panics
/// Panics when `d` is not a line diff or emphasis scratch is too small.
pub fn write_unified(
    w: &mut dyn Write,
    d: &Text_Diff<'_>,
    a_name: &[u8],
    b_name: &[u8],
    context_len: isize,
    style: Style<'_>,
    emphasis: Emphasis,
    scratch: &mut [u8],
) -> std::io::Result<()> {
    // Without an emphasis colour there is nothing to show.
    let mut emphasis = emphasis;
    if style.delete_emphasis.is_empty() && style.insert_emphasis.is_empty() {
        emphasis = Emphasis::None;
    }

    let mut it = unified_iterator_make(d, context_len);
    let mut block = crate::emphasis::Emphasis_Block::default();
    let mut headers_written = false;
    loop {
        let (line, ok) = unified_iterate(&mut it);
        if !ok {
            break;
        }
        if !headers_written {
            match write_styled(w, style.file_header, style.reset, b"--- ", a_name) {
                Ok(()) => {}
                Err(e) => return Err(e),
            }
            match write_styled(w, style.file_header, style.reset, b"+++ ", b_name) {
                Ok(()) => {}
                Err(e) => return Err(e),
            }
            headers_written = true;
        }

        match line.kind {
            Unified_Kind::Hunk_Header => {
                block = crate::emphasis::Emphasis_Block::default();
                if !style.hunk_header.is_empty() {
                    match write_bytes(w, style.hunk_header) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                }
                match write_bytes(w, b"@@ -") {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match write_range(w, line.hunk.a_lo, line.hunk.a_hi) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match write_bytes(w, b" +") {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match write_range(w, line.hunk.b_lo, line.hunk.b_hi) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match write_bytes(w, b" @@") {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                if !style.hunk_header.is_empty() {
                    match write_bytes(w, style.reset) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                }
                match write_bytes(w, b"\n") {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
            }
            Unified_Kind::Equal => {
                block = crate::emphasis::Emphasis_Block::default();
                match write_styled(w, style.equal, style.reset, b" ", line.text) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
            }
            Unified_Kind::Delete => {
                if emphasis != Emphasis::None && line.a_line - 1 == it.edit.a_lo {
                    block = emphasis_block_make(&it, line, emphasis, scratch);
                }
                if block.active {
                    match write_emphasized(w, &mut block, Unified_Kind::Delete, line.text, style) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                } else {
                    match write_styled(w, style.delete, style.reset, b"-", line.text) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                }
            }
            Unified_Kind::Insert => {
                if block.active {
                    match write_emphasized(w, &mut block, Unified_Kind::Insert, line.text, style) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                } else {
                    match write_styled(w, style.insert, style.reset, b"+", line.text) {
                        Ok(()) => {}
                        Err(e) => return Err(e),
                    }
                }
            }
            Unified_Kind::No_Newline => match write_bytes(w, b"\\ No newline at end of file\n") {
                Ok(()) => {}
                Err(e) => return Err(e),
            },
        }
    }
    return Ok(());
}

/// Appends `d` to `sb` as a unified diff, file headers included. `d` must be a line diff.
/// `.Exact` grows `sb` once, by exactly `unified_size` bytes. `.Grow` grows it while writing. If `sb` cannot grow enough, nothing is appended.
pub fn write_unified_to_builder(
    sb: &mut Vec<u8>,
    d: &Text_Diff<'_>,
    a_name: &[u8],
    b_name: &[u8],
    context_len: isize,
    style: Style<'_>,
    emphasis: Emphasis,
    scratch: &mut [u8],
    sizing: Sizing,
) -> std::io::Result<()> {
    match sizing {
        Sizing::Exact => {
            let size = unified_size(d, a_name, b_name, context_len, style, emphasis, scratch);
            sb.reserve(size as usize);
            return write_unified(sb, d, a_name, b_name, context_len, style, emphasis, scratch);
        }
        Sizing::Grow => {
            let start = sb.len();
            match write_unified(sb, d, a_name, b_name, context_len, style, emphasis, scratch) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    sb.truncate(start);
                    return Err(e);
                }
            }
        }
    }
}

/// Counting output sink used by [`unified_size`].
struct Counting_Stream {
    bytes: usize,
}

impl Write for Counting_Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes += buf.len();
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Returns the exact number of bytes `write_unified` would write.
pub fn unified_size(
    d: &Text_Diff<'_>,
    a_name: &[u8],
    b_name: &[u8],
    context_len: isize,
    style: Style<'_>,
    emphasis: Emphasis,
    scratch: &mut [u8],
) -> isize {
    let mut counter = Counting_Stream { bytes: 0 };
    match write_unified(
        &mut counter,
        d,
        a_name,
        b_name,
        context_len,
        style,
        emphasis,
        scratch,
    ) {
        Ok(()) => {}
        Err(_) => {}
    }
    return counter.bytes as isize;
}

/// Returns `d` as a unified diff.
/// `.Exact` makes one allocation of exactly `unified_size` bytes. `.Grow` grows the vector while writing, then shrinks it to fit.
pub fn unified(
    d: &Text_Diff<'_>,
    a_name: &[u8],
    b_name: &[u8],
    context_len: isize,
    style: Style<'_>,
    emphasis: Emphasis,
    scratch: &mut [u8],
    sizing: Sizing,
) -> Vec<u8> {
    match sizing {
        Sizing::Exact => {
            let size = unified_size(d, a_name, b_name, context_len, style, emphasis, scratch);
            let mut out: Vec<u8> = Vec::with_capacity(size as usize);
            match write_unified(
                &mut out,
                d,
                a_name,
                b_name,
                context_len,
                style,
                emphasis,
                scratch,
            ) {
                Ok(()) => {}
                Err(e) => panic!("unified write failed: {}", e),
            }
            assert_eq!(
                out.len() as isize,
                size,
                "unified output outgrew its own size"
            );
            return out;
        }
        Sizing::Grow => {
            let mut out: Vec<u8> = Vec::new();
            match write_unified(
                &mut out,
                d,
                a_name,
                b_name,
                context_len,
                style,
                emphasis,
                scratch,
            ) {
                Ok(()) => {}
                Err(e) => panic!("unified write failed: {}", e),
            }
            out.shrink_to_fit();
            return out;
        }
    }
}
