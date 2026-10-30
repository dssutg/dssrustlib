// [port] binobj/varint.odin — LEB128 uvarint / zig-zag svarint plus the
// byte-level helpers the Odin file shares with the rest of the package. The
// byte-level encodings are bit-faithful; allocator-flavored helpers
// (`clone_string`, `clone_bytes`, `string_data`) lose their `mem.Allocator`
// parameter because Rust ownership replaces it.

use crate::{read_byte, remaining, Error, Reader, Writer};

// MAX_VARINT_BYTES is the largest number of bytes a u64 varint can occupy.
// A correctly encoded u64 needs at most 10, so a longer run is malformed.
pub(crate) const MAX_VARINT_BYTES: usize = 10;

// MAX_COUNT bounds any length read from the wire. A varint can encode a value
// far larger than an `int` can hold, so a length is rejected rather than
// truncated; the bound is checked against the bytes left in the stream as well.
pub const MAX_COUNT: isize = 0x7FFF_FFFF;

// put_uvarint appends the LEB128 encoding of value to the Writer.
pub(crate) fn put_uvarint(w: &mut Writer, value: u64) {
    let mut rest = value;
    while rest >= 0x80 {
        w.data.push(rest as u8 | 0x80);
        rest >>= 7;
    }
    w.data.push(rest as u8);
}

// put_svarint appends the zig-zag then LEB128 encoding of value. Zig-zag
// maps small magnitudes onto small unsigned values, so small negative numbers
// stay short instead of costing a full 10 bytes.
// [port] Odin's integer shifts wrap; `wrapping_shl` keeps that exact.
pub(crate) fn put_svarint(w: &mut Writer, value: i64) {
    put_uvarint(w, (value.wrapping_shl(1)) as u64 ^ ((value >> 63) as u64));
}

// put_bool appends a single byte, 1 for true and 0 for false.
pub(crate) fn put_bool(w: &mut Writer, value: bool) {
    w.data.push(if value { 1 } else { 0 });
}

// uvarint_size returns how many bytes put_uvarint would append.
pub(crate) fn uvarint_size(value: u64) -> isize {
    let mut size: isize = 1;
    let mut rest = value;
    while rest >= 0x80 {
        rest >>= 7;
        size += 1;
    }
    size
}

// put_raw appends bytes verbatim. This compiler has no `append(s, ..)`, so the
// copy is explicit.
pub(crate) fn put_raw(w: &mut Writer, bytes: &[u8]) {
    for byte in bytes {
        w.data.push(*byte);
    }
}

// put_string appends value as a varint byte count followed by its bytes.
// [port] Odin reinterprets the 16-byte `{data, len}` string header as a
// `[]u8` with `transmute`; `as_bytes` is the same view without the cast.
pub(crate) fn put_string(w: &mut Writer, value: &str) {
    put_uvarint(w, value.len() as u64);
    put_raw(w, value.as_bytes());
}

// byte_swap reverses the byte order of an integer, which is how a `_be` Odin
// integer is normalized onto the always-little-endian wire.
// [port] one generic proc per Odin; here it fronts the `Wire_Integer` trait
// that implements it for every integer width (a 1-byte swap is a no-op).
pub(crate) trait Wire_Integer: Copy {
    fn byte_swapped(self) -> Self;
    fn write_wire_bytes(self, w: &mut Writer, big_endian: bool);
}

macro_rules! impl_wire_integer {
    ($($t:ty),*) => { $(
        impl Wire_Integer for $t {
            fn byte_swapped(self) -> $t {
                <$t>::from_be_bytes(self.to_le_bytes())
            }
            fn write_wire_bytes(self, w: &mut Writer, big_endian: bool) {
                let mut raw = self.to_le_bytes();
                if big_endian {
                    raw.reverse();
                }
                put_raw(w, &raw);
            }
        }
    )* };
}

impl_wire_integer!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

pub(crate) fn byte_swap<T: Wire_Integer>(value: T) -> T {
    value.byte_swapped()
}

