package textedit

import "core:mem"
import "core:testing"
import "core:unicode/utf8"

// Fixture bundles a buffer, a state and the backend view that ties them
// together, which is what every test below drives.
@(private)
Fixture :: struct {
	buf:  Buffer,
	st:   State,
	edit: Backend,
}

// setup builds a fixture with the given initial text. The metrics are fixed
// (10px per character, 20px per row) so every expected position in these
// tests is a round number.
@(private)
setup :: proc(
	f: ^Fixture,
	str := "",
	single_line := false,
	wrap := 0,
	undo_states := DEFAULT_UNDO_STATE_COUNT,
	undo_chars := DEFAULT_UNDO_CHAR_COUNT,
	allocator := context.allocator,
) {
	init(&f.buf, char_width = 10, line_height = 20, wrap_columns = wrap, allocator = allocator)
	set_text(&f.buf, str)
	init_state(&f.st, single_line, undo_states, undo_chars, allocator)
	f.edit = backend(&f.buf)
}

@(private)
teardown :: proc(f: ^Fixture) {
	destroy_state(&f.st)
	destroy(&f.buf)
}

// runes turns a literal string into the rune slice that paste takes.
@(private)
runes :: proc(s: string) -> []rune {
	out := make([]rune, utf8.rune_count_in_string(s), context.allocator)
	i := 0
	for k in 0 ..< len(out) {
		r, n := utf8.decode_rune_in_string(s[i:])
		out[k] = r
		i += n
	}
	return out
}

// paste_str pastes a literal string. It owns the rune slice it has to build for
// [paste], so the caller does not have to.
@(private)
paste_str :: proc(str: ^Backend, state: ^State, s: string) -> bool {
	r := runes(s)
	defer delete(r, context.allocator)
	return paste(str, state, r)
}

// select_range puts a selection on the state directly, the way a drag would.
@(private)
select_range :: proc(st: ^State, from, to: int) {
	st.select_start = from
	st.select_end = to
	st.cursor = to
}

@(private)
expect_text :: proc(t: ^testing.T, f: ^Fixture, want: string) {
	got := text(&f.buf)
	defer delete_string(got, f.buf.allocator)
	testing.expect_value(t, got, want)
}

// expect_caret checks just the caret. stb only ever writes select_start and
// select_end from the keys that manipulate a selection, so after a key that
// merely moves the caret the two stay where the last selection left them --
// still equal, so there is still no selection.
@(private)
expect_caret :: proc(t: ^testing.T, st: ^State, cursor: int) {
	testing.expect_value(t, st.cursor, cursor)
	testing.expect_value(t, has_selection(st), false)
}

@(private)
expect_pos :: proc(t: ^testing.T, st: ^State, cursor, sel_start, sel_end: int) {
	testing.expect_value(t, st.cursor, cursor)
	testing.expect_value(t, st.select_start, sel_start)
	testing.expect_value(t, st.select_end, sel_end)
}

@(test)
test_init_state_defaults :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f)

	expect_pos(t, &f.st, 0, 0, 0)
	testing.expect_value(t, f.st.insert_mode, false)
	testing.expect_value(t, f.st.single_line, false)
	testing.expect_value(t, f.st.has_preferred_x, false)
	testing.expect_value(t, f.st.preferred_x, f32(0))
	testing.expect_value(t, f.st.row_count_per_page, 0)
	testing.expect_value(t, has_selection(&f.st), false)

	// the undo stack starts empty and the redo stack pinned to the ends
	testing.expect_value(t, f.st.undo.undo_point, 0)
	testing.expect_value(t, f.st.undo.undo_char_point, 0)
	testing.expect_value(t, f.st.undo.redo_point, len(f.st.undo.records))
	testing.expect_value(t, f.st.undo.redo_char_point, len(f.st.undo.chars))
	testing.expect_value(t, len(f.st.undo.records), DEFAULT_UNDO_STATE_COUNT)
	testing.expect_value(t, len(f.st.undo.chars), DEFAULT_UNDO_CHAR_COUNT)
}

@(test)
test_init_state_honours_single_line_and_limits :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc", single_line = true, undo_states = 4, undo_chars = 6)

	testing.expect_value(t, f.st.single_line, true)
	testing.expect_value(t, len(f.st.undo.records), 4)
	testing.expect_value(t, len(f.st.undo.chars), 6)
	testing.expect_value(t, f.st.undo.redo_point, 4)
	testing.expect_value(t, f.st.undo.redo_char_point, 6)
}

@(test)
test_clear_state_resets_without_reallocating :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	records := raw_data(f.st.undo.records)
	for ch in "xyz" {
		input_char(&f.edit, &f.st, ch)
	}
	select_range(&f.st, 0, 2)
	testing.expect(t, has_selection(&f.st), "expected a selection")

	clear_state(&f.st)
	expect_pos(t, &f.st, 0, 0, 0)
	testing.expect_value(t, f.st.undo.undo_point, 0)
	testing.expect_value(t, f.st.undo.redo_point, len(f.st.undo.records))
	// the text is not the state's business, and the buffers are reused
	expect_text(t, &f, "xyzabc")
	testing.expect(
		t,
		raw_data(f.st.undo.records) == records,
		"clear_state reallocated the undo records",
	)
}

@(test)
test_buffer_text_round_trip :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f)

	set_text(&f.buf, "héllo\nwörld")
	expect_text(t, &f, "héllo\nwörld")
	testing.expect_value(t, len(f.buf.runes), 11)
	testing.expect_value(t, f.buf.runes[1], 'é')

	set_text(&f.buf, "")
	expect_text(t, &f, "")
	testing.expect_value(t, len(f.buf.runes), 0)
}

@(test)
test_input_char_inserts_at_cursor :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	input_char(&f.edit, &f.st, 'X')
	expect_text(t, &f, "Xabc")
	expect_caret(t, &f.st, 1)

	f.st.cursor = len(f.buf.runes)
	input_char(&f.edit, &f.st, 'Y')
	expect_text(t, &f, "XabcY")
	expect_caret(t, &f.st, 5)

	// and a newline is inserted in a multi-line field
	input_char(&f.edit, &f.st, '\n')
	expect_text(t, &f, "XabcY\n")
	expect_caret(t, &f.st, 6)
}

@(test)
test_input_char_ignores_nul_and_single_line_newline :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab", single_line = true)

	input_char(&f.edit, &f.st, 0)
	expect_text(t, &f, "ab")
	expect_pos(t, &f.st, 0, 0, 0)

	input_char(&f.edit, &f.st, '\n')
	expect_text(t, &f, "ab")
	expect_pos(t, &f.st, 0, 0, 0)

	input_char(&f.edit, &f.st, 'c')
	expect_text(t, &f, "cab")
	expect_caret(t, &f.st, 1)
}

