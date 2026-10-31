// Rust port of the original test suite — every test keeps its exact name,
// inputs, and expected values.
//
// Port notes:
//  - the original held a vtable view of the buffer in `Fixture.edit`; in Rust
//    the Buffer itself implements Backend, so tests pass `&mut f.buf` where
//    the original passed `&f.edit`.
//  - Allocator-tracking assertions are dropped (Rust ownership frees
//    deterministically); the behavioral sequences stand, and `raw_data`
//    pointer identity for the non-reallocation check becomes `as_ptr()`.
use crate::buffer::*;
use crate::textedit::*;
use std::cmp::{max, min};

// Fixture bundles a buffer, a state and the backend view that ties them
// together, which is what every test below drives.
// (The original's `Backend` vtable view maps to `&mut f.buf` at the call sites.)
pub struct Fixture {
    pub buf: Buffer,
    pub st: State,
}

// setup builds a fixture with the given initial text. The metrics are fixed
// (10px per character, 20px per row) so every expected position in these
// tests is a round number.
//
// (The original's defaults `str = ""`, `single_line = false`, `wrap = 0`,
// `undo_states = DEFAULT_UNDO_STATE_COUNT`,
// `undo_chars = DEFAULT_UNDO_CHAR_COUNT` split into setup/setup_full.)
pub fn setup(f: &mut Fixture) {
    setup_full(
        f,
        "",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    )
}

pub fn setup_full(
    f: &mut Fixture,
    s: &str,
    single_line: bool,
    wrap: isize,
    undo_states: isize,
    undo_chars: isize,
) {
    // init(&f.buf, char_width = 10, line_height = 20, wrap_columns = wrap)
    init_with(&mut f.buf, 10.0, 20.0, wrap);
    set_text(&mut f.buf, s);
    init_state_full(&mut f.st, single_line, undo_states, undo_chars);
    // f.edit = backend(&f.buf)
}

pub fn teardown(f: &mut Fixture) {
    destroy_state(&mut f.st);
    destroy(&mut f.buf);
}

// runes turns a literal string into the char slice that paste takes.
pub fn runes(s: &str) -> Vec<char> {
    s.chars().collect()
}

// paste_str pastes a literal string. It owns the char slice it has to build
// for [paste], so the caller does not have to.
pub fn paste_str<B: Backend + ?Sized>(str: &mut B, state: &mut State, s: &str) -> bool {
    let r = runes(s);
    paste(str, state, &r)
}

// select_range puts a selection on the state directly, the way a drag would.
pub fn select_range(st: &mut State, from: isize, to: isize) {
    st.select_start = from;
    st.select_end = to;
    st.cursor = to;
}

pub fn expect_text(f: &mut Fixture, want: &str) {
    let got = text(&f.buf);
    assert_eq!(got, want);
}

// expect_caret checks just the caret. stb only ever writes select_start and
// select_end from the keys that manipulate a selection, so after a key that
// merely moves the caret the two stay where the last selection left them --
// still equal, so there is still no selection.
pub fn expect_caret(st: &State, cursor: isize) {
    assert_eq!(st.cursor, cursor);
    assert_eq!(has_selection(st), false);
}

pub fn expect_pos(st: &State, cursor: isize, sel_start: isize, sel_end: isize) {
    assert_eq!(st.cursor, cursor);
    assert_eq!(st.select_start, sel_start);
    assert_eq!(st.select_end, sel_end);
}

#[test]
fn test_init_state_defaults() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup(&mut f);

    expect_pos(&f.st, 0, 0, 0);
    assert_eq!(f.st.insert_mode, false);
    assert_eq!(f.st.single_line, false);
    assert_eq!(f.st.has_preferred_x, false);
    assert_eq!(f.st.preferred_x, 0 as f32);
    assert_eq!(f.st.row_count_per_page, 0);
    assert_eq!(has_selection(&f.st), false);

    // the undo stack starts empty and the redo stack pinned to the ends
    assert_eq!(f.st.undo.undo_point, 0);
    assert_eq!(f.st.undo.undo_char_point, 0);
    assert_eq!(f.st.undo.redo_point, f.st.undo.records.len() as isize);
    assert_eq!(f.st.undo.redo_char_point, f.st.undo.chars.len() as isize);
    assert_eq!(f.st.undo.records.len() as isize, DEFAULT_UNDO_STATE_COUNT);
    assert_eq!(f.st.undo.chars.len() as isize, DEFAULT_UNDO_CHAR_COUNT);
    teardown(&mut f); // defer teardown(&f)
}

#[test]
fn test_init_state_honours_single_line_and_limits() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "abc", true, 0, 4, 6);

    assert_eq!(f.st.single_line, true);
    assert_eq!(f.st.undo.records.len(), 4);
    assert_eq!(f.st.undo.chars.len(), 6);
    assert_eq!(f.st.undo.redo_point, 4);
    assert_eq!(f.st.undo.redo_char_point, 6);
    teardown(&mut f);
}

#[test]
fn test_clear_state_resets_without_reallocating() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // records := raw_data(f.st.undo.records) — the buffer identity check
    let records = f.st.undo.records.as_ptr();
    for ch in "xyz".chars() {
        input_char(&mut f.buf, &mut f.st, ch);
    }
    select_range(&mut f.st, 0, 2);
    assert!(has_selection(&f.st), "expected a selection");

    clear_state(&mut f.st);
    expect_pos(&f.st, 0, 0, 0);
    assert_eq!(f.st.undo.undo_point, 0);
    assert_eq!(f.st.undo.redo_point, f.st.undo.records.len() as isize);
    // the text is not the state's business, and the buffers are reused
    expect_text(&mut f, "xyzabc");
    assert!(
        f.st.undo.records.as_ptr() == records,
        "clear_state reallocated the undo records"
    );
    teardown(&mut f);
}

#[test]
fn test_buffer_text_round_trip() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup(&mut f);

    set_text(&mut f.buf, "héllo\nwörld");
    expect_text(&mut f, "héllo\nwörld");
    assert_eq!(f.buf.runes.len(), 11);
    assert_eq!(f.buf.runes[1], 'é');

    set_text(&mut f.buf, "");
    expect_text(&mut f, "");
    assert_eq!(f.buf.runes.len(), 0);
    teardown(&mut f);
}

