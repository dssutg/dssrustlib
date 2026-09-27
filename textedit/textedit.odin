// Package textedit is the guts of a multi-line text-editing widget.
//
// This is a pure-Odin rewrite of stb_textedit.h (v1.14) by Sean Barrett,
// released under the MIT / public-domain licenses. The editing semantics —
// click/drag hit testing, cursor movement, selection handling and the
// fixed-capacity undo history — are transliterated faithfully from the
// original C; the macro-configured C interface has been reshaped into an
// ordinary Odin package.
//
//   Credit:
//     Library  - Sean Barrett
//     Minor    - Ulf Winklemann, Fabian Giesen, Martins Mozeiko,
//                Louis Schnellbach
//     Bugfixes - Scott Graham, Daniel Keller, Omar Cornut, Dan Thompson
//     Port     - this Odin port by the dssodinlib maintainers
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
//	buf: Buffer
//	init(&buf, char_width = 7, line_height = 14, wrap_columns = 80)
//	defer destroy(&buf)
//	set_text(&buf, "hello")
//
//	state: State
//	init_state(&state)
//	defer destroy_state(&state)
//
//	edit := buffer_backend(&buf)
//	click(edit, &state, 12, 3)                     // mouse down
//	drag(edit, &state, 40, 3)                      // mouse drag
//	key(edit, &state, Key{code = .Backspace})      // backspace
//	input_char(edit, &state, 'x')                  // typed text
//	key(edit, &state, Key{code = .Undo})
//
//	// draw the text, then the caret at state.cursor and the highlighted
//	// range [min(state.select_start, state.select_end), max(...))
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
package textedit

import "core:mem"
import "core:unicode"

// DEFAULT_UNDO_STATE_COUNT is how many undo records [init_state] allocates
// unless told otherwise (stb's STB_TEXTEDIT_UNDOSTATECOUNT, 99).
DEFAULT_UNDO_STATE_COUNT :: 99

// DEFAULT_UNDO_CHAR_COUNT is how many characters [init_state] reserves for
// undoing deletions unless told otherwise (stb's
// STB_TEXTEDIT_UNDOCHARCOUNT, 999).
DEFAULT_UNDO_CHAR_COUNT :: 999

// Row is the result of one layout query: the shape of a displayed run of
// characters, as produced by [Backend.layout_row] and consumed by the
// cursor-walking code.
Row :: struct {
	// x0 is the left edge of the row and x1 its right edge. They are equal
	// for left-aligned rows and differ for centred or right-aligned ones.
	x0:               f32,
	x1:               f32,
	// baseline_y_delta is this row's baseline relative to the previous
	// row's. Rows are walked by accumulating these deltas.
	baseline_y_delta: f32,
	// ymin is the distance from the previous baseline up to the top of this
	// row, and ymax the distance down to its bottom.
	ymin:             f32,
	ymax:             f32,
	// num_chars is how many characters this row consumed, counting the
	// newline that terminated it (so a row's last character may be the
	// newline itself).
	num_chars:        int,
}

// Backend is the vtable standing in for stb's STB_TEXTEDIT_STRING object and
// its STB_TEXTEDIT_* function macros. It is the seam between this package and
// whatever actually holds the text: point [Backend.user] at that object and
// fill in the required slots.
//
// All positions are indices into the client's text, not byte offsets, and are
// half-open: the caret at index `i` sits before character `i`.
Backend :: struct {
	// user is passed back to every slot, so a [Backend] literal is a
	// type-erased view of any object. It is never read by this package.
	user:            rawptr,
	// length is the number of characters in the text (ideally O(1)).
	length:          proc(user: rawptr) -> int,
	// char_at returns character `i`, 0-based. Callers stay in bounds.
	char_at:         proc(user: rawptr, i: int) -> rune,
	// char_width returns the pixel advance from character
	// `row_start + i` to `row_start + i + 1` on a row that starts at
	// `row_start`, so it accounts for kerning against the previous
	// character. A row that ends in a newline normally reports the newline's
	// own advance here.
	char_width:      proc(user: rawptr, row_start, i: int) -> f32,
	// layout_row fills in the row that starts at character `row_start`. It
	// must consume at least one character while `row_start` is inside the
	// text, and report `num_chars == 0` at or past the end.
	layout_row:      proc(user: rawptr, row_start: int) -> Row,
	// delete_chars removes `count` characters starting at `at`.
	delete_chars:    proc(user: rawptr, at, count: int),
	// insert_chars inserts `chars` at `at`, returning false if the
	// insertion was refused. A refusal is not fatal: the caller reports the
	// failed operation and the user can undo back out of it.
	insert_chars:    proc(user: rawptr, at: int, chars: []rune) -> bool,
	// newline is the character [char_at] returns that this package treats
	// as a hard line break (stb's STB_TEXTEDIT_NEWLINE).
	newline:         rune,
	// is_space classifies whitespace for the default word-motion handlers
	// (stb's STB_TEXTEDIT_IS_SPACE, required for them). A nil slot falls
	// back to [core:unicode.is_space].
	is_space:        proc(ch: rune) -> bool,
	// move_word_left and move_word_right replace the default word-motion
	// handlers (stb's STB_TEXTEDIT_MOVEWORDLEFT / _MOVEWORDRIGHT, optional
	// there). Both receive the current index and return the index to move
	// to. A nil slot selects the built-in handler.
	move_word_left:  proc(user: rawptr, i: int) -> int,
	move_word_right: proc(user: rawptr, i: int) -> int,
}