@(test)
test_input_char_replaces_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	select_range(&f.st, 1, 3)
	input_char(&f.edit, &f.st, 'Z')
	expect_text(t, &f, "aZdef")
	// the caret lands after the inserted character; the selection collapsed
	// onto the start of what it replaced
	expect_pos(t, &f.st, 2, 1, 1)
}

@(test)
test_input_char_replaces_selection_made_backwards :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	// a drag to the left leaves select_start > select_end
	select_range(&f.st, 4, 1)
	input_char(&f.edit, &f.st, 'Z')
	expect_text(t, &f, "aZef")
	expect_pos(t, &f.st, 2, 1, 1)
}

@(test)
test_insert_mode_overwrites_following_char :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcd")

	f.st.cursor = 1
	key(&f.edit, &f.st, Key{code = .Insert})
	testing.expect_value(t, f.st.insert_mode, true)

	input_char(&f.edit, &f.st, 'X')
	expect_text(t, &f, "aXcd")
	expect_caret(t, &f.st, 2)

	// at the end of the text insert mode inserts like append mode
	f.st.cursor = 4
	input_char(&f.edit, &f.st, 'Y')
	expect_text(t, &f, "aXcdY")
	expect_caret(t, &f.st, 5)

	// toggling back
	key(&f.edit, &f.st, Key{code = .Insert})
	testing.expect_value(t, f.st.insert_mode, false)
}

@(test)
test_backspace_and_delete :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcd")

	// none of these keys touch a selection, so select_start/select_end keep
	// the value the fixture was created with
	f.st.cursor = 2
	key(&f.edit, &f.st, Key{code = .Backspace})
	expect_text(t, &f, "acd")
	expect_pos(t, &f.st, 1, 0, 0)

	f.st.cursor = 0
	key(&f.edit, &f.st, Key{code = .Backspace})
	expect_text(t, &f, "acd")
	expect_pos(t, &f.st, 0, 0, 0)

	// delete on the last character removes it
	f.st.cursor = 1
	key(&f.edit, &f.st, Key{code = .Delete})
	expect_text(t, &f, "ad")
	expect_pos(t, &f.st, 1, 0, 0)

	// and at the end of the text it does nothing
	f.st.cursor = 2
	key(&f.edit, &f.st, Key{code = .Delete})
	expect_text(t, &f, "ad")
	expect_pos(t, &f.st, 2, 0, 0)
}

@(test)
test_backspace_and_delete_use_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	select_range(&f.st, 1, 4)
	key(&f.edit, &f.st, Key{code = .Backspace})
	expect_text(t, &f, "aef")
	expect_pos(t, &f.st, 1, 1, 1)

	select_range(&f.st, 0, 2)
	key(&f.edit, &f.st, Key{code = .Delete})
	expect_text(t, &f, "f")
	expect_pos(t, &f.st, 0, 0, 0)
}

@(test)
test_cut_reports_whether_there_was_a_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	testing.expect_value(t, cut(&f.edit, &f.st), false)
	expect_text(t, &f, "abcdef")

	select_range(&f.st, 1, 3)
	testing.expect_value(t, cut(&f.edit, &f.st), true)
	expect_text(t, &f, "adef")
	expect_pos(t, &f.st, 1, 1, 1)
}

@(test)
test_paste_inserts_at_cursor_and_is_undoable :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcd")

	f.st.cursor = 2
	testing.expect_value(t, paste_str(&f.edit, &f.st, "XY"), true)
	expect_text(t, &f, "abXYcd")
	// paste leaves the selection endpoints where they were
	expect_pos(t, &f.st, 4, 0, 0)

	// undo restores the text and the caret; the selection endpoints are not
	// part of an undo record, so they stay wherever the last key left them
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcd")
	expect_caret(t, &f.st, 2)
}

@(test)
test_paste_replaces_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	select_range(&f.st, 1, 4)
	testing.expect_value(t, paste_str(&f.edit, &f.st, "Z"), true)
	expect_text(t, &f, "aZef")
	// the selection collapses onto the start of the replaced range
	expect_pos(t, &f.st, 2, 1, 1)

	// replacing a selection is two records -- the deletion and the insert --
	// so it takes two undos to put "bcd" back
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "aef")
	expect_caret(t, &f.st, 1)
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcdef")
	expect_caret(t, &f.st, 4)

	// redoing replays the two records in the order they were recorded, so the
	// deletion comes back before the insert
	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "aef")
	expect_caret(t, &f.st, 1)
	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "aZef")
	expect_caret(t, &f.st, 2)
}

@(test)
test_paste_failure_leaves_the_selection_deleted :: proc(t: ^testing.T) {
	m: Mock
	defer destroy(&m.buf)
	setup_mock(&m, "abcdef")
	st: State
	init_state(&st)
	defer destroy_state(&st)
	edit := mock_backend(&m)

	select_range(&st, 1, 4)
	m.refuse_insert = true
	testing.expect_value(t, paste_str(&edit, &st, "Z"), false)
	// stb's behaviour: the insert failed, so the selected text is gone and no
	// undo record was made for the insertion -- but the deletion of the
	// selection was recorded
	expect_mock_text(t, &m, "aef")
	testing.expect_value(t, st.undo.undo_point, 1)

	// the deletion of the selection is itself undoable
	key(&edit, &st, Key{code = .Undo})
	expect_mock_text(t, &m, "abcdef")
}

@(test)
test_shift_arrows_extend_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	key(&f.edit, &f.st, Key{code = .Right, shift = true})
	key(&f.edit, &f.st, Key{code = .Right, shift = true})
	expect_pos(t, &f.st, 2, 0, 2)
	expect_text(t, &f, "abcdef")

	key(&f.edit, &f.st, Key{code = .Left, shift = true})
	expect_pos(t, &f.st, 1, 0, 1)
}

@(test)
test_unshifted_arrows_collapse_a_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	select_range(&f.st, 1, 4)
	key(&f.edit, &f.st, Key{code = .Left})
	expect_pos(t, &f.st, 1, 1, 1)
	testing.expect_value(t, has_selection(&f.st), false)

	select_range(&f.st, 1, 4)
	key(&f.edit, &f.st, Key{code = .Right})
	expect_pos(t, &f.st, 4, 4, 4)
	testing.expect_value(t, has_selection(&f.st), false)
}

@(test)
test_arrows_stop_at_the_text_bounds :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab")

	key(&f.edit, &f.st, Key{code = .Left})
	expect_caret(t, &f.st, 0)

	for _ in 0 ..< 5 {
		key(&f.edit, &f.st, Key{code = .Right})
	}
	expect_caret(t, &f.st, 2)
	expect_text(t, &f, "ab")
}

