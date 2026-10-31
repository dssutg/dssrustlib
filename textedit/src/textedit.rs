// (Rust port of the original textedit package — the package header lives in
// lib.rs.)

// DEFAULT_UNDO_STATE_COUNT is how many undo records [init_state] allocates
// unless told otherwise (stb's STB_TEXTEDIT_UNDOSTATECOUNT, 99).
pub const DEFAULT_UNDO_STATE_COUNT: isize = 99;

// DEFAULT_UNDO_CHAR_COUNT is how many characters [init_state] reserves for
// undoing deletions unless told otherwise (stb's
// STB_TEXTEDIT_UNDOCHARCOUNT, 999).
pub const DEFAULT_UNDO_CHAR_COUNT: isize = 999;

// Row is the result of one layout query: the shape of a displayed run of
// characters, as produced by [Backend.layout_row] and consumed by the
// cursor-walking code.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    // x0 is the left edge of the row and x1 its right edge. They are equal
    // for left-aligned rows and differ for centred or right-aligned ones.
    pub x0: f32,
    pub x1: f32,
    // baseline_y_delta is this row's baseline relative to the previous
    // row's. Rows are walked by accumulating these deltas.
    pub baseline_y_delta: f32,
    // ymin is the distance from the previous baseline up to the top of this
    // row, and ymax the distance down to its bottom.
    pub ymin: f32,
    pub ymax: f32,
    // num_chars is how many characters this row consumed, counting the
    // newline that terminated it (so a row's last character may be the
    // newline itself).
    pub num_chars: isize,
}

// Backend is the vtable standing in for stb's STB_TEXTEDIT_STRING object and
// its STB_TEXTEDIT_* function macros. It is the seam between this package and
// whatever actually holds the text.
//
// (Rust port note: the original's vtable with its opaque `user` pointer
// becomes a trait — the object
// that holds the text implements it, and methods take `&self`/`&mut self`
// where the original passed `user: rawptr`.)
//
// All positions are indices into the client's text, not byte offsets, and are
// half-open: the caret at index `i` sits before character `i`.
pub trait Backend {
    // length is the number of characters in the text (ideally O(1)).
    fn length(&self) -> isize;
    // char_at returns character `i`, 0-based. Callers stay in bounds.
    fn char_at(&self, i: isize) -> char;
    // char_width returns the pixel advance from character
    // `row_start + i` to `row_start + i + 1` on a row that starts at
    // `row_start`, so it accounts for kerning against the previous
    // character. A row that ends in a newline normally reports the newline's
    // own advance here.
    fn char_width(&self, row_start: isize, i: isize) -> f32;
    // layout_row fills in the row that starts at character `row_start`. It
    // must consume at least one character while `row_start` is inside the
    // text, and report `num_chars == 0` at or past the end.
    fn layout_row(&self, row_start: isize) -> Row;
    // delete_chars removes `count` characters starting at `at`.
    fn delete_chars(&mut self, at: isize, count: isize);
    // insert_chars inserts `chars` at `at`, returning false if the
    // insertion was refused. A refusal is not fatal: the caller reports the
    // failed operation and the user can undo back out of it.
    fn insert_chars(&mut self, at: isize, chars: &[char]) -> bool;
    // newline is the character [char_at] returns that this package treats
    // as a hard line break (stb's STB_TEXTEDIT_NEWLINE).
    fn newline(&self) -> char;
    // is_space classifies whitespace for the default word-motion handlers
    // (stb's STB_TEXTEDIT_IS_SPACE, required for them). A nil slot falls
    // back to a standard Unicode whitespace predicate — here, the default
    // trait method.
    fn is_space(&self, ch: char) -> bool {
        unicode_is_space(ch)
    }
    // move_word_left and move_word_right replace the default word-motion
    // handlers (stb's STB_TEXTEDIT_MOVEWORDLEFT / _MOVEWORDRIGHT, optional
    // there). Both receive the current index and return the index to move
    // to. A nil slot selects the built-in handler — here, the default trait
    // methods (the same loops the core's `word_left`/`word_right` ran).
    fn move_word_left(&self, i: isize) -> isize {
        let mut c = i - 1;
        while c >= 0 && !is_word_boundary(self, c) {
            c -= 1;
        }
        std::cmp::max(c, 0)
    }
    fn move_word_right(&self, i: isize) -> isize {
        let mut c = i + 1;
        let n = self.length();
        while c < n && !is_word_boundary(self, c) {
            c += 1;
        }
        std::cmp::min(c, n)
    }
}

// Undo_Record is one entry of the edit history. It is a package-private
// detail of [State] — read `undo_point` / `redo_point` if you need to know how
// much history survives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Undo_Record {
    // pos is the index the edit happened at.
    pub pos: isize,
    // insert_length is how many characters the edit inserted, and
    // delete_length how many it deleted.
    pub insert_length: isize,
    pub delete_length: isize,
    // char_storage is where the deleted characters live in
    // [Undo_State.chars], or -1 when the record stores none (an insertion
    // has nothing to store).
    pub char_storage: isize,
}

// Undo_State is the shared undo/redo history. Both stacks live in the same two
// buffers: undo entries grow up from the front of `records` while redo
// entries sit in its tail, bounded by `undo_point` and `redo_point`. A
// `redo_point` (or `redo_char_point`) equal to the buffer length means "no
// redo".
#[derive(Debug, Default)]
pub struct Undo_State {
    // records holds undo records in `[0, undo_point)` and redo records in
    // `[redo_point, len(records))`. (The original: a fixed-length record
    // array used as a slot array; the Vec is allocated once at that fixed
    // length and indexed in place.)
    pub records: Vec<Undo_Record>,
    // chars holds the characters deleted by undo records in
    // `[0, undo_char_point)` and those deleted by redo records in
    // `[redo_char_point, len(chars))`.
    pub chars: Vec<char>,
    pub undo_point: isize,
    pub redo_point: isize,
    pub undo_char_point: isize,
    pub redo_char_point: isize,
    // (The original's `allocator` field owned the buffers; Vec owns its storage.)
}