// Undo_Record is one entry of the edit history. It is a package-private
// detail of [State] — read `undo_point` / `redo_point` if you need to know how
// much history survives.
Undo_Record :: struct {
	// pos is the index the edit happened at.
	pos:           int,
	// insert_length is how many characters the edit inserted, and
	// delete_length how many it deleted.
	insert_length: int,
	delete_length: int,
	// char_storage is where the deleted characters live in
	// [Undo_State.chars], or -1 when the record stores none (an insertion
	// has nothing to store).
	char_storage:  int,
}

// Undo_State is the shared undo/redo history. Both stacks live in the same two
// buffers: undo entries grow up from the front of `records` while redo
// entries sit in its tail, bounded by `undo_point` and `redo_point`. A
// `redo_point` (or `redo_char_point`) equal to the buffer length means "no
// redo".
Undo_State :: struct {
	// records holds undo records in `[0, undo_point)` and redo records in
	// `[redo_point, len(records))`.
	records:         []Undo_Record,
	// chars holds the characters deleted by undo records in
	// `[0, undo_char_point)` and those deleted by redo records in
	// `[redo_char_point, len(chars))`.
	chars:           []rune,
	undo_point:      int,
	redo_point:      int,
	undo_char_point: int,
	redo_char_point: int,
	// allocator owns both buffers; [destroy_state] needs it.
	allocator:       mem.Allocator,
}

// State is the per-widget editor state: caret, selection, insert mode, page
// size and undo history. Keep one per text field. It deliberately does not own
// the text, which lives in the client's [Backend] object.
State :: struct {
	// cursor is the caret position, as an index into the text.
	cursor:             int,
	// select_start and select_end bound the selection. They are equal when
	// nothing is selected, and select_start may exceed select_end (dragging
	// left selects backwards), so normalise with [sort_selection] before
	// treating them as an interval.
	select_start:       int,
	select_end:         int,
	// insert_mode makes typed characters overwrite the one after the caret
	// instead of being inserted. Every State keeps its own; copy it in and
	// out of your app state to share a single mode across widgets.
	insert_mode:        bool,
	// row_count_per_page is how many rows [Key_Code.Page_Up] and
	// [Key_Code.Page_Down] move. Values below 1 are treated as 1; the field
	// has no meaning for the other keys.
	row_count_per_page: int,

	// Everything below is bookkeeping this package maintains itself. It is
	// readable but not meant to be written — Odin has no package-private
	// struct fields, so the C's "private data" half of the struct is
	// public here by necessity. The one exception worth knowing about:
	// `single_line` reports how the state was initialized, and
	// `has_preferred_x` / `preferred_x` describe the column the caret is
	// aiming for, which a custom renderer may want to draw a caret guide
	// from.

	// has_preferred_x and preferred_x remember the horizontal position the
	// caret last aimed for, so that moving down onto a short row and back up
	// returns to the same column instead of snapping to the row's end.
	has_preferred_x:    bool,
	preferred_x:        f32,
	// single_line is what [init_state] was told: a single-line field has no
	// vertical movement, refuses newlines, and treats row movement as
	// horizontal.
	single_line:        bool,
	undo:               Undo_State,
	// allocator owns the undo buffers; [destroy_state] needs it.
	allocator:          mem.Allocator,
}

// init_state resets `state` to a known good default and allocates its undo
// history. `undo_states` and `undo_chars` are the C's
// STB_TEXTEDIT_UNDOSTATECOUNT and STB_TEXTEDIT_UNDOCHARCOUNT, clamped to at
// least 1: a State with no history at all cannot even record an insertion.
//
// Re-initializing an already-initialized state frees its old buffers first, so
// it is safe to call twice; the text itself is untouched.
init_state :: proc(
	state: ^State,
	single_line := false,
	undo_states := DEFAULT_UNDO_STATE_COUNT,
	undo_chars := DEFAULT_UNDO_CHAR_COUNT,
	allocator := context.allocator,
) {
	if state.undo.records != nil {
		delete(state.undo.records, state.allocator)
		delete(state.undo.chars, state.allocator)
	}

	state.allocator = allocator
	state.undo.records = make([]Undo_Record, max(undo_states, 1), allocator)
	state.undo.chars = make([]rune, max(undo_chars, 1), allocator)
	state.undo.allocator = allocator
	state.single_line = single_line

	clear_state(state)
}

// clear_state returns an initialized state to its post-[init_state] condition
// without touching the text or reallocating: caret and selection home, undo
// and redo emptied.
clear_state :: proc(state: ^State) {
	state.undo.undo_point = 0
	state.undo.undo_char_point = 0
	state.undo.redo_point = len(state.undo.records)
	state.undo.redo_char_point = len(state.undo.chars)
	state.select_start = 0
	state.select_end = 0
	state.cursor = 0
	state.has_preferred_x = false
	state.preferred_x = 0
	state.insert_mode = false
}

// destroy_state releases the buffers [init_state] allocated. The text is not
// owned by the state and is left alone.
destroy_state :: proc(state: ^State) {
	delete(state.undo.records, state.allocator)
	delete(state.undo.chars, state.allocator)
	state.undo.records = nil
	state.undo.chars = nil
}

// has_selection reports whether a non-empty range is selected (stb's
// STB_TEXT_HAS_SELECTION). It is the check every client needs before
// offering "copy" or "delete".
has_selection :: proc(state: ^State) -> bool {
	return state.select_start != state.select_end
}

