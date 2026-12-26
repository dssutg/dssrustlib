// All vectors, options, expected outputs and error expectations are kept. Allocator/IO plumbing is adapted to Rust ownership as noted in `lib.rs`.

use super::*;

struct Decode_Case {
    src: &'static [u8],
    options: XML_Decode_Options,
    out: &'static [u8],
    err: Error,
}

fn run_decode_cases(cases: &[Decode_Case]) {
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = decode_xml(c.src, c.options);
        match result {
            Ok(out) => {
                assert!(
                    c.err == Error::None,
                    "{:?} {:?}: expected {:?}, got {:?}",
                    c.src,
                    c.options,
                    c.err,
                    Error::None
                );
                assert!(
                    out == c.out,
                    "{:?} {:?}: expected {:?}, got {:?}",
                    c.src,
                    c.options,
                    c.out,
                    out
                );
            }
            Err(err) => {
                assert!(
                    err == c.err,
                    "{:?} {:?}: expected {:?}, got {:?}",
                    c.src,
                    c.options,
                    c.err,
                    err
                );
            }
        }
        i += 1;
    }
    return;
}

#[test]
fn test_decode_xml_bom() {
    let cases: [Decode_Case; 3] = [
        Decode_Case {
            src: b"a\xef\xbb\xbfb&amp;",
            options: XML_Decode_Options::NONE,
            out: b"a\xef\xbb\xbfb&",
            err: Error::None,
        },
        Decode_Case {
            src: b"\xef\xbb\xbf&lt;",
            options: XML_Decode_Options::NONE,
            out: b"\xef\xbb\xbf<",
            err: Error::None,
        },
        Decode_Case {
            src: b"<![CDATA[a\xef\xbb\xbfb]]>&amp;",
            options: XML_Decode_Options::NONE,
            out: b"a\xef\xbb\xbfb&",
            err: Error::None,
        },
    ];
    run_decode_cases(&cases);
    return;
}

#[test]
fn test_decode_xml_markup() {
    let cases: [Decode_Case; 13] = [
        Decode_Case {
            src: b"x<y",
            options: XML_Decode_Options::NONE,
            out: b"x<y",
            err: Error::None,
        },
        Decode_Case {
            src: b"x<!--c-->",
            options: XML_Decode_Options::NONE,
            out: b"x",
            err: Error::None,
        },
        Decode_Case {
            src: b"x<!--c-->",
            options: XML_Decode_Options::KEEP_COMMENTS,
            out: b"x<!--c-->",
            err: Error::None,
        },
        Decode_Case {
            src: b"a<!---->",
            options: XML_Decode_Options::NONE,
            out: b"a",
            err: Error::None,
        },
        Decode_Case {
            src: b"a<!-- c -->b",
            options: XML_Decode_Options::NONE,
            out: b"ab",
            err: Error::None,
        },
        Decode_Case {
            src: b"a<!-- &bad; -->b",
            options: XML_Decode_Options::NONE,
            out: b"ab",
            err: Error::None,
        },
        Decode_Case {
            src: b"a<!--x",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Comment_Not_Terminated,
        },
        Decode_Case {
            src: b"a<!--\x00-->",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Illegal_NUL_Character,
        },
        Decode_Case {
            src: b"<![CDATA[x&amp;]]>",
            options: XML_Decode_Options::NONE,
            out: b"x&amp;",
            err: Error::None,
        },
        Decode_Case {
            src: b"<![CDATA[x&amp;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::CDATA_Not_Terminated,
        },
        Decode_Case {
            src: b"<![CDATA[<!--c-->]]>",
            options: XML_Decode_Options::NONE,
            out: b"<!--c-->",
            err: Error::None,
        },
        Decode_Case {
            src: b"<![CDATA[a\xffb]]>",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Illegal_UTF_Encoding,
        },
        Decode_Case {
            src: b"a]]>b",
            options: XML_Decode_Options::NONE,
            out: b"a]]>b",
            err: Error::None,
        },
    ];
    run_decode_cases(&cases);
    return;
}