// State is the per-widget editor state: caret, selection, insert mode, page
// size and undo history. Keep one per text field. It deliberately does not own
// the text, which lives in the client's [Backend] object.
#[derive(Debug, Default)]
pub struct State {
    // cursor is the caret position, as an index into the text.
    pub cursor: isize,
    // select_start and select_end bound the selection. They are equal when
    // nothing is selected, and select_start may exceed select_end (dragging
    // left selects backwards), so normalise with [sort_selection] before
    // treating them as an interval.
    pub select_start: isize,
    pub select_end: isize,
    // insert_mode makes typed characters overwrite the one after the caret
    // instead of being inserted. Every State keeps its own; copy it in and
    // out of your app state to share a single mode across widgets.
    pub insert_mode: bool,
    // row_count_per_page is how many rows [Key_Code.Page_Up] and
    // [Key_Code.Page_Down] move. Values below 1 are treated as 1; the field
    // has no meaning for the other keys.
    pub row_count_per_page: isize,
    //
    // Everything below is bookkeeping this package maintains itself. It is
    // readable but not meant to be written — the original had no
    // package-private struct fields, so the C's "private data" half of the
    // struct is public here by necessity. The one exception worth knowing
    // about:
    // `single_line` reports how the state was initialized, and
    // `has_preferred_x` / `preferred_x` describe the column the caret is
    // aiming for, which a custom renderer may want to draw a caret guide
    // from.
    //
    // has_preferred_x and preferred_x remember the horizontal position the
    // caret last aimed for, so that moving down onto a short row and back up
    // returns to the same column instead of snapping to the row's end.
    pub has_preferred_x: bool,
    pub preferred_x: f32,
    // single_line is what [init_state] was told: a single-line field has no
    // vertical movement, refuses newlines, and treats row movement as
    // horizontal.
    pub single_line: bool,
    pub undo: Undo_State,
    // (The original's `allocator` field owned the undo buffers; Vec owns its storage.)
}

// init_state resets `state` to a known good default and allocates its undo
// history. `undo_states` and `undo_chars` are the C's
// STB_TEXTEDIT_UNDOSTATECOUNT and STB_TEXTEDIT_UNDOCHARCOUNT, clamped to at
// least 1: a State with no history at all cannot even record an insertion.
//
// Re-initializing an already-initialized state frees its old buffers first, so
// it is safe to call twice; the text itself is untouched.
//
// (The original's defaults `single_line = false`, `undo_states = 99`,
// `undo_chars = 999` split into the two fns below.)
pub fn init_state_full(
    state: &mut State,
    single_line: bool,
    undo_states: isize,
    undo_chars: isize,
) {
    if !state.undo.records.is_empty() {
        // delete(state.undo.records) / delete(state.undo.chars) — Vec owns
        // its storage; replacing the Vec frees the old buffers.
        state.undo.records = Vec::new();
        state.undo.chars = Vec::new();
    }

    // state.undo.records = make([]Undo_Record, max(undo_states, 1))
    // state.undo.chars = make([]char, max(undo_chars, 1))
    state.undo.records = vec![Undo_Record::default(); std::cmp::max(undo_states, 1) as usize];
    state.undo.chars = vec!['\0'; std::cmp::max(undo_chars, 1) as usize];
    state.single_line = single_line;

    clear_state(state);
}

// init_state with the original's defaults (`single_line = false`, stb's 99/999).
pub fn init_state(state: &mut State) {
    init_state_full(
        state,
        false,
        DEFAULT_UNDO_STATE_COUNT,
        DEFAULT_UNDO_CHAR_COUNT,
    )
}

// clear_state returns an initialized state to its post-[init_state] condition
// without touching the text or reallocating: caret and selection home, undo
// and redo emptied.
pub fn clear_state(state: &mut State) {
    state.undo.undo_point = 0;
    state.undo.undo_char_point = 0;
    state.undo.redo_point = state.undo.records.len() as isize;
    state.undo.redo_char_point = state.undo.chars.len() as isize;
    state.select_start = 0;
    state.select_end = 0;
    state.cursor = 0;
    state.has_preferred_x = false;
    state.preferred_x = 0 as f32;
    state.insert_mode = false;
}

// destroy_state releases the buffers [init_state] allocated. The text is not
// owned by the state and is left alone.
pub fn destroy_state(state: &mut State) {
    // delete(state.undo.records) / delete(state.undo.chars)
    state.undo.records = Vec::new();
    state.undo.chars = Vec::new();
}

// has_selection reports whether a non-empty range is selected (stb's
// STB_TEXT_HAS_SELECTION). It is the check every client needs before
// offering "copy" or "delete".
pub fn has_selection(state: &State) -> bool {
    state.select_start != state.select_end
}

// sort_selection normalises a backwards selection — one made by dragging
// left, where select_start exceeds select_end — so that select_start is the
// first character of the range. It moves the caret nowhere, so a client that
// wants the range as an interval should call it before reading the two
// fields; `stb_textedit_sortselection` is the same helper.
pub fn sort_selection(state: &mut State) {
    if state.select_end < state.select_start {
        std::mem::swap(&mut state.select_start, &mut state.select_end);
    }
}

// move_to_first collapses the selection to its first character. With no
// selection it does nothing, as in stb.
pub(crate) fn move_to_first(state: &mut State) {
    if !has_selection(state) {
        return;
    }
    sort_selection(state);
    state.cursor = state.select_start;
    state.select_end = state.select_start;
    state.has_preferred_x = false;
}