// sort_selection normalises a backwards selection — one made by dragging
// left, where select_start exceeds select_end — so that select_start is the
// first character of the range. It moves the caret nowhere, so a client that
// wants the range as an interval should call it before reading the two
// fields; `stb_textedit_sortselection` is the same helper.
sort_selection :: proc(state: ^State) {
	if state.select_end < state.select_start {
		state.select_start, state.select_end = state.select_end, state.select_start
	}
}

// move_to_first collapses the selection to its first character. With no
// selection it does nothing, as in stb.
@(private)
move_to_first :: proc(state: ^State) {
	if !has_selection(state) {
		return
	}
	sort_selection(state)
	state.cursor = state.select_start
	state.select_end = state.select_start
	state.has_preferred_x = false
}

// move_to_last collapses the selection to its last character, clamping first
// in case the client shortened the text. With no selection it does nothing,
// as in stb.
@(private)
move_to_last :: proc(str: ^Backend, state: ^State) {
	if !has_selection(state) {
		return
	}
	sort_selection(state)
	clamp(str, state)
	state.cursor = state.select_end
	state.select_start = state.select_end
	state.has_preferred_x = false
}

// clamp makes the caret and selection valid after the client changed the text
// behind the editor's back (loading a document, a length cap, an undo of an
// external edit). Selection endpoints past the end are pulled in, and a
// selection that collapses because of that pulls the caret with it.
@(private)
clamp :: proc(str: ^Backend, state: ^State) {
	n := str.length(str.user)
	if has_selection(state) {
		if state.select_start > n {
			state.select_start = n
		}
		if state.select_end > n {
			state.select_end = n
		}
		if state.select_start == state.select_end {
			state.cursor = state.select_start
		}
	}
	if state.cursor > n {
		state.cursor = n
	}
}

// prep_selection_at_cursor makes the caret and the selection agree: with no
// selection the caret starts one (anchored at the caret), otherwise the caret
// follows the moving end of the selection.
@(private)
prep_selection_at_cursor :: proc(state: ^State) {
	if !has_selection(state) {
		state.select_start = state.cursor
		state.select_end = state.cursor
	} else {
		state.cursor = state.select_end
	}
}

// delete_range removes `count` characters at `pos` and records the removal
// in the undo history.
@(private)
delete_range :: proc(str: ^Backend, state: ^State, pos, count: int) {
	makeundo_delete(str, state, pos, count)
	str.delete_chars(str.user, pos, count)
	state.has_preferred_x = false
}

// delete_selection removes the selected range, if any, and collapses the
// caret onto the start of what it removed. It clamps first, so it is safe on a
// selection left stale by a client-side text change.
@(private)
delete_selection :: proc(str: ^Backend, state: ^State) {
	clamp(str, state)
	if !has_selection(state) {
		return
	}
	if state.select_start < state.select_end {
		delete_range(str, state, state.select_start, state.select_end - state.select_start)
		state.cursor = state.select_start
		state.select_end = state.select_start
	} else {
		delete_range(str, state, state.select_end, state.select_start - state.select_end)
		state.cursor = state.select_end
		state.select_start = state.select_end
	}
	state.has_preferred_x = false
}

// cut deletes the current selection, reporting whether there was one. The
// caller is expected to copy the selection out first (it is just
// `str[min(select_start, select_end):max(...)]`).
cut :: proc(str: ^Backend, state: ^State) -> bool {
	if !has_selection(state) {
		return false
	}
	delete_selection(str, state)
	state.has_preferred_x = false
	return true
}

// paste replaces the current selection with `chars`, reporting whether the
// text was modified. A [Backend.insert_chars] that refuses the insertion
// leaves the selection deleted, as in stb; an undo puts it back.
paste :: proc(str: ^Backend, state: ^State, chars: []rune) -> bool {
	clamp(str, state)
	delete_selection(str, state)
	if !str.insert_chars(str.user, state.cursor, chars) {
		return false
	}
	makeundo_insert(state, state.cursor, len(chars))
	state.cursor += len(chars)
	state.has_preferred_x = false
	return true
}

// Find_State is where a character sits, plus enough of its row's context to
// step to a neighbouring row without re-scanning the whole layout.
Find_State :: struct {
	// x is the pixel position of the character within its row, and y the
	// accumulated baseline offset from the first row.
	x:          f32,
	y:          f32,
	// height is the row's ymax - ymin.
	height:     f32,
	// first_char is the first index of the row containing the character and
	// length how many characters that row consumed.
	first_char: int,
	length:     int,
	// prev_first is the first index of the row above. Finding a row's
	// predecessor going upwards requires scanning backwards for a newline
	// (rows need not start at a hard line break once a client wraps), so it
	// is recorded as the layout is walked.
	prev_first: int,
}

// find_charpos locates character `n`, scanning the layout one row at a time.
// The end of the text is special-cased: it belongs to the last row, and
// finding that row is cheaper than threading a virtual row through every
// caller.
@(private)
find_charpos :: proc(str: ^Backend, n: int, single_line: bool) -> Find_State {
	find: Find_State
	r: Row
	prev_start := 0
	z := str.length(str.user)
	i := 0

	if n == z {
		// At the end. For a single-line field that is simply the one row;
		// otherwise walk to the last row so the caller can see it is the
		// last (length 0, with prev_first pointing at the row above).
		if single_line {
			r = str.layout_row(str.user, 0)
			find.y = 0
			find.x = r.x1
			find.height = r.ymax - r.ymin
			find.first_char = 0
			find.length = z
		} else {
			find.x = 0
			find.y = 0
			find.height = 1
			for i < z {
				r = str.layout_row(str.user, i)
				prev_start = i
				i += r.num_chars
			}
			find.first_char = i
			find.length = 0
			find.prev_first = prev_start
		}
		return find
	}

	find.y = 0
	for {
		r = str.layout_row(str.user, i)
		if n < i + r.num_chars {
			break
		}
		prev_start = i
		i += r.num_chars
		find.y += r.baseline_y_delta
	}

	find.first_char = i
	find.length = r.num_chars
	find.height = r.ymax - r.ymin
	find.prev_first = prev_start

	// now scan to find the x position of the character
	find.x = r.x0
	for i = 0; find.first_char + i < n; i += 1 {
		find.x += str.char_width(str.user, find.first_char, i)
	}
	return find
}