#[test]
fn test_decode_xml_references() {
    let cases: [Decode_Case; 28] = [
        Decode_Case {
            src: b"&lt;&gt;&amp;&apos;&quot;",
            options: XML_Decode_Options::NONE,
            out: b"<>&'\"",
            err: Error::None,
        },
        Decode_Case {
            src: b"&#65;&#x41;&#x4a;&#x4A;",
            options: XML_Decode_Options::NONE,
            out: b"AAJJ",
            err: Error::None,
        },
        Decode_Case {
            src: b"&#9;&#10;&#13;",
            options: XML_Decode_Options::NONE,
            out: b"\t\n\r",
            err: Error::None,
        },
        Decode_Case {
            src: b"&#x10FFFF;&#xFEFF;",
            options: XML_Decode_Options::NONE,
            out: "\u{10ffff}\u{feff}".as_bytes(),
            err: Error::None,
        },
        Decode_Case {
            src: b"a&#13;x",
            options: XML_Decode_Options::NONE,
            out: b"a\rx",
            err: Error::None,
        },
        Decode_Case {
            src: b"Tom & Jerry",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&amp",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"& amp;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#x;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#X41;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#65",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#6a;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#0;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#1;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#xD800;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#xFFFE;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#x110000;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&#99999999999999999999;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
        Decode_Case {
            src: b"&copy;",
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Unknown_Entity,
        },
        Decode_Case {
            src: b"&copy;",
            options: XML_Decode_Options::HTML_ENTITIES,
            out: "\u{00a9}".as_bytes(),
            err: Error::None,
        },
        Decode_Case {
            src: b"&nvlt;",
            options: XML_Decode_Options::HTML_ENTITIES,
            out: "<\u{20d2}".as_bytes(),
            err: Error::None,
        },
        Decode_Case {
            src: b"&nosuch;",
            options: XML_Decode_Options::HTML_ENTITIES,
            out: b"",
            err: Error::Unknown_Entity,
        },
        Decode_Case {
            src: b"&nosuch;&copy;",
            options: XML_Decode_Options::KEEP_UNKNOWN_ENTITIES,
            out: b"&nosuch;&copy;",
            err: Error::None,
        },
        Decode_Case {
            src: "&\u{00e9};".as_bytes(),
            options: XML_Decode_Options::NONE,
            out: b"",
            err: Error::Unknown_Entity,
        },
        Decode_Case {
            src: "&\u{00e9};".as_bytes(),
            options: XML_Decode_Options::KEEP_UNKNOWN_ENTITIES,
            out: "&\u{00e9};".as_bytes(),
            err: Error::None,
        },
        Decode_Case {
            src: b"&\xff;",
            options: XML_Decode_Options::KEEP_UNKNOWN_ENTITIES,
            out: b"",
            err: Error::Invalid_Entity_Encoding,
        },
    ];
    run_decode_cases(&cases);
    return;
}

#[test]
fn test_decode_xml_line_ends() {
    let cases: [Decode_Case; 6] = [
        Decode_Case {
            src: b"a\r&amp;",
            options: XML_Decode_Options::NONE,
            out: b"a\n&",
            err: Error::None,
        },
        Decode_Case {
            src: b"a\r",
            options: XML_Decode_Options::NONE,
            out: b"a\n",
            err: Error::None,
        },
        Decode_Case {
            src: b"a\r\nb\r\r\nc",
            options: XML_Decode_Options::NONE,
            out: b"a\nb\n\nc",
            err: Error::None,
        },
        Decode_Case {
            src: b"a\r<!--c-->\nb",
            options: XML_Decode_Options::NONE,
            out: b"a\n\nb",
            err: Error::None,
        },
        Decode_Case {
            src: b"<![CDATA[a\r\nb]]>",
            options: XML_Decode_Options::NONE,
            out: b"a\nb",
            err: Error::None,
        },
        Decode_Case {
            src: "a\u{0085}b\u{2028}c".as_bytes(),
            options: XML_Decode_Options::NONE,
            out: "a\u{0085}b\u{2028}c".as_bytes(),
            err: Error::None,
        },
    ];
    run_decode_cases(&cases);
    return;
}

#[test]
fn test_decode_xml_whitespace() {
    let cases: [Decode_Case; 10] = [
        Decode_Case {
            src: b"  a\t\nb  ",
            options: XML_Decode_Options::NORMALIZE_ATTRIBUTE,
            out: b"  a  b  ",
            err: Error::None,
        },
        Decode_Case {
            src: b"a\r\nb\rc",
            options: XML_Decode_Options::NORMALIZE_ATTRIBUTE,
            out: b"a b c",
            err: Error::None,
        },
        Decode_Case {
            src: b"a&#32; b",
            options: XML_Decode_Options::NORMALIZE_ATTRIBUTE,
            out: b"a  b",
            err: Error::None,
        },
        Decode_Case {
            src: b"a&#10;&#9;b",
            options: XML_Decode_Options::NORMALIZE_ATTRIBUTE,
            out: b"a\n\tb",
            err: Error::None,
        },
        Decode_Case {
            src: b"  a\t\nb  ",
            options: XML_Decode_Options::COLLAPSE_WHITESPACE,
            out: b"a b",
            err: Error::None,
        },
        Decode_Case {
            src: b"a&#32; b",
            options: XML_Decode_Options::COLLAPSE_WHITESPACE,
            out: b"a b",
            err: Error::None,
        },
        Decode_Case {
            src: b"&#32;a&#32;",
            options: XML_Decode_Options::COLLAPSE_WHITESPACE,
            out: b"a",
            err: Error::None,
        },
        Decode_Case {
            src: b"a &#10; b",
            options: XML_Decode_Options::COLLAPSE_WHITESPACE,
            out: b"a \n b",
            err: Error::None,
        },
        Decode_Case {
            src: b" \t\n ",
            options: XML_Decode_Options::COLLAPSE_WHITESPACE,
            out: b"",
            err: Error::None,
        },
        Decode_Case {
            src: b"a\t b",
            options: XML_Decode_Options::NONE,
            out: b"a\t b",
            err: Error::None,
        },
    ];
    run_decode_cases(&cases);
    return;
}

#[test]
fn test_decode_xml_in_place() {
    let inputs: [&[u8]; 10] = [
        b"",
        b"abc",
        b"a&amp;b",
        b"a&#x1F600;b",
        b"<![CDATA[x]]>&lt;<!--c-->y",
        b"a\r\nb\rc",
        b"  a\t\nb  &#32; ",
        b"&nvlt;&copy;",
        b"x&#13;\r\n",
        b"&bad;",
    ];
    let option_sets: [XML_Decode_Options; 7] = [
        XML_Decode_Options::NONE,
        XML_Decode_Options::KEEP_COMMENTS,
        XML_Decode_Options::NORMALIZE_ATTRIBUTE,
        XML_Decode_Options::COLLAPSE_WHITESPACE,
        XML_Decode_Options::HTML_ENTITIES,
        XML_Decode_Options::COLLAPSE_WHITESPACE
            .with(XML_Decode_Option::HTML_Entities)
            .with(XML_Decode_Option::Keep_Comments),
        XML_Decode_Options::KEEP_UNKNOWN_ENTITIES,
    ];

    let mut input_idx: usize = 0;
    while input_idx < inputs.len() {
        let src = inputs[input_idx];
        let mut option_idx: usize = 0;
        while option_idx < option_sets.len() {
            let options = option_sets[option_idx];
            let want = decode_xml(src, options);

            let mut buf_vec: Vec<u8> = Vec::with_capacity(src.len());
            buf_vec.extend_from_slice(src);
            let base_ptr: *const u8 = buf_vec.as_ptr();
            let outcome = decode_xml_in_place(&mut buf_vec, options);

            match want {
                Ok(want_out) => match outcome.0 {
                    Ok(got_out) => {
                        assert!(
                            outcome.1 == 0,
                            "{:?} {:?}: expected offset 0, got {}",
                            src,
                            options,
                            outcome.1
                        );
                        assert!(
                            got_out == &want_out[..],
                            "{:?} {:?}: expected {:?}, got {:?}",
                            src,
                            options,
                            want_out,
                            got_out
                        );
                        if !got_out.is_empty() {
                            assert!(
                                got_out.as_ptr() == base_ptr,
                                "{:?} {:?}: not decoded in place",
                                src,
                                options
                            );
                        }
                    }
                    Err(err) => {
                        panic!(
                            "{:?} {:?}: expected {:?}, got {:?}",
                            src,
                            options,
                            Error::None,
                            err
                        );
                    }
                },
                Err(want_err) => {
                    match outcome.0 {
                        Err(got_err) => {
                            assert!(
                                got_err == want_err,
                                "{:?} {:?}: expected {:?}, got {:?}",
                                src,
                                options,
                                want_err,
                                got_err
                            );
                        }
                        Ok(_) => {
                            panic!("{:?} {:?}: expected {:?}, got ok", src, options, want_err);
                        }
                    }
                    assert!(
                        buf_vec == src,
                        "{:?} {:?}: buffer changed on error: {:?}",
                        src,
                        options,
                        buf_vec
                    );
                }
            }
            option_idx += 1;
        }
        input_idx += 1;
    }

    let mut grow_vec: Vec<u8> = Vec::with_capacity(7);
    grow_vec.extend_from_slice(b"a&nGt;b");
    let grow_outcome = decode_xml_in_place(&mut grow_vec, XML_Decode_Options::HTML_ENTITIES);
    match grow_outcome.0 {
        Err(err) => {
            assert!(
                err == Error::Buffer_Too_Small,
                "grow: expected Buffer_Too_Small, got {:?}",
                err
            );
        }
        Ok(_) => panic!("grow: expected Buffer_Too_Small, got ok"),
    }
    assert!(grow_outcome.1 == 1, "grow offset: got {}", grow_outcome.1);
    assert!(grow_vec == b"a&nGt;b", "grow buffer was changed");

    let grown = decode_xml(b"a&nGt;b", XML_Decode_Options::HTML_ENTITIES);
    match grown {
        Ok(out) => {
            assert!(
                out == "a\u{226b}\u{20d2}b".as_bytes(),
                "grown: got {:?}",
                out
            );
        }
        Err(err) => panic!("grown: expected ok, got {:?}", err),
    }

    let mut bad_vec: Vec<u8> = Vec::with_capacity(12);
    bad_vec.extend_from_slice(b"a&amp;b&bad;");
    let bad_outcome = decode_xml_in_place(&mut bad_vec, XML_Decode_Options::NONE);
    match bad_outcome.0 {
        Err(err) => {
            assert!(
                err == Error::Unknown_Entity,
                "bad: expected Unknown_Entity, got {:?}",
                err
            );
        }
        Ok(_) => panic!("bad: expected Unknown_Entity, got ok"),
    }
    assert!(bad_outcome.1 == 7, "bad offset: got {}", bad_outcome.1);
    assert!(bad_vec == b"a&amp;b&bad;", "bad buffer was changed");
    return;
}

#[test]
fn test_named_entity_iso_code_points() {
    struct Name_Case {
        name: &'static [u8],
        decoded: i32,
    }
    let cases: [Name_Case; 4] = [
        Name_Case {
            name: b"lowast",
            decoded: 0x2217,
        },
        Name_Case {
            name: b"blank",
            decoded: 0x2423,
        },
        Name_Case {
            name: b"Aring",
            decoded: 0x00C5,
        },
        Name_Case {
            name: b"angst",
            decoded: 0x00C5,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let named = named_xml_entity_to_rune(c.name);
        let decoded = named.0;
        let count = named.1;
        let ok = named.2;
        assert!(
            ok && count == 1 && decoded[0] == c.decoded,
            "{:?}: expected U+{:04X}, got {:?} ({}, {})",
            c.name,
            c.decoded,
            decoded,
            count,
            ok
        );
        i += 1;
    }
    return;
}

fn contains_byte(s: &[u8], needle: u8) -> bool {
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == needle {
            return true;
        }
        i += 1;
    }
    return false;
}

#[test]
fn test_unescape_html() {
    struct Unescape_Case {
        src: &'static [u8],
        out: &'static [u8],
    }
    let cases: [Unescape_Case; 47] = [
        Unescape_Case {
            src: b"plain",
            out: b"plain",
        },
        Unescape_Case {
            src: b"a&",
            out: b"a&",
        },
        Unescape_Case {
            src: b"&",
            out: b"&",
        },
        Unescape_Case {
            src: b"&&amp;",
            out: b"&&",
        },
        Unescape_Case {
            src: b"AT&T rocks",
            out: b"AT&T rocks",
        },
        Unescape_Case {
            src: b"a&b",
            out: b"a&b",
        },
        Unescape_Case {
            src: b"&;",
            out: b"&;",
        },
        Unescape_Case {
            src: b"&#",
            out: b"&#",
        },
        Unescape_Case {
            src: b"&#;x",
            out: b"&#;x",
        },
        Unescape_Case {
            src: b"&#x",
            out: b"&#x",
        },
        Unescape_Case {
            src: b"&#x;",
            out: b"&#x;",
        },
        Unescape_Case {
            src: b"&#xg;",
            out: b"&#xg;",
        },
        Unescape_Case {
            src: b"&#1",
            out: b"\x01",
        },
        Unescape_Case {
            src: b"&#65",
            out: b"A",
        },
        Unescape_Case {
            src: b"&#65;x",
            out: b"Ax",
        },
        Unescape_Case {
            src: b"&#65x",
            out: b"Ax",
        },
        Unescape_Case {
            src: b"&#x41;",
            out: b"A",
        },
        Unescape_Case {
            src: b"&#X41;",
            out: b"A",
        },
        Unescape_Case {
            src: b"&#x41g",
            out: b"Ag",
        },
        Unescape_Case {
            src: b"&#0;",
            out: "\u{fffd}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#xd800;",
            out: "\u{fffd}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#x10ffff;",
            out: "\u{10ffff}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#x110000;",
            out: "\u{fffd}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#4294967361;",
            out: "\u{fffd}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#00000000065;",
            out: b"A",
        },
        Unescape_Case {
            src: b"&#x80;",
            out: "\u{20ac}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#x81;",
            out: "\u{0081}".as_bytes(),
        },
        Unescape_Case {
            src: b"&#150;",
            out: "\u{2013}".as_bytes(),
        },
        Unescape_Case {
            src: b"&Alpha;",
            out: "\u{0391}".as_bytes(),
        },
        Unescape_Case {
            src: b"&Alpha",
            out: b"&Alpha",
        },
        Unescape_Case {
            src: b"&Alphax",
            out: b"&Alphax",
        },
        Unescape_Case {
            src: b"&notin;",
            out: "\u{2209}".as_bytes(),
        },
        Unescape_Case {
            src: b"&notit;",
            out: "\u{00ac}it;".as_bytes(),
        },
        Unescape_Case {
            src: b"&amp",
            out: b"&",
        },
        Unescape_Case {
            src: b"&amp;",
            out: b"&",
        },
        Unescape_Case {
            src: b"&ampx",
            out: b"&x",
        },
        Unescape_Case {
            src: b"&AMP;&COPY",
            out: "&\u{00a9}".as_bytes(),
        },
        Unescape_Case {
            src: b"&apos;",
            out: b"'",
        },
        Unescape_Case {
            src: b"&apos",
            out: b"&apos",
        },
        Unescape_Case {
            src: b"&TRADE;",
            out: "\u{2122}".as_bytes(),
        },
        Unescape_Case {
            src: b"&TRADE",
            out: b"&TRADE",
        },
        Unescape_Case {
            src: b"&frac34;",
            out: "\u{00be}".as_bytes(),
        },
        Unescape_Case {
            src: b"&frac345",
            out: "\u{00be}5".as_bytes(),
        },
        Unescape_Case {
            src: b"&copy2024",
            out: "\u{00a9}2024".as_bytes(),
        },
        Unescape_Case {
            src: b"&nGt;",
            out: "\u{226b}\u{20d2}".as_bytes(),
        },
        Unescape_Case {
            src: b"&Agr;",
            out: b"&Agr;",
        },
        Unescape_Case {
            src: b"&lowast;",
            out: "\u{2217}".as_bytes(),
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = unescape_html(c.src);
        let out = result.0;
        let allocated = result.1;
        assert!(
            out == c.out,
            "{:?}: expected {:?}, got {:?}",
            c.src,
            c.out,
            out
        );
        assert!(
            allocated == contains_byte(c.src, b'&'),
            "{:?}: allocated = {}",
            c.src,
            allocated
        );
        i += 1;
    }
    return;
}

#[test]
fn test_percent_encode() {
    struct Encode_Case {
        src: &'static [u8],
        out: &'static [u8],
    }
    let cases: [Encode_Case; 8] = [
        Encode_Case { src: b"", out: b"" },
        Encode_Case {
            src: b"azAZ09-._~",
            out: b"azAZ09-._~",
        },
        Encode_Case {
            src: b"a b",
            out: b"a%20b",
        },
        Encode_Case {
            src: b"%",
            out: b"%25",
        },
        Encode_Case {
            src: b"+",
            out: b"%2B",
        },
        Encode_Case {
            src: b":/?#[]@!$&'()*,;=",
            out: b"%3A%2F%3F%23%5B%5D%40%21%24%26%27%28%29%2A%2C%3B%3D",
        },
        Encode_Case {
            src: "\u{00fc}".as_bytes(),
            out: b"%C3%BC",
        },
        Encode_Case {
            src: b"\xff\x00",
            out: b"%FF%00",
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = percent_encode(c.src);
        let out = result.0;
        let allocated = result.1;
        assert!(
            out == c.out,
            "{:?}: expected {:?}, got {:?}",
            c.src,
            c.out,
            out
        );
        assert!(
            allocated == (c.src != c.out),
            "{:?}: allocated = {}",
            c.src,
            allocated
        );
        i += 1;
    }
    return;
}

#[test]
fn test_percent_decode() {
    struct Decode_Percent_Case {
        src: &'static [u8],
        out: &'static [u8],
        err: Option<Error>,
    }
    let cases: [Decode_Percent_Case; 12] = [
        Decode_Percent_Case {
            src: b"",
            out: b"",
            err: None,
        },
        Decode_Percent_Case {
            src: b"plain+text",
            out: b"plain+text",
            err: None,
        },
        Decode_Percent_Case {
            src: b"a%20b",
            out: b"a b",
            err: None,
        },
        Decode_Percent_Case {
            src: b"%c3%bc%C3%BC",
            out: "\u{00fc}\u{00fc}".as_bytes(),
            err: None,
        },
        Decode_Percent_Case {
            src: b"%25%32%35",
            out: b"%25",
            err: None,
        },
        Decode_Percent_Case {
            src: b"%FF%00",
            out: b"\xff\x00",
            err: None,
        },
        Decode_Percent_Case {
            src: b"%",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
        Decode_Percent_Case {
            src: b"a%2",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
        Decode_Percent_Case {
            src: b"%%",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
        Decode_Percent_Case {
            src: b"%zz",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
        Decode_Percent_Case {
            src: b"%0x41",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
        Decode_Percent_Case {
            src: b"%+1",
            out: b"",
            err: Some(Error::Invalid_Entity_Encoding),
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = percent_decode(c.src);
        match result {
            Ok(pair) => {
                let out = pair.0;
                let allocated = pair.1;
                assert!(c.err.is_none(), "{:?}: expected {:?}, got ok", c.src, c.err);
                assert!(
                    out == c.out,
                    "{:?}: expected {:?}, got {:?}",
                    c.src,
                    c.out,
                    out
                );
                assert!(
                    allocated == (c.src != c.out),
                    "{:?}: allocated = {}",
                    c.src,
                    allocated
                );
            }
            Err(err) => {
                let mut expected_error: Error = Error::None;
                let mut has_expected_error: bool = false;
                if let Some(value) = c.err {
                    expected_error = value;
                    has_expected_error = true;
                }
                assert!(
                    has_expected_error,
                    "{:?}: expected ok, got {:?}",
                    c.src, err
                );
                assert!(
                    err == expected_error,
                    "{:?}: expected {:?}, got {:?}",
                    c.src,
                    expected_error,
                    err
                );
                assert!(
                    c.out.is_empty(),
                    "{:?}: malformed vector expected empty output",
                    c.src
                );
            }
        }
        i += 1;
    }
    return;
}

#[test]
fn test_escape_html() {
    struct Escape_Case {
        src: &'static [u8],
        out: &'static [u8],
    }
    let cases: [Escape_Case; 10] = [
        Escape_Case { src: b"", out: b"" },
        Escape_Case {
            src: b"plain text",
            out: b"plain text",
        },
        Escape_Case {
            src: b"&",
            out: b"&amp;",
        },
        Escape_Case {
            src: b"'",
            out: b"&#39;",
        },
        Escape_Case {
            src: b"<",
            out: b"&lt;",
        },
        Escape_Case {
            src: b">",
            out: b"&gt;",
        },
        Escape_Case {
            src: b"\"",
            out: b"&#34;",
        },
        Escape_Case {
            src: b"&amp;",
            out: b"&amp;amp;",
        },
        Escape_Case {
            src: b"<a href=\"x\">Tom & Jerry's</a>",
            out: b"&lt;a href=&#34;x&#34;&gt;Tom &amp; Jerry&#39;s&lt;/a&gt;",
        },
        Escape_Case {
            src: b"\xc3\xa9\xff\x00",
            out: b"\xc3\xa9\xff\x00",
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = escape_html(c.src);
        let out = result.0;
        let allocated = result.1;
        assert!(
            out == c.out,
            "{:?}: expected {:?}, got {:?}",
            c.src,
            c.out,
            out
        );
        assert!(
            allocated == (c.src != c.out),
            "{:?}: allocated = {}",
            c.src,
            allocated
        );

        let back_result = unescape_html(&out);
        let back = back_result.0;
        assert!(back == c.src, "{:?}: round trip gave {:?}", c.src, back);
        i += 1;
    }
    return;
}

#[test]
fn test_unescape_entity() {
    struct Entity_Case {
        src: &'static [u8],
        out: &'static [u8],
        consumed: usize,
    }
    let cases: [Entity_Case; 17] = [
        Entity_Case {
            src: b"",
            out: b"",
            consumed: 0,
        },
        Entity_Case {
            src: b"x&amp;",
            out: b"",
            consumed: 0,
        },
        Entity_Case {
            src: b"&",
            out: b"&",
            consumed: 1,
        },
        Entity_Case {
            src: b"& x",
            out: b"&",
            consumed: 1,
        },
        Entity_Case {
            src: b"&#;",
            out: b"&",
            consumed: 1,
        },
        Entity_Case {
            src: b"&#x;",
            out: b"&",
            consumed: 1,
        },
        Entity_Case {
            src: b"&nosuch;",
            out: b"&",
            consumed: 1,
        },
        Entity_Case {
            src: b"&amp;rest",
            out: b"&",
            consumed: 5,
        },
        Entity_Case {
            src: b"&amp rest",
            out: b"&",
            consumed: 4,
        },
        Entity_Case {
            src: b"&#65;x",
            out: b"A",
            consumed: 5,
        },
        Entity_Case {
            src: b"&#65x",
            out: b"A",
            consumed: 4,
        },
        Entity_Case {
            src: b"&#x41;",
            out: b"A",
            consumed: 6,
        },
        Entity_Case {
            src: b"&#x10ffff;",
            out: "\u{10ffff}".as_bytes(),
            consumed: 10,
        },
        Entity_Case {
            src: b"&#0;",
            out: "\u{fffd}".as_bytes(),
            consumed: 4,
        },
        Entity_Case {
            src: b"&#x80;",
            out: "\u{20ac}".as_bytes(),
            consumed: 6,
        },
        Entity_Case {
            src: b"&notit;",
            out: "\u{00ac}".as_bytes(),
            consumed: 4,
        },
        Entity_Case {
            src: b"&nGt;",
            out: "\u{226b}\u{20d2}".as_bytes(),
            consumed: 5,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = unescape_entity(c.src);
        let b = result.0;
        let w = result.1;
        let j = result.2;
        assert!(
            &b[..w] == c.out && j == c.consumed,
            "{:?}: expected {:?} and {} consumed, got {:?} and {}",
            c.src,
            c.out,
            c.consumed,
            &b[..w],
            j
        );
        i += 1;
    }
    return;
}

#[test]
fn test_xml_decode_entity() {
    struct Rune_Case {
        src: &'static [u8],
        runes: [i32; 2],
        count: usize,
        ok: bool,
    }
    let cases: [Rune_Case; 17] = [
        Rune_Case {
            src: b"amp",
            runes: [b'&' as i32, 0],
            count: 1,
            ok: true,
        },
        Rune_Case {
            src: b"#65",
            runes: [b'A' as i32, 0],
            count: 1,
            ok: true,
        },
        Rune_Case {
            src: b"#x41",
            runes: [b'A' as i32, 0],
            count: 1,
            ok: true,
        },
        Rune_Case {
            src: b"#9",
            runes: [b'\t' as i32, 0],
            count: 1,
            ok: true,
        },
        Rune_Case {
            src: b"#x10FFFF",
            runes: [0x10FFFF, 0],
            count: 1,
            ok: true,
        },
        Rune_Case {
            src: b"nGt",
            runes: [0x226B, 0x20D2],
            count: 2,
            ok: true,
        },
        Rune_Case {
            src: b"",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#x",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#6a",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#xg",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#0",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#xD800",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#xFFFE",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#x110000",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"#99999999999999999999",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
        Rune_Case {
            src: b"nosuch",
            runes: [0, 0],
            count: 0,
            ok: false,
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        let result = xml_decode_entity(c.src);
        let runes = result.0;
        let count = result.1;
        let ok = result.2;
        assert!(
            ok == c.ok,
            "{:?}: expected ok = {}, got {}",
            c.src,
            c.ok,
            ok
        );
        if ok && c.ok {
            let mut second_matches: bool = true;
            if count >= 2 {
                second_matches = runes[1] == c.runes[1];
            }
            assert!(
                count == c.count && runes[0] == c.runes[0] && second_matches,
                "{:?}: expected {:?} {}, got {:?} {}",
                c.src,
                c.runes,
                c.count,
                runes,
                count
            );
        }
        i += 1;
    }
    return;
}

#[test]
fn test_decode_xml_sb() {
    let mut builder: Vec<u8> = Vec::new();
    let written = write_string(&mut builder, b"pre:");
    assert!(written == 4, "write_string wrote {}", written);

    {
        let result = decode_xml_sb(
            &mut builder,
            b"a&amp;b<![CDATA[&lt;]]>",
            XML_Decode_Options::NONE,
        );
        match result {
            Ok(decoded) => {
                assert!(decoded == b"a&b&lt;", "expected a&b&lt;, got {:?}", decoded);
            }
            Err(err) => panic!("expected ok, got {:?}", err),
        }
    }
    assert!(builder == b"pre:a&b&lt;", "builder contents: {:?}", builder);

    {
        let result = decode_xml_sb(&mut builder, b"", XML_Decode_Options::NONE);
        match result {
            Ok(empty) => {
                assert!(empty == b"", "expected empty, got {:?}", empty);
            }
            Err(err) => panic!("expected ok, got {:?}", err),
        }
    }
    assert!(
        builder == b"pre:a&b&lt;",
        "builder contents after empty: {:?}",
        builder
    );

    {
        let result = decode_xml_sb(&mut builder, b"&copy;", XML_Decode_Options::HTML_ENTITIES);
        match result {
            Ok(html) => {
                assert!(
                    html == "\u{00a9}".as_bytes(),
                    "expected copyright sign, got {:?}",
                    html
                );
            }
            Err(err) => panic!("expected ok, got {:?}", err),
        }
    }
    assert!(
        builder == "pre:a&b&lt;\u{00a9}".as_bytes(),
        "builder contents after html: {:?}",
        builder
    );

    let result = decode_xml_sb(&mut builder, b"x&bad;", XML_Decode_Options::NONE);
    match result {
        Ok(_) => panic!("expected Unknown_Entity, got ok"),
        Err(err) => {
            assert!(
                err == Error::Unknown_Entity,
                "expected Unknown_Entity, got {:?}",
                err
            );
        }
    }
    return;
}

#[test]
fn test_advance_tokenizer() {
    let src = b"a\xc3\xa9\x00";
    let mut t = Tokenizer {
        r: 0,
        w: 0,
        src,
        offset: 0,
        read_offset: 0,
    };
    let err1 = advance(&mut t);
    assert!(err1 == Error::None, "first advance: {:?}", err1);
    assert!(t.r == b'a' as i32, "first rune: {}", t.r);
    assert!(t.offset == 0 && t.w == 1, "first position");
    let err2 = advance(&mut t);
    assert!(err2 == Error::None, "second advance: {:?}", err2);
    assert!(t.r == 0x00E9, "second rune: {}", t.r);
    assert!(t.offset == 1 && t.w == 2, "second position");
    let err3 = advance(&mut t);
    assert!(
        err3 == Error::Illegal_NUL_Character,
        "NUL: expected Illegal_NUL_Character, got {:?}",
        err3
    );
    assert!(t.offset == 3 && t.r == 0, "NUL position");
    return;
}
