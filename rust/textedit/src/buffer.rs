/*
The reference string object: a plain run of runes laid out with a fixed
character advance, optionally wrapped at a column. It is what a client would
write for a monospace field, and it is what the tests drive the editor with.

The layout rules this package relies on are all visible here: every row
consumes at least one character, a row always ends on a newline when there is
one before the wrap column, wrapped rows are pulled back to a word boundary so
words stay intact, and a start index at or past the end of the text reports an
empty row instead of running off the end.
*/

use crate::textedit::{Backend, Row};

// Buffer is a minimal in-memory string object: the runes being edited plus the
// metrics needed to lay them out. It implements [Backend] (it is the trait
// object the editor sees — Odin's `backend()` vtable view is the object
// itself in Rust, see [backend]).
//
// It is deliberately simple — fixed advance per character, one row per hard
// newline, greedy wrapping at `wrap_columns` — and it is not fast: every
// insertion reallocates the text. A real widget draws glyphs and will supply
// its own [Backend], with caching, and with per-character widths if it wants
// them.
#[derive(Debug, Clone)]
pub struct Buffer {
    // runes is the text, as the editor sees it: one rune per character, with
    // no encoding. It is public so a client can seed or read it directly, but
    // changing its length behind the editor's back leaves a stale caret until
    // the next operation that clamps — [key], [input_char], [paste] and
    // [cut] all clamp, [click] and [drag] do not need to since they compute
    // a fresh position anyway.
    pub runes: Vec<char>,
    // char_width is the pixel advance of every character. A proportional
    // layout would answer per character through [backend] instead.
    pub char_width: f32,
    // line_height is the distance from one row's baseline to the next, and
    // also the full height of a row (ymin 0, ymax line_height).
    pub line_height: f32,
    // wrap_columns is how many characters fit on a row before wrapping. Zero
    // (the default) means the text never wraps and rows are hard lines only.
    pub wrap_columns: isize,
    // newline is the character treated as a hard line break. It must match
    // the value the [Backend] this buffer hands out reports.
    pub newline: char,
    // (Odin's `allocator` owned `runes`; Vec owns its storage.)
}

impl Default for Buffer {
    fn default() -> Self {
        Buffer {
            runes: Vec::new(),
            char_width: 8.0,
            line_height: 16.0,
            wrap_columns: 0,
            newline: '\n',
        }
    }
}

// init prepares an empty buffer laid out with the given metrics. Rows are
// left-aligned, each `line_height` tall, and every character `char_width`
// wide. Re-initializing a buffer frees the text it was holding.
//
// (Odin's defaulted `char_width := 8`, `line_height := 16`,
// `wrap_columns := 0` split into the two procs below.)
pub fn init_with(b: &mut Buffer, char_width: f32, line_height: f32, wrap_columns: isize) {
    // delete(b.runes, b.allocator)
    b.runes = Vec::new();

    // b.allocator = allocator — Vec owns its storage
    b.char_width = char_width;
    b.line_height = line_height;
    b.wrap_columns = wrap_columns;
    b.newline = '\n';
}

// init with the Odin defaults: char_width = 8, line_height = 16, no wrap.
pub fn init(b: &mut Buffer) {
    init_with(b, 8.0, 16.0, 0)
}

// destroy releases the buffer's text.
pub fn destroy(b: &mut Buffer) {
    b.runes = Vec::new();
}

// set_text replaces the buffer's contents with the runes of `str`. No undo
// record is created — the editor is not involved — so seed a buffer before
// [init_state], or call [clear_state] afterwards.
pub fn set_text(b: &mut Buffer, s: &str) {
    // make([]rune, utf8.rune_count_in_string(str)) + decode loop — Rust
    // iteration over a &str decodes the same UTF-8 runes in order.
    b.runes = s.chars().collect();
}

// text returns the buffer's contents as a string. Handy for tests, and for
// pushing an edit back into an application's own model.
// text returns the buffer's contents as a string.
//
// In the Odin original the string was heap-allocated with the buffer's own
// allocator and belonged to the caller, who had to release it with
// `delete_string(s, b.allocator)`; the clone was not incidental because
// `strings.to_string` aliases the builder's bytes. Rust returns an owned
// String built exactly once.
pub fn text(b: &Buffer) -> String {
    let mut out = String::new();
    for r in &b.runes {
        out.push(*r);
    }
    out
}

// backend returns the [Backend] view of this buffer. It points at the [Buffer]
// itself, so it must not outlive it and must not be used after [destroy].
pub fn backend(b: &mut Buffer) -> &mut dyn Backend {
    b
}