// locate_coord walks the layout to find the character nearest a display
// position. Both axes round to the nearest character boundary: x rounds to
// whichever side of a character's midpoint the pointer is on, and y picks the
// row that straddles it. Clicks above the first row land at 0 and clicks
// below the last land at the end of the text.
@(private)
locate_coord :: proc(str: ^Backend, x, y: f32) -> int {
	n := str.length(str.user)
	r: Row
	base_y: f32 = 0
	prev_x: f32
	i := 0
	k := 0

	// search rows for one that straddles y
	for i < n {
		r = str.layout_row(str.user, i)
		if r.num_chars <= 0 {
			return n
		}
		if i == 0 && y < base_y + r.ymin {
			return 0
		}
		if y < base_y + r.ymax {
			break
		}
		i += r.num_chars
		base_y += r.baseline_y_delta
	}

	// below all text: the position is the end of the text
	if i >= n {
		return n
	}

	// an empty row means the layout has run out of text
	if r.num_chars <= 0 {
		return n
	}

	// before the beginning of the line
	if x < r.x0 {
		return i
	}

	// before the end of the line: find the character straddling x
	if x < r.x1 {
		prev_x = r.x0
		for k < r.num_chars {
			w := str.char_width(str.user, i, k)
			if x < prev_x + w {
				// snap to the nearer edge of the character
				if x < prev_x + w / 2 {
					return k + i
				}
				return k + i + 1
			}
			prev_x += w
			k += 1
		}
		// unreachable for a consistent layout; fall through to the row end
	}

	// if the last character is a newline, land on it, otherwise after it
	if str.char_at(str.user, i + r.num_chars - 1) == str.newline {
		return i + r.num_chars - 1
	}
	return i + r.num_chars
}

// click handles a mouse down: it moves the caret to the clicked position and
// drops any existing selection. `x` and `y` are relative to the widget's top
// left, in the same units [Backend.layout_row] reports.
click :: proc(str: ^Backend, state: ^State, x, y: f32) {
	// In single-line mode the y axis is meaningless, so clamp it to the one
	// row. That also keeps a drag working when the pointer leaves the field
	// vertically.
	pos_y := y
	if state.single_line {
		r := str.layout_row(str.user, 0)
		pos_y = r.ymin
	}

	state.cursor = locate_coord(str, x, pos_y)
	state.select_start = state.cursor
	state.select_end = state.cursor
	state.has_preferred_x = false
}

// drag handles a mouse move or button-up while the button is held: it moves
// the caret and the moving end of the selection to the dragged position, so
// dragging left produces a backwards selection. The anchor stays where the
// click landed.
drag :: proc(str: ^Backend, state: ^State, x, y: f32) {
	pos_y := y
	if state.single_line {
		r := str.layout_row(str.user, 0)
		pos_y = r.ymin
	}

	if !has_selection(state) {
		state.select_start = state.cursor
	}

	state.cursor = locate_coord(str, x, pos_y)
	state.select_end = state.cursor
}

// Key_Code enumerates the editing commands the core understands. Translate
// your platform's key events into these; a key the core does not recognise
// ([Key_Code.None], or anything the caller never sends) does nothing.
Key_Code :: enum u32 {
	// None is the zero value and does nothing.
	None         = 0,
	// Left and Right move the caret one character, or collapse a selection
	// to its respective end.
	Left         = 1 << 0,
	Right        = 1 << 1,
	// Up and Down move the caret one row, keeping the horizontal position
	// (see [State.has_preferred_x]). In a single-line field they act as
	// Left and Right, as they do in a Windows text control.
	Up           = 1 << 2,
	Down         = 1 << 3,
	// Page_Up and Page_Down move [State.row_count_per_page] rows.
	Page_Up      = 1 << 4,
	Page_Down    = 1 << 5,
	// Line_Start and Line_End move to the start or end of the caret's row.
	// In a single-line field that is the start or end of the text.
	Line_Start   = 1 << 6,
	Line_End     = 1 << 7,
	// Text_Start and Text_End move to the start or end of the text, e.g.
	// ctrl-HOME and ctrl-END.
	Text_Start   = 1 << 8,
	Text_End     = 1 << 9,
	// Delete removes the selection, or the character after the caret.
	Delete       = 1 << 10,
	// Backspace removes the selection, or the character before the caret.
	Backspace    = 1 << 11,
	// Undo and Redo step through the edit history.
	Undo         = 1 << 12,
	Redo         = 1 << 13,
	// Word_Left and Word_Right move to the previous/next word boundary,
	// using [Backend.is_space] (or the built-in handler it falls back to).
	Word_Left    = 1 << 14,
	Word_Right   = 1 << 15,
	// Insert toggles [State.insert_mode]. It is optional: leave it unmapped
	// for a field that is always insert-only.
	Insert       = 1 << 16,
	// The "_2" codes are secondary bindings for keys that already have a
	// primary binding, so a client can map two platform keys to one command
	// without the core caring which arrived.
	Line_Start_2 = 1 << 17,
	Line_End_2   = 1 << 18,
	Text_Start_2 = 1 << 19,
	Text_End_2   = 1 << 20,
}

