//! Emphasis highlighting of changed parts within changed lines.
//! Emphasis highlights the changed part of changed lines. It works on blocks: the deleted lines of a change and the inserted lines after them. A block with only one side has nothing to compare.
//! - `.Prefix_Suffix` pairs the lines of a block in order when both sides have as many. It highlights what lies between their common prefix and suffix. - `.Words` diffs the words of the deleted text against those of the inserted text. It highlights the changed words, even across lines.
//! Parts sharing nothing but whitespace stay plain. Highlighting all of them would say nothing.

use std::io::Write;

use crate::diff::{changes_from_buffer, changes_size, is_deleted, is_inserted, Changes};
use crate::edit::{edit_iterate, edit_iterator_make, Op};
use crate::scratch::{Scratch, SCRATCH_ALIGN};
use crate::text::{
    diff_text_buffer, scratch_size_text, span_iterate, span_iterator_make, token_count, Text_Diff,
    Text_Flags, Token,
};
use crate::unicode::{decode_rune_in_bytes, is_space, rune_start};
use crate::unified::{Emphasis, Style, Unified_Iterator, Unified_Kind, Unified_Line};

/// One `.Delete` edit and the `.Insert` edit straight after it, being written.
pub(crate) struct Emphasis_Block<'a> {
    pub(crate) active: bool,
    pub(crate) emphasis: Emphasis,
    /// The block's deleted and inserted lines, newlines included.
    pub(crate) del: &'a [u8],
    pub(crate) ins: &'a [u8],
    /// Byte offset in `del` and `ins` of the next line to be written.
    pub(crate) del_line: isize,
    pub(crate) ins_line: isize,
    /// `.Prefix_Suffix`: byte offset of the next line's partner on the other side.
    pub(crate) del_partner: isize,
    pub(crate) ins_partner: isize,
    /// `.Words`: the word diff of `del` against `ins`, and the next word on each side.
    pub(crate) words: Changes,
    pub(crate) del_word: Word_Cursor,
    pub(crate) ins_word: Word_Cursor,
}

impl<'a> Default for Emphasis_Block<'a> {
    fn default() -> Emphasis_Block<'a> {
        return Emphasis_Block {
            active: false,
            emphasis: Emphasis::None,
            del: b"",
            ins: b"",
            del_line: 0,
            ins_line: 0,
            del_partner: 0,
            ins_partner: 0,
            words: Changes::default(),
            del_word: Word_Cursor::default(),
            ins_word: Word_Cursor::default(),
        };
    }
}

/// Position of the next word in an emphasis block side.
#[derive(Clone, Copy, Default)]
pub(crate) struct Word_Cursor {
    /// Byte offset of the word.
    pub(crate) pos: isize,
    /// Which word it is.
    pub(crate) index: isize,
}

/// Returns the scratch bytes `write_unified`, `unified_size`, and `unified` need for `emphasis`. 0 unless it is `.Words`.
pub fn emphasis_scratch_size(d: &Text_Diff<'_>, emphasis: Emphasis) -> isize {
    if emphasis != Emphasis::Words {
        return 0;
    }
    assert!(d.token == Token::Line, "emphasis needs a line diff");

    let mut largest: isize = 0;
    let mut a_pos: isize = 0;
    let mut b_pos: isize = 0;
    let mut del: &[u8] = b"";
    let mut it = edit_iterator_make(&d.changes);
    loop {
        let (e, ok) = edit_iterate(&mut it);
        if !ok {
            break;
        }
        let a_end = crate::text::_skip_tokens(d.a, a_pos, e.a_hi - e.a_lo, Token::Line);
        let b_end = crate::text::_skip_tokens(d.b, b_pos, e.b_hi - e.b_lo, Token::Line);

        match e.op {
            Op::Equal => {
                del = b"";
            }
            Op::Delete => {
                del = &d.a[a_pos as usize..a_end as usize];
            }
            Op::Insert => {
                if !del.is_empty() {
                    let n = token_count(del, Token::Word);
                    let m = token_count(&d.b[b_pos as usize..b_end as usize], Token::Word);
                    let size = words_scratch_size(n, m);
                    if size > largest {
                        largest = size;
                    }
                }
                del = b"";
            }
        }

        a_pos = a_end;
        b_pos = b_end;
    }
    return largest;
}

/// The scratch the word diff of a block of `n` and `m` words needs, its `Changes` included.
fn words_scratch_size(n: isize, m: isize) -> isize {
    return SCRATCH_ALIGN
        + Scratch::bytes::<u64>(changes_size(n, m))
        + scratch_size_text(n, m, crate::diff::Options::default());
}

/// Whether every rune of `s` is whitespace.
fn is_all_space(s: &[u8]) -> bool {
    let mut pos: isize = 0;
    let end = s.len() as isize;
    while pos < end {
        let (r, width) = decode_rune_in_bytes(&s[pos as usize..end as usize]);
        if !is_space(r) {
            return false;
        }
        pos += width;
    }
    return true;
}