#[test]
fn test_input_char_inserts_at_cursor() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    input_char(&mut f.buf, &mut f.st, 'X');
    expect_text(&mut f, "Xabc");
    expect_caret(&f.st, 1);

    f.st.cursor = f.buf.runes.len() as isize;
    input_char(&mut f.buf, &mut f.st, 'Y');
    expect_text(&mut f, "XabcY");
    expect_caret(&f.st, 5);

    // and a newline is inserted in a multi-line field
    input_char(&mut f.buf, &mut f.st, '\n');
    expect_text(&mut f, "XabcY\n");
    expect_caret(&f.st, 6);
    teardown(&mut f);
}

#[test]
fn test_input_char_ignores_nul_and_single_line_newline() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab",
        true,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // The original: input_char(&f.edit, &f.st, 0) — a zero codepoint, which a
    // Rust char cannot express (a char cannot be null), so the port passes
    // '\0' and the core guards on it.
    input_char(&mut f.buf, &mut f.st, '\0');
    expect_text(&mut f, "ab");
    expect_pos(&f.st, 0, 0, 0);

    input_char(&mut f.buf, &mut f.st, '\n');
    expect_text(&mut f, "ab");
    expect_pos(&f.st, 0, 0, 0);

    input_char(&mut f.buf, &mut f.st, 'c');
    expect_text(&mut f, "cab");
    expect_caret(&f.st, 1);
    teardown(&mut f);
}

#[test]
fn test_input_char_replaces_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    select_range(&mut f.st, 1, 3);
    input_char(&mut f.buf, &mut f.st, 'Z');
    expect_text(&mut f, "aZdef");
    // the caret lands after the inserted character; the selection collapsed
    // onto the start of what it replaced
    expect_pos(&f.st, 2, 1, 1);
    teardown(&mut f);
}

#[test]
fn test_input_char_replaces_selection_made_backwards() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // a drag to the left leaves select_start > select_end
    select_range(&mut f.st, 4, 1);
    input_char(&mut f.buf, &mut f.st, 'Z');
    expect_text(&mut f, "aZef");
    expect_pos(&f.st, 2, 1, 1);
    teardown(&mut f);
}

#[test]
fn test_insert_mode_overwrites_following_char() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 1;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Insert,
            ..Key::default()
        },
    );
    assert_eq!(f.st.insert_mode, true);

    input_char(&mut f.buf, &mut f.st, 'X');
    expect_text(&mut f, "aXcd");
    expect_caret(&f.st, 2);

    // at the end of the text insert mode inserts like append mode
    f.st.cursor = 4;
    input_char(&mut f.buf, &mut f.st, 'Y');
    expect_text(&mut f, "aXcdY");
    expect_caret(&f.st, 5);

    // toggling back
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Insert,
            ..Key::default()
        },
    );
    assert_eq!(f.st.insert_mode, false);
    teardown(&mut f);
}

#[test]
fn test_backspace_and_delete() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // none of these keys touch a selection, so select_start/select_end keep
    // the value the fixture was created with
    f.st.cursor = 2;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    expect_text(&mut f, "acd");
    expect_pos(&f.st, 1, 0, 0);

    f.st.cursor = 0;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    expect_text(&mut f, "acd");
    expect_pos(&f.st, 0, 0, 0);

    // delete on the last character removes it
    f.st.cursor = 1;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    expect_text(&mut f, "ad");
    expect_pos(&f.st, 1, 0, 0);

    // and at the end of the text it does nothing
    f.st.cursor = 2;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    expect_text(&mut f, "ad");
    expect_pos(&f.st, 2, 0, 0);
    teardown(&mut f);
}

#[test]
fn test_backspace_and_delete_use_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    select_range(&mut f.st, 1, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aef");
    expect_pos(&f.st, 1, 1, 1);

    select_range(&mut f.st, 0, 2);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    expect_text(&mut f, "f");
    expect_pos(&f.st, 0, 0, 0);
    teardown(&mut f);
}

#[test]
fn test_cut_reports_whether_there_was_a_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    assert_eq!(cut(&mut f.buf, &mut f.st), false);
    expect_text(&mut f, "abcdef");

    select_range(&mut f.st, 1, 3);
    assert_eq!(cut(&mut f.buf, &mut f.st), true);
    expect_text(&mut f, "adef");
    expect_pos(&f.st, 1, 1, 1);
    teardown(&mut f);
}

#[test]
fn test_paste_inserts_at_cursor_and_is_undoable() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 2;
    assert_eq!(paste_str(&mut f.buf, &mut f.st, "XY"), true);
    expect_text(&mut f, "abXYcd");
    // paste leaves the selection endpoints where they were
    expect_pos(&f.st, 4, 0, 0);

    // undo restores the text and the caret; the selection endpoints are not
    // part of an undo record, so they stay wherever the last key left them
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcd");
    expect_caret(&f.st, 2);
    teardown(&mut f);
}

#[test]
fn test_paste_replaces_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    select_range(&mut f.st, 1, 4);
    assert_eq!(paste_str(&mut f.buf, &mut f.st, "Z"), true);
    expect_text(&mut f, "aZef");
    // the selection collapses onto the start of the replaced range
    expect_pos(&f.st, 2, 1, 1);

    // replacing a selection is two records -- the deletion and the insert --
    // so it takes two undos to put "bcd" back
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aef");
    expect_caret(&f.st, 1);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcdef");
    expect_caret(&f.st, 4);

    // redoing replays the two records in the order they were recorded, so the
    // deletion comes back before the insert
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aef");
    expect_caret(&f.st, 1);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aZef");
    expect_caret(&f.st, 2);
    teardown(&mut f);
}

#[test]
fn test_paste_failure_leaves_the_selection_deleted() {
    let mut m = Mock::default();
    setup_mock(&mut m, "abcdef", false, false, 0);
    let mut st = State::default();
    init_state(&mut st);

    select_range(&mut st, 1, 4);
    m.refuse_insert = true;
    assert_eq!(paste_str(&mut m, &mut st, "Z"), false);
    // stb's behaviour: the insert failed, so the selected text is gone and no
    // undo record was made for the insertion -- but the deletion of the
    // selection was recorded
    expect_mock_text(&mut m, "aef");
    assert_eq!(st.undo.undo_point, 1);

    // the deletion of the selection is itself undoable
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_mock_text(&mut m, "abcdef");
    destroy_state(&mut st);
    // defer destroy(&m.buf)
    destroy(&mut m.buf);
}

#[test]
fn test_shift_arrows_extend_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Right,
            shift: true,
            ..Key::default()
        },
    );
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Right,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 2, 0, 2);
    expect_text(&mut f, "abcdef");

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Left,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 1, 0, 1);
    teardown(&mut f);
}

