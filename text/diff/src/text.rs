//! Text tokenization, flag-aware comparison, and text diff results.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::compact::line_indent;
use crate::diff::{changes_make, diff_interned_scratch, Changes, Option_Flag, Options};
use crate::edit::{edit_iterate, edit_iterator_make, Edit_Iterator, Op};
use crate::intern::{intern_table_len, intern_text, text_token_at, Intern_Slot, Text_Tokens};
use crate::scratch::{Scratch, SCRATCH_ALIGN};
use crate::unicode::{
    decode_last_rune_in_bytes, decode_rune_in_bytes, fold_rune, is_digit, is_letter, is_space,
    rune_count_in_bytes, RUNE_SELF,
};

/// How text is split into tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Token {
    /// Up to and including `"\n"`; the last line may have no `"\n"`.
    #[default]
    Line,
    /// A run of letters, digits, and `'_'`, a run of whitespace, or any other single rune.
    Word,
    /// One rune; each byte of invalid UTF-8 is a rune of its own.
    Rune,
}

/// What to ignore when comparing tokens. Each flag applies to every token's text. A final `"\n"` is never ignored: a last line without one still differs from the same line with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text_Flag {
    /// `"a\r\n"` equals `"a\n"`.
    Ignore_CR,
    /// Whitespace at the end, before any final `"\n"`.
    Ignore_Trailing_Space,
    /// All whitespace, apart from a final `"\n"`.
    Ignore_All_Space,
    /// Simple per-rune case folding.
    Ignore_Case,
}

/// The set of text comparison flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Text_Flags(pub u8);

impl Text_Flags {
    /// The empty flag set (exact byte comparison).
    pub const EMPTY: Text_Flags = Text_Flags(0);
    /// Ignore a carriage return immediately before a final newline.
    pub const Ignore_CR: Text_Flags = Text_Flags(1);
    /// Ignore trailing whitespace before any final newline.
    pub const Ignore_Trailing_Space: Text_Flags = Text_Flags(2);
    /// Ignore all whitespace apart from a final newline.
    pub const Ignore_All_Space: Text_Flags = Text_Flags(4);
    /// Fold case with simple per-rune folding.
    pub const Ignore_Case: Text_Flags = Text_Flags(8);

    /// Returns whether `flag` is set.
    pub fn contains(self, flag: Text_Flag) -> bool {
        match flag {
            Text_Flag::Ignore_CR => return self.0 & 1 != 0,
            Text_Flag::Ignore_Trailing_Space => return self.0 & 2 != 0,
            Text_Flag::Ignore_All_Space => return self.0 & 4 != 0,
            Text_Flag::Ignore_Case => return self.0 & 8 != 0,
        }
    }

    /// Returns the union of two flag sets.
    pub fn union(self, other: Text_Flags) -> Text_Flags {
        return Text_Flags(self.0 | other.0);
    }
}

/// A diff of two byte strings. It owns only `changes`; `a` and `b` are borrowed.
#[derive(Debug)]
pub struct Text_Diff<'a> {
    /// The first input text.
    pub a: &'a [u8],
    /// The second input text.
    pub b: &'a [u8],
    /// The tokenization used.
    pub token: Token,
    /// The token-by-token change bits.
    pub changes: Changes,
}

/// A run of whole tokens as one substring. `.Equal` and `.Delete` spans come from `a`. `.Insert` spans come from `b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span<'a> {
    /// The operation of the span.
    pub op: Op,
    /// The substring covered by the span.
    pub text: &'a [u8],
}

/// Iterator over the spans of a [`Text_Diff`].
pub struct Span_Iterator<'a> {
    /// The text diff being iterated.
    pub d: &'a Text_Diff<'a>,
    /// The underlying edit iterator.
    pub edits: Edit_Iterator<'a>,
    /// Byte offset of the next token on the `a` side.
    pub a_pos: isize,
    /// Byte offset of the next token on the `b` side.
    pub b_pos: isize,
}

/// Returns the number of tokens in `s`: the `n` or `m` used to size `Changes` and scratch.
pub fn token_count(s: &[u8], token: Token) -> isize {
    let mut count: isize = 0;
    match token {
        Token::Line => {
            let mut i: usize = 0;
            while i < s.len() {
                if s[i] == b'\n' {
                    count += 1;
                }
                i += 1;
            }
            if !s.is_empty() && s[s.len() - 1] != b'\n' {
                count += 1;
            }
            return count;
        }
        Token::Rune => {
            // Count each byte of invalid UTF-8 as a rune.
            return rune_count_in_bytes(s);
        }
        Token::Word => {
            let mut pos: isize = 0;
            let len = s.len() as isize;
            while pos < len {
                count += 1;
                pos = _token_end(s, pos, token);
            }
            return count;
        }
    }
}

