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
package textedit

import "core:fmt"
import "core:mem"
import "core:strings"
import "core:unicode"
import "core:unicode/utf8"

// Buffer is a minimal in-memory string object: the runes being edited plus the
// metrics needed to lay them out. It implements [Backend] through [backend],
// which is the only way the editor can see it.
//
// It is deliberately simple — fixed advance per character, one row per hard
// newline, greedy wrapping at `wrap_columns` — and it is not fast: every
// insertion reallocates the text. A real widget draws glyphs and will supply
// its own [Backend], with caching, and with per-character widths if it wants
// them.
Buffer :: struct {
	// runes is the text, as the editor sees it: one rune per character, with
	// no encoding. It is public so a client can seed or read it directly, but
	// changing its length behind the editor's back leaves a stale caret until
	// the next operation that clamps — [key], [input_char], [paste] and
	// [cut] all clamp, [click] and [drag] do not need to since they compute
	// a fresh position anyway.
	runes:        []rune,
	// char_width is the pixel advance of every character. A proportional
	// layout would answer per character through [backend] instead.
	char_width:   f32,
	// line_height is the distance from one row's baseline to the next, and
	// also the full height of a row (ymin 0, ymax line_height).
	line_height:  f32,
	// wrap_columns is how many characters fit on a row before wrapping. Zero
	// (the default) means the text never wraps and rows are hard lines only.
	wrap_columns: int,
	// newline is the character treated as a hard line break. It must match
	// the value the [Backend] this buffer hands out reports.
	newline:      rune,
	// allocator owns runes; it is passed to every [make] and [delete].
	allocator:    mem.Allocator,
}

// init prepares an empty buffer laid out with the given metrics. Rows are
// left-aligned, each `line_height` tall, and every character `char_width`
// wide. Re-initializing a buffer frees the text it was holding.
init :: proc(
	b: ^Buffer,
	char_width: f32 = 8,
	line_height: f32 = 16,
	wrap_columns := 0,
	allocator := context.allocator,
) {
	delete(b.runes, b.allocator)

	b.allocator = allocator
	b.char_width = char_width
	b.line_height = line_height
	b.wrap_columns = wrap_columns
	b.newline = '\n'
}

// destroy releases the buffer's text.
destroy :: proc(b: ^Buffer) {
	delete(b.runes, b.allocator)
	b.runes = nil
}

// set_text replaces the buffer's contents with the runes of `str`. No undo
// record is created — the editor is not involved — so seed a buffer before
// [init_state], or call [clear_state] afterwards.
set_text :: proc(b: ^Buffer, str: string) {
	fresh := make([]rune, utf8.rune_count_in_string(str), b.allocator)
	i := 0
	for k in 0 ..< len(fresh) {
		r, size := utf8.decode_rune_in_string(str[i:])
		fresh[k] = r
		i += size
	}

	delete(b.runes, b.allocator)
	b.runes = fresh
}

// text returns the buffer's contents as a string. Handy for tests, and for
// pushing an edit back into an application's own model.
// text returns the buffer's contents as a string.
//
// The string is heap-allocated with the buffer's own allocator and belongs to
// the caller, who must release it with `delete_string(s, b.allocator)`. The
// clone is not incidental: [strings.to_string] hands back a string that aliases
// the builder's bytes, which the deferred destroy would free. The builder
// itself is a local, so building the string allocates exactly once.
text :: proc(b: ^Buffer) -> string {
	sb: strings.Builder
	strings.builder_init(&sb, allocator = b.allocator)
	defer strings.builder_destroy(&sb)
	for r in b.runes {
		strings.write_rune(&sb, r)
	}
	return strings.clone(strings.to_string(sb), b.allocator)
}