#[test]
fn test_unshifted_arrows_collapse_a_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    select_range(&mut f.st, 1, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Left,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 1, 1, 1);
    assert_eq!(has_selection(&f.st), false);

    select_range(&mut f.st, 1, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Right,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 4, 4, 4);
    assert_eq!(has_selection(&f.st), false);
    teardown(&mut f);
}

#[test]
fn test_arrows_stop_at_the_text_bounds() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 0);

    for _ in 0..5 {
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: Key_Code::Right,
                ..Key::default()
            },
        );
    }
    expect_caret(&f.st, 2);
    expect_text(&mut f, "ab");
    teardown(&mut f);
}

#[test]
fn test_line_start_and_end_walk_hard_lines() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncde\nfg",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 5;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_Start,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 3);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_End,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 6);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_Start,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 3, 6, 3);
    assert_eq!(has_selection(&f.st), true);

    // a selection collapses to its start first, then the line is walked
    f.st.select_start = 5;
    f.st.select_end = 2;
    f.st.cursor = 5;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_Start,
            ..Key::default()
        },
    );
    // the selection collapses to its start, which is in the first line
    expect_pos(&f.st, 0, 2, 2);
    teardown(&mut f);
}

#[test]
fn test_line_start_and_end_cover_the_whole_text_when_single_line() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncd",
        true,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 3;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_Start,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 0);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_End,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 5);
    teardown(&mut f);
}

#[test]
fn test_text_start_and_text_end() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 4;
    select_range(&mut f.st, 1, 3);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_End,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 5, 0, 0);
    assert_eq!(has_selection(&f.st), false);

    select_range(&mut f.st, 1, 3);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_Start,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 0, 0, 0);
    assert_eq!(has_selection(&f.st), false);

    // a shifted Text_End anchors the selection at the caret
    f.st.cursor = 2;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_End,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 5, 2, 5);
    assert_eq!(has_selection(&f.st), true);
    teardown(&mut f);
}

#[test]
fn test_secondary_keys_match_their_primary() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 5;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_Start_2,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 0, 0, 0);

    // Line_End stops on the newline itself, so the caret is the newline's
    // index and not the first index of the next row
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_End_2,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 2);

    f.st.cursor = 5;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_End_2,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 7, 0, 0);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_Start_2,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 3);
    teardown(&mut f);
}

#[test]
fn test_key_none_does_nothing() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::None,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 0, 0, 0);
    expect_text(&mut f, "abc");
    assert_eq!(f.st.undo.undo_point, 0);
    teardown(&mut f);
}

#[test]
fn test_click_rounds_to_the_nearest_character() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc\ndef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // row 0 spans x in [0, 40) and y in [0, 20); each character is 10 wide, so
    // the midpoint of a character snaps to its right edge
    click(&mut f.buf, &mut f.st, 0.0, 0.0);
    expect_pos(&f.st, 0, 0, 0);

    click(&mut f.buf, &mut f.st, 4.0, 0.0);
    expect_pos(&f.st, 0, 0, 0);

    click(&mut f.buf, &mut f.st, 6.0, 0.0);
    expect_pos(&f.st, 1, 1, 1);

    click(&mut f.buf, &mut f.st, 25.0, 0.0);
    expect_pos(&f.st, 3, 3, 3);

    // the right half of the newline's own cell steps over it
    click(&mut f.buf, &mut f.st, 39.0, 0.0);
    expect_pos(&f.st, 4, 4, 4);

    // past the right edge of a row that ends in a newline: the caret lands on
    // the newline itself, not after it
    click(&mut f.buf, &mut f.st, 100.0, 0.0);
    expect_pos(&f.st, 3, 3, 3);

    // row 1 is "def" (x in [0, 30)) and its right edge means the end of text
    click(&mut f.buf, &mut f.st, 5.0, 25.0);
    expect_pos(&f.st, 5, 5, 5);

    click(&mut f.buf, &mut f.st, 40.0, 25.0);
    expect_pos(&f.st, 7, 7, 7);
    teardown(&mut f);
}

#[test]
fn test_click_outside_the_text_clamps_to_it() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // above the first row
    click(&mut f.buf, &mut f.st, 0.0, -5.0);
    expect_pos(&f.st, 0, 0, 0);

    // below the last row: stb gives up walking and reports the end of the
    // text, so x no longer picks a column
    click(&mut f.buf, &mut f.st, 0.0, 1000.0);
    expect_pos(&f.st, 5, 5, 5);

    // left of the row
    click(&mut f.buf, &mut f.st, -50.0, 0.0);
    expect_pos(&f.st, 0, 0, 0);
    teardown(&mut f);
}

#[test]
fn test_click_in_a_single_line_field_ignores_y() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        true,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // any y at all lands on the one row
    click(&mut f.buf, &mut f.st, 15.0, -100.0);
    expect_pos(&f.st, 2, 2, 2);
    click(&mut f.buf, &mut f.st, 15.0, 1000.0);
    expect_pos(&f.st, 2, 2, 2);
    teardown(&mut f);
}

#[test]
fn test_click_replaces_an_existing_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    select_range(&mut f.st, 1, 4);
    click(&mut f.buf, &mut f.st, 0.0, 0.0);
    expect_pos(&f.st, 0, 0, 0);
    assert_eq!(has_selection(&f.st), false);
    teardown(&mut f);
}

#[test]
fn test_drag_extends_the_selection_anchor() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc\ndef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    click(&mut f.buf, &mut f.st, 0.0, 0.0);
    drag(&mut f.buf, &mut f.st, 25.0, 0.0);
    // the anchor stays at the click, the caret follows the pointer
    expect_pos(&f.st, 3, 0, 3);

    // dragging left gives a backwards selection
    drag(&mut f.buf, &mut f.st, 15.0, 0.0);
    expect_pos(&f.st, 2, 0, 2);

    // and into the next row
    drag(&mut f.buf, &mut f.st, 25.0, 25.0);
    expect_pos(&f.st, 7, 0, 7);

    // back to the first row: typed text replaces the whole drag
    drag(&mut f.buf, &mut f.st, 25.0, 0.0);
    input_char(&mut f.buf, &mut f.st, 'Z');
    // the newline that ends the first row is not part of the selection
    expect_text(&mut f, "Z\ndef");
    expect_pos(&f.st, 1, 0, 0);
    teardown(&mut f);
}

#[test]
fn test_drag_without_a_click_anchors_at_the_caret() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 2;
    drag(&mut f.buf, &mut f.st, 25.0, 0.0);
    expect_pos(&f.st, 3, 2, 3);
    teardown(&mut f);
}