@(test)
test_line_start_and_end_walk_hard_lines :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncde\nfg")

	f.st.cursor = 5
	key(&f.edit, &f.st, Key{code = .Line_Start})
	expect_caret(t, &f.st, 3)

	key(&f.edit, &f.st, Key{code = .Line_End})
	expect_caret(t, &f.st, 6)

	key(&f.edit, &f.st, Key{code = .Line_Start, shift = true})
	expect_pos(t, &f.st, 3, 6, 3)
	testing.expect_value(t, has_selection(&f.st), true)

	// a selection collapses to its start first, then the line is walked
	f.st.select_start = 5
	f.st.select_end = 2
	f.st.cursor = 5
	key(&f.edit, &f.st, Key{code = .Line_Start})
	// the selection collapses to its start, which is in the first line
	expect_pos(t, &f.st, 0, 2, 2)
}

@(test)
test_line_start_and_end_cover_the_whole_text_when_single_line :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncd", single_line = true)

	f.st.cursor = 3
	key(&f.edit, &f.st, Key{code = .Line_Start})
	expect_caret(t, &f.st, 0)

	key(&f.edit, &f.st, Key{code = .Line_End})
	expect_caret(t, &f.st, 5)
}

@(test)
test_text_start_and_text_end :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncd")

	f.st.cursor = 4
	select_range(&f.st, 1, 3)
	key(&f.edit, &f.st, Key{code = .Text_End})
	expect_pos(t, &f.st, 5, 0, 0)
	testing.expect_value(t, has_selection(&f.st), false)

	select_range(&f.st, 1, 3)
	key(&f.edit, &f.st, Key{code = .Text_Start})
	expect_pos(t, &f.st, 0, 0, 0)
	testing.expect_value(t, has_selection(&f.st), false)

	// a shifted Text_End anchors the selection at the caret
	f.st.cursor = 2
	key(&f.edit, &f.st, Key{code = .Text_End, shift = true})
	expect_pos(t, &f.st, 5, 2, 5)
	testing.expect_value(t, has_selection(&f.st), true)
}

@(test)
test_secondary_keys_match_their_primary :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncdef")

	f.st.cursor = 5
	key(&f.edit, &f.st, Key{code = .Text_Start_2})
	expect_pos(t, &f.st, 0, 0, 0)

	// Line_End stops on the newline itself, so the caret is the newline's
	// index and not the first index of the next row
	key(&f.edit, &f.st, Key{code = .Line_End_2})
	expect_caret(t, &f.st, 2)

	f.st.cursor = 5
	key(&f.edit, &f.st, Key{code = .Text_End_2})
	expect_pos(t, &f.st, 7, 0, 0)

	key(&f.edit, &f.st, Key{code = .Line_Start_2})
	expect_caret(t, &f.st, 3)
}

@(test)
test_key_none_does_nothing :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	key(&f.edit, &f.st, Key{code = .None})
	expect_pos(t, &f.st, 0, 0, 0)
	expect_text(t, &f, "abc")
	testing.expect_value(t, f.st.undo.undo_point, 0)
}

@(test)
test_click_rounds_to_the_nearest_character :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc\ndef")

	// row 0 spans x in [0, 40) and y in [0, 20); each character is 10 wide, so
	// the midpoint of a character snaps to its right edge
	click(&f.edit, &f.st, 0, 0)
	expect_pos(t, &f.st, 0, 0, 0)

	click(&f.edit, &f.st, 4, 0)
	expect_pos(t, &f.st, 0, 0, 0)

	click(&f.edit, &f.st, 6, 0)
	expect_pos(t, &f.st, 1, 1, 1)

	click(&f.edit, &f.st, 25, 0)
	expect_pos(t, &f.st, 3, 3, 3)

	// the right half of the newline's own cell steps over it
	click(&f.edit, &f.st, 39, 0)
	expect_pos(t, &f.st, 4, 4, 4)

	// past the right edge of a row that ends in a newline: the caret lands on
	// the newline itself, not after it
	click(&f.edit, &f.st, 100, 0)
	expect_pos(t, &f.st, 3, 3, 3)

	// row 1 is "def" (x in [0, 30)) and its right edge means the end of text
	click(&f.edit, &f.st, 5, 25)
	expect_pos(t, &f.st, 5, 5, 5)

	click(&f.edit, &f.st, 40, 25)
	expect_pos(t, &f.st, 7, 7, 7)
}

@(test)
test_click_outside_the_text_clamps_to_it :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncd")

	// above the first row
	click(&f.edit, &f.st, 0, -5)
	expect_pos(t, &f.st, 0, 0, 0)

	// below the last row: stb gives up walking and reports the end of the
	// text, so x no longer picks a column
	click(&f.edit, &f.st, 0, 1000)
	expect_pos(t, &f.st, 5, 5, 5)

	// left of the row
	click(&f.edit, &f.st, -50, 0)
	expect_pos(t, &f.st, 0, 0, 0)
}

@(test)
test_click_in_a_single_line_field_ignores_y :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc", single_line = true)

	// any y at all lands on the one row
	click(&f.edit, &f.st, 15, -100)
	expect_pos(t, &f.st, 2, 2, 2)
	click(&f.edit, &f.st, 15, 1000)
	expect_pos(t, &f.st, 2, 2, 2)
}

@(test)
test_click_replaces_an_existing_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	select_range(&f.st, 1, 4)
	click(&f.edit, &f.st, 0, 0)
	expect_pos(t, &f.st, 0, 0, 0)
	testing.expect_value(t, has_selection(&f.st), false)
}

@(test)
test_drag_extends_the_selection_anchor :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc\ndef")

	click(&f.edit, &f.st, 0, 0)
	drag(&f.edit, &f.st, 25, 0)
	// the anchor stays at the click, the caret follows the pointer
	expect_pos(t, &f.st, 3, 0, 3)

	// dragging left gives a backwards selection
	drag(&f.edit, &f.st, 15, 0)
	expect_pos(t, &f.st, 2, 0, 2)

	// and into the next row
	drag(&f.edit, &f.st, 25, 25)
	expect_pos(t, &f.st, 7, 0, 7)

	// back to the first row: typed text replaces the whole drag
	drag(&f.edit, &f.st, 25, 0)
	input_char(&f.edit, &f.st, 'Z')
	// the newline that ends the first row is not part of the selection
	expect_text(t, &f, "Z\ndef")
	expect_pos(t, &f.st, 1, 0, 0)
}

@(test)
test_drag_without_a_click_anchors_at_the_caret :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	f.st.cursor = 2
	drag(&f.edit, &f.st, 25, 0)
	expect_pos(t, &f.st, 3, 2, 3)
}