/// Sets up the block starting at `line`: the first line of the iterator's `.Delete` edit. Leaves it inactive when there is nothing to compare it with.
pub(crate) fn emphasis_block_make<'a>(
    it: &Unified_Iterator<'a>,
    line: Unified_Line<'a>,
    emphasis: Emphasis,
    scratch: &mut [u8],
) -> Emphasis_Block<'a> {
    let d = it.d;
    let del = it.edit;

    // The iterator has already moved past `line`.
    let mut line_len = line.text.len() as isize;
    if !it.no_newline {
        line_len += 1;
    }
    let del_start = it.a_pos - line_len;
    let del_end = crate::text::_skip_tokens(d.a, del_start, del.a_hi - del.a_lo, Token::Line);

    let mut block = Emphasis_Block::default();
    let mut peek = it.edits;
    let (ins, has_ins) = edit_iterate(&mut peek);
    if !has_ins || ins.op != Op::Insert {
        return block;
    }
    let ins_end = crate::text::_skip_tokens(d.b, it.b_pos, ins.b_hi - ins.b_lo, Token::Line);

    block.emphasis = emphasis;
    block.del = &d.a[del_start as usize..del_end as usize];
    block.ins = &d.b[it.b_pos as usize..ins_end as usize];

    match emphasis {
        Emphasis::None => {
            return block;
        }
        Emphasis::Prefix_Suffix => {
            block.active = del.a_hi - del.a_lo == ins.b_hi - ins.b_lo;
        }
        Emphasis::Words => {
            let n = token_count(block.del, Token::Word);
            let m = token_count(block.ins, Token::Word);
            assert!(
                scratch.len() as isize >= words_scratch_size(n, m),
                ".Words emphasis needs `emphasis_scratch_size` bytes of scratch"
            );

            let mut s = Scratch::new(scratch);
            let bits = s.take::<u64>(changes_size(n, m));
            let initial = changes_from_buffer(n, m, bits);
            let tail = s.remaining_mut();
            let words_diff = diff_text_buffer(
                block.del,
                block.ins,
                initial,
                tail,
                Token::Word,
                Text_Flags::EMPTY,
                crate::diff::Options::default(),
            );

            // Sharing only whitespace, such as the line breaks, is not having anything in common.
            let mut spans = span_iterator_make(&words_diff);
            loop {
                let (span, ok) = span_iterate(&mut spans);
                if !ok {
                    break;
                }
                if span.op == Op::Equal && !is_all_space(span.text) {
                    block.active = true;
                    break;
                }
            }
            block.words = words_diff.changes;
        }
    }
    return block;
}

/// State of the styled writer for one emphasised line.
struct Pen<'w, 'a> {
    w: &'w mut dyn Write,
    base: &'a [u8],
    emph: &'a [u8],
    reset: &'a [u8],
    emphasized: bool,
    /// A colour is on: `reset` is due before the next one or at the end.
    colored: bool,
}

/// Writes raw bytes to a writer.
fn write_bytes(w: &mut dyn Write, bytes: &[u8]) -> std::io::Result<()> {
    return w.write_all(bytes);
}

/// Writes the base colour of a pen when it has one.
fn pen_start(p: &mut Pen<'_, '_>) -> std::io::Result<()> {
    if !p.base.is_empty() {
        match write_bytes(&mut *p.w, p.base) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
        p.colored = true;
    }
    return Ok(());
}

/// Writes one piece of text with or without emphasis.
fn pen_write(p: &mut Pen<'_, '_>, text: &[u8], emphasized: bool) -> std::io::Result<()> {
    if text.is_empty() {
        return Ok(());
    }

    if emphasized && !p.emphasized {
        if !p.emph.is_empty() {
            match write_bytes(&mut *p.w, p.emph) {
                Ok(()) => {}
                Err(e) => return Err(e),
            }
            p.colored = true;
        }
    } else if !emphasized && p.emphasized {
        if p.colored {
            match write_bytes(&mut *p.w, p.reset) {
                Ok(()) => {}
                Err(e) => return Err(e),
            }
            p.colored = false;
        }
        match pen_start(p) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
    }
    p.emphasized = emphasized;

    return write_bytes(&mut *p.w, text);
}

/// Writes the reset colour of a pen when a colour is on.
fn pen_end(p: &mut Pen<'_, '_>) -> std::io::Result<()> {
    if p.colored {
        return write_bytes(&mut *p.w, p.reset);
    }
    return Ok(());
}

/// The line at `s[pos]` without its `"\n"`, and where the next line starts.
fn line_at(s: &[u8], pos: isize) -> (&[u8], isize) {
    let next = crate::text::_token_end(s, pos, Token::Line);
    let mut text = &s[pos as usize..next as usize];
    if !text.is_empty() && text[text.len() - 1] == b'\n' {
        text = &text[..text.len() - 1];
    }
    return (text, next);
}