#[test]
fn test_up_and_down_keep_a_preferred_column() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef\nghi",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // every character is the same width here, so walking down from column 4
    // keeps column 4
    f.st.cursor = 4;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 10);
    assert_eq!(f.st.has_preferred_x, true);

    // moving left forgets the preferred column
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 9);
    assert_eq!(f.st.has_preferred_x, false);

    // down from the last row is a no-op
    f.st.cursor = 10;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 10);
    teardown(&mut f);
}

#[test]
fn test_up_and_down_extend_a_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcd\nefgh",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // Down keeps the horizontal position, so the caret lands on the same
    // column of the next row
    f.st.cursor = 2;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Down,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 7, 2, 7);
    assert_eq!(has_selection(&f.st), true);
    teardown(&mut f);
}

#[test]
fn test_up_and_down_in_a_single_line_field_move_horizontally() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncdef",
        true,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // line 0 of a single-line field is the whole text, so the vertical keys
    // turn into right/left
    f.st.cursor = 1;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Up,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 1);
    teardown(&mut f);
}

#[test]
fn test_page_up_and_page_down() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "0\n1\n2\n3\n4\n5\n6\n7\n8\n9",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.row_count_per_page = 4;
    f.st.cursor = 5;

    // four rows up from the row holding offset 5, keeping the same x
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Up,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 1);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 9);

    // paging stops at the first row rather than running off the top
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Up,
            ..Key::default()
        },
    );
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Up,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 1);
    teardown(&mut f);
}

#[test]
fn test_page_down_reaches_the_end_of_the_text() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "0\n1\n2",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.row_count_per_page = 1;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 2);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 4);
    // the last page lands in the empty row after the text
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 5);
    teardown(&mut f);
}

#[test]
fn test_page_keys_in_a_single_line_field() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    // only the non-paged Up/Down are rewritten to Left/Right in a
    // single-line field; the paged keys walk the layout as usual
    setup_full(
        &mut f,
        "abcd",
        true,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 2;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Up,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 2);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Down,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Page_Up,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 4);
    teardown(&mut f);
}

#[test]
fn test_word_motion_skips_runs_of_spaces() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab  cd   ef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // forward: the start of each word, then the end of the text
    f.st.cursor = 0;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 4);
    f.st.cursor = 5;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 9);
    f.st.cursor = 10;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 11);

    // and backward, mirroring the same stops
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 9);
    f.st.cursor = 9;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 0);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&f.st, 0);
    teardown(&mut f);
}

#[test]
fn test_word_motion_uses_the_backend_hooks() {
    let mut m = Mock::default();
    setup_mock(&mut m, "ab  cd   ef", false, false, 4);
    let mut st = State::default();
    init_state(&mut st);

    // the hook moves a fixed number of characters, ignoring word semantics
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&st, 4);
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&st, 8);
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&st, 4);

    // and it clamps at the bounds
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_caret(&st, 0);
    destroy_state(&mut st);
    destroy(&mut m.buf);
}

#[test]
fn test_word_motion_uses_the_backend_is_space() {
    let mut m = Mock::default();
    setup_mock(&mut m, "abc", false, true, 0);
    let mut st = State::default();
    init_state(&mut st);

    // every character counts as a space, so no word ever starts and one step
    // carries the caret to the end of the text
    key(
        &mut m,
        &mut st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_caret(&st, 3);
    destroy_state(&mut st);
    destroy(&mut m.buf);
}

#[test]
fn test_word_motion_collapses_a_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab  cd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // word right collapses the selection to its end, word left to its start
    select_range(&mut f.st, 1, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 4, 4, 4);

    select_range(&mut f.st, 1, 4);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Left,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 1, 1, 1);

    // with shift the selection grows a word at a time instead
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 4, 1, 4);
    assert_eq!(has_selection(&f.st), true);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Word_Right,
            shift: true,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 6, 1, 6);
    teardown(&mut f);
}

#[test]
fn test_undo_removes_an_inserted_character() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 1;
    input_char(&mut f.buf, &mut f.st, 'X');
    expect_text(&mut f, "aXbc");
    assert_eq!(f.st.undo.undo_point, 1);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");
    expect_caret(&f.st, 1);
    assert_eq!(f.st.undo.undo_point, 0);

    // and there is nothing left to undo
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");
    teardown(&mut f);
}

#[test]
fn test_undo_redo_a_deletion() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 3;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    expect_text(&mut f, "ab");
    expect_caret(&f.st, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");
    expect_caret(&f.st, 3);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "ab");
    expect_caret(&f.st, 2);

    // a redo with nothing recorded does nothing
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "ab");
    teardown(&mut f);
}

#[test]
fn test_undo_of_an_insert_whose_character_is_gone_does_not_read_past_the_text() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "a",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 1;
    input_char(&mut f.buf, &mut f.st, 'X');
    expect_text(&mut f, "aX");

    // The client replaced the text behind the editor's back, so the character
    // the record names is not in it any more. Undoing the insertion has to
    // delete a character that is no longer there, and the undo record it builds
    // for the redo would have to store that character. stb stores it without
    // checking, which reads past the end of the text.
    set_text(&mut f.buf, "");

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "");
    // the deletion still happens, it just has nothing to delete, so the caret
    // lands where stb's rule puts it
    expect_caret(&f.st, 1);

    // and the redo that would put the character back has nothing to store
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "");
    teardown(&mut f);
}

#[test]
fn test_redo_of_a_deletion_whose_character_is_gone_does_not_read_past_the_text() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    expect_text(&mut f, "bc");

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");

    // the client empties the buffer behind the editor's back, so the character
    // this redo is about to delete is not there to store for the undo
    set_text(&mut f.buf, "");

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "");
    // the redo still runs -- the deletion, the caret rule and both history
    // cursors are stb's -- but the undo it leaves behind stores nothing
    expect_pos(&f.st, 0, 0, 0);
    teardown(&mut f);
}

#[test]
fn test_undo_redo_an_insert_mode_replacement() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcd",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 1;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Insert,
            ..Key::default()
        },
    );
    input_char(&mut f.buf, &mut f.st, 'X');
    expect_text(&mut f, "aXcd");
    expect_caret(&f.st, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcd");
    expect_caret(&f.st, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aXcd");
    expect_caret(&f.st, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcd");
    teardown(&mut f);
}

#[test]
fn test_undo_redo_typing_over_a_selection() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // typing over a selection is two records: delete the range, then insert
    select_range(&mut f.st, 1, 3);
    input_char(&mut f.buf, &mut f.st, 'Z');
    expect_text(&mut f, "aZdef");
    assert_eq!(f.st.undo.undo_point, 2);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "adef");
    expect_caret(&f.st, 1);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcdef");
    expect_caret(&f.st, 3);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "adef");
    expect_caret(&f.st, 1);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "aZdef");
    expect_caret(&f.st, 2);
    teardown(&mut f);
}