@(test)
test_up_and_down_keep_a_preferred_column :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef\nghi")

	// every character is the same width here, so walking down from column 4
	// keeps column 4
	f.st.cursor = 4
	key(&f.edit, &f.st, Key{code = .Down})
	expect_caret(t, &f.st, 10)
	testing.expect_value(t, f.st.has_preferred_x, true)

	// moving left forgets the preferred column
	key(&f.edit, &f.st, Key{code = .Left})
	expect_caret(t, &f.st, 9)
	testing.expect_value(t, f.st.has_preferred_x, false)

	// down from the last row is a no-op
	f.st.cursor = 10
	key(&f.edit, &f.st, Key{code = .Down})
	expect_caret(t, &f.st, 10)
}

@(test)
test_up_and_down_extend_a_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcd\nefgh")

	// Down keeps the horizontal position, so the caret lands on the same
	// column of the next row
	f.st.cursor = 2
	key(&f.edit, &f.st, Key{code = .Down, shift = true})
	expect_pos(t, &f.st, 7, 2, 7)
	testing.expect_value(t, has_selection(&f.st), true)
}

@(test)
test_up_and_down_in_a_single_line_field_move_horizontally :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncdef", single_line = true)

	// line 0 of a single-line field is the whole text, so the vertical keys
	// turn into right/left
	f.st.cursor = 1
	key(&f.edit, &f.st, Key{code = .Down})
	expect_caret(t, &f.st, 2)

	key(&f.edit, &f.st, Key{code = .Up})
	expect_caret(t, &f.st, 1)
}

@(test)
test_page_up_and_page_down :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "0\n1\n2\n3\n4\n5\n6\n7\n8\n9")

	f.st.row_count_per_page = 4
	f.st.cursor = 5

	// four rows up from the row holding offset 5, keeping the same x
	key(&f.edit, &f.st, Key{code = .Page_Up})
	expect_caret(t, &f.st, 1)

	key(&f.edit, &f.st, Key{code = .Page_Down})
	expect_caret(t, &f.st, 9)

	// paging stops at the first row rather than running off the top
	key(&f.edit, &f.st, Key{code = .Page_Up})
	key(&f.edit, &f.st, Key{code = .Page_Up})
	expect_caret(t, &f.st, 1)
}

@(test)
test_page_down_reaches_the_end_of_the_text :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "0\n1\n2")

	f.st.row_count_per_page = 1
	key(&f.edit, &f.st, Key{code = .Page_Down})
	expect_caret(t, &f.st, 2)
	key(&f.edit, &f.st, Key{code = .Page_Down})
	expect_caret(t, &f.st, 4)
	// the last page lands in the empty row after the text
	key(&f.edit, &f.st, Key{code = .Page_Down})
	expect_caret(t, &f.st, 5)
}

@(test)
test_page_keys_in_a_single_line_field :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	// only the non-paged Up/Down are rewritten to Left/Right in a
	// single-line field; the paged keys walk the layout as usual
	setup(&f, "abcd", single_line = true)

	f.st.cursor = 2
	key(&f.edit, &f.st, Key{code = .Page_Up})
	expect_caret(t, &f.st, 2)
	key(&f.edit, &f.st, Key{code = .Page_Down})
	expect_caret(t, &f.st, 4)
	key(&f.edit, &f.st, Key{code = .Page_Up})
	expect_caret(t, &f.st, 4)
}

@(test)
test_word_motion_skips_runs_of_spaces :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab  cd   ef")

	// forward: the start of each word, then the end of the text
	f.st.cursor = 0
	key(&f.edit, &f.st, Key{code = .Word_Right})
	expect_caret(t, &f.st, 4)
	f.st.cursor = 5
	key(&f.edit, &f.st, Key{code = .Word_Right})
	expect_caret(t, &f.st, 9)
	f.st.cursor = 10
	key(&f.edit, &f.st, Key{code = .Word_Right})
	expect_caret(t, &f.st, 11)

	// and backward, mirroring the same stops
	key(&f.edit, &f.st, Key{code = .Word_Left})
	expect_caret(t, &f.st, 9)
	f.st.cursor = 9
	key(&f.edit, &f.st, Key{code = .Word_Left})
	expect_caret(t, &f.st, 4)
	key(&f.edit, &f.st, Key{code = .Word_Left})
	expect_caret(t, &f.st, 0)
	key(&f.edit, &f.st, Key{code = .Word_Left})
	expect_caret(t, &f.st, 0)
}

@(test)
test_word_motion_uses_the_backend_hooks :: proc(t: ^testing.T) {
	m: Mock
	defer destroy(&m.buf)
	setup_mock(&m, "ab  cd   ef", word_step = 4)
	st: State
	init_state(&st)
	defer destroy_state(&st)
	edit := mock_backend(&m)

	// the hook moves a fixed number of characters, ignoring word semantics
	key(&edit, &st, Key{code = .Word_Right})
	expect_caret(t, &st, 4)
	key(&edit, &st, Key{code = .Word_Right})
	expect_caret(t, &st, 8)
	key(&edit, &st, Key{code = .Word_Left})
	expect_caret(t, &st, 4)

	// and it clamps at the bounds
	key(&edit, &st, Key{code = .Word_Left})
	key(&edit, &st, Key{code = .Word_Left})
	key(&edit, &st, Key{code = .Word_Left})
	expect_caret(t, &st, 0)
}

@(test)
test_word_motion_uses_the_backend_is_space :: proc(t: ^testing.T) {
	m: Mock
	defer destroy(&m.buf)
	setup_mock(&m, "abc", all_space = true)
	st: State
	init_state(&st)
	defer destroy_state(&st)
	edit := mock_backend(&m)

	// every character counts as a space, so no word ever starts and one step
	// carries the caret to the end of the text
	key(&edit, &st, Key{code = .Word_Right})
	expect_caret(t, &st, 3)
}

@(test)
test_word_motion_collapses_a_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab  cd")

	// word right collapses the selection to its end, word left to its start
	select_range(&f.st, 1, 4)
	key(&f.edit, &f.st, Key{code = .Word_Right})
	expect_pos(t, &f.st, 4, 4, 4)

	select_range(&f.st, 1, 4)
	key(&f.edit, &f.st, Key{code = .Word_Left})
	expect_pos(t, &f.st, 1, 1, 1)

	// with shift the selection grows a word at a time instead
	key(&f.edit, &f.st, Key{code = .Word_Right, shift = true})
	expect_pos(t, &f.st, 4, 1, 4)
	testing.expect_value(t, has_selection(&f.st), true)

	key(&f.edit, &f.st, Key{code = .Word_Right, shift = true})
	expect_pos(t, &f.st, 6, 1, 6)
}

@(test)
test_undo_removes_an_inserted_character :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	f.st.cursor = 1
	input_char(&f.edit, &f.st, 'X')
	expect_text(t, &f, "aXbc")
	testing.expect_value(t, f.st.undo.undo_point, 1)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")
	expect_caret(t, &f.st, 1)
	testing.expect_value(t, f.st.undo.undo_point, 0)

	// and there is nothing left to undo
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")
}