// move_to_last collapses the selection to its last character, clamping first
// in case the client shortened the text. With no selection it does nothing,
// as in stb.
pub(crate) fn move_to_last<B: Backend + ?Sized>(str: &mut B, state: &mut State) {
    if !has_selection(state) {
        return;
    }
    sort_selection(state);
    clamp(str, state);
    state.cursor = state.select_end;
    state.select_start = state.select_end;
    state.has_preferred_x = false;
}

// clamp makes the caret and selection valid after the client changed the text
// behind the editor's back (loading a document, a length cap, an undo of an
// external edit). Selection endpoints past the end are pulled in, and a
// selection that collapses because of that pulls the caret with it.
pub(crate) fn clamp<B: Backend + ?Sized>(str: &B, state: &mut State) {
    let n = str.length();
    if has_selection(state) {
        if state.select_start > n {
            state.select_start = n;
        }
        if state.select_end > n {
            state.select_end = n;
        }
        if state.select_start == state.select_end {
            state.cursor = state.select_start;
        }
    }
    if state.cursor > n {
        state.cursor = n;
    }
}

// prep_selection_at_cursor makes the caret and the selection agree: with no
// selection the caret starts one (anchored at the caret), otherwise the caret
// follows the moving end of the selection.
pub(crate) fn prep_selection_at_cursor(state: &mut State) {
    if !has_selection(state) {
        state.select_start = state.cursor;
        state.select_end = state.cursor;
    } else {
        state.cursor = state.select_end;
    }
}

// delete_range removes `count` characters at `pos` and records the removal
// in the undo history.
pub(crate) fn delete_range<B: Backend + ?Sized>(
    str: &mut B,
    state: &mut State,
    pos: isize,
    count: isize,
) {
    makeundo_delete(str, state, pos, count);
    str.delete_chars(pos, count);
    state.has_preferred_x = false;
}

// delete_selection removes the selected range, if any, and collapses the
// caret onto the start of what it removed. It clamps first, so it is safe on a
// selection left stale by a client-side text change.
pub(crate) fn delete_selection<B: Backend + ?Sized>(str: &mut B, state: &mut State) {
    clamp(str, state);
    if !has_selection(state) {
        return;
    }
    if state.select_start < state.select_end {
        delete_range(
            str,
            state,
            state.select_start,
            state.select_end - state.select_start,
        );
        state.cursor = state.select_start;
        state.select_end = state.select_start;
    } else {
        delete_range(
            str,
            state,
            state.select_end,
            state.select_start - state.select_end,
        );
        state.cursor = state.select_end;
        state.select_start = state.select_end;
    }
    state.has_preferred_x = false;
}

// cut deletes the current selection, reporting whether there was one. The
// caller is expected to copy the selection out first (it is just
// `str[min(select_start, select_end):max(...)]`).
pub fn cut<B: Backend + ?Sized>(str: &mut B, state: &mut State) -> bool {
    if !has_selection(state) {
        return false;
    }
    delete_selection(str, state);
    state.has_preferred_x = false;
    true
}

// paste replaces the current selection with `chars`, reporting whether the
// text was modified. A [Backend.insert_chars] that refuses the insertion
// leaves the selection deleted, as in stb; an undo puts it back.
pub fn paste<B: Backend + ?Sized>(str: &mut B, state: &mut State, chars: &[char]) -> bool {
    clamp(str, state);
    delete_selection(str, state);
    if !str.insert_chars(state.cursor, chars) {
        return false;
    }
    makeundo_insert(state, state.cursor, chars.len() as isize);
    state.cursor += chars.len() as isize;
    state.has_preferred_x = false;
    true
}

// Find_State is where a character sits, plus enough of its row's context to
// step to a neighbouring row without re-scanning the whole layout.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Find_State {
    // x is the pixel position of the character within its row, and y the
    // accumulated baseline offset from the first row.
    pub x: f32,
    pub y: f32,
    // height is the row's ymax - ymin.
    pub height: f32,
    // first_char is the first index of the row containing the character and
    // length how many characters that row consumed.
    pub first_char: isize,
    pub length: isize,
    // prev_first is the first index of the row above. Finding a row's
    // predecessor going upwards requires scanning backwards for a newline
    // (rows need not start at a hard line break once a client wraps), so it
    // is recorded as the layout is walked.
    pub prev_first: isize,
}

// find_charpos locates character `n`, scanning the layout one row at a time.
// The end of the text is special-cased: it belongs to the last row, and
// finding that row is cheaper than threading a virtual row through every
// caller.
pub(crate) fn find_charpos<B: Backend + ?Sized>(
    str: &B,
    n: isize,
    single_line: bool,
) -> Find_State {
    let mut find = Find_State::default();
    let mut r: Row;
    let mut prev_start: isize = 0;
    let z = str.length();
    let mut i: isize = 0;

    if n == z {
        // At the end. For a single-line field that is simply the one row;
        // otherwise walk to the last row so the caller can see it is the
        // last (length 0, with prev_first pointing at the row above).
        if single_line {
            r = str.layout_row(0);
            find.y = 0 as f32;
            find.x = r.x1;
            find.height = r.ymax - r.ymin;
            find.first_char = 0;
            find.length = z;
        } else {
            find.x = 0 as f32;
            find.y = 0 as f32;
            find.height = 1 as f32;
            while i < z {
                r = str.layout_row(i);
                prev_start = i;
                i += r.num_chars;
            }
            find.first_char = i;
            find.length = 0;
            find.prev_first = prev_start;
        }
        return find;
    }

    find.y = 0 as f32;
    loop {
        r = str.layout_row(i);
        if n < i + r.num_chars {
            break;
        }
        prev_start = i;
        i += r.num_chars;
        find.y += r.baseline_y_delta;
    }

    find.first_char = i;
    find.length = r.num_chars;
    find.height = r.ymax - r.ymin;
    find.prev_first = prev_start;

    // now scan to find the x position of the character
    find.x = r.x0;
    let mut k: isize = 0;
    while find.first_char + k < n {
        find.x += str.char_width(find.first_char, k);
        k += 1;
    }
    find
}