// buffer_length implements [Backend.length].
fn buffer_length(b: &Buffer) -> isize {
    b.runes.len() as isize
}

// buffer_char_at implements [Backend.char_at].
fn buffer_char_at(b: &Buffer, i: isize) -> char {
    b.runes[i as usize]
}

// buffer_char_width implements [Backend.char_width]. Every character has the
// same advance, so the row and offset arguments are unused.
fn buffer_char_width(b: &Buffer, _row_start: isize, _i: isize) -> f32 {
    b.char_width
}

// buffer_delete_chars implements [Backend.delete_chars]. The tail slides down
// over the hole, as memmove would, and the text keeps its capacity.
//
// The Odin original copied into a right-sized buffer rather than reslicing
// (`delete` on a slice frees `len` elements, so a trimmed length would hand
// back a size it was never allocated with); Vec::drain keeps the capacity and
// drops the same characters, so the length-vs-capacity problem does not exist
// here — the hole removal is equivalent.
fn buffer_delete_chars(b: &mut Buffer, at: isize, count: isize) {
    if count <= 0 || at < 0 || at > b.runes.len() as isize {
        return;
    }
    let n = std::cmp::min(count, b.runes.len() as isize - at);
    b.runes.drain(at as usize..(at + n) as usize);
}

// buffer_insert_chars implements [Backend.insert_chars]. It fails only on an
// out-of-range `at`, and grows the text by reallocating.
fn buffer_insert_chars(b: &mut Buffer, at: isize, chars: &[char]) -> bool {
    if at < 0 || at > b.runes.len() as isize {
        return false;
    }
    if chars.is_empty() {
        return true;
    }

    // grown := make([]rune, old + len(chars)) + three copies —
    // Vec::splice inserts the same way in place.
    b.runes
        .splice(at as usize..at as usize, chars.iter().copied());
    true
}

// buffer_layout_row implements [Backend.layout_row]: the row starting at
// `row_start` runs to the next newline or to `wrap_columns` characters,
// whichever comes first — except that a row cut short by wrapping backs up to
// the last space in it, so words are not split. A word too long for a row is
// left to overflow it.
//
// A start index at or past the end of the text yields an empty row, which is
// how the editor recognises the end of the text.
fn buffer_layout_row(b: &Buffer, row_start: isize) -> Row {
    let n = b.runes.len() as isize;
    let mut r: Row = Row::default();
    if row_start >= n {
        return r;
    }

    let mut limit = n;
    if b.wrap_columns > 0 {
        limit = std::cmp::min(n, row_start + b.wrap_columns);
    }

    let mut end = limit;
    let mut hit_newline = false;
    for i in row_start..limit {
        if b.runes[i as usize] == b.newline {
            end = i + 1;
            hit_newline = true;
            break;
        }
    }

    // Cut short by wrapping rather than by a newline, so pull the break back
    // to the end of the last whole word in the row. A row with no space to
    // break at keeps the full width rather than making no progress.
    if !hit_newline && end < n {
        let mut backup: isize = 0;
        for i in row_start..end {
            // unicode.is_space(b.runes[i])
            if crate::textedit::unicode_is_space(b.runes[i as usize]) {
                backup = i + 1;
            }
        }
        if backup > row_start {
            end = backup;
        }
    }

    r.x0 = 0.0;
    r.x1 = b.char_width * (end - row_start) as f32;
    r.ymin = 0.0;
    r.ymax = b.line_height;
    r.baseline_y_delta = b.line_height;
    r.num_chars = end - row_start;
    r
}

// The [Buffer] implements [Backend] here (each impl item carries the comment
// of the Odin procedure it implements).
impl Backend for Buffer {
    fn length(&self) -> isize {
        buffer_length(self)
    }
    fn char_at(&self, i: isize) -> char {
        buffer_char_at(self, i)
    }
    fn char_width(&self, row_start: isize, i: isize) -> f32 {
        buffer_char_width(self, row_start, i)
    }
    fn layout_row(&self, row_start: isize) -> Row {
        buffer_layout_row(self, row_start)
    }
    fn delete_chars(&mut self, at: isize, count: isize) {
        buffer_delete_chars(self, at, count)
    }
    fn insert_chars(&mut self, at: isize, chars: &[char]) -> bool {
        buffer_insert_chars(self, at, chars)
    }
    fn newline(&self) -> char {
        self.newline
    }
}