/// Returns the scratch bytes `diff_text_buffer` needs for `n` and `m` tokens.
/// The token IDs, and each line's indent with `.Indent_Heuristic`, last the whole diff. The token starts and the interning table share the rest with the algorithm, one after the other.
pub fn scratch_size_text(n: isize, m: isize, opts: Options) -> isize {
    let tokens = n + m;
    let mut kept = Scratch::bytes::<i32>(tokens);
    if opts.flags.contains(Option_Flag::Indent_Heuristic) {
        kept += Scratch::bytes::<u8>(tokens);
    }
    let interning = Scratch::bytes::<i32>(n + 1)
        + Scratch::bytes::<i32>(m + 1)
        + crate::intern::intern_scratch_size(tokens);
    let algorithm = crate::diff::algorithm_scratch_size(n, m, tokens, opts);
    return SCRATCH_ALIGN
        + kept
        + if interning > algorithm {
            interning
        } else {
            algorithm
        };
}

/// Exact byte equality callback for text interning.
fn text_equal_exact(x: &[u8], y: &[u8], _user_data: &mut ()) -> bool {
    return x == y;
}

/// Exact byte hash callback for text interning.
fn text_hash_exact(x: &[u8], _user_data: &mut ()) -> u64 {
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    return h.finish();
}

/// Diffs `a` and `b` into `changes`, sized for `token_count(a, token)` and `token_count(b, token)`. Never allocates.
/// # Panics
/// Panics when the inputs are too long, `changes` is sized for different inputs, `scratch` is too small, or `.Indent_Heuristic` is used on a non-line diff.
pub fn diff_text_buffer<'a>(
    a: &'a [u8],
    b: &'a [u8],
    mut changes: Changes,
    scratch: &mut [u8],
    token: Token,
    flags: Text_Flags,
    opts: Options,
) -> Text_Diff<'a> {
    let n = changes.n;
    let m = changes.m;

    assert!(a.len() < i32::MAX as usize, "text too long to diff");
    assert!(b.len() < i32::MAX as usize, "text too long to diff");
    assert!(n + m < i32::MAX as isize, "too many tokens to intern");

    let mut s = Scratch::new(scratch);
    let ids = s.take::<i32>(n + m);

    let mut indents: Option<&mut [u8]> = None;
    if opts.flags.contains(Option_Flag::Indent_Heuristic) {
        assert!(token == Token::Line, ".Indent_Heuristic needs a line diff");
        indents = Some(s.take::<u8>(n + m));
    }

    let interning_start = s.pos();
    let a_starts = s.take::<i32>(n + 1);
    let b_starts = s.take::<i32>(m + 1);

    _token_starts(a, token, a_starts);
    _token_starts(b, token, b_starts);
    let a_tokens = Text_Tokens {
        text: a,
        starts: &*a_starts,
    };
    let b_tokens = Text_Tokens {
        text: b,
        starts: &*b_starts,
    };
    match indents {
        Some(ref mut ind) => {
            let mut k: isize = 0;
            while k < n {
                ind[k as usize] = line_indent(text_token_at(&a_tokens, k));
                k += 1;
            }
            let mut k: isize = 0;
            while k < m {
                ind[(n + k) as usize] = line_indent(text_token_at(&b_tokens, k));
                k += 1;
            }
        }
        None => {}
    }
    let table = s.take::<Intern_Slot>(intern_table_len(n + m));

    let id_count: isize;
    if flags == Text_Flags::EMPTY {
        let mut unit: () = ();
        id_count = intern_text(
            &a_tokens,
            &b_tokens,
            text_equal_exact,
            text_hash_exact,
            &mut unit,
            ids,
            table,
        );
    } else {
        let mut flag_copy = flags;
        id_count = intern_text(
            &a_tokens,
            &b_tokens,
            _text_equal,
            _text_hash,
            &mut flag_copy,
            ids,
            table,
        );
    }
    s.set_pos(interning_start);

    let split = n as usize;
    let (ids_a, ids_b) = ids.split_at_mut(split);
    let indents_ref: Option<&[u8]> = match indents {
        Some(ref ind) => Some(&**ind),
        None => None,
    };
    diff_interned_scratch(
        ids_a,
        ids_b,
        indents_ref,
        id_count,
        &mut changes,
        &mut s,
        opts,
    );
    return Text_Diff {
        a,
        b,
        token,
        changes,
    };
}