// locate_coord walks the layout to find the character nearest a display
// position. Both axes round to the nearest character boundary: x rounds to
// whichever side of a character's midpoint the pointer is on, and y picks the
// row that straddles it. Clicks above the first row land at 0 and clicks
// below the last land at the end of the text.
pub(crate) fn locate_coord<B: Backend + ?Sized>(str: &B, x: f32, y: f32) -> isize {
    let n = str.length();
    let mut r: Row = Row::default();
    let mut base_y: f32 = 0.0;
    #[allow(unused_assignments)] // The original inits prev_x before the row scan
    let mut prev_x: f32 = 0.0;
    let mut i: isize = 0;
    let mut k: isize = 0;

    // search rows for one that straddles y
    while i < n {
        r = str.layout_row(i);
        if r.num_chars <= 0 {
            return n;
        }
        if i == 0 && y < base_y + r.ymin {
            return 0;
        }
        if y < base_y + r.ymax {
            break;
        }
        i += r.num_chars;
        base_y += r.baseline_y_delta;
    }

    // below all text: the position is the end of the text
    if i >= n {
        return n;
    }

    // an empty row means the layout has run out of text
    if r.num_chars <= 0 {
        return n;
    }

    // before the beginning of the line
    if x < r.x0 {
        return i;
    }

    // before the end of the line: find the character straddling x
    if x < r.x1 {
        prev_x = r.x0;
        while k < r.num_chars {
            let w = str.char_width(i, k);
            if x < prev_x + w {
                // snap to the nearer edge of the character
                if x < prev_x + w / 2.0 {
                    return k + i;
                }
                return k + i + 1;
            }
            prev_x += w;
            k += 1;
        }
        // unreachable for a consistent layout; fall through to the row end
    }

    // if the last character is a newline, land on it, otherwise after it
    if str.char_at(i + r.num_chars - 1) == str.newline() {
        return i + r.num_chars - 1;
    }
    i + r.num_chars
}

// click handles a mouse down: it moves the caret to the clicked position and
// drops any existing selection. `x` and `y` are relative to the widget's top
// left, in the same units [Backend.layout_row] reports.
pub fn click<B: Backend + ?Sized>(str: &mut B, state: &mut State, x: f32, y: f32) {
    // In single-line mode the y axis is meaningless, so clamp it to the one
    // row. That also keeps a drag working when the pointer leaves the field
    // vertically.
    let mut pos_y = y;
    if state.single_line {
        let r = str.layout_row(0);
        pos_y = r.ymin;
    }

    state.cursor = locate_coord(str, x, pos_y);
    state.select_start = state.cursor;
    state.select_end = state.cursor;
    state.has_preferred_x = false;
}

// drag handles a mouse move or button-up while the button is held: it moves
// the caret and the moving end of the selection to the dragged position, so
// dragging left produces a backwards selection. The anchor stays where the
// click landed.
pub fn drag<B: Backend + ?Sized>(str: &mut B, state: &mut State, x: f32, y: f32) {
    let mut pos_y = y;
    if state.single_line {
        let r = str.layout_row(0);
        pos_y = r.ymin;
    }

    if !has_selection(state) {
        state.select_start = state.cursor;
    }

    state.cursor = locate_coord(str, x, pos_y);
    state.select_end = state.cursor;
}

// Key_Code enumerates the editing commands the core understands. Translate
// your platform's key events into these; a key the core does not recognise
// ([Key_Code.None], or anything the caller never sends) does nothing.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Key_Code {
    // None is the zero value and does nothing.
    #[default]
    None = 0,
    // Left and Right move the caret one character, or collapse a selection
    // to its respective end.
    Left = 1 << 0,
    Right = 1 << 1,
    // Up and Down move the caret one row, keeping the horizontal position
    // (see [State.has_preferred_x]). In a single-line field they act as
    // Left and Right, as they do in a Windows text control.
    Up = 1 << 2,
    Down = 1 << 3,
    // Page_Up and Page_Down move [State.row_count_per_page] rows.
    Page_Up = 1 << 4,
    Page_Down = 1 << 5,
    // Line_Start and Line_End move to the start or end of the caret's row.
    // In a single-line field that is the start or end of the text.
    Line_Start = 1 << 6,
    Line_End = 1 << 7,
    // Text_Start and Text_End move to the start or end of the text, e.g.
    // ctrl-HOME and ctrl-END.
    Text_Start = 1 << 8,
    Text_End = 1 << 9,
    // Delete removes the selection, or the character after the caret.
    Delete = 1 << 10,
    // Backspace removes the selection, or the character before the caret.
    Backspace = 1 << 11,
    // Undo and Redo step through the edit history.
    Undo = 1 << 12,
    Redo = 1 << 13,
    // Word_Left and Word_Right move to the previous/next word boundary,
    // using [Backend.is_space] (or the built-in handler it falls back to).
    Word_Left = 1 << 14,
    Word_Right = 1 << 15,
    // Insert toggles [State.insert_mode]. It is optional: leave it unmapped
    // for a field that is always insert-only.
    Insert = 1 << 16,
    // The "_2" codes are secondary bindings for keys that already have a
    // primary binding, so a client can map two platform keys to one command
    // without the core caring which arrived.
    Line_Start_2 = 1 << 17,
    Line_End_2 = 1 << 18,
    Text_Start_2 = 1 << 19,
    Text_End_2 = 1 << 20,
}