// to_wire_bytes writes an integer component in the wire byte order: the value
// arrives in host order, and is reversed only when the source type was `_be`.
// [port] Odin transmutes the value to a `[]u8` over its words (host byte
// order); the Rust port spells it as `to_le_bytes` — the wire is always
// little-endian (see binobj.odin's `big_endian` note), and the bytes are
// reversed for an explicit `_be` source type.
pub(crate) fn to_wire_bytes<T: Wire_Integer>(w: &mut Writer, value: T, big_endian: bool) -> bool {
    value.write_wire_bytes(w, big_endian);
    true
}

// bytes_equal reports whether two byte runs are equal. It is written out rather
// than taken from `core:bytes` so the package keeps its imports to `mem` and
// `fmt`.
pub(crate) fn bytes_equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for index in 0..a.len() {
        if a[index] != b[index] {
            return false;
        }
    }
    true
}

// clone_string copies a string into allocator, with the same reasoning as
// `clone_bytes`.
// [port] the allocator parameter is gone; a `String` owns a fresh copy. Odin's
// `string` is a raw byte sequence and Rust's is UTF-8, so a stream carrying
// non-UTF-8 string bytes is coerced here — the one non-bit-faithful corner of
// the port (documented at the `Value` layer too).
pub(crate) fn clone_string(value: &str) -> String {
    String::from_utf8_lossy(value.as_bytes()).into_owned()
}

// string_data returns the block a string owns. It is the counterpart of
// `clone_bytes` for freeing: a string is a `{data, len}` pair whose first word
// is the block `clone_bytes` allocated, so a caller that owns the string can
// release it with that block and the allocator it was cloned with.
// [port] kept for parity; Rust frees through ownership, so the returned data
// pointer is never used to release anything.
pub(crate) fn string_data(value: &str) -> *const u8 {
    value.as_ptr()
}

// clone_bytes copies bytes into allocator. `mem` in this compiler has no
// `copy_bytes`, and the copy is required: the reader's buffer belongs to whoever
// called `unmarshal`, while the decoded value must survive on its own.
// [port] Odin returns nil for an empty input and nil on allocation error; Rust
// allocation aborts instead, and an empty `Vec` is the empty case.
pub(crate) fn clone_bytes(bytes: &[u8]) -> Vec<u8> {
    bytes.to_vec()
}

// read_uvarint consumes a LEB128 varint from *r.
pub(crate) fn read_uvarint(r: &mut Reader) -> Result<u64, Error> {
    let mut value: u64 = 0;
    let mut shift: u32 = 0;

    for i in 0..MAX_VARINT_BYTES {
        let b = read_byte(r)?;
        // On the last legal byte only bit 63 can still be set, so anything
        // above 1 overflows u64.
        if i == MAX_VARINT_BYTES - 1 && b > 1 {
            return Err(Error::Invalid_Format_Error);
        }
        value |= (b as u64 & 0x7F) << shift;
        if b & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
    }
    Err(Error::Invalid_Format_Error)
}

// read_svarint consumes a zig-zag varint from *r.
pub(crate) fn read_svarint(r: &mut Reader) -> Result<i64, Error> {
    let raw = read_uvarint(r)?;
    // Reinterpret the low bits as signed, then shift the sign back down. This
    // is the exact inverse of put_svarint without relying on signed overflow.
    Ok((raw >> 1) as i64 ^ -((raw & 1) as i64))
}

// read_bool consumes a single presence byte.
pub(crate) fn read_bool(r: &mut Reader) -> Result<bool, Error> {
    let b = read_byte(r)?;
    Ok(b != 0)
}

// read_raw consumes exactly n bytes and returns them as a subslice of the
// reader's buffer, valid only until the buffer is compacted. Callers that need
// the bytes to outlive the buffer must copy them.
pub(crate) fn read_raw<'a>(r: &mut Reader<'a>, n: isize) -> Result<&'a [u8], Error> {
    if n < 0 {
        return Err(Error::Invalid_Format_Error);
    }
    if r.pos + n > r.data.len() as isize {
        return Err(Error::Unexpected_EOF_Error {
            needed: n,
            have: r.data.len() as isize - r.pos,
        });
    }
    let bytes = &r.data[r.pos as usize..(r.pos + n) as usize];
    r.pos += n;
    Ok(bytes)
}