// Key is one keyboard input: a command plus the modifier state that decides
// whether it moves the caret or extends the selection. A `shift` Left is
// "extend the selection left".
Key :: struct {
	code:  Key_Code,
	shift: bool,
	// ctrl and alt are recorded for clients that want them, but the core
	// ignores both: it never interprets ctrl-arrow as word motion, leaving
	// that mapping to whoever fills in [Key_Code.Word_Left].
	ctrl:  bool,
	alt:   bool,
}

// key applies one keyboard input to the editor. Commands that only move the
// caret leave [State.preferred_x] alone, so word motion deliberately does not
// disturb the column a later up/down will aim for — the same as stb.
key :: proc(str: ^Backend, state: ^State, k: Key) {
	switch k.code {
	case .None:
		return
	case .Insert:
		state.insert_mode = !state.insert_mode
	case .Undo:
		undo(str, state)
		state.has_preferred_x = false
	case .Redo:
		redo(str, state)
		state.has_preferred_x = false
	case .Left:
		if k.shift {
			// extend the selection one character to the left
			clamp(str, state)
			prep_selection_at_cursor(state)
			if state.select_end > 0 {
				state.select_end -= 1
			}
			state.cursor = state.select_end
		} else if has_selection(state) {
			// with a selection, land on its first character
			move_to_first(state)
		} else if state.cursor > 0 {
			state.cursor -= 1
		}
		state.has_preferred_x = false
	case .Right:
		if k.shift {
			// extend the selection one character to the right
			prep_selection_at_cursor(state)
			state.select_end += 1
			clamp(str, state)
			state.cursor = state.select_end
		} else if has_selection(state) {
			// with a selection, land on its last character
			move_to_last(str, state)
		} else {
			state.cursor += 1
		}
		clamp(str, state)
		state.has_preferred_x = false
	case .Up, .Page_Up:
		move_vertically(str, state, k, .Up)
	case .Down, .Page_Down:
		move_vertically(str, state, k, .Down)
	case .Word_Left:
		if k.shift {
			// extend the selection a word at a time
			prep_selection_at_cursor(state)
			state.cursor = word_left(str, state.cursor)
			state.select_end = state.cursor
			clamp(str, state)
		} else {
			if has_selection(state) {
				move_to_first(state)
			} else {
				state.cursor = word_left(str, state.cursor)
				clamp(str, state)
			}
		}
	case .Word_Right:
		if k.shift {
			prep_selection_at_cursor(state)
			state.cursor = word_right(str, state.cursor)
			state.select_end = state.cursor
			clamp(str, state)
		} else {
			if has_selection(state) {
				move_to_last(str, state)
			} else {
				state.cursor = word_right(str, state.cursor)
				clamp(str, state)
			}
		}
	case .Delete:
		// delete ignores shift: a shifted Delete is still a plain Delete
		if has_selection(state) {
			delete_selection(str, state)
		} else {
			n := str.length(str.user)
			if state.cursor < n {
				delete_range(str, state, state.cursor, 1)
			}
		}
		state.has_preferred_x = false
	case .Backspace:
		if has_selection(state) {
			delete_selection(str, state)
		} else {
			clamp(str, state)
			if state.cursor > 0 {
				delete_range(str, state, state.cursor - 1, 1)
				state.cursor -= 1
			}
		}
		state.has_preferred_x = false
	case .Text_Start, .Text_Start_2:
		if k.shift {
			prep_selection_at_cursor(state)
			state.cursor = 0
			state.select_end = 0
		} else {
			// stb homes the caret *and* drops the selection
			state.cursor = 0
			state.select_start = 0
			state.select_end = 0
		}
		state.has_preferred_x = false
	case .Text_End, .Text_End_2:
		if k.shift {
			prep_selection_at_cursor(state)
			state.cursor = str.length(str.user)
			state.select_end = state.cursor
		} else {
			// stb's Text_End moves the caret to the end of the text but
			// leaves select_start/select_end at 0; the only observable
			// effect is that no selection survives the key.
			state.cursor = str.length(str.user)
			state.select_start = 0
			state.select_end = 0
		}
		state.has_preferred_x = false
	case .Line_Start, .Line_Start_2:
		clamp(str, state)
		if !k.shift {
			move_to_first(state)
		} else {
			prep_selection_at_cursor(state)
		}
		if state.single_line {
			state.cursor = 0
		} else {
			for state.cursor > 0 && str.char_at(str.user, state.cursor - 1) != str.newline {
				state.cursor -= 1
			}
		}
		if k.shift {
			state.select_end = state.cursor
		}
		state.has_preferred_x = false
	case .Line_End, .Line_End_2:
		n := str.length(str.user)
		clamp(str, state)
		if !k.shift {
			move_to_first(state)
		} else {
			prep_selection_at_cursor(state)
		}
		if state.single_line {
			state.cursor = n
		} else {
			for state.cursor < n && str.char_at(str.user, state.cursor) != str.newline {
				state.cursor += 1
			}
		}
		if k.shift {
			state.select_end = state.cursor
		}
		state.has_preferred_x = false
	}
}

