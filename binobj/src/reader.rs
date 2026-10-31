// [port] reader.rs — which also defines the Writer. Both lived at the
// crate root during the part-1 split; these are definitions for the whole
// crate now. The original's `destroy_writer` has no Rust counterpart (the buffer is
// released when the Writer drops), noted at its the original site below.

use crate::Error;

// Reader is a bounds-checked cursor over a byte slice. Every read in this
// package goes through it, so a truncated or hostile stream produces an
// `Unexpected_EOF_Error` instead of an out-of-bounds access.
//
// [port] the `allocator` field (used for decode temporaries, while result
// values go to the caller's allocator) has no Rust counterpart: allocation is
// ownership here, not a pluggable proc. The buffer stays borrowed, as in the original.
pub struct Reader<'a> {
    // data is the whole buffer. It is borrowed, never copied.
    pub data: &'a [u8],
    // pos is the read cursor into data.
    pub pos: isize,
}

// reader_init returns a Reader positioned at the start of data.
// [port] no allocator parameter.
pub fn reader_init<'a>(data: &'a [u8]) -> Reader<'a> {
    Reader { data, pos: 0 }
}

// remaining returns how many unread bytes are left.
pub(crate) fn remaining(r: &Reader) -> isize {
    r.data.len() as isize - r.pos
}

// eof reports whether the cursor is at or past the end of the buffer.
pub(crate) fn eof(r: &Reader) -> bool {
    r.pos >= r.data.len() as isize
}

// read_byte consumes a single byte.
pub(crate) fn read_byte(r: &mut Reader) -> Result<u8, Error> {
    if r.pos >= r.data.len() as isize {
        return Err(Error::Unexpected_EOF_Error { needed: 1, have: 0 });
    }
    let value = r.data[r.pos as usize];
    r.pos += 1;
    Ok(value)
}

// Writer is an append-only byte buffer. It is the sink for every write in this
// package, and it owns the buffer it hands back to the caller.
//
// [port] a growable byte array plus its `allocator` field collapse into one
// `Vec<u8>`, which records its own capacity and owns its memory. The original's
// `destroy_writer` has no counterpart: the buffer is released when the Writer
// drops.
pub struct Writer {
    // data is the accumulated output. It is appended to in place, so holding
    // on to a slice of it across writes is not safe.
    pub data: Vec<u8>,
}

// writer_init returns an empty Writer.
// [port] no allocator parameter; the original seeds the buffer at capacity 256.
pub fn writer_init() -> Writer {
    Writer {
        data: Vec::with_capacity(256),
    }
}

// take_data hands the accumulated bytes to the caller and resets the Writer,
// so the returned slice is owned by the caller and the Writer can be reused.
// [port] the original hands back a slice over the array and replaces it; the Vec moves,
// which is the same ownership handoff.
pub(crate) fn take_data(w: &mut Writer) -> Vec<u8> {
    let out = std::mem::take(&mut w.data);
    w.data = Vec::with_capacity(256);
    out
}

// writer_len returns the number of bytes written so far.
pub(crate) fn writer_len(w: &Writer) -> isize {
    w.data.len() as isize
}
