// UUID formatting and writing.

use crate::common::EXPECTED_LENGTH;
use crate::io;
use crate::Identifier;

/// Writes a UUID in the 8-4-4-4-12 format to a writer.
/// Keeps writing until all 36 bytes are written and returns [`io::Error::Short_Write`] if the stream stops accepting bytes without an error. Any error reported by the writer is returned unchanged.
pub fn write(writer: &mut dyn io::Writer, id: Identifier) -> Result<(), io::Error> {
    let text = format(id);
    return io::write_full(writer, &text[..]);
}

/// Writes a UUID in the 8-4-4-4-12 format with one writer call and no error checking.
pub fn unsafe_write(writer: &mut dyn io::Writer, id: Identifier) {
    let text = format(id);
    let _ = writer.write(&text[..]);
    return;
}

/// Converts a UUID to a string in the 8-4-4-4-12 format, allocating the result.
pub fn to_string_allocated(id: Identifier) -> String {
    let text = format(id);
    let mut result = String::with_capacity(EXPECTED_LENGTH);
    let mut i: usize = 0;
    while i < EXPECTED_LENGTH {
        result.push(text[i] as char);
        i += 1;
    }
    return result;
}

/// Converts a UUID to a string in the 8-4-4-4-12 format, storing the result in `buffer`.
/// The buffer must be at least [`EXPECTED_LENGTH`] bytes large. The returned string borrows from the buffer.
pub fn to_string_buffer(id: Identifier, buffer: &mut [u8]) -> &str {
    assert!(
        buffer.len() >= EXPECTED_LENGTH,
        "The buffer provided is not at least 36 bytes large."
    );
    let text = format(id);
    let mut i: usize = 0;
    while i < EXPECTED_LENGTH {
        buffer[i] = text[i];
        i += 1;
    }
    return match std::str::from_utf8(&buffer[..EXPECTED_LENGTH]) {
        Ok(value) => value,
        Err(_) => panic!("uuid: formatted UUID is not valid UTF-8"),
    };
}

/// Converts a UUID to an owned string in the 8-4-4-4-12 format.
/// Use [`to_string_buffer`] to format into a caller-provided buffer.
pub fn to_string(id: Identifier) -> String {
    return to_string_allocated(id);
}

// format encodes an identifier into the 36-byte 8-4-4-4-12 textual form.
fn format(id: Identifier) -> [u8; EXPECTED_LENGTH] {
    let digits = b"0123456789abcdef";
    let mut text = [0u8; EXPECTED_LENGTH];
    let mut i: usize = 0;
    let mut index: usize = 0;
    while index < 16 {
        if index == 4 || index == 6 || index == 8 || index == 10 {
            text[i] = b'-';
            i += 1;
        }
        let octet = id[index];
        text[i] = digits[(octet >> 4) as usize];
        text[i + 1] = digits[(octet & 0x0F) as usize];
        i += 2;
        index += 1;
    }
    return text;
}