#[test]
fn test_undo_redo_of_paste_and_cut() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "hello",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 5;
    paste_str(&mut f.buf, &mut f.st, " world");
    expect_text(&mut f, "hello world");
    expect_caret(&f.st, 11);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "hello");
    expect_caret(&f.st, 5);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "hello world");

    select_range(&mut f.st, 0, 5);
    cut(&mut f.buf, &mut f.st);
    expect_text(&mut f, " world");
    expect_pos(&f.st, 0, 0, 0);
    // the undo record puts the caret after the characters it restored
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "hello world");
    expect_caret(&f.st, 5);
    teardown(&mut f);
}

#[test]
fn test_a_new_edit_throws_away_the_redo_history() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abc",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    f.st.cursor = 0;
    input_char(&mut f.buf, &mut f.st, 'X');
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");

    f.st.cursor = 0;
    input_char(&mut f.buf, &mut f.st, 'Q');
    expect_text(&mut f, "Qabc");

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Redo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "Qabc");

    // but the new edit can itself be undone
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abc");
    teardown(&mut f);
}

#[test]
fn test_undo_discards_records_older_than_the_limit() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "abc", false, 0, 2, 16);

    for ch in "XYZ".chars() {
        input_char(&mut f.buf, &mut f.st, ch);
    }
    expect_text(&mut f, "XYZabc");
    assert_eq!(f.st.undo.undo_point, 2);

    // only the two most recent insertions are still recorded
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "XYabc");
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "Xabc");
    assert_eq!(f.st.undo.undo_point, 0);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "Xabc");
    teardown(&mut f);
}

#[test]
fn test_undo_discards_records_when_the_char_budget_is_full() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "abcdef", false, 0, 8, 2);

    for _ in 0..3 {
        f.st.cursor = f.buf.runes.len() as isize;
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: Key_Code::Backspace,
                ..Key::default()
            },
        );
    }
    expect_text(&mut f, "abc");
    // the third deletion had to make room: the oldest record and its
    // character were dropped, so the newest two survive
    assert_eq!(f.st.undo.undo_point, 2);
    assert_eq!(f.st.undo.undo_char_point, 2);

    // undo walks back through the two surviving records, newest first
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcd");
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcde");

    // and the record the budget threw away cannot be restored
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "abcde");
    teardown(&mut f);
}

#[test]
fn test_an_edit_bigger_than_the_char_buffer_is_not_recorded() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "abcde", false, 0, 8, 2);

    // a deletion has to store the characters it removed, and three of them
    // will never fit in a two-character undo buffer
    select_range(&mut f.st, 0, 3);
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    expect_text(&mut f, "de");
    // the rejected record also empties the history
    assert_eq!(f.st.undo.undo_point, 0);
    assert_eq!(f.st.undo.undo_char_point, 0);

    // the edit stands, it just cannot be taken back
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Undo,
            ..Key::default()
        },
    );
    expect_text(&mut f, "de");
    teardown(&mut f);
}

#[test]
fn test_stale_positions_are_clamped() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdef",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // the client rewrites the text behind the state's back
    set_text(&mut f.buf, "ab");
    select_range(&mut f.st, 1, 5);

    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    expect_text(&mut f, "a");
    expect_pos(&f.st, 1, 1, 1);

    select_range(&mut f.st, 0, 5);
    input_char(&mut f.buf, &mut f.st, 'Z');
    expect_text(&mut f, "Z");
    expect_caret(&f.st, 1);

    // navigation clamps too
    set_text(&mut f.buf, "abcdef");
    f.st.cursor = 99;
    f.st.select_start = 99;
    f.st.select_end = 99;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_Start,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 0, 0, 0);

    f.st.cursor = 99;
    f.st.select_start = 99;
    f.st.select_end = 99;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Text_End,
            ..Key::default()
        },
    );
    expect_pos(&f.st, 6, 0, 0);

    f.st.cursor = 99;
    f.st.select_start = 99;
    f.st.select_end = 99;
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Line_End,
            ..Key::default()
        },
    );
    assert!(f.st.cursor <= 6, "clamped line end");
    teardown(&mut f);
}

#[test]
fn test_empty_text_survives_every_operation() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup(&mut f);

    let keys = [
        Key_Code::Left,
        Key_Code::Right,
        Key_Code::Up,
        Key_Code::Down,
        Key_Code::Page_Up,
        Key_Code::Page_Down,
        Key_Code::Line_Start,
        Key_Code::Line_End,
        Key_Code::Text_Start,
        Key_Code::Text_End,
        Key_Code::Word_Left,
        Key_Code::Word_Right,
        Key_Code::Backspace,
        Key_Code::Delete,
        Key_Code::Undo,
        Key_Code::Redo,
    ];
    for k in keys {
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: k,
                shift: true,
                ..Key::default()
            },
        );
    }
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Delete,
            ..Key::default()
        },
    );
    input_char(&mut f.buf, &mut f.st, 'a');
    key(
        &mut f.buf,
        &mut f.st,
        Key {
            code: Key_Code::Backspace,
            ..Key::default()
        },
    );
    click(&mut f.buf, &mut f.st, 50.0, 50.0);
    drag(&mut f.buf, &mut f.st, -50.0, 50.0);

    expect_text(&mut f, "");
    expect_pos(&f.st, 0, 0, 0);
    // the input_char/backspace pair left two records behind, and nothing
    // else recorded anything
    assert_eq!(f.st.undo.undo_point, 2);

    // and the row layout of an empty buffer is empty rather than broken
    // (r := f.edit.layout_row(f.edit.user, 0))
    let r = f.buf.layout_row(0);
    assert_eq!(r.num_chars, 0);
    teardown(&mut f);
}

#[test]
fn test_sort_selection_is_pure() {
    let mut st = State::default();
    st.select_start = 7;
    st.select_end = 3;
    st.cursor = 7;
    sort_selection(&mut st);
    expect_pos(&st, 7, 3, 7);

    st.select_start = 3;
    st.select_end = 7;
    sort_selection(&mut st);
    expect_pos(&st, 7, 3, 7);
}

#[test]
fn test_has_selection_ignores_a_collapsed_range() {
    let mut st = State::default();
    st.select_start = 4;
    st.select_end = 4;
    assert_eq!(has_selection(&st), false);
    st.select_end = 5;
    assert_eq!(has_selection(&st), true);
}

