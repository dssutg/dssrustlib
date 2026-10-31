// Package textedit is the guts of a multi-line text-editing widget.
//
// This is a pure rewrite of stb_textedit.h (v1.14) by Sean Barrett,
// released under the MIT / public-domain licenses. The editing semantics —
// click/drag hit testing, cursor movement, selection handling and the
// fixed-capacity undo history — are transliterated faithfully from the
// original C; the macro-configured C interface has been reshaped into an
// ordinary package.
//
//   Credit:
//     Library  - Sean Barrett
//     Minor    - Ulf Winklemann, Fabian Giesen, Martins Mozeiko,
//                Louis Schnellbach
//     Bugfixes - Scott Graham, Daniel Keller, Omar Cornut, Dan Thompson
//     Port     - this Rust port by the dssrustlib maintainers
//
// The division of labour
//
// stb_textedit contains no text and no drawing. You supply the string being
// edited plus the metrics needed to lay it out, and this package maps user
// input (mouse, keys, cut/paste) into insertions and deletions, and updates
// the cursor, the selection and the undo history. All of that is delivered
// through a [Backend] vtable: the client's string object lives behind
// [Backend.user] and every slot is called with that pointer.
//
// (Rust port note: the original's `Backend` vtable with its `user: rawptr` became a
// `Backend` trait — the client object itself implements it, so `&mut Buffer`
// is passed where the original passed `^Backend`. The optional slots (`is_space`,
// `move_word_left`, `move_word_right`) keep their nil-slot fallbacks as
// default trait methods.)
//
// The layout contract is incremental, not absolute. [Backend.layout_row]
// answers "starting at character N, what does the next row look like?", and
// the cursor walks the text by repeatedly asking that question. There is no
// "where is character N" query and no cached layout, which is what makes the
// package usable from an immediate-mode UI that rebuilds its layout every
// frame. [Backend.layout_row] must report a positive `num_chars` for any
// start index inside the text (a row always consumes at least the newline
// that ends it), and zero for a start index at or past the end — the editor
// relies on that to find the end of the text and to stop vertical movement.
//
// Word wrapping is likewise the client's job: layout rows are the only place
// a line break can be introduced, so a widget with a narrow viewport puts its
// wrap points there. [Buffer], the reference string object in this package,
// implements a fixed-advance layout with optional column wrapping.
//
// Quick start
//
// ```text
// buf: Buffer
// init(&buf, char_width = 7, line_height = 14, wrap_columns = 80)
// defer destroy(&buf)
// set_text(&buf, "hello")
//
// state: State
// init_state(&state)
// defer destroy_state(&state)
//
// edit := buffer_backend(&buf)
// click(edit, &state, 12, 3)                     // mouse down
// drag(edit, &state, 40, 3)                      // mouse drag
// key(edit, &state, Key{code = .Backspace})      // backspace
// input_char(edit, &state, 'x')                  // typed text
// key(edit, &state, Key{code = .Undo})
//
// // draw the text, then the caret at state.cursor and the highlighted
// // range [min(state.select_start, state.select_end), max(...))
// ```
//
// The undo history
//
// Undo and redo share one pair of fixed-capacity buffers, exactly as in the C:
// undo records grow from the front of [Undo_State.records] while redo records
// occupy its tail, and undo characters grow from the front of
// [Undo_State.chars] while redo characters occupy its tail. When a buffer
// fills, the oldest undo record is discarded, so the editable history is
// bounded rather than unbounded (stb's default is 99 records / 999
// characters). The C picks those two limits at compile time with
// STB_TEXTEDIT_UNDOSTATECOUNT / STB_TEXTEDIT_UNDOCHARCOUNT; here they are
// arguments to [init_state], which is also what lets a caller trade state size
// for history depth — and lets a test drive the discard paths with a
// three-character undo buffer.
//
// A deletion stores the characters it removed, so it can be undone. An
// insertion stores nothing, so [Undo_State.chars] only fills up as text is
// deleted. Deletions do not fail: a client whose [Backend.insert_chars] refuses
// an insertion (a single-line field, a length cap) gets the selection deleted
// anyway, exactly as in stb, and the text is restored by an undo.
//
// Deviations from the C, all deliberate
//
//   - [Backend] is a vtable instead of ~20 macros, and it is required: the
//     core has no built-in string object. [Buffer] is a working one.
//   - Keys are a [Key] struct (code + modifier flags) rather than one integer
//     with a shift bit, and text input is [input_char] rather than a
//     STB_TEXTEDIT_KEYTOTEXT callback, so the core no longer needs to guess
//     whether an integer is a command or a character.
//   - STB_TEXTEDIT_CHARTYPE is [rune] and STB_TEXTEDIT_POSITIONTYPE is `int`.
//   - The undo buffers are heap-allocated and configurable rather than inline
//     arrays sized by #define; `init_state` / `destroy_state` own that.
//   - `row_count_per_page` below 1 is treated as 1. The C requires the field
//     to be positive and silently does nothing when it is 0.
//   - One out-of-bounds `memmove` in stb's redo-discard path is fixed rather
//     than reproduced; see [discard_redo].
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod buffer;
pub mod textedit;

#[cfg(test)]
mod textedit_test;

pub use buffer::*;
pub use textedit::*;