// move_vertically implements [Key_Code.Up], [Key_Code.Down] and their paged
// and shifted forms. It is one routine because the two directions differ only
// in which neighbouring row they step to, and because a single-line field
// rewrites a non-paged Up/Down into a Left/Right before doing anything else.
//
// The horizontal position the caret is aiming for is [State.preferred_x] if
// one is remembered, and the caret's own x otherwise; that is what lets
// Up/Down thread a column through rows of differing widths. Going up needs
// the previous row's first character, which the layout cannot report directly,
// so it is found by scanning backwards for a newline.
@(private)
move_vertically :: proc(str: ^Backend, state: ^State, k: Key, dir: Key_Code) {
	going_down := dir == .Down
	is_page := k.code == .Page_Up || k.code == .Page_Down

	// On Windows, up & down in a single-line field behave like left & right.
	// Paged movement is left alone: there is only one row to page through.
	if !is_page && state.single_line {
		replacement := Key_Code.Left
		if going_down {
			replacement = .Right
		}
		key(str, state, Key{code = replacement, shift = k.shift, ctrl = k.ctrl, alt = k.alt})
		return
	}

	row_count := 1
	if is_page {
		row_count = max(state.row_count_per_page, 1)
	}

	if k.shift {
		prep_selection_at_cursor(state)
	} else if has_selection(state) {
		if going_down {
			move_to_last(str, state)
		} else {
			move_to_first(state)
		}
	}

	clamp(str, state)
	find := find_charpos(str, state.cursor, state.single_line)

	for _ in 0 ..< row_count {
		goal_x := find.x
		if state.has_preferred_x {
			goal_x = state.preferred_x
		}

		if going_down {
			// nothing below the last row
			if find.length == 0 {
				break
			}
			// find the character position one row down
			start := find.first_char + find.length
			state.cursor = start
			row := str.layout_row(str.user, state.cursor)
			state.cursor = scan_row_for_x(str, start, row, goal_x)
			// the row below the one we just moved into becomes the
			// candidate for the next iteration
			find.first_char = start
			find.length = row.num_chars
		} else {
			// nothing above the first row
			if find.prev_first == find.first_char {
				break
			}
			// find the character position one row up
			row := str.layout_row(str.user, find.prev_first)
			state.cursor = scan_row_for_x(str, find.prev_first, row, goal_x)

			// go to the previous line. This has to be scanned the hard
			// way, because a row need not start at a newline once the
			// client wraps.
			prev_scan := 0
			if find.prev_first > 0 {
				prev_scan = find.prev_first - 1
			}
			for prev_scan > 0 && str.char_at(str.user, prev_scan - 1) != str.newline {
				prev_scan -= 1
			}
			find.first_char = find.prev_first
			find.prev_first = prev_scan
		}

		clamp(str, state)
		state.has_preferred_x = true
		state.preferred_x = goal_x

		if k.shift {
			state.select_end = state.cursor
		}
	}
}

// scan_row_for_x returns the first character index at or after `row_start`
// whose right edge passes `goal_x`, i.e. the character a caret aiming at
// `goal_x` would land on in that row. A caret past the end of the row stays at
// the row's end, and the caller clamps it to the text.
@(private)
scan_row_for_x :: proc(str: ^Backend, row_start: int, row: Row, goal_x: f32) -> int {
	cursor := row_start
	x := row.x0
	for i in 0 ..< row.num_chars {
		x += str.char_width(str.user, row_start, i)
		if x > goal_x {
			break
		}
		cursor += 1
	}
	return cursor
}

// input_char inserts one typed character at the caret, replacing the current
// selection if there is one, or — in insert mode, with nothing selected, and
// with a character after the caret — overwriting the following character. A
// newline is refused in a single-line field, and a zero character is refused
// everywhere, matching stb's "not a character we can insert" rule.
//
// A [Backend.insert_chars] that refuses the insertion leaves the text as it is
// (in overwrite mode the overwritten character is already gone; an undo puts
// it back).
input_char :: proc(str: ^Backend, state: ^State, ch: rune) {
	if ch <= 0 {
		return
	}
	// can't add a newline in single-line mode
	if ch == '\n' && state.single_line {
		return
	}

	if state.insert_mode && !has_selection(state) && state.cursor < str.length(str.user) {
		makeundo_replace(str, state, state.cursor, 1, 1)
		str.delete_chars(str.user, state.cursor, 1)
		if str.insert_chars(str.user, state.cursor, []rune{ch}) {
			state.cursor += 1
			state.has_preferred_x = false
		}
	} else {
		delete_selection(str, state)
		if str.insert_chars(str.user, state.cursor, []rune{ch}) {
			makeundo_insert(state, state.cursor, 1)
			state.cursor += 1
			state.has_preferred_x = false
		}
	}
}

// is_space classifies a character for word motion, honouring
// [Backend.is_space] and falling back to the Unicode definition.
@(private)
is_space :: proc(str: ^Backend, ch: rune) -> bool {
	if str.is_space != nil {
		return str.is_space(ch)
	}
	return unicode.is_space(ch)
}

// is_word_boundary reports whether a word starts at `idx`: either the start of
// the text, or a whitespace-to-non-whitespace transition.
@(private)
is_word_boundary :: proc(str: ^Backend, idx: int) -> bool {
	if idx <= 0 {
		return true
	}
	return(
		is_space(str, str.char_at(str.user, idx - 1)) &&
		!is_space(str, str.char_at(str.user, idx)) \
	)
}

// word_left and word_right are the default word-motion handlers, used unless
// [Backend.move_word_left] / [Backend.move_word_right] are supplied. Both
// always move at least one character, then keep going while still inside the
// same word, and clamp to the ends of the text.
@(private)
word_left :: proc(str: ^Backend, i: int) -> int {
	if str.move_word_left != nil {
		return str.move_word_left(str.user, i)
	}
	c := i - 1
	for c >= 0 && !is_word_boundary(str, c) {
		c -= 1
	}
	return max(c, 0)
}