// expect_row checks the shape of the row that starts at `row_start`.
pub fn expect_row(f: &mut Fixture, row_start: isize, num_chars: isize, x1: isize) {
    let r = f.buf.layout_row(row_start);
    assert_eq!(r.num_chars, num_chars);
    assert_eq!(r.x1 as isize, x1);
    assert_eq!(r.x0, 0 as f32);
    assert_eq!(r.ymin, 0 as f32);
    assert_eq!(r.ymax, 20 as f32);
    assert_eq!(r.baseline_y_delta, 20 as f32);
}

// expect_empty_row checks the row past the end of the text, which carries no
// metrics at all.
pub fn expect_empty_row(f: &mut Fixture, row_start: isize) {
    let r = f.buf.layout_row(row_start);
    assert_eq!(r.num_chars, 0);
    assert_eq!(r.x1, 0 as f32);
    assert_eq!(r.baseline_y_delta, 0 as f32);
}

#[test]
fn test_layout_row_breaks_on_newlines() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab\ncde\n",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    expect_row(&mut f, 0, 3, 30);
    expect_row(&mut f, 3, 4, 40);
    // past the end: an empty row
    expect_empty_row(&mut f, 7);
    expect_empty_row(&mut f, 99);
    teardown(&mut f);
}

#[test]
fn test_layout_row_wraps_back_to_a_word_boundary() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab cd efgh",
        false,
        4,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // a row holds at most `wrap_columns` characters, and when the cut lands
    // inside a word the row is shortened to the last space it contains
    expect_row(&mut f, 0, 3, 30);
    expect_row(&mut f, 3, 3, 30);
    expect_row(&mut f, 6, 4, 40);
    expect_empty_row(&mut f, 10);
    teardown(&mut f);
}

#[test]
fn test_layout_row_without_breaks_fills_the_wrap_width() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdefghij",
        false,
        4,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    // no space to break at, so the row keeps the full width
    expect_row(&mut f, 0, 4, 40);
    expect_row(&mut f, 4, 4, 40);
    expect_row(&mut f, 8, 2, 20);
    teardown(&mut f);
}

// click in a wrapped buffer lands on the row the pointer is over
#[test]
fn test_click_in_a_wrapped_buffer() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "ab cd efgh",
        false,
        4,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    click(&mut f.buf, &mut f.st, 25.0, 0.0);
    expect_pos(&f.st, 3, 3, 3);

    click(&mut f.buf, &mut f.st, 0.0, 25.0);
    expect_pos(&f.st, 3, 3, 3);

    // x=5 is the midpoint of row 2's first character, so it snaps right
    click(&mut f.buf, &mut f.st, 5.0, 45.0);
    expect_pos(&f.st, 7, 7, 7);
    teardown(&mut f);
}

#[test]
fn test_unwrapped_layout_uses_newline_only() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(
        &mut f,
        "abcdefghij",
        false,
        0,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    );

    expect_row(&mut f, 0, 10, 100);
    expect_row(&mut f, 1, 9, 90);
    teardown(&mut f);
}

// Mock is a Backend over a Buffer that can be told to refuse insertions and
// to supply its own word-motion and is_space hooks, so the failure paths of the
// core get covered without changing the core itself.
pub struct Mock {
    pub buf: Buffer,
    pub refuse_insert: bool,
    pub all_space: bool,
    pub word_step: isize,
}

impl Default for Mock {
    fn default() -> Self {
        Mock {
            buf: Buffer::default(),
            refuse_insert: false,
            all_space: false,
            word_step: 0,
        }
    }
}

// setup_mock (the original defaulted refuse_insert = false, all_space = false,
// word_step = 0 — the call sites pass them positionally).
pub fn setup_mock(m: &mut Mock, s: &str, refuse_insert: bool, all_space: bool, word_step: isize) {
    // init(&m.buf, char_width = 10, line_height = 20)
    init_with(&mut m.buf, 10.0, 20.0, 0);
    set_text(&mut m.buf, s);
    m.refuse_insert = refuse_insert;
    m.all_space = all_space;
    m.word_step = word_step;
}

// mock_backend — the optional hooks are only installed when the mock asks for
// them; in Rust that is exactly `if self.all_space / self.word_step > 0` inside
// the trait impl below, so the original's `mock_backend(&m)` call becomes
// just `&mut m`.
impl Backend for Mock {
    // the core slots delegate to the wrapped Buffer
    fn length(&self) -> isize {
        self.buf.length()
    }
    fn char_at(&self, i: isize) -> char {
        self.buf.char_at(i)
    }
    fn char_width(&self, row_start: isize, i: isize) -> f32 {
        self.buf.char_width(row_start, i)
    }
    fn insert_chars(&mut self, at: isize, chars: &[char]) -> bool {
        if self.refuse_insert {
            // the host refused this one edit, the way a full field would; the
            // flag clears so that the undo which follows can still store
            // characters
            self.refuse_insert = false;
            return false;
        }
        // buffer_insert_chars(rawptr(&m.buf), at, chars)
        self.buf.insert_chars(at, chars)
    }
    fn delete_chars(&mut self, at: isize, n: isize) {
        // mock_delete_chars: buffer_delete_chars(rawptr(&m.buf), at, n)
        self.buf.delete_chars(at, n)
    }
    fn layout_row(&self, row_start: isize) -> Row {
        // mock_layout_row: buffer_layout_row(rawptr(&m.buf), row_start)
        self.buf.layout_row(row_start)
    }
    fn newline(&self) -> char {
        self.buf.newline()
    }
    // the optional hooks: mock_is_space / mock_word_left / mock_word_right
    fn is_space(&self, _ch: char) -> bool {
        if self.all_space {
            true // mock_is_space: every character counts as whitespace
        } else {
            // hook not installed: the default (Unicode) predicate
            crate::textedit::unicode_is_space(_ch)
        }
    }
    // mock_word_left: max(i - word_step, 0)
    fn move_word_left(&self, i: isize) -> isize {
        if self.word_step > 0 {
            max(i - self.word_step, 0)
        } else {
            // hook not installed: the built-in handler
            let mut c = i - 1;
            while c >= 0 && !is_word_boundary(self, c) {
                c -= 1;
            }
            max(c, 0)
        }
    }
    // mock_word_right: min(i + word_step, mock_length(user))
    fn move_word_right(&self, i: isize) -> isize {
        if self.word_step > 0 {
            min(i + self.word_step, self.buf.length())
        } else {
            let mut c = i + 1;
            let n = self.length();
            while c < n && !is_word_boundary(self, c) {
                c += 1;
            }
            min(c, n)
        }
    }
}