// Key is one keyboard input: a command plus the modifier state that decides
// whether it moves the caret or extends the selection. A `shift` Left is
// "extend the selection left".
#[derive(Clone, Copy, Debug, Default)]
pub struct Key {
    pub code: Key_Code,
    pub shift: bool,
    // ctrl and alt are recorded for clients that want them, but the core
    // ignores both: it never interprets ctrl-arrow as word motion, leaving
    // that mapping to whoever fills in [Key_Code.Word_Left].
    pub ctrl: bool,
    pub alt: bool,
}

// key applies one keyboard input to the editor. Commands that only move the
// caret leave [State.preferred_x] alone, so word motion deliberately does not
// disturb the column a later up/down will aim for — the same as stb.
pub fn key<B: Backend + ?Sized>(str: &mut B, state: &mut State, k: Key) {
    match k.code {
        Key_Code::None => {
            return;
        }
        Key_Code::Insert => {
            state.insert_mode = !state.insert_mode;
        }
        Key_Code::Undo => {
            undo(str, state);
            state.has_preferred_x = false;
        }
        Key_Code::Redo => {
            redo(str, state);
            state.has_preferred_x = false;
        }
        Key_Code::Left => {
            if k.shift {
                // extend the selection one character to the left
                clamp(str, state);
                prep_selection_at_cursor(state);
                if state.select_end > 0 {
                    state.select_end -= 1;
                }
                state.cursor = state.select_end;
            } else if has_selection(state) {
                // with a selection, land on its first character
                move_to_first(state);
            } else if state.cursor > 0 {
                state.cursor -= 1;
            }
            state.has_preferred_x = false;
        }
        Key_Code::Right => {
            if k.shift {
                // extend the selection one character to the right
                prep_selection_at_cursor(state);
                state.select_end += 1;
                clamp(str, state);
                state.cursor = state.select_end;
            } else if has_selection(state) {
                // with a selection, land on its last character
                move_to_last(str, state);
            } else {
                state.cursor += 1;
            }
            clamp(str, state);
            state.has_preferred_x = false;
        }
        Key_Code::Up | Key_Code::Page_Up => {
            move_vertically(str, state, k, Key_Code::Up);
        }
        Key_Code::Down | Key_Code::Page_Down => {
            move_vertically(str, state, k, Key_Code::Down);
        }
        Key_Code::Word_Left => {
            if k.shift {
                // extend the selection a word at a time
                prep_selection_at_cursor(state);
                state.cursor = word_left(str, state.cursor);
                state.select_end = state.cursor;
                clamp(str, state);
            } else {
                if has_selection(state) {
                    move_to_first(state);
                } else {
                    state.cursor = word_left(str, state.cursor);
                    clamp(str, state);
                }
            }
        }
        Key_Code::Word_Right => {
            if k.shift {
                prep_selection_at_cursor(state);
                state.cursor = word_right(str, state.cursor);
                state.select_end = state.cursor;
                clamp(str, state);
            } else {
                if has_selection(state) {
                    move_to_last(str, state);
                } else {
                    state.cursor = word_right(str, state.cursor);
                    clamp(str, state);
                }
            }
        }
        Key_Code::Delete => {
            // delete ignores shift: a shifted Delete is still a plain Delete
            if has_selection(state) {
                delete_selection(str, state);
            } else {
                let n = str.length();
                if state.cursor < n {
                    delete_range(str, state, state.cursor, 1);
                }
            }
            state.has_preferred_x = false;
        }
        Key_Code::Backspace => {
            if has_selection(state) {
                delete_selection(str, state);
            } else {
                clamp(str, state);
                if state.cursor > 0 {
                    delete_range(str, state, state.cursor - 1, 1);
                    state.cursor -= 1;
                }
            }
            state.has_preferred_x = false;
        }
        Key_Code::Text_Start | Key_Code::Text_Start_2 => {
            if k.shift {
                prep_selection_at_cursor(state);
                state.cursor = 0;
                state.select_end = 0;
            } else {
                // stb homes the caret *and* drops the selection
                state.cursor = 0;
                state.select_start = 0;
                state.select_end = 0;
            }
            state.has_preferred_x = false;
        }
        Key_Code::Text_End | Key_Code::Text_End_2 => {
            if k.shift {
                prep_selection_at_cursor(state);
                state.cursor = str.length();
                state.select_end = state.cursor;
            } else {
                // stb's Text_End moves the caret to the end of the text but
                // leaves select_start/select_end at 0; the only observable
                // effect is that no selection survives the key.
                state.cursor = str.length();
                state.select_start = 0;
                state.select_end = 0;
            }
            state.has_preferred_x = false;
        }
        Key_Code::Line_Start | Key_Code::Line_Start_2 => {
            clamp(str, state);
            if !k.shift {
                move_to_first(state);
            } else {
                prep_selection_at_cursor(state);
            }
            if state.single_line {
                state.cursor = 0;
            } else {
                while state.cursor > 0 && str.char_at(state.cursor - 1) != str.newline() {
                    state.cursor -= 1;
                }
            }
            if k.shift {
                state.select_end = state.cursor;
            }
            state.has_preferred_x = false;
        }
        Key_Code::Line_End | Key_Code::Line_End_2 => {
            let n = str.length();
            clamp(str, state);
            if !k.shift {
                move_to_first(state);
            } else {
                prep_selection_at_cursor(state);
            }
            if state.single_line {
                state.cursor = n;
            } else {
                while state.cursor < n && str.char_at(state.cursor) != str.newline() {
                    state.cursor += 1;
                }
            }
            if k.shift {
                state.select_end = state.cursor;
            }
            state.has_preferred_x = false;
        }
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
pub(crate) fn move_vertically<B: Backend + ?Sized>(
    str: &mut B,
    state: &mut State,
    k: Key,
    dir: Key_Code,
) {
    let going_down = dir == Key_Code::Down;
    let is_page = k.code == Key_Code::Page_Up || k.code == Key_Code::Page_Down;

    // On Windows, up & down in a single-line field behave like left & right.
    // Paged movement is left alone: there is only one row to page through.
    if !is_page && state.single_line {
        let mut replacement = Key_Code::Left;
        if going_down {
            replacement = Key_Code::Right;
        }
        key(
            str,
            state,
            Key {
                code: replacement,
                shift: k.shift,
                ctrl: k.ctrl,
                alt: k.alt,
            },
        );
        return;
    }

    let mut row_count: isize = 1;
    if is_page {
        row_count = std::cmp::max(state.row_count_per_page, 1);
    }

    if k.shift {
        prep_selection_at_cursor(state);
    } else if has_selection(state) {
        if going_down {
            move_to_last(str, state);
        } else {
            move_to_first(state);
        }
    }

    clamp(str, state);
    let mut find = find_charpos(str, state.cursor, state.single_line);

    for _ in 0..row_count {
        let goal_x = if state.has_preferred_x {
            state.preferred_x
        } else {
            find.x
        };

        if going_down {
            // nothing below the last row
            if find.length == 0 {
                break;
            }
            // find the character position one row down
            let start = find.first_char + find.length;
            state.cursor = start;
            let row = str.layout_row(state.cursor);
            state.cursor = scan_row_for_x(str, start, row, goal_x);
            // the row below the one we just moved into becomes the
            // candidate for the next iteration
            find.first_char = start;
            find.length = row.num_chars;
        } else {
            // nothing above the first row
            if find.prev_first == find.first_char {
                break;
            }
            // find the character position one row up
            let row = str.layout_row(find.prev_first);
            state.cursor = scan_row_for_x(str, find.prev_first, row, goal_x);

            // go to the previous line. This has to be scanned the hard
            // way, because a row need not start at a newline once the
            // client wraps.
            let mut prev_scan: isize = 0;
            if find.prev_first > 0 {
                prev_scan = find.prev_first - 1;
            }
            while prev_scan > 0 && str.char_at(prev_scan - 1) != str.newline() {
                prev_scan -= 1;
            }
            find.first_char = find.prev_first;
            find.prev_first = prev_scan;
        }

        clamp(str, state);
        state.has_preferred_x = true;
        state.preferred_x = goal_x;

        if k.shift {
            state.select_end = state.cursor;
        }
    }
}

// scan_row_for_x returns the first character index at or after `row_start`
// whose right edge passes `goal_x`, i.e. the character a caret aiming at
// `goal_x` would land on in that row. A caret past the end of the row stays at
// the row's end, and the caller clamps it to the text.
pub(crate) fn scan_row_for_x<B: Backend + ?Sized>(
    str: &B,
    row_start: isize,
    row: Row,
    goal_x: f32,
) -> isize {
    let mut cursor = row_start;
    let mut x = row.x0;
    for i in 0..row.num_chars {
        x += str.char_width(row_start, i);
        if x > goal_x {
            break;
        }
        cursor += 1;
    }
    cursor
}

// input_char inserts one typed character at the caret, replacing the current
// selection if there is one, or — in insert mode, with nothing selected, and
// with a character after the caret — overwriting the following character. A
// newline is refused in a single-line field, and a zero character is refused
// everywhere, matching stb's "not a character we can insert" rule.
//
// (Rust port note: the original's rune is an i32 and the guard `ch <= 0` covers null
// and invalid code points; a `char` cannot encode those, so the guard checks
// the NUL character that the tests pass for the C's `rune(0)`.)
//
// A [Backend.insert_chars] that refuses the insertion leaves the text as it is
// (in overwrite mode the overwritten character is already gone; an undo puts
// it back).
pub fn input_char<B: Backend + ?Sized>(str: &mut B, state: &mut State, ch: char) {
    if ch == '\0' {
        return;
    }
    // can't add a newline in single-line mode
    if ch == '\n' && state.single_line {
        return;
    }

    if state.insert_mode && !has_selection(state) && state.cursor < str.length() {
        makeundo_replace(str, state, state.cursor, 1, 1);
        str.delete_chars(state.cursor, 1);
        if str.insert_chars(state.cursor, &[ch]) {
            state.cursor += 1;
            state.has_preferred_x = false;
        }
    } else {
        delete_selection(str, state);
        if str.insert_chars(state.cursor, &[ch]) {
            makeundo_insert(state, state.cursor, 1);
            state.cursor += 1;
            state.has_preferred_x = false;
        }
    }
}

// is_space classifies a character for word motion, honouring
// [Backend.is_space] and falling back to the Unicode definition. (Rust: the
// fallback lives in the trait's default method.)
pub(crate) fn is_space<B: Backend + ?Sized>(str: &B, ch: char) -> bool {
    str.is_space(ch)
}

// is_word_boundary reports whether a word starts at `idx`: either the start of
// the text, or a whitespace-to-non-whitespace transition.
pub(crate) fn is_word_boundary<B: Backend + ?Sized>(str: &B, idx: isize) -> bool {
    if idx <= 0 {
        return true;
    }
    is_space(str, str.char_at(idx - 1)) && !is_space(str, str.char_at(idx))
}

// word_left and word_right are the default word-motion handlers, used unless
// [Backend.move_word_left] / [Backend.move_word_right] are supplied. Both
// always move at least one character, then keep going while still inside the
// same word, and clamp to the ends of the text. (Rust: the built-in loops are
// the trait's default methods, called through the trait here.)
pub(crate) fn word_left<B: Backend + ?Sized>(str: &B, i: isize) -> isize {
    str.move_word_left(i)
}

// word_right is word_left's mirror; see it for the algorithm.
pub(crate) fn word_right<B: Backend + ?Sized>(str: &B, i: isize) -> isize {
    str.move_word_right(i)
}

// unicode_is_space — the Unicode `is_space` check for the default [Backend.is_space];
// Rust's `char::is_whitespace` is the same Unicode `White_Space` property.
pub(crate) fn unicode_is_space(ch: char) -> bool {
    ch.is_whitespace()
}

// flush_redo throws away the redo history. Called whenever a new edit makes
// the redo branch unreachable.
pub(crate) fn flush_redo(us: &mut Undo_State) {
    us.redo_point = us.records.len() as isize;
    us.redo_char_point = us.chars.len() as isize;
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
pub(crate) fn move_chars(chars: &mut [char], from: isize, to: isize, count: isize) {
    let src = std::cmp::max(0, from);
    let dst = std::cmp::max(0, to);
    let len = chars.len() as isize;
    // n := min(count, len(chars) - src, len(chars) - dst)
    let n = std::cmp::min(std::cmp::min(count, len - src), len - dst);
    if n <= 0 {
        return;
    }
    // copy(chars[dst:dst + n], chars[src:src + n]) — memmove-safe, as in the original
    chars.copy_within(src as usize..(src + n) as usize, dst as usize);
}

// discard_undo drops the oldest undo record, sliding the remaining records
// and the characters they reference down to the front of their buffers. When
// the oldest record stored characters (i.e. it was a deletion) those
// characters are released, and every later record's `char_storage` is
// rebased onto the shifted buffer.
pub(crate) fn discard_undo(us: &mut Undo_State) {
    if us.undo_point == 0 {
        return;
    }

    // if the 0th undo state has characters, clean those up
    if us.records[0].char_storage >= 0 {
        let n = us.records[0].insert_length;
        // remove the n characters from all the other records
        us.undo_char_point -= n;
        move_chars(&mut us.chars, n, 0, us.undo_char_point);
        for i in 0..us.undo_point {
            if us.records[i as usize].char_storage >= 0 {
                us.records[i as usize].char_storage -= n;
            }
        }
    }

    us.undo_point -= 1;
    // copy(us.records[0:], us.records[1:1 + us.undo_point]) — memmove-safe
    us.records.copy_within(1..(1 + us.undo_point) as usize, 0);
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
pub(crate) fn discard_redo(us: &mut Undo_State) {
    let k = (us.records.len() - 1) as isize;
    if us.redo_point > k {
        return;
    }

    // if the k'th record has characters, clean those up
    if us.records[k as usize].char_storage >= 0 {
        let n = us.records[k as usize].insert_length;
        // move the remaining redo character data to the end of the buffer
        us.redo_char_point += n;
        let char_len = us.chars.len() as isize;
        move_chars(
            &mut us.chars,
            us.redo_char_point - n,
            us.redo_char_point,
            char_len,
        );
        // adjust the other records to account for the move above
        for i in us.redo_point..k {
            if us.records[i as usize].char_storage >= 0 {
                us.records[i as usize].char_storage += n;
            }
        }
    }

    // move all the redo records towards the end of the buffer; the first one
    // is at redo_point.
    // copy(us.records[us.redo_point + 1:], us.records[us.redo_point:len - 1])
    // — one record fewer than stb's overflowing memmove (see above).
    let rec_len = us.records.len();
    us.records.copy_within(
        us.redo_point as usize..(rec_len - 1),
        us.redo_point as usize + 1,
    );
    us.redo_point += 1;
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
//
// (the original returned a `^Undo_Record` into the records array; Rust returns its
// index.)
pub(crate) fn create_undo_record(us: &mut Undo_State, numchars: isize) -> Option<usize> {
    // any new record discards redo
    flush_redo(us);

    // no free records: make room by sliding the existing ones down
    if us.undo_point == us.records.len() as isize {
        discard_undo(us);
    }

    // characters that can never fit: we cannot undo this
    if numchars > us.chars.len() as isize {
        us.undo_point = 0;
        us.undo_char_point = 0;
        return None;
    }

    // not enough free characters: make room
    while us.undo_point > 0 && us.undo_char_point + numchars > us.chars.len() as isize {
        discard_undo(us);
    }

    // record := &us.records[us.undo_point]; us.undo_point += 1
    let record = us.undo_point as usize;
    us.undo_point += 1;
    Some(record)
}

// createundo records an edit made at `pos` that inserted `insert_len` and
// deleted `delete_len` characters, and returns the storage the caller must
// fill with the `insert_len` deleted characters at `pos`
// (None when the edit deleted nothing, or when it could not be recorded at
// all — the original returned the `[]rune` slice of [Undo_State.chars], or nil).
//
// The `Undo_Storage` names the record slot (index into `Undo_State.records`)
// and the character slice (offset into `Undo_State.chars`) to fill.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Undo_Storage {
    // (the record slot; the original handed back a ^Undo_Record into records directly)
    #[allow(dead_code)]
    pub rec: usize,
    pub char_storage: usize,
    pub insert_len: isize,
}

pub(crate) fn createundo(
    us: &mut Undo_State,
    pos: isize,
    insert_len: isize,
    delete_len: isize,
) -> Option<Undo_Storage> {
    let rec = create_undo_record(us, insert_len)?;

    let record = &mut us.records[rec];
    record.pos = pos;
    record.insert_length = insert_len;
    record.delete_length = delete_len;

    if insert_len == 0 {
        record.char_storage = -1;
        return None;
    }

    record.char_storage = us.undo_char_point;
    us.undo_char_point += insert_len;
    Some(Undo_Storage {
        rec,
        char_storage: record.char_storage as usize,
        insert_len,
    })
}

// makeundo_insert records the deletion an insertion replaced, so that undoing
// the insertion can re-delete what it overwrote.
pub(crate) fn makeundo_insert(state: &mut State, pos: isize, length: isize) {
    createundo(&mut state.undo, pos, 0, length);
}

// makeundo_delete records a deletion, storing the characters it removed.
pub(crate) fn makeundo_delete<B: Backend + ?Sized>(
    str: &B,
    state: &mut State,
    pos: isize,
    length: isize,
) {
    let storage = createundo(&mut state.undo, pos, length, 0);
    if let Some(storage) = storage {
        for i in 0..storage.insert_len {
            state.undo.chars[storage.char_storage + i as usize] = str.char_at(pos + i);
        }
    }
}

// makeundo_replace records a replacement of `old_length` characters by
// `new_length`, storing the replaced characters. This is insert mode's undo
// record.
pub(crate) fn makeundo_replace<B: Backend + ?Sized>(
    str: &B,
    state: &mut State,
    pos: isize,
    old_length: isize,
    new_length: isize,
) {
    let storage = createundo(&mut state.undo, pos, old_length, new_length);
    if let Some(storage) = storage {
        for i in 0..storage.insert_len {
            state.undo.chars[storage.char_storage + i as usize] = str.char_at(pos + i);
        }
    }
}

// undo reverses the most recent edit and turns it into a redo. The redo record
// is the inverse of the undo record with its insert and delete lengths
// swapped; where the edit deleted characters, they are copied into the redo
// half of [Undo_State.chars] so the redo can put them back.
//
// An undo whose redo cannot be stored is still applied — the undo side is what
// the user asked for — but it is not redoable.
pub(crate) fn undo<B: Backend + ?Sized>(str: &mut B, state: &mut State) {
    if state.undo.undo_point == 0 {
        return;
    }
    let us = &mut state.undo;

    // apply the undo record, and create the redo record for it
    // u := us.records[us.undo_point - 1] — copied out before the writes below
    let u = us.records[(us.undo_point - 1) as usize];
    {
        let r = &mut us.records[(us.redo_point - 1) as usize];
        r.char_storage = -1;
        r.insert_length = u.delete_length;
        r.delete_length = u.insert_length;
        r.pos = u.pos;
    }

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
        if u.pos + u.delete_length > str.length()
            || us.undo_char_point + u.delete_length >= us.chars.len() as isize
        {
            let r = &mut us.records[(us.redo_point - 1) as usize];
            r.insert_length = 0;
        } else {
            // there is definitely room eventually
            while us.undo_char_point + u.delete_length > us.redo_char_point {
                if us.redo_point == us.records.len() as isize {
                    return;
                }
                discard_redo(us);
            }
            // r = &us.records[us.redo_point - 1] — re-taken after the
            // discard_redo loop may have moved it
            let rcp = us.redo_char_point - u.delete_length;
            {
                let r = &mut us.records[(us.redo_point - 1) as usize];
                r.char_storage = rcp;
            }
            us.redo_char_point = rcp;

            // now save the characters
            for i in 0..u.delete_length {
                us.chars[(rcp + i) as usize] = str.char_at(u.pos + i);
            }
        }

        str.delete_chars(u.pos, u.delete_length);
    }

    // check the type of recorded action
    if u.insert_length != 0 {
        // easy case: was a deletion, so re-insert n characters
        let cs = u.char_storage;
        str.insert_chars(
            u.pos,
            &us.chars[cs as usize..(cs + u.insert_length) as usize],
        );
        us.undo_char_point -= u.insert_length;
    }

    state.cursor = u.pos + u.insert_length;

    us.undo_point -= 1;
    us.redo_point -= 1;
}

// redo reapplies the most recently undone edit and turns it back into an undo
// record. The undo record is derived from the redo record by swapping its
// insert and delete lengths, which is why there is always room for it: the
// redo record exists only because the undo that created it stored the
// characters first.
pub(crate) fn redo<B: Backend + ?Sized>(str: &mut B, state: &mut State) {
    let us = &mut state.undo;
    if us.redo_point == us.records.len() as isize {
        return;
    }

    // apply the redo record, and create the undo record for it
    // u := &us.records[us.undo_point]; r := us.records[us.redo_point]
    let r = us.records[us.redo_point as usize];
    {
        let u = &mut us.records[us.undo_point as usize];
        u.delete_length = r.insert_length;
        u.insert_length = r.delete_length;
        u.pos = r.pos;
        u.char_storage = -1;
    }

    if r.delete_length != 0 {
        // the redo deletes characters, so the undo needs to store them
        if r.pos + r.insert_length > str.length() {
            // the characters are not in the text any more, so there is
            // nothing to store; as in the no-room case below, the edit
            // happens but is not undoable
            let u = &mut us.records[us.undo_point as usize];
            u.insert_length = 0;
            u.delete_length = 0;
        } else if us.undo_char_point + r.insert_length > us.redo_char_point {
            // no room: the edit happens, but is not undoable
            let u = &mut us.records[us.undo_point as usize];
            u.insert_length = 0;
            u.delete_length = 0;
        } else {
            let csp = us.undo_char_point;
            {
                let u = &mut us.records[us.undo_point as usize];
                u.char_storage = csp;
            }
            us.undo_char_point = us.undo_char_point + r.insert_length;

            // now save the characters
            for i in 0..r.insert_length {
                us.chars[(csp + i) as usize] = str.char_at(r.pos + i);
            }
        }

        str.delete_chars(r.pos, r.delete_length);
    }

    if r.insert_length != 0 {
        // easy case: need to insert n characters
        let cs = r.char_storage;
        str.insert_chars(
            r.pos,
            &us.chars[cs as usize..(cs + r.insert_length) as usize],
        );
        us.redo_char_point += r.insert_length;
    }

    state.cursor = r.pos + r.insert_length;

    us.undo_point += 1;
    us.redo_point += 1;
}