// word_right is word_left's mirror; see it for the algorithm.
@(private)
word_right :: proc(str: ^Backend, i: int) -> int {
	if str.move_word_right != nil {
		return str.move_word_right(str.user, i)
	}
	c := i + 1
	n := str.length(str.user)
	for c < n && !is_word_boundary(str, c) {
		c += 1
	}
	return min(c, n)
}

// flush_redo throws away the redo history. Called whenever a new edit makes
// the redo branch unreachable.
@(private)
flush_redo :: proc(us: ^Undo_State) {
	us.redo_point = len(us.records)
	us.redo_char_point = len(us.chars)
}

// move_chars shifts `count` characters from `from` to `to` inside the undo
// character buffer.
//
// stb does the same shift with a [memmove] whose length comes from the fixed
// capacity of its character array, so an inconsistent pointer makes it read or
// write outside the array. The count is clamped here instead, which keeps both
// ends of the move inside the allocation; the characters that get clamped away
// are ones no record can reference any more, because the callers rebase every
// surviving record's `char_storage` onto the shifted block.
@(private)
move_chars :: proc(chars: []rune, from, to, count: int) {
	src := max(0, from)
	dst := max(0, to)
	n := min(count, len(chars) - src, len(chars) - dst)
	if n <= 0 {
		return
	}
	copy(chars[dst:dst + n], chars[src:src + n])
}

// discard_undo drops the oldest undo record, sliding the remaining records
// and the characters they reference down to the front of their buffers. When
// the oldest record stored characters (i.e. it was a deletion) those
// characters are released, and every later record's `char_storage` is
// rebased onto the shifted buffer.
@(private)
discard_undo :: proc(us: ^Undo_State) {
	if us.undo_point == 0 {
		return
	}

	// if the 0th undo state has characters, clean those up
	if us.records[0].char_storage >= 0 {
		n := us.records[0].insert_length
		// remove the n characters from all the other records
		us.undo_char_point -= n
		move_chars(us.chars, n, 0, us.undo_char_point)
		for i in 0 ..< us.undo_point {
			if us.records[i].char_storage >= 0 {
				us.records[i].char_storage -= n
			}
		}
	}

	us.undo_point -= 1
	copy(us.records[0:], us.records[1:1 + us.undo_point])
}

// discard_redo drops the oldest redo record, sliding the remaining ones
// towards the end of the record buffer. This is a rare path: undo and redo
// store their characters in opposite halves of [Undo_State.chars], so the redo
// character buffer can fill up even when the undo side is comfortable, and
// stb trades the oldest redo record away rather than refusing the undo.
//
// stb moves `len(records) - redo_point` records into
// `records[redo_point + 1:... ]`, which writes one record past the end of the
// array and shifts the front of `chars` by one character. The count here is
// one smaller, which moves exactly the same real records without leaving the
// buffers.
@(private)
discard_redo :: proc(us: ^Undo_State) {
	k := len(us.records) - 1
	if us.redo_point > k {
		return
	}

	// if the k'th record has characters, clean those up
	if us.records[k].char_storage >= 0 {
		n := us.records[k].insert_length
		// move the remaining redo character data to the end of the buffer
		us.redo_char_point += n
		move_chars(us.chars, us.redo_char_point - n, us.redo_char_point, len(us.chars))
		// adjust the other records to account for the move above
		for i in us.redo_point ..< k {
			if us.records[i].char_storage >= 0 {
				us.records[i].char_storage += n
			}
		}
	}

	// move all the redo records towards the end of the buffer; the first one
	// is at redo_point
	copy(us.records[us.redo_point + 1:], us.records[us.redo_point:len(us.records) - 1])
	us.redo_point += 1
}

// create_undo_record reserves a record for a new edit, making room by
// discarding the oldest undo records if the buffers are full. It returns nil
// when the edit cannot be recorded at all — an edit that needs more character
// storage than the buffer could ever hold — which also empties the undo
// history, since that history's characters would be interleaved with the
// rejected edit's.
//
// The `undo_point > 0` guard in the reclaim loop cannot change which records
// are discarded, given the size check above; it only keeps the loop finite if
// the state was never initialized.
@(private)
create_undo_record :: proc(us: ^Undo_State, numchars: int) -> ^Undo_Record {
	// any new record discards redo
	flush_redo(us)

	// no free records: make room by sliding the existing ones down
	if us.undo_point == len(us.records) {
		discard_undo(us)
	}

	// characters that can never fit: we cannot undo this
	if numchars > len(us.chars) {
		us.undo_point = 0
		us.undo_char_point = 0
		return nil
	}

	// not enough free characters: make room
	for us.undo_point > 0 && us.undo_char_point + numchars > len(us.chars) {
		discard_undo(us)
	}

	record := &us.records[us.undo_point]
	us.undo_point += 1
	return record
}

// createundo records an edit made at `pos` that inserted `insert_len` and
// deleted `delete_len` characters, and returns the slice of
// [Undo_State.chars] the caller must fill with the `insert_len` deleted
// characters at `pos` (empty when the edit deleted nothing, or when it could
// not be recorded at all).
@(private)
createundo :: proc(us: ^Undo_State, pos, insert_len, delete_len: int) -> []rune {
	r := create_undo_record(us, insert_len)
	if r == nil {
		return nil
	}

	r.pos = pos
	r.insert_length = insert_len
	r.delete_length = delete_len

	if insert_len == 0 {
		r.char_storage = -1
		return nil
	}

	r.char_storage = us.undo_char_point
	us.undo_char_point += insert_len
	return us.chars[r.char_storage:r.char_storage + insert_len]
}