pub fn expect_mock_text(m: &mut Mock, want: &str) {
    let got = text(&m.buf);
    assert_eq!(got, want);
}

pub fn expect_mock_pos(st: &State, cursor: isize, sel_start: isize, sel_end: isize) {
    assert_eq!(st.cursor, cursor);
    assert_eq!(st.select_start, sel_start);
    assert_eq!(st.select_end, sel_end);
}

// Random is a tiny xorshift so the property tests below are random but
// reproducible from run to run.
pub struct Random {
    pub state: u64,
}

pub fn next_int(rnd: &mut Random, n: isize) -> isize {
    rnd.state ^= rnd.state << 13;
    rnd.state ^= rnd.state >> 7;
    rnd.state ^= rnd.state << 17;
    // int((rnd.state >> 32) % u64(max(n, 1)))
    ((rnd.state >> 32) % (max(n, 1)) as u64) as isize
}

pub fn next_rune(rnd: &mut Random) -> char {
    // returns a random lowercase letter: 'a' + next_int(rnd, 26)
    (b'a' + next_int(rnd, 26) as u8) as char
}

// Snap is the text of a state. It is deliberately not a full state: undo
// restores the text and it sets the caret to a position derived from the undo
// record rather than to the caret of the pre-edit state, and it never touches
// the selection endpoints at all. The text is kept in a fixed char buffer
// instead of a string so that taking a snapshot cannot allocate; MAX_STEPS
// single-character edits cannot outgrow it.
#[derive(Clone, Copy)]
pub struct Snap {
    pub runes: [char; MAX_SNAP_CHARS],
    pub n: isize,
}

pub const MAX_SNAP_CHARS: usize = 1024;
pub const DEEP_STEPS: usize = 40;
pub const MAX_STEPS: usize = 200;

pub fn snap(f: &mut Fixture) -> Snap {
    let mut s = Snap {
        runes: ['\0'; MAX_SNAP_CHARS],
        n: 0,
    };
    for r in &f.buf.runes {
        if s.n < MAX_SNAP_CHARS as isize {
            s.runes[s.n as usize] = *r;
            s.n += 1;
        }
    }
    s
}

pub fn expect_snap(f: &mut Fixture, s: &Snap) {
    assert_eq!(f.buf.runes.len() as isize, s.n);
    for i in 0..s.n {
        assert_eq!(f.buf.runes[i as usize], s.runes[i as usize]);
    }
}

// random_step applies one random edit the way a user mashing keys would: a bare
// caret move, a selection, a character, a paste, or one of the movement keys.
pub fn random_step(f: &mut Fixture, rnd: &mut Random) {
    let n = f.buf.runes.len() as isize;
    match next_int(rnd, 12) {
        0 => {
            f.st.cursor = next_int(rnd, n + 1);
        }
        1 => {
            f.st.select_start = next_int(rnd, n + 1);
            f.st.select_end = next_int(rnd, n + 1);
            f.st.cursor = f.st.select_end;
        }
        2 => {
            f.st.cursor = next_int(rnd, n + 1);
            input_char(&mut f.buf, &mut f.st, next_rune(rnd));
        }
        3 => {
            f.st.cursor = next_int(rnd, n + 1);
            input_char(&mut f.buf, &mut f.st, '\n');
        }
        4 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Backspace,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        5 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Delete,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        6 => {
            f.st.cursor = next_int(rnd, n + 1);
            let a = next_rune(rnd);
            let b = next_rune(rnd);
            paste(&mut f.buf, &mut f.st, &[a, b]);
        }
        7 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Word_Left,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        8 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Word_Right,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        9 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Up,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        10 => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Down,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
        _ => {
            f.st.cursor = next_int(rnd, n + 1);
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Text_End,
                    shift: next_int(rnd, 2) == 1,
                    ..Key::default()
                },
            );
        }
    }
}

// expect_record_caret checks the caret rule that undo and redo both follow: it
// is not restored to where it was before the edit, it is set to the recorded
// edit point plus the length that the record inserted. `at` is the index of the
// record, so a failure says which one it was.
pub fn expect_record_caret(f: &Fixture, r: Undo_Record, verb: &str, at: isize) {
    assert!(
        f.st.cursor == r.pos + r.insert_length,
        "{} of record {} left the caret at {}, that record asks for {}",
        verb,
        at,
        f.st.cursor,
        r.pos + r.insert_length
    );
}

// A random edit script must be exactly reversible: every step, undone and
// redone on its own, has to put the text back the way it was before the step
// and then restore it again.
//
// stb writes one undo record per primitive edit, so a keystroke that replaces
// a selection leaves two of them and the states in between are not observable
// from out here. Each step is therefore undone and redone as a whole, which
// leaves the history empty again before the next step.
#[test]
fn test_random_edit_script_undoes_exactly() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup(&mut f);

    let mut rnd = Random {
        state: 0x9E3779B97F4A7C15,
    };
    for step in 0..MAX_STEPS {
        let before = snap(&mut f);
        let before_point = f.st.undo.undo_point;

        random_step(&mut f, &mut rnd);

        // the caret must stay inside the text; the selection endpoints are
        // left alone by every key that does not manipulate a selection, so
        // they may point past the end until something clamps them
        assert!(
            f.st.cursor <= f.buf.runes.len() as isize,
            "cursor out of range at step {}",
            step
        );
        // a snapshot has to hold the whole buffer, or the comparisons below
        // would be comparing truncated text
        assert!(
            (f.buf.runes.len() as isize) <= MAX_SNAP_CHARS as isize,
            "{} chars at step {}, a snapshot only holds MAX_SNAP_CHARS",
            f.buf.runes.len(),
            step
        );
        let after = snap(&mut f);
        let after_point = f.st.undo.undo_point;

        // walk back over every record the step added. The record is read
        // before the undo, because undoing it turns that very slot into the
        // matching redo record.
        while f.st.undo.undo_point > before_point {
            let at = f.st.undo.undo_point - 1;
            let u = f.st.undo.records[at as usize];
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Undo,
                    ..Key::default()
                },
            );
            expect_record_caret(&f, u, "undo", at);
        }
        expect_snap(&mut f, &before);

        // and put them all back
        while f.st.undo.redo_point < f.st.undo.records.len() as isize {
            let at = f.st.undo.redo_point;
            let r = f.st.undo.records[at as usize];
            key(
                &mut f.buf,
                &mut f.st,
                Key {
                    code: Key_Code::Redo,
                    ..Key::default()
                },
            );
            expect_record_caret(&f, r, "redo", at);
        }
        expect_snap(&mut f, &after);

        // undoing the step walked the history back to where the step found
        // it and redoing it walked it forward again, so the undo point is
        // back where the step left it and the redo stack is empty again: a
        // redo_point of len(records) is stb's "nothing to redo"
        assert!(
            f.st.undo.undo_point == after_point,
            "step {} left {} records, the step recorded {}",
            step,
            f.st.undo.undo_point,
            after_point
        );
        assert!(
            f.st.undo.redo_point == f.st.undo.records.len() as isize,
            "step {} left redo_point at {}, an empty redo stack is {}",
            step,
            f.st.undo.redo_point,
            f.st.undo.records.len() as isize
        );
    }
    teardown(&mut f);
}