// read_string consumes a varint-prefixed string, copying it into a.
// [port] Odin reads the length, bounds it by `MAX_COUNT`, then `clone_bytes`
// into the allocator; the `String` here owns an equivalent fresh copy. (The
// allocator parameter is dropped.)
pub(crate) fn read_string(r: &mut Reader) -> Result<String, Error> {
    let length = read_uvarint(r)?;
    if length > MAX_COUNT as u64 {
        return Err(Error::Invalid_Format_Error);
    }
    let bytes = read_raw(r, length as isize)?;
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

// read_count consumes a varint length and validates it against the bytes left in
// the stream, which is what stops a corrupt length from provoking a huge
// allocation.
pub(crate) fn read_count(r: &mut Reader, elem_size: isize) -> Result<isize, Error> {
    let raw = read_uvarint(r)?;
    let bytes_left = remaining(r);
    if elem_size > 0 && raw > (bytes_left / elem_size) as u64 {
        return Err(Error::Unexpected_EOF_Error {
            needed: if raw <= MAX_COUNT as u64 {
                raw as isize
            } else {
                MAX_COUNT
            },
            have: bytes_left,
        });
    }
    if raw > MAX_COUNT as u64 {
        return Err(Error::Invalid_Format_Error);
    }
    Ok(raw as isize)
}

// ---------------------------------------------------------------------------
// [port] raw-block allocation, the `core:mem` shapes the typed encode/decode
// paths need. Odin's allocator layer hands every block's ownership to whoever
// the header names and books each block on the rollback list; a Rust `String`
// / `Vec` cannot express that handoff, so the typed paths allocate process
// blocks directly and the rollback record carries the (size, align) needed to
// free them. The managed `String`/`Vec` forms above remain the `Value` layer's
// shapes, whose blocks are owned by the tree and dropped with it.
// ---------------------------------------------------------------------------

// DEFAULT_ALIGNMENT [port] is `core:mem`'s `2*align_of(rawptr)` on this host —
// the alignment `mem.alloc_bytes` uses when a call site does not name one, and
// so the alignment of every allocator-default block the typed paths make.
pub(crate) const DEFAULT_ALIGNMENT: usize = 16;

// alloc_bytes_block is the raw-block shape of `mem.alloc_bytes`: uninitialized
// process allocation at the given alignment. Odin's allocator returns an error
// result; Rust allocation aborts on failure, and a zero-size block has no
// first element to take (Odin's empty `[]byte` has `nil` data), so the port
// returns nil for one.
pub(crate) fn alloc_bytes_block(size: usize, align: usize) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = std::alloc::Layout::from_size_align(size, align).expect("block layout");
    unsafe { std::alloc::alloc(layout) }
}

// clone_string_block is the raw-block counterpart of `clone_string` for the
// typed destination paths: Odin's allocator clone hands the block's ownership
// into the destination's string header and books it on the rollback list,
// which a managed `String` cannot express. The copy is byte-exact (Odin's
// `string` is a byte sequence; no UTF-8 coercion happens on this path).
pub(crate) fn clone_string_block(value: &[u8]) -> *mut u8 {
    let block = alloc_bytes_block(value.len(), DEFAULT_ALIGNMENT);
    if block.is_null() {
        return block;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(value.as_ptr(), block, value.len());
    }
    block
}

// clone_bytes_block is the raw-block counterpart of `clone_bytes` for the
// typed `.Bytes` path (Odin's `clone_bytes` produces exactly this shape); the
// `Vec` form above serves the managed `Value` tree.
pub(crate) fn clone_bytes_block(bytes: &[u8]) -> *mut u8 {
    let block = alloc_bytes_block(bytes.len(), DEFAULT_ALIGNMENT);
    if block.is_null() {
        return block;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), block, bytes.len());
    }
    block
}