@(test)
test_undo_redo_a_deletion :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	f.st.cursor = 3
	key(&f.edit, &f.st, Key{code = .Backspace})
	expect_text(t, &f, "ab")
	expect_caret(t, &f.st, 2)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")
	expect_caret(t, &f.st, 3)

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "ab")
	expect_caret(t, &f.st, 2)

	// a redo with nothing recorded does nothing
	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "ab")
}

@(test)
test_undo_of_an_insert_whose_character_is_gone_does_not_read_past_the_text :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "a")

	f.st.cursor = 1
	input_char(&f.edit, &f.st, 'X')
	expect_text(t, &f, "aX")

	// The client replaced the text behind the editor's back, so the character
	// the record names is not in it any more. Undoing the insertion has to
	// delete a character that is no longer there, and the undo record it builds
	// for the redo would have to store that character. stb stores it without
	// checking, which reads past the end of the text.
	set_text(&f.buf, "")

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "")
	// the deletion still happens, it just has nothing to delete, so the caret
	// lands where stb's rule puts it
	expect_caret(t, &f.st, 1)

	// and the redo that would put the character back has nothing to store
	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "")
}

@(test)
test_redo_of_a_deletion_whose_character_is_gone_does_not_read_past_the_text :: proc(
	t: ^testing.T,
) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	key(&f.edit, &f.st, Key{code = .Delete})
	expect_text(t, &f, "bc")

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")

	// the client empties the buffer behind the editor's back, so the character
	// this redo is about to delete is not there to store for the undo
	set_text(&f.buf, "")

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "")
	// the redo still runs -- the deletion, the caret rule and both history
	// cursors are stb's -- but the undo it leaves behind stores nothing
	expect_pos(t, &f.st, 0, 0, 0)
}

@(test)
test_undo_redo_an_insert_mode_replacement :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcd")

	f.st.cursor = 1
	key(&f.edit, &f.st, Key{code = .Insert})
	input_char(&f.edit, &f.st, 'X')
	expect_text(t, &f, "aXcd")
	expect_caret(t, &f.st, 2)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcd")
	expect_caret(t, &f.st, 2)

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "aXcd")
	expect_caret(t, &f.st, 2)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcd")
}

@(test)
test_undo_redo_typing_over_a_selection :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	// typing over a selection is two records: delete the range, then insert
	select_range(&f.st, 1, 3)
	input_char(&f.edit, &f.st, 'Z')
	expect_text(t, &f, "aZdef")
	testing.expect_value(t, f.st.undo.undo_point, 2)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "adef")
	expect_caret(t, &f.st, 1)

	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcdef")
	expect_caret(t, &f.st, 3)

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "adef")
	expect_caret(t, &f.st, 1)

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "aZdef")
	expect_caret(t, &f.st, 2)
}

@(test)
test_undo_redo_of_paste_and_cut :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "hello")

	f.st.cursor = 5
	paste_str(&f.edit, &f.st, " world")
	expect_text(t, &f, "hello world")
	expect_caret(t, &f.st, 11)
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "hello")
	expect_caret(t, &f.st, 5)

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "hello world")

	select_range(&f.st, 0, 5)
	cut(&f.edit, &f.st)
	expect_text(t, &f, " world")
	expect_pos(t, &f.st, 0, 0, 0)
	// the undo record puts the caret after the characters it restored
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "hello world")
	expect_caret(t, &f.st, 5)
}

@(test)
test_a_new_edit_throws_away_the_redo_history :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc")

	f.st.cursor = 0
	input_char(&f.edit, &f.st, 'X')
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")

	f.st.cursor = 0
	input_char(&f.edit, &f.st, 'Q')
	expect_text(t, &f, "Qabc")

	key(&f.edit, &f.st, Key{code = .Redo})
	expect_text(t, &f, "Qabc")

	// but the new edit can itself be undone
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abc")
}

@(test)
test_undo_discards_records_older_than_the_limit :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abc", undo_states = 2, undo_chars = 16)

	for ch in "XYZ" {
		input_char(&f.edit, &f.st, ch)
	}
	expect_text(t, &f, "XYZabc")
	testing.expect_value(t, f.st.undo.undo_point, 2)

	// only the two most recent insertions are still recorded
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "XYabc")
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "Xabc")
	testing.expect_value(t, f.st.undo.undo_point, 0)
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "Xabc")
}

@(test)
test_undo_discards_records_when_the_char_budget_is_full :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef", undo_states = 8, undo_chars = 2)

	for _ in 0 ..< 3 {
		f.st.cursor = len(f.buf.runes)
		key(&f.edit, &f.st, Key{code = .Backspace})
	}
	expect_text(t, &f, "abc")
	// the third deletion had to make room: the oldest record and its
	// character were dropped, so the newest two survive
	testing.expect_value(t, f.st.undo.undo_point, 2)
	testing.expect_value(t, f.st.undo.undo_char_point, 2)

	// undo walks back through the two surviving records, newest first
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcd")
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcde")

	// and the record the budget threw away cannot be restored
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "abcde")
}

@(test)
test_an_edit_bigger_than_the_char_buffer_is_not_recorded :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcde", undo_states = 8, undo_chars = 2)

	// a deletion has to store the characters it removed, and three of them
	// will never fit in a two-character undo buffer
	select_range(&f.st, 0, 3)
	key(&f.edit, &f.st, Key{code = .Delete})
	expect_text(t, &f, "de")
	// the rejected record also empties the history
	testing.expect_value(t, f.st.undo.undo_point, 0)
	testing.expect_value(t, f.st.undo.undo_char_point, 0)

	// the edit stands, it just cannot be taken back
	key(&f.edit, &f.st, Key{code = .Undo})
	expect_text(t, &f, "de")
}

@(test)
test_stale_positions_are_clamped :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdef")

	// the client rewrites the text behind the state's back
	set_text(&f.buf, "ab")
	select_range(&f.st, 1, 5)

	key(&f.edit, &f.st, Key{code = .Backspace})
	expect_text(t, &f, "a")
	expect_pos(t, &f.st, 1, 1, 1)

	select_range(&f.st, 0, 5)
	input_char(&f.edit, &f.st, 'Z')
	expect_text(t, &f, "Z")
	expect_caret(t, &f.st, 1)

	// navigation clamps too
	set_text(&f.buf, "abcdef")
	f.st.cursor = 99
	f.st.select_start = 99
	f.st.select_end = 99
	key(&f.edit, &f.st, Key{code = .Text_Start})
	expect_pos(t, &f.st, 0, 0, 0)

	f.st.cursor = 99
	f.st.select_start = 99
	f.st.select_end = 99
	key(&f.edit, &f.st, Key{code = .Text_End})
	expect_pos(t, &f.st, 6, 0, 0)

	f.st.cursor = 99
	f.st.select_start = 99
	f.st.select_end = 99
	key(&f.edit, &f.st, Key{code = .Line_End})
	testing.expect(t, f.st.cursor <= 6, "clamped line end")
}