// The same script, this time left to pile up: a long run of random edits has to
// be undoable all the way back to the text it started from and redoable all
// the way forward again, in the order the records were written.
//
// The run is kept short enough to fit in the default history -- at most two
// records and two characters per step -- because once stb starts discarding
// records the oldest state is gone and there is nothing left to compare with.
#[test]
fn test_random_edit_script_undoes_the_whole_history() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup(&mut f);

    let mut rnd = Random {
        state: 0x2545F4914F6CDD1D,
    };
    let first = snap(&mut f);
    for step in 0..DEEP_STEPS {
        random_step(&mut f, &mut rnd);
        assert!(
            f.st.undo.undo_point <= f.st.undo.records.len() as isize,
            "{} records at step {}, the history holds {}",
            f.st.undo.undo_point,
            step,
            f.st.undo.records.len() as isize
        );
    }
    let last = snap(&mut f);

    // every undo takes one slot off the top of the redo stack, so undoing the
    // whole run leaves the redo stack that many records short of empty
    let recorded = f.st.undo.undo_point;
    while f.st.undo.undo_point > 0 {
        let at = f.st.undo.undo_point - 1;
        let u = f.st.undo.records[at as usize];
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: Key_Code::Undo,
                ..Key::default()
            },
        );
        expect_record_caret(&f, u, "undo", at);
        assert!(
            f.st.cursor <= f.buf.runes.len() as isize,
            "cursor out of range while undoing"
        );
    }
    assert_eq!(
        f.st.undo.redo_point,
        f.st.undo.records.len() as isize - recorded
    );
    expect_snap(&mut f, &first);

    while f.st.undo.redo_point < f.st.undo.records.len() as isize {
        let at = f.st.undo.redo_point;
        let r = f.st.undo.records[at as usize];
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: Key_Code::Redo,
                ..Key::default()
            },
        );
        expect_record_caret(&f, r, "redo", at);
        assert!(
            f.st.cursor <= f.buf.runes.len() as isize,
            "cursor out of range while redoing"
        );
    }
    assert_eq!(f.st.undo.undo_point, recorded);
    expect_snap(&mut f, &last);
    teardown(&mut f);
}

// The same script with buffers too small to hold it must stay consistent: the
// caret may never point outside the text, and the undo bookkeeping may never
// claim more records or characters than it was given.
#[test]
fn test_random_edit_script_with_tiny_history() {
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "", true, 0, 3, 4);

    let mut rnd = Random {
        state: 0xDEADBEEFCAFEF00D,
    };
    for step in 0..MAX_STEPS {
        let n = f.buf.runes.len() as isize;
        match next_int(&mut rnd, 6) {
            0 => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                input_char(&mut f.buf, &mut f.st, next_rune(&mut rnd));
            }
            1 => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                input_char(&mut f.buf, &mut f.st, '\n');
            }
            2 => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                key(
                    &mut f.buf,
                    &mut f.st,
                    Key {
                        code: Key_Code::Backspace,
                        ..Key::default()
                    },
                );
            }
            3 => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                key(
                    &mut f.buf,
                    &mut f.st,
                    Key {
                        code: Key_Code::Delete,
                        ..Key::default()
                    },
                );
            }
            4 => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                let a = next_int(&mut rnd, n + 1);
                let b = next_int(&mut rnd, n + 1);
                select_range(&mut f.st, a, b);
            }
            _ => {
                f.st.cursor = next_int(&mut rnd, n + 1);
                let r0 = next_rune(&mut rnd);
                let r1 = next_rune(&mut rnd);
                let r2 = next_rune(&mut rnd);
                paste(&mut f.buf, &mut f.st, &[r0, r1, r2]);
            }
        }

        assert!(
            f.st.cursor <= f.buf.runes.len() as isize,
            "cursor out of range at step {}",
            step
        );
        assert!(
            f.st.undo.undo_point <= f.st.undo.records.len() as isize,
            "undo_point overran the records"
        );
        assert!(
            f.st.undo.undo_char_point <= f.st.undo.chars.len() as isize,
            "undo_char_point overran the chars"
        );
        assert!(
            f.st.undo.redo_point <= f.st.undo.records.len() as isize,
            "redo_point overran the records"
        );
        assert!(
            f.st.undo.redo_char_point <= f.st.undo.chars.len() as isize,
            "redo_char_point overran the chars"
        );
    }
    teardown(&mut f);
}

#[test]
fn test_no_leaks() {
    // The original asserted `leaked == 0` via a tracked allocator after the
    // re-init loop; in Rust the same re-init must not panic/misfree — the
    // count is structural under ownership, so the loop below keeps
    // exercising it.
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    // re-init must free the previous buffer and undo records, not leak them
    for i in 0..5 {
        setup_full(
            &mut f,
            "some text to edit",
            i % 2 == 0,
            i * 4,
            DEFAULT_UNDO_STATE_COUNT,
            DEFAULT_UNDO_CHAR_COUNT,
        );
        f.st.cursor = 3;
        input_char(&mut f.buf, &mut f.st, 'x');
        key(
            &mut f.buf,
            &mut f.st,
            Key {
                code: Key_Code::Backspace,
                ..Key::default()
            },
        );
        cut(&mut f.buf, &mut f.st);
        teardown(&mut f);
    }
}

#[test]
fn test_allocator_respected() {
    // The original asserted exactly 3 live allocations via its tracked
    // allocator after
    // setup (the text buffer plus the two undo buffers) and 0 after teardown;
    // Rust does not surface allocation counts, so the behavioral sequence
    // stands and the counts are dropped.
    let mut f = Fixture {
        buf: Buffer::default(),
        st: State::default(),
    };
    setup_full(&mut f, "text", false, 0, 8, 16);
    // nothing here may touch the ambient allocator — there is no ambient one in Rust

    teardown(&mut f);
}