// backend returns the [Backend] view of this buffer. It points at the [Buffer]
// itself, so it must not outlive it and must not be used after [destroy].
backend :: proc(b: ^Buffer) -> Backend {
	return Backend {
		user = rawptr(b),
		length = buffer_length,
		char_at = buffer_char_at,
		char_width = buffer_char_width,
		layout_row = buffer_layout_row,
		delete_chars = buffer_delete_chars,
		insert_chars = buffer_insert_chars,
		newline = b.newline,
	}
}

// buffer_length implements [Backend.length].
@(private)
buffer_length :: proc(user: rawptr) -> int {
	return len((^Buffer)(user).runes)
}

// buffer_char_at implements [Backend.char_at].
@(private)
buffer_char_at :: proc(user: rawptr, i: int) -> rune {
	return (^Buffer)(user).runes[i]
}

// buffer_char_width implements [Backend.char_width]. Every character has the
// same advance, so the row and offset arguments are unused.
@(private)
buffer_char_width :: proc(user: rawptr, row_start, i: int) -> f32 {
	return (^Buffer)(user).char_width
}

// buffer_delete_chars implements [Backend.delete_chars]. The tail slides down
// over the hole, as memmove would, and the text keeps its capacity.
@(private)
buffer_delete_chars :: proc(user: rawptr, at, count: int) {
	b := (^Buffer)(user)
	if count <= 0 || at < 0 || at > len(b.runes) {
		return
	}
	// copy into a right-sized buffer rather than reslicing: `delete` on a
	// slice frees `len` elements, so a buffer whose length was trimmed would
	// be handed back to the allocator with a size it was never allocated with
	n := min(count, len(b.runes) - at)
	old := b.runes
	out := make([]rune, len(old) - n, b.allocator)
	copy(out, old[0:at])
	copy(out[at:], old[at + n:])
	delete(old, b.allocator)
	b.runes = out
}

// buffer_insert_chars implements [Backend.insert_chars]. It fails only on an
// out-of-range `at`, and grows the text by reallocating.
@(private)
buffer_insert_chars :: proc(user: rawptr, at: int, chars: []rune) -> bool {
	b := (^Buffer)(user)
	if at < 0 || at > len(b.runes) {
		return false
	}
	if len(chars) == 0 {
		return true
	}

	old := len(b.runes)
	grown := make([]rune, old + len(chars), b.allocator)
	copy(grown[0:at], b.runes[0:at])
	copy(grown[at:], chars)
	copy(grown[at + len(chars):], b.runes[at:old])

	delete(b.runes, b.allocator)
	b.runes = grown
	return true
}

// buffer_layout_row implements [Backend.layout_row]: the row starting at
// `row_start` runs to the next newline or to `wrap_columns` characters,
// whichever comes first — except that a row cut short by wrapping backs up to
// the last space in it, so words are not split. A word too long for a row is
// left to overflow it.
//
// A start index at or past the end of the text yields an empty row, which is
// how the editor recognises the end of the text.
@(private)
buffer_layout_row :: proc(user: rawptr, row_start: int) -> Row {
	b := (^Buffer)(user)
	n := len(b.runes)
	r: Row
	if row_start >= n {
		return r
	}

	limit := n
	if b.wrap_columns > 0 {
		limit = min(n, row_start + b.wrap_columns)
	}

	end := limit
	hit_newline := false
	for i in row_start ..< limit {
		if b.runes[i] == b.newline {
			end = i + 1
			hit_newline = true
			break
		}
	}

	// Cut short by wrapping rather than by a newline, so pull the break back
	// to the end of the last whole word in the row. A row with no space to
	// break at keeps the full width rather than making no progress.
	if !hit_newline && end < n {
		backup := 0
		for i in row_start ..< end {
			if unicode.is_space(b.runes[i]) {
				backup = i + 1
			}
		}
		if backup > row_start {
			end = backup
		}
	}

	r.x0 = 0
	r.x1 = b.char_width * f32(end - row_start)
	r.ymin = 0
	r.ymax = b.line_height
	r.baseline_y_delta = b.line_height
	r.num_chars = end - row_start
	return r
}