/// Diffs `a` and `b`, allocating the result.
pub fn diff_text<'a>(
    a: &'a [u8],
    b: &'a [u8],
    token: Token,
    flags: Text_Flags,
    opts: Options,
) -> Text_Diff<'a> {
    let n = token_count(a, token);
    let m = token_count(b, token);
    let changes = changes_make(n, m);
    let scratch_len = scratch_size_text(n, m, opts);
    let mut scratch = vec![0u8; scratch_len as usize];
    return diff_text_buffer(a, b, changes, &mut scratch, token, flags, opts);
}

/// Frees `d`.
pub fn text_diff_destroy(_d: Text_Diff<'_>) {
    return;
}

/// Makes an iterator over the spans of `d`.
pub fn span_iterator_make<'a>(d: &'a Text_Diff<'a>) -> Span_Iterator<'a> {
    return Span_Iterator {
        d,
        edits: edit_iterator_make(&d.changes),
        a_pos: 0,
        b_pos: 0,
    };
}

/// Iterates over spans in order. Never allocates.
/// Returns `(span, true)` for each span, then `(empty, false)` once exhausted.
pub fn span_iterate<'a>(it: &mut Span_Iterator<'a>) -> (Span<'a>, bool) {
    let (e, ok) = edit_iterate(&mut it.edits);
    if !ok {
        return (
            Span {
                op: Op::Equal,
                text: b"",
            },
            false,
        );
    }
    let d = it.d;
    let d_token = d.token;
    let a_start = it.a_pos;
    let b_start = it.b_pos;
    it.a_pos = _skip_tokens(d.a, it.a_pos, e.a_hi - e.a_lo, d_token);
    it.b_pos = _skip_tokens(d.b, it.b_pos, e.b_hi - e.b_lo, d_token);

    let s: Span<'a>;
    match e.op {
        Op::Equal | Op::Delete => {
            s = Span {
                op: e.op,
                text: &d.a[a_start as usize..it.a_pos as usize],
            };
        }
        Op::Insert => {
            s = Span {
                op: e.op,
                text: &d.b[b_start as usize..it.b_pos as usize],
            };
        }
    }
    return (s, true);
}

/// Word classes used by `.Word` tokenization.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word_Class {
    Other,
    Word,
    Space,
}

/// Classifies a rune for `.Word` tokenization.
fn word_class(r: i32) -> Word_Class {
    if r == b'_' as i32
        || (r >= b'a' as i32 && r <= b'z' as i32)
        || (r >= b'A' as i32 && r <= b'Z' as i32)
        || (r >= b'0' as i32 && r <= b'9' as i32)
    {
        return Word_Class::Word;
    }
    if r == b'\t' as i32
        || r == b'\n' as i32
        || r == 0x0b
        || r == 0x0c
        || r == b'\r' as i32
        || r == b' ' as i32
    {
        return Word_Class::Space;
    }
    if r < RUNE_SELF {
        return Word_Class::Other;
    }
    if is_letter(r) || is_digit(r) {
        return Word_Class::Word;
    }
    if is_space(r) {
        return Word_Class::Space;
    }
    return Word_Class::Other;
}

/// Returns where the token starting at `s[pos]` ends.
pub(crate) fn _token_end(s: &[u8], pos: isize, token: Token) -> isize {
    match token {
        Token::Line => {
            let mut i = pos as usize;
            while i < s.len() {
                if s[i] == b'\n' {
                    return (i + 1) as isize;
                }
                i += 1;
            }
            return s.len() as isize;
        }
        Token::Rune => {
            let p = pos as usize;
            if (s[p] as i32) < RUNE_SELF {
                return pos + 1;
            }
            let (_r, width) = decode_rune_in_bytes(&s[p..]);
            return pos + width;
        }
        Token::Word => {
            // ASCII without decoding because most text will be mostly ASCII in practice with what gets diffed.
            let p = pos as usize;
            let mut r = s[p] as i32;
            let mut width: isize = 1;
            if r >= RUNE_SELF {
                let decoded = decode_rune_in_bytes(&s[p..]);
                r = decoded.0;
                width = decoded.1;
            }
            let class = word_class(r);
            let mut end = pos + width;
            if class == Word_Class::Other {
                return end;
            }
            let len = s.len() as isize;
            while end < len {
                let ep = end as usize;
                let mut next = s[ep] as i32;
                let mut next_width: isize = 1;
                if next >= RUNE_SELF {
                    let decoded = decode_rune_in_bytes(&s[ep..]);
                    next = decoded.0;
                    next_width = decoded.1;
                }
                if word_class(next) != class {
                    break;
                }
                end += next_width;
            }
            return end;
        }
    }
}