@(test)
test_empty_text_survives_every_operation :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f)

	for k in ([]Key_Code {
			.Left,
			.Right,
			.Up,
			.Down,
			.Page_Up,
			.Page_Down,
			.Line_Start,
			.Line_End,
			.Text_Start,
			.Text_End,
			.Word_Left,
			.Word_Right,
			.Backspace,
			.Delete,
			.Undo,
			.Redo,
		}) {
		key(&f.edit, &f.st, Key{code = k, shift = true})
	}
	key(&f.edit, &f.st, Key{code = .Backspace})
	key(&f.edit, &f.st, Key{code = .Delete})
	input_char(&f.edit, &f.st, 'a')
	key(&f.edit, &f.st, Key{code = .Backspace})
	click(&f.edit, &f.st, 50, 50)
	drag(&f.edit, &f.st, -50, 50)

	expect_text(t, &f, "")
	expect_pos(t, &f.st, 0, 0, 0)
	// the input_char/backspace pair left two records behind, and nothing
	// else recorded anything
	testing.expect_value(t, f.st.undo.undo_point, 2)

	// and the row layout of an empty buffer is empty rather than broken
	r := f.edit.layout_row(f.edit.user, 0)
	testing.expect_value(t, r.num_chars, 0)
}

@(test)
test_sort_selection_is_pure :: proc(t: ^testing.T) {
	st: State
	st.select_start = 7
	st.select_end = 3
	st.cursor = 7
	sort_selection(&st)
	expect_pos(t, &st, 7, 3, 7)

	st.select_start = 3
	st.select_end = 7
	sort_selection(&st)
	expect_pos(t, &st, 7, 3, 7)
}

@(test)
test_has_selection_ignores_a_collapsed_range :: proc(t: ^testing.T) {
	st: State
	st.select_start = 4
	st.select_end = 4
	testing.expect_value(t, has_selection(&st), false)
	st.select_end = 5
	testing.expect_value(t, has_selection(&st), true)
}

// expect_row checks the shape of the row that starts at `row_start`.
@(private)
expect_row :: proc(t: ^testing.T, f: ^Fixture, row_start, num_chars, x1: int) {
	r := f.edit.layout_row(f.edit.user, row_start)
	testing.expect_value(t, r.num_chars, num_chars)
	testing.expect_value(t, int(r.x1), x1)
	testing.expect_value(t, r.x0, f32(0))
	testing.expect_value(t, r.ymin, f32(0))
	testing.expect_value(t, r.ymax, f32(20))
	testing.expect_value(t, r.baseline_y_delta, f32(20))
}

// expect_empty_row checks the row past the end of the text, which carries no
// metrics at all.
@(private)
expect_empty_row :: proc(t: ^testing.T, f: ^Fixture, row_start: int) {
	r := f.edit.layout_row(f.edit.user, row_start)
	testing.expect_value(t, r.num_chars, 0)
	testing.expect_value(t, r.x1, f32(0))
	testing.expect_value(t, r.baseline_y_delta, f32(0))
}

@(test)
test_layout_row_breaks_on_newlines :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab\ncde\n")

	expect_row(t, &f, 0, 3, 30)
	expect_row(t, &f, 3, 4, 40)
	// past the end: an empty row
	expect_empty_row(t, &f, 7)
	expect_empty_row(t, &f, 99)
}

@(test)
test_layout_row_wraps_back_to_a_word_boundary :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab cd efgh", wrap = 4)

	// a row holds at most `wrap_columns` characters, and when the cut lands
	// inside a word the row is shortened to the last space it contains
	expect_row(t, &f, 0, 3, 30)
	expect_row(t, &f, 3, 3, 30)
	expect_row(t, &f, 6, 4, 40)
	expect_empty_row(t, &f, 10)
}

@(test)
test_layout_row_without_breaks_fills_the_wrap_width :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdefghij", wrap = 4)

	// no space to break at, so the row keeps the full width
	expect_row(t, &f, 0, 4, 40)
	expect_row(t, &f, 4, 4, 40)
	expect_row(t, &f, 8, 2, 20)
}

// click in a wrapped buffer lands on the row the pointer is over
@(test)
test_click_in_a_wrapped_buffer :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "ab cd efgh", wrap = 4)

	click(&f.edit, &f.st, 25, 0)
	expect_pos(t, &f.st, 3, 3, 3)

	click(&f.edit, &f.st, 0, 25)
	expect_pos(t, &f.st, 3, 3, 3)

	// x=5 is the midpoint of row 2's first character, so it snaps right
	click(&f.edit, &f.st, 5, 45)
	expect_pos(t, &f.st, 7, 7, 7)
}

@(test)
test_unwrapped_layout_uses_newline_only :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, "abcdefghij")

	expect_row(t, &f, 0, 10, 100)
	expect_row(t, &f, 1, 9, 90)
}

// Mock is a Backend over a Buffer that can be told to refuse insertions and
// to supply its own word-motion and is_space hooks, so the failure paths of the
// core get covered without changing the core itself.
@(private)
Mock :: struct {
	buf:           Buffer,
	refuse_insert: bool,
	all_space:     bool,
	word_step:     int,
}

@(private)
setup_mock :: proc(
	m: ^Mock,
	str: string,
	refuse_insert := false,
	all_space := false,
	word_step := 0,
) {
	init(&m.buf, char_width = 10, line_height = 20)
	set_text(&m.buf, str)
	m.refuse_insert = refuse_insert
	m.all_space = all_space
	m.word_step = word_step
}

@(private)
mock_backend :: proc(m: ^Mock) -> Backend {
	b := Backend {
		user         = rawptr(m),
		length       = mock_length,
		char_at      = mock_char_at,
		char_width   = mock_char_width,
		insert_chars = mock_insert_chars,
		delete_chars = mock_delete_chars,
		layout_row   = mock_layout_row,
	}
	// the optional hooks are only installed when the mock asks for them
	if m.all_space {
		b.is_space = mock_is_space
	}
	if m.word_step > 0 {
		b.move_word_left = mock_word_left
		b.move_word_right = mock_word_right
	}
	return b
}

@(private)
mock_length :: proc(user: rawptr) -> int {
	return len((^Mock)(user).buf.runes)
}

@(private)
mock_char_at :: proc(user: rawptr, i: int) -> rune {
	return (^Mock)(user).buf.runes[i]
}

@(private)
mock_char_width :: proc(user: rawptr, first, k: int) -> f32 {
	return (^Mock)(user).buf.char_width
}