/// Writes a deleted or inserted line of `block`, highlighting its changed part.
pub(crate) fn write_emphasized(
    w: &mut dyn Write,
    block: &mut Emphasis_Block<'_>,
    kind: Unified_Kind,
    text: &[u8],
    style: Style<'_>,
) -> std::io::Result<()> {
    let mut base = style.delete;
    let mut emph = style.delete_emphasis;
    let mut prefix: &[u8] = b"-";
    if kind == Unified_Kind::Insert {
        base = style.insert;
        emph = style.insert_emphasis;
        prefix = b"+";
    }
    let mut pen = Pen {
        w,
        base,
        emph,
        reset: style.reset,
        emphasized: false,
        colored: false,
    };
    match pen_start(&mut pen) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }
    match write_bytes(&mut *pen.w, prefix) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }

    match block.emphasis {
        Emphasis::None => match write_bytes(&mut *pen.w, text) {
            Ok(()) => {}
            Err(e) => return Err(e),
        },
        Emphasis::Prefix_Suffix => {
            let partner: &[u8];
            if kind == Unified_Kind::Delete {
                let ins = block.ins;
                let (p, next) = line_at(ins, block.ins_partner);
                partner = p;
                block.ins_partner = next;
            } else {
                let del = block.del;
                let (p, next) = line_at(del, block.del_partner);
                partner = p;
                block.del_partner = next;
            }

            let (prefix_len, suffix_len) = _common_affixes(text, partner);
            if prefix_len == 0 && suffix_len == 0 {
                match write_bytes(&mut *pen.w, text) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
            } else {
                let plen = prefix_len as usize;
                let slen = suffix_len as usize;
                match pen_write(&mut pen, &text[..plen], false) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match pen_write(&mut pen, &text[plen..text.len() - slen], true) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                match pen_write(&mut pen, &text[text.len() - slen..], false) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        Emphasis::Words => {
            let is_ins = kind == Unified_Kind::Insert;
            let src: &[u8];
            let line_pos: isize;
            if is_ins {
                src = block.ins;
                line_pos = block.ins_line;
            } else {
                src = block.del;
                line_pos = block.del_line;
            }
            let line_end = line_pos + text.len() as isize;

            loop {
                let cursor_pos: isize;
                if is_ins {
                    cursor_pos = block.ins_word.pos;
                } else {
                    cursor_pos = block.del_word.pos;
                }
                if cursor_pos >= line_end {
                    break;
                }
                let word_end = crate::text::_token_end(src, cursor_pos, Token::Word);
                let index: isize;
                if is_ins {
                    index = block.ins_word.index;
                } else {
                    index = block.del_word.index;
                }
                let changed: bool;
                if is_ins {
                    changed = is_inserted(&block.words, index);
                } else {
                    changed = is_deleted(&block.words, index);
                }
                // A word of whitespace can run on past the end of the line, into the next.
                let lo = std::cmp::max(cursor_pos, line_pos);
                let hi = std::cmp::min(word_end, line_end);
                match pen_write(&mut pen, &src[lo as usize..hi as usize], changed) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
                if word_end > line_end {
                    break;
                }
                if is_ins {
                    block.ins_word.pos = word_end;
                    block.ins_word.index += 1;
                } else {
                    block.del_word.pos = word_end;
                    block.del_word.index += 1;
                }
            }
        }
    }

    if kind == Unified_Kind::Delete {
        let del = block.del;
        let (_t, next) = line_at(del, block.del_line);
        block.del_line = next;
    } else {
        let ins = block.ins;
        let (_t, next) = line_at(ins, block.ins_line);
        block.ins_line = next;
    }
    match pen_end(&mut pen) {
        Ok(()) => {}
        Err(e) => return Err(e),
    }
    return pen.w.write_all(b"\n");
}

/// Returns how many bytes `x` and `y` share at the start and at the end, on rune boundaries and without overlapping.
pub(crate) fn _common_affixes(x: &[u8], y: &[u8]) -> (isize, isize) {
    let n = std::cmp::min(x.len() as isize, y.len() as isize);
    let mut prefix: isize = 0;
    while prefix < n && x[prefix as usize] == y[prefix as usize] {
        prefix += 1;
    }
    while prefix > 0 && !(rune_starts(x, prefix) && rune_starts(y, prefix)) {
        prefix -= 1;
    }

    let mut suffix: isize = 0;
    while suffix < n - prefix
        && x[(x.len() as isize - 1 - suffix) as usize]
            == y[(y.len() as isize - 1 - suffix) as usize]
    {
        suffix += 1;
    }
    while suffix > 0
        && !(rune_starts(x, x.len() as isize - suffix) && rune_starts(y, y.len() as isize - suffix))
    {
        suffix -= 1;
    }
    return (prefix, suffix);
}

/// Whether a rune starts at `s[i]`, counting the end of `s` as a start.
fn rune_starts(s: &[u8], i: isize) -> bool {
    return i >= s.len() as isize || rune_start(s[i as usize]);
}