/// Returns where the `count` tokens from `s[pos]` end.
pub(crate) fn _skip_tokens(s: &[u8], pos: isize, count: isize, token: Token) -> isize {
    let mut p = pos;
    let mut t: isize = 0;
    while t < count {
        p = _token_end(s, p, token);
        t += 1;
    }
    return p;
}

/// Fills `starts` with where each token of `s` starts, then `len(s)`. `starts` must hold exactly one more than the tokens.
fn _token_starts(s: &[u8], token: Token, starts: &mut [i32]) {
    let mut k: usize = 0;
    let mut pos: isize = 0;
    let len = s.len() as isize;
    while pos < len {
        assert!(k < starts.len() - 1, "changes sized for different inputs");
        starts[k] = pos as i32;
        k += 1;
        pos = _token_end(s, pos, token);
    }
    assert!(k == starts.len() - 1, "changes sized for different inputs");
    starts[k] = s.len() as i32;
    return;
}

/// Compares the runes `Text_Reader` gives, with `user_data` pointing at the `Text_Flags`.
fn _text_equal(x: &[u8], y: &[u8], user_data: &mut Text_Flags) -> bool {
    let flags = *user_data;
    let mut rx = text_reader_make(x, flags);
    let mut ry = text_reader_make(y, flags);
    loop {
        let (cx, ok_x) = text_reader_next(&mut rx);
        let (cy, ok_y) = text_reader_next(&mut ry);
        if ok_x != ok_y || cx != cy {
            return false;
        }
        if !ok_x {
            return true;
        }
    }
}

/// FNV-1a over the runes `Text_Reader` gives, with `user_data` pointing at the `Text_Flags`.
fn _text_hash(x: &[u8], user_data: &mut Text_Flags) -> u64 {
    let flags = *user_data;
    let mut r = text_reader_make(x, flags);
    let mut h: u64 = 0xcbf29ce484222325;
    loop {
        let (c, ok) = text_reader_next(&mut r);
        if !ok {
            break;
        }
        h = (h ^ (c as u64)).wrapping_mul(0x100000001b3);
    }
    return h;
}

/// Reads a token's runes with `Text_Flags` applied: whitespace and carriage returns dropped, case folded.
struct Text_Reader<'a> {
    s: &'a [u8],
    pos: isize,
    /// Where the runes to read stop, before any final `"\n"` and whatever is ignored before it.
    end: isize,
    /// A final `"\n"` is still to be read.
    newline: bool,
    flags: Text_Flags,
}

/// Makes a reader for one token's bytes.
fn text_reader_make(s: &[u8], flags: Text_Flags) -> Text_Reader<'_> {
    let mut end = s.len() as isize;
    let mut newline = false;
    if end > 0 && s[(end - 1) as usize] == b'\n' {
        newline = true;
        end -= 1;
    }
    if flags.contains(Text_Flag::Ignore_CR) && newline && end > 0 && s[(end - 1) as usize] == b'\r'
    {
        end -= 1;
    }
    if flags.contains(Text_Flag::Ignore_Trailing_Space)
        || flags.contains(Text_Flag::Ignore_All_Space)
    {
        while end > 0 {
            let (c, width) = decode_last_rune_in_bytes(&s[..end as usize]);
            if !is_space(c) {
                break;
            }
            end -= width;
        }
    }
    return Text_Reader {
        s,
        pos: 0,
        end,
        newline,
        flags,
    };
}

/// Reads the next rune from `r`.
fn text_reader_next(r: &mut Text_Reader<'_>) -> (i32, bool) {
    while r.pos < r.end {
        let slice = &r.s[r.pos as usize..r.end as usize];
        let (mut c, width) = decode_rune_in_bytes(slice);
        r.pos += width;
        if r.flags.contains(Text_Flag::Ignore_All_Space) && is_space(c) {
            continue;
        }
        if r.flags.contains(Text_Flag::Ignore_Case) {
            c = fold_rune(c);
        }
        return (c, true);
    }
    if r.newline {
        r.newline = false;
        return (b'\n' as i32, true);
    }
    return (0, false);
}