@(private)
mock_insert_chars :: proc(user: rawptr, at: int, chars: []rune) -> bool {
	m := (^Mock)(user)
	if m.refuse_insert {
		// the host refused this one edit, the way a full field would; the
		// flag clears so that the undo which follows can still store
		// characters
		m.refuse_insert = false
		return false
	}
	buffer_insert_chars(rawptr(&m.buf), at, chars)
	return true
}

@(private)
mock_delete_chars :: proc(user: rawptr, at: int, n: int) {
	buffer_delete_chars(rawptr(&(^Mock)(user).buf), at, n)
}

@(private)
mock_layout_row :: proc(user: rawptr, row_start: int) -> Row {
	return buffer_layout_row(rawptr(&(^Mock)(user).buf), row_start)
}

@(private)
mock_is_space :: proc(ch: rune) -> bool {
	return true
}

@(private)
mock_word_left :: proc(user: rawptr, i: int) -> int {
	return max(i - (^Mock)(user).word_step, 0)
}

@(private)
mock_word_right :: proc(user: rawptr, i: int) -> int {
	return min(i + (^Mock)(user).word_step, mock_length(user))
}

@(private)
expect_mock_text :: proc(t: ^testing.T, m: ^Mock, want: string) {
	got := text(&m.buf)
	defer delete_string(got, m.buf.allocator)
	testing.expect_value(t, got, want)
}

@(private)
expect_mock_pos :: proc(t: ^testing.T, st: ^State, cursor, sel_start, sel_end: int) {
	testing.expect_value(t, st.cursor, cursor)
	testing.expect_value(t, st.select_start, sel_start)
	testing.expect_value(t, st.select_end, sel_end)
}

// Random is a tiny xorshift so the property tests below are random but
// reproducible from run to run.
@(private)
Random :: struct {
	state: u64,
}

@(private)
next_int :: proc(rnd: ^Random, n: int) -> int {
	rnd.state ~= rnd.state << 13
	rnd.state ~= rnd.state >> 7
	rnd.state ~= rnd.state << 17
	return int((rnd.state >> 32) % u64(max(n, 1)))
}

@(private)
next_rune :: proc(rnd: ^Random) -> rune {
	return rune('a' + next_int(rnd, 26))
}

// Snap is the text of a state. It is deliberately not a full state: undo
// restores the text and it sets the caret to a position derived from the undo
// record rather than to the caret of the pre-edit state, and it never touches
// the selection endpoints at all. The text is kept in a fixed rune buffer
// instead of a string so that taking a snapshot cannot allocate; MAX_STEPS
// single-character edits cannot outgrow it.
@(private)
Snap :: struct {
	runes: [MAX_SNAP_CHARS]rune,
	n:     int,
}

MAX_SNAP_CHARS :: 1024
DEEP_STEPS := 40
MAX_STEPS := 200

@(private)
snap :: proc(f: ^Fixture) -> Snap {
	s: Snap
	for r in f.buf.runes {
		if s.n < MAX_SNAP_CHARS {
			s.runes[s.n] = r
			s.n += 1
		}
	}
	return s
}

@(private)
expect_snap :: proc(t: ^testing.T, f: ^Fixture, s: Snap) {
	testing.expect_value(t, len(f.buf.runes), s.n)
	for i in 0 ..< s.n {
		testing.expect_value(t, f.buf.runes[i], s.runes[i])
	}
}

// A random edit script must be exactly reversible: every step, undone and
// redone on its own, has to put the text back the way it was before the step
// and then restore it again.
// random_step applies one random edit the way a user mashing keys would: a bare
// caret move, a selection, a character, a paste, or one of the movement keys.
@(private)
random_step :: proc(f: ^Fixture, rnd: ^Random) {
	n := len(f.buf.runes)
	switch next_int(rnd, 12) {
	case 0:
		f.st.cursor = next_int(rnd, n + 1)
	case 1:
		f.st.select_start = next_int(rnd, n + 1)
		f.st.select_end = next_int(rnd, n + 1)
		f.st.cursor = f.st.select_end
	case 2:
		f.st.cursor = next_int(rnd, n + 1)
		input_char(&f.edit, &f.st, next_rune(rnd))
	case 3:
		f.st.cursor = next_int(rnd, n + 1)
		input_char(&f.edit, &f.st, '\n')
	case 4:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Backspace, shift = next_int(rnd, 2) == 1})
	case 5:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Delete, shift = next_int(rnd, 2) == 1})
	case 6:
		f.st.cursor = next_int(rnd, n + 1)
		paste(&f.edit, &f.st, []rune{next_rune(rnd), next_rune(rnd)})
	case 7:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Word_Left, shift = next_int(rnd, 2) == 1})
	case 8:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Word_Right, shift = next_int(rnd, 2) == 1})
	case 9:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Up, shift = next_int(rnd, 2) == 1})
	case 10:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Down, shift = next_int(rnd, 2) == 1})
	case:
		f.st.cursor = next_int(rnd, n + 1)
		key(&f.edit, &f.st, Key{code = .Text_End, shift = next_int(rnd, 2) == 1})
	}
}

// expect_record_caret checks the caret rule that undo and redo both follow: it
// is not restored to where it was before the edit, it is set to the recorded
// edit point plus the length that the record inserted. `at` is the index of the
// record, so a failure says which one it was.
@(private)
expect_record_caret :: proc(t: ^testing.T, f: ^Fixture, r: Undo_Record, verb: string, at: int) {
	testing.expectf(
		t,
		f.st.cursor == r.pos + r.insert_length,
		"%v of record %v left the caret at %v, that record asks for %v",
		verb,
		at,
		f.st.cursor,
		r.pos + r.insert_length,
	)
}

