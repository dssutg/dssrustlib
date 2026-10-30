// Package filepos provides the routines to work with file positions.
// It's useful to make parser error reporting richer and human-readable.

/// LinePosition stores a human-readable position of a file offset.
#[derive(Clone, Debug, PartialEq)]
pub struct LinePosition {
    /// Data offset in bytes (0-based)
    pub byte_offset: isize,
    /// Number of \n-separated line of the offset (1-based)
    pub line_number: isize,
    /// Byte offset inside the line (0-based)
    pub column: isize,
    /// Line content at the offset
    pub line: String,
}

/// byte_offset_to_line_position returns the line number (1-based), column
/// (0-based), and the full line content at the given byte offset in data.
/// If offset is out of range, the function returns the line position of the
/// minimum (if negative) or maximum offset in the provided data. If the
/// provided data is of zero length, the function returns line number and
/// column equal to one, and an empty line.
pub fn byte_offset_to_line_position(data: &[u8], offset: isize) -> LinePosition {
    // Handle edge case when data length is zero.
    if data.is_empty() {
        return LinePosition {
            byte_offset: offset,
            line_number: 1,
            column: 1,
            line: String::new(),
        };
    }

    // Make sure offset stays within the data bounds.
    let off = offset.clamp(0, data.len() as isize - 1);

    // Scan bytes up to offset to count newlines and
    // locate the start of the line.
    let mut line_num = 1;
    let mut line_start = 0usize;
    let mut rest = &data[..off as usize];
    loop {
        // idx is relative to rest
        let idx = match rest.iter().position(|&b| b == b'\n') {
            Some(i) => i,
            None => break,
        };
        line_num += 1;
        line_start += idx + 1;
        rest = &rest[idx + 1..];
    }

    // Column is byte offset minus the start-of-line index.
    let column = off as usize - line_start;

    // Find the end of line (next '\n') after lineStart.
    let line_end = match data[line_start..].iter().position(|&b| b == b'\n') {
        Some(idx) => line_start + idx,
        None => data.len(),
    };

    LinePosition {
        byte_offset: off,
        line_number: line_num,
        column: column as isize,
        // SAFETY-ish: line_start..line_end are always on '\n' or slice bounds,
        // so slices here are valid UTF-8 boundaries when data is UTF-8.
        line: String::from_utf8_lossy(&data[line_start..line_end]).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_data() {
        let p = byte_offset_to_line_position(&[], 5);
        assert_eq!(p.byte_offset, 5, "byte offset preserved");
        assert_eq!(p.line_number, 1, "line number");
        assert_eq!(p.column, 1, "column");
        assert_eq!(p.line, "", "empty line");
    }

    #[test]
    fn test_first_line() {
        let data = b"hello\nworld\nfoo";
        let p = byte_offset_to_line_position(data, 2);
        assert_eq!(p.line_number, 1, "first line");
        assert_eq!(p.column, 2, "column");
        assert_eq!(p.line, "hello", "line content");
    }

    #[test]
    fn test_second_line() {
        let data = b"hello\nworld\nfoo";
        let p = byte_offset_to_line_position(data, 9);
        assert_eq!(p.line_number, 2, "second line");
        assert_eq!(p.column, 3, "column inside second line");
        assert_eq!(p.line, "world", "line content");
    }

    #[test]
    fn test_offset_at_newline() {
        let data = b"ab\ncd";
        let p = byte_offset_to_line_position(data, 2);
        assert_eq!(p.line_number, 1, "newline offset belongs to previous line");
        assert_eq!(p.column, 2, "column");
        assert_eq!(p.line, "ab", "line content");
    }

    #[test]
    fn test_offset_out_of_range() {
        let data = b"ab\ncd";
        let p = byte_offset_to_line_position(data, -10);
        assert_eq!(p.byte_offset, 0, "clamped to zero");

        let p = byte_offset_to_line_position(data, 100);
        assert_eq!(p.byte_offset, 4, "clamped to max");
        assert_eq!(p.line_number, 2, "line number at max");
        assert_eq!(p.column, 1, "column at max");
        assert_eq!(p.line, "cd", "line content at max");
    }

    #[test]
    fn test_last_line_without_newline() {
        let data = b"a\nb";
        let p = byte_offset_to_line_position(data, data.len() as isize - 1);
        assert_eq!(p.line_number, 2, "last line");
        assert_eq!(p.line, "b", "line content");
    }
}