// makeundo_insert records the deletion an insertion replaced, so that undoing
// the insertion can re-delete what it overwrote.
@(private)
makeundo_insert :: proc(state: ^State, pos, length: int) {
	createundo(&state.undo, pos, 0, length)
}

// makeundo_delete records a deletion, storing the characters it removed.
@(private)
makeundo_delete :: proc(str: ^Backend, state: ^State, pos, length: int) {
	storage := createundo(&state.undo, pos, length, 0)
	for i in 0 ..< len(storage) {
		storage[i] = str.char_at(str.user, pos + i)
	}
}

// makeundo_replace records a replacement of `old_length` characters by
// `new_length`, storing the replaced characters. This is insert mode's undo
// record.
@(private)
makeundo_replace :: proc(str: ^Backend, state: ^State, pos, old_length, new_length: int) {
	storage := createundo(&state.undo, pos, old_length, new_length)
	for i in 0 ..< len(storage) {
		storage[i] = str.char_at(str.user, pos + i)
	}
}

// undo reverses the most recent edit and turns it into a redo. The redo record
// is the inverse of the undo record with its insert and delete lengths
// swapped; where the edit deleted characters, they are copied into the redo
// half of [Undo_State.chars] so the redo can put them back.
//
// An undo whose redo cannot be stored is still applied — the undo side is what
// the user asked for — but it is not redoable.
@(private)
undo :: proc(str: ^Backend, state: ^State) {
	us := &state.undo
	if us.undo_point == 0 {
		return
	}

	// apply the undo record, and create the redo record for it
	u := us.records[us.undo_point - 1]
	r := &us.records[us.redo_point - 1]
	r.char_storage = -1
	r.insert_length = u.delete_length
	r.delete_length = u.insert_length
	r.pos = u.pos

	if u.delete_length != 0 {
		// the undo deletes characters, so the redo will have to insert them
		// again and needs to store them. Three cases:
		//   there is enough room to store them
		//   the characters stored for *redoing* leave no room for the redo
		//   the characters stored for *undoing* leave no room for the redo
		// in the last case we have to bail on storing, but still undo.
		//
		// stb reads those characters out of the text without checking that
		// they are still there. They are not there if the client changed the
		// text behind the editor's back, or left a selection endpoint past
		// the end, and reading them would run off the end of the text, so
		// that is a fourth case with the same bail: the undo happens, but the
		// redo will not put the characters back.
		if u.pos + u.delete_length > str.length(str.user) ||
		   us.undo_char_point + u.delete_length >= len(us.chars) {
			r.insert_length = 0
		} else {
			// there is definitely room eventually
			for us.undo_char_point + u.delete_length > us.redo_char_point {
				if us.redo_point == len(us.records) {
					return
				}
				discard_redo(us)
			}
			r = &us.records[us.redo_point - 1]

			r.char_storage = us.redo_char_point - u.delete_length
			us.redo_char_point = us.redo_char_point - u.delete_length

			// now save the characters
			for i in 0 ..< u.delete_length {
				us.chars[r.char_storage + i] = str.char_at(str.user, u.pos + i)
			}
		}

		str.delete_chars(str.user, u.pos, u.delete_length)
	}

	// check the type of recorded action
	if u.insert_length != 0 {
		// easy case: was a deletion, so re-insert n characters
		str.insert_chars(
			str.user,
			u.pos,
			us.chars[u.char_storage:u.char_storage + u.insert_length],
		)
		us.undo_char_point -= u.insert_length
	}

	state.cursor = u.pos + u.insert_length

	us.undo_point -= 1
	us.redo_point -= 1
}

// redo reapplies the most recently undone edit and turns it back into an undo
// record. The undo record is derived from the redo record by swapping its
// insert and delete lengths, which is why there is always room for it: the
// redo record exists only because the undo that created it stored the
// characters first.
@(private)
redo :: proc(str: ^Backend, state: ^State) {
	us := &state.undo
	if us.redo_point == len(us.records) {
		return
	}

	// apply the redo record, and create the undo record for it
	u := &us.records[us.undo_point]
	r := us.records[us.redo_point]

	u.delete_length = r.insert_length
	u.insert_length = r.delete_length
	u.pos = r.pos
	u.char_storage = -1

	if r.delete_length != 0 {
		// the redo deletes characters, so the undo needs to store them
		if u.pos + u.insert_length > str.length(str.user) {
			// the characters are not in the text any more, so there is
			// nothing to store; as in the no-room case below, the edit
			// happens but is not undoable
			u.insert_length = 0
			u.delete_length = 0
		} else if us.undo_char_point + u.insert_length > us.redo_char_point {
			// no room: the edit happens, but is not undoable
			u.insert_length = 0
			u.delete_length = 0
		} else {
			u.char_storage = us.undo_char_point
			us.undo_char_point = us.undo_char_point + u.insert_length

			// now save the characters
			for i in 0 ..< u.insert_length {
				us.chars[u.char_storage + i] = str.char_at(str.user, u.pos + i)
			}
		}

		str.delete_chars(str.user, r.pos, r.delete_length)
	}

	if r.insert_length != 0 {
		// easy case: need to insert n characters
		str.insert_chars(
			str.user,
			r.pos,
			us.chars[r.char_storage:r.char_storage + r.insert_length],
		)
		us.redo_char_point += r.insert_length
	}

	state.cursor = r.pos + r.insert_length

	us.undo_point += 1
	us.redo_point += 1
}