// A random edit script must be exactly reversible: every step, undone and
// redone on its own, has to put the text back the way it was before the step
// and then restore it again.
//
// stb writes one undo record per primitive edit, so a keystroke that replaces
// a selection leaves two of them and the states in between are not observable
// from out here. Each step is therefore undone and redone as a whole, which
// leaves the history empty again before the next step.
@(test)
test_random_edit_script_undoes_exactly :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f)

	rnd := Random {
		state = 0x9E3779B97F4A7C15,
	}
	for step in 0 ..< MAX_STEPS {
		before := snap(&f)
		before_point := f.st.undo.undo_point

		random_step(&f, &rnd)

		// the caret must stay inside the text; the selection endpoints are
		// left alone by every key that does not manipulate a selection, so
		// they may point past the end until something clamps them
		testing.expectf(t, f.st.cursor <= len(f.buf.runes), "cursor out of range at step %v", step)
		// a snapshot has to hold the whole buffer, or the comparisons below
		// would be comparing truncated text
		testing.expectf(
			t,
			len(f.buf.runes) <= MAX_SNAP_CHARS,
			"%v runes at step %v, a snapshot only holds MAX_SNAP_CHARS",
			len(f.buf.runes),
			step,
		)
		after := snap(&f)
		after_point := f.st.undo.undo_point

		// walk back over every record the step added. The record is read
		// before the undo, because undoing it turns that very slot into the
		// matching redo record.
		for f.st.undo.undo_point > before_point {
			at := f.st.undo.undo_point - 1
			u := f.st.undo.records[at]
			key(&f.edit, &f.st, Key{code = .Undo})
			expect_record_caret(t, &f, u, "undo", at)
		}
		expect_snap(t, &f, before)

		// and put them all back
		for f.st.undo.redo_point < len(f.st.undo.records) {
			at := f.st.undo.redo_point
			r := f.st.undo.records[at]
			key(&f.edit, &f.st, Key{code = .Redo})
			expect_record_caret(t, &f, r, "redo", at)
		}
		expect_snap(t, &f, after)

		// undoing the step walked the history back to where the step found
		// it and redoing it walked it forward again, so the undo point is
		// back where the step left it and the redo stack is empty again: a
		// redo_point of len(records) is stb's "nothing to redo"
		testing.expectf(
			t,
			f.st.undo.undo_point == after_point,
			"step %v left %v records, the step recorded %v",
			step,
			f.st.undo.undo_point,
			after_point,
		)
		testing.expectf(
			t,
			f.st.undo.redo_point == len(f.st.undo.records),
			"step %v left redo_point at %v, an empty redo stack is %v",
			step,
			f.st.undo.redo_point,
			len(f.st.undo.records),
		)
	}
}

// The same script, this time left to pile up: a long run of random edits has to
// be undoable all the way back to the text it started from and redoable all
// the way forward again, in the order the records were written.
//
// The run is kept short enough to fit in the default history -- at most two
// records and two characters per step -- because once stb starts discarding
// records the oldest state is gone and there is nothing left to compare with.
@(test)
test_random_edit_script_undoes_the_whole_history :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f)

	rnd := Random {
		state = 0x2545F4914F6CDD1D,
	}
	first := snap(&f)
	for step in 0 ..< DEEP_STEPS {
		random_step(&f, &rnd)
		testing.expectf(
			t,
			f.st.undo.undo_point <= len(f.st.undo.records),
			"%v records at step %v, the history holds %v",
			f.st.undo.undo_point,
			step,
			len(f.st.undo.records),
		)
	}
	last := snap(&f)

	// every undo takes one slot off the top of the redo stack, so undoing the
	// whole run leaves the redo stack that many records short of empty
	recorded := f.st.undo.undo_point
	for f.st.undo.undo_point > 0 {
		at := f.st.undo.undo_point - 1
		u := f.st.undo.records[at]
		key(&f.edit, &f.st, Key{code = .Undo})
		expect_record_caret(t, &f, u, "undo", at)
		testing.expectf(t, f.st.cursor <= len(f.buf.runes), "cursor out of range while undoing")
	}
	testing.expect_value(t, f.st.undo.redo_point, len(f.st.undo.records) - recorded)
	expect_snap(t, &f, first)

	for f.st.undo.redo_point < len(f.st.undo.records) {
		at := f.st.undo.redo_point
		r := f.st.undo.records[at]
		key(&f.edit, &f.st, Key{code = .Redo})
		expect_record_caret(t, &f, r, "redo", at)
		testing.expectf(t, f.st.cursor <= len(f.buf.runes), "cursor out of range while redoing")
	}
	testing.expect_value(t, f.st.undo.undo_point, recorded)
	expect_snap(t, &f, last)
}

// The same script with buffers too small to hold it must stay consistent: the
// caret may never point outside the text, and the undo bookkeeping may never
// claim more records or characters than it was given.
@(test)
test_random_edit_script_with_tiny_history :: proc(t: ^testing.T) {
	f: Fixture
	defer teardown(&f)
	setup(&f, single_line = true, undo_states = 3, undo_chars = 4)

	rnd := Random {
		state = 0xDEADBEEFCAFEF00D,
	}
	for step in 0 ..< MAX_STEPS {
		n := len(f.buf.runes)
		switch next_int(&rnd, 6) {
		case 0:
			f.st.cursor = next_int(&rnd, n + 1)
			input_char(&f.edit, &f.st, next_rune(&rnd))
		case 1:
			f.st.cursor = next_int(&rnd, n + 1)
			input_char(&f.edit, &f.st, '\n')
		case 2:
			f.st.cursor = next_int(&rnd, n + 1)
			key(&f.edit, &f.st, Key{code = .Backspace})
		case 3:
			f.st.cursor = next_int(&rnd, n + 1)
			key(&f.edit, &f.st, Key{code = .Delete})
		case 4:
			f.st.cursor = next_int(&rnd, n + 1)
			select_range(&f.st, next_int(&rnd, n + 1), next_int(&rnd, n + 1))
		case:
			f.st.cursor = next_int(&rnd, n + 1)
			paste(&f.edit, &f.st, []rune{next_rune(&rnd), next_rune(&rnd), next_rune(&rnd)})
		}

		testing.expectf(t, f.st.cursor <= len(f.buf.runes), "cursor out of range at step %v", step)
		testing.expect(
			t,
			f.st.undo.undo_point <= len(f.st.undo.records),
			"undo_point overran the records",
		)
		testing.expect(
			t,
			f.st.undo.undo_char_point <= len(f.st.undo.chars),
			"undo_char_point overran the chars",
		)
		testing.expect(
			t,
			f.st.undo.redo_point <= len(f.st.undo.records),
			"redo_point overran the records",
		)
		testing.expect(
			t,
			f.st.undo.redo_char_point <= len(f.st.undo.chars),
			"redo_char_point overran the chars",
		)
	}
}

@(test)
test_no_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	f: Fixture
	// re-init must free the previous buffer and undo records, not leak them
	for i in 0 ..< 5 {
		setup(&f, "some text to edit", single_line = i % 2 == 0, wrap = i * 4)
		f.st.cursor = 3
		input_char(&f.edit, &f.st, 'x')
		key(&f.edit, &f.st, Key{code = .Backspace})
		cut(&f.edit, &f.st)
		teardown(&f)
	}

	leaked := 0
	for _, _ in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "%v allocations leaked", leaked)
}

@(test)
test_allocator_respected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	user_alloc := mem.tracking_allocator(&track)

	// nothing here may touch context.allocator
	f: Fixture
	setup(&f, "text", undo_states = 8, undo_chars = 16, allocator = user_alloc)
	live := 0
	for _, _ in track.allocation_map {
		live += 1
	}
	// the text buffer plus the two undo buffers
	testing.expectf(t, live == 3, "expected 3 allocations from the user allocator, got %v", live)

	teardown(&f)
	live = 0
	for _, _ in track.allocation_map {
		live += 1
	}
	testing.expectf(t, live == 0, "destroy left %v allocations live", live)
}
