use tinyjson::stream::RuneSource;
use tinyjson::utf8::{Rune, REPLACEMENT_RUNE};
fn runes(data: &[u8], replacement: bool) -> Vec<Rune> {
    let mut src = RuneSource::new(data);
    src.set_replacement(replacement);
    let mut out = Vec::new();
    loop {
        let r = src.getrune();
        if r == Rune::Eof {
            break;
        }
        out.push(r);
    }
    out
}

#[test]
fn simple_decode() {
    let rs = runes("héllo\n".as_bytes(), false);
    assert_eq!(
        rs,
        vec![
            Rune::Ch('h'),
            Rune::Ch('é'),
            Rune::Ch('l'),
            Rune::Ch('l'),
            Rune::Ch('o'),
            Rune::Ch('\n')
        ]
    );
}

#[test]
fn crlf_counts_one_line_break() {
    let mut src = RuneSource::new("a\r\nb".as_bytes());
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('\n'));
    assert_eq!(src.getrune(), Rune::Ch('b'));
    assert_eq!(src.lineno(), 1);
    assert_eq!(src.colno(), 1);
}

#[test]
fn broken_sequence_is_replaced_and_resynced() {
    // "À" lead byte followed by 'A' (not a continuation byte): the 'A'
    // must be replayed after the replacement rune.
    let rs = runes(&[0xc2, b'A'], true);
    assert_eq!(rs, vec![Rune::Ch(REPLACEMENT_RUNE), Rune::Ch('A')]);
    // without replacement the byte after the lead byte is consumed
    assert_eq!(runes(&[0xc2, b'A'], false), vec![Rune::Bad]);
}

#[test]
fn eof_inside_sequence() {
    let rs = runes(&[0xe5, 0x80], true);
    // the trailing continuation byte is replayed after the replacement
    assert_eq!(
        rs,
        vec![Rune::Ch(REPLACEMENT_RUNE), Rune::Ch(REPLACEMENT_RUNE)]
    );
}

#[test]
fn surrogate_encoding_is_a_replacement() {
    // CESU-8 encoding of U+D800: decodes to the surrogate half which is
    // not a valid rune, so the whole sequence is broken.
    let rs = runes(&[0xed, 0xa0, 0x80], true);
    assert_eq!(
        rs,
        vec![
            Rune::Ch(REPLACEMENT_RUNE),
            Rune::Ch(REPLACEMENT_RUNE),
            Rune::Ch(REPLACEMENT_RUNE)
        ]
    );
    assert_eq!(runes(&[0xed, 0xa0, 0x80], false), vec![Rune::Bad]);
}

#[test]
fn bare_carriage_return_breaks_the_line() {
    // a lone \r is a line break: the rune after it is given back
    let mut src = RuneSource::new("a\rb".as_bytes());
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('\n'));
    assert_eq!(src.getrune(), Rune::Ch('b'));
    assert_eq!(src.lineno(), 1);
    assert_eq!(src.colno(), 1);

    // a lone \r at the end of the input: canceling the end of input is
    // ignored
    let mut src = RuneSource::new("a\r".as_bytes());
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('\n'));
    assert_eq!(src.getrune(), Rune::Eof);
}

#[test]
fn other_unicode_newlines_break_the_line() {
    for newlines in [
        '\u{0085}', // NEL
        '\u{2028}', // LS
        '\u{2029}', // PS
        '\u{000B}', // VT
        '\u{000C}', // FF
    ] {
        let text: String = format!("a{}b", newlines);
        let mut src = RuneSource::new(text.as_bytes());
        assert_eq!(src.getrune(), Rune::Ch('a'));
        assert_eq!(src.getrune(), Rune::Ch('\n'));
        assert_eq!(src.getrune(), Rune::Ch('b'));
        assert_eq!(src.lineno(), 1);
    }
}

#[test]
fn carriage_return_before_another_newline_counts_twice() {
    // \r followed by VT: the \r break is counted now and the VT break
    // when its rune is read again
    let mut src = RuneSource::new("a\r\u{000B}b".as_bytes());
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('\n'));
    assert_eq!(src.getrune(), Rune::Ch('\n'));
    assert_eq!(src.getrune(), Rune::Ch('b'));
    assert_eq!(src.lineno(), 2);
}

#[test]
fn broken_rune_after_carriage_return() {
    // a broken sequence right after \r yields a bad rune (counting is
    // suspended); the replacement mode is off here, which is what makes
    // the reader return `Rune::Bad` at all
    let data = [0x0d_u8, 0xc2, b'A'];
    let mut src = RuneSource::new(&data[..]);
    assert_eq!(src.getrune(), Rune::Bad);
    let mut src = RuneSource::new(&data[..]);
    src.set_replacement(true);
    assert_eq!(src.getrune(), Rune::Ch('\n'));
}

#[test]
fn eof_increments_the_column_counter() {
    let mut src = RuneSource::new("ab".as_bytes());
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('b'));
    assert_eq!(src.colno(), 2);
    assert_eq!(src.getrune(), Rune::Eof);
    assert_eq!(src.colno(), 3); // the eof rune counts as a column too
}

#[test]
fn only_one_rune_can_be_canceled() {
    let mut src = RuneSource::new("abc".as_bytes());
    let r = src.getrune();
    src.ungetrune(r);
    assert_eq!(src.getrune(), Rune::Ch('a'));
    assert_eq!(src.getrune(), Rune::Ch('b'));
    src.ungetrune(Rune::Eof); // ignored
    assert_eq!(src.getrune(), Rune::Ch('c'));
}
