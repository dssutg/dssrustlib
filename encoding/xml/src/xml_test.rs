use crate::entity::{self, XML_Decode_Options};
use crate::*;
use std::format;
use std::string::String;
use std::vec::Vec;

struct Silent;

impl Error_Handler for Silent {
    fn handle(&mut self, _pos: Pos, _msg: &str) {
        return;
    }
}

struct Remember_Pos {
    last: Pos,
}

impl Error_Handler for Remember_Pos {
    fn handle(&mut self, pos: Pos, _msg: &str) {
        self.last = pos;
        return;
    }
}

struct Remember_Message {
    last: Pos,
    messages: Vec<String>,
}

impl Error_Handler for Remember_Message {
    fn handle(&mut self, pos: Pos, msg: &str) {
        self.last = pos;
        self.messages.push(String::from(msg));
        return;
    }
}

fn make_options(flags: &[Option_Flag], expected_doctype: &str) -> Options {
    return Options {
        flags: Option_Flags::new(flags),
        expected_doctype: expected_doctype.to_string(),
    };
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    let mut i = 0usize;
    while i < bytes.len() {
        crc ^= bytes[i] as u32;
        let mut k = 0usize;
        while k < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
            k += 1;
        }
        i += 1;
    }
    return !crc;
}

fn asset_path(filename: &str) -> String {
    return format!("{}/testdata/{}", env!("CARGO_MANIFEST_DIR"), filename);
}

const UTF8_XML: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE 恥ずべきフクロウ>\n<恥ずべきフクロウ 올빼미_id=\"Foozle&#32;Barzle\">\n<부끄러운:barzle>\n\t<name foo:bar=\"birmese\">ရှက်စရာ ဇီးကွက်</name>\n\t<nickname>Owl of Shame</nickname>\n\t<data>More CDATA <![CDATA[<greeting>Hello, world!</greeting><![CDATA] <$]]> Nonsense.</data>\n</부끄러운:barzle>\n</恥ずべきフクロウ>\n";

const ENTITIES_HTML: &str = "<html>\n\t<head>\n\t\t<title>Entity Reference Test</title>\n\t\t<style>\n\t\t\tbody {\n\t\t\t\tbackground: #000; color: #eee;\n\t\t\t\twidth: 40%;\n\t\t\t\tmargin-left:  auto;\n\t\t\t\tmargin-right: auto;\n\t\t\t\tfont-size: 14pt;\n\t\t\t}\n\t\t</style>\n\t</head>\n\t<body>\n\t\t<h1>Entity Reference Test</h1>\n\t\t<div id=\"test_cdata_in_comment\" foo=\"\">\n\t\t\tFoozle]!&#32;&copy;&#x20;<!-- <![CDATA[&#32;&reg;&#x20;]]> -->42&amp;;1234&amp;\n\t\t</div>\n\t\t<!-- foo attribute should be empty but present -->\n\t\t<!-- EXPECTED: Foozle]! © 42&;1234& -->\n\t\t<div id=\"test_cdata_unwrap_and_passthrough\">\n\t\t\tFoozle]!&#32;&copy;&#x20;<![CDATA[BOX&#32;&reg;&#x20;/BOX]]>42&amp;;1234&amp;\n\t\t</div>\n\t\t<!-- EXPECTED: Foozle]! © BOX ® /BOX42&;1234& -->\n\t\t<div>\n\t\t\t&verbar; &vert; &VerticalLine; &fjlig; &grave; &bsol; &reg; &rhov; &CounterClockwiseContourIntegral; &bsemi;\n\t\t</div>\n\t\t<div> H<![CDATA[ellope!]]>Hellope!</div>\n\t\t<div>\tH<![CDATA[ellope!]]>Hellope!</div>\n\t\t<div> H<![CDATA[ellope!]]>Hellope! </div>\n\t\t<div>\tH<![CDATA[ellope!]]>Hellope!\t</div>\n\t\t<div>H<![CDATA[ellope!]]>Hellope! </div>\n\t</body>\n</html>";

const ATTRIBUTE_WHITESPACE_XML: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE foozle>\n<foozle>Barzle\n<부끄러운:barzle>\n\t<name foo:bar=\"   birmese\n\tkittens   have\n\tfur   \">Indeed!</name>\n</부끄러운:barzle>\n</foozle>\n";

fn doc_to_string(doc: Option<&Document>) -> String {
    struct Builder {
        out: String,
    }
    impl Builder {
        fn push(&mut self, s: &str) {
            self.out.push_str(s);
            return;
        }
        fn print_element(&mut self, doc: &Document, element_id: Element_ID, indent: usize) {
            let mut t = 0usize;
            while t <= indent {
                self.out.push('\t');
                t += 1;
            }
            let element = &doc.elements[element_id as usize];
            if element.kind == Element_Kind::Element {
                self.print(&format!("<{}>\n", element.ident));
                let mut i = 0usize;
                while i < element.value.len() {
                    match &element.value[i] {
                        Value::String(v) => {
                            let mut t2 = 0usize;
                            while t2 <= indent + 1 {
                                self.out.push('\t');
                                t2 += 1;
                            }
                            self.print(&format!("[Value] {}\n", v));
                        }
                        Value::Element_ID(id) => {
                            self.print_element(doc, *id, indent + 1);
                        }
                    }
                    i += 1;
                }
                let mut ai = 0usize;
                while ai < element.attribs.len() {
                    let attr = &element.attribs[ai];
                    let mut t2 = 0usize;
                    while t2 <= indent + 1 {
                        self.out.push('\t');
                        t2 += 1;
                    }
                    self.print(&format!("[Attr] {}: {}\n", attr.key, attr.val));
                    ai += 1;
                }
            } else if element.kind == Element_Kind::Comment {
                self.push("[COMMENT] ");
                let mut i = 0usize;
                while i < element.value.len() {
                    match &element.value[i] {
                        Value::String(text) => self.push(text),
                        Value::Element_ID(_) => {}
                    }
                    i += 1;
                }
                self.push("\n");
            }
            return;
        }
        fn print(&mut self, s: &str) {
            self.push(s);
            return;
        }
    }
    let mut b = Builder { out: String::new() };
    let d = match doc {
        Some(v) => v,
        None => return b.out,
    };
    b.push("[XML Prolog]\n");
    let mut i = 0usize;
    while i < d.prologue.len() {
        b.print(&format!("\t{}: {}\n", d.prologue[i].key, d.prologue[i].val));
        i += 1;
    }
    let enc = match d.encoding {
        Encoding::Unknown => "Unknown",
        Encoding::UTF_8 => "UTF_8",
        Encoding::ISO_8859_1 => "ISO_8859_1",
    };
    b.print(&format!("[Encoding] {}\n", enc));
    if !d.doctype.ident.is_empty() {
        b.print(&format!("[DOCTYPE]  {}\n", d.doctype.ident));
        if !d.doctype.rest.is_empty() {
            b.print(&format!("\t{}\n", d.doctype.rest));
        }
    }
    i = 0;
    while i < d.comments.len() {
        b.print(&format!("[Pre-root comment]  {}\n", d.comments[i]));
        i += 1;
    }
    if d.element_count > 0 {
        b.push(" --- \n");
        b.print_element(d, 0, 0);
        b.push(" --- \n");
    }
    return b.out;
}

struct Run_Test {
    filename: &'static str,
    src: Option<&'static str>,
    options: Options,
    err: Error,
    crc32: u32,
}

fn run_test(case: &Run_Test) {
    let mut silent = Silent;
    let (doc, err) = match case.src {
        Some(src) => parse_string(src, case.options.clone(), case.filename, &mut silent),
        None => {
            let path = asset_path(case.filename);
            load_from_file(&path, case.options.clone(), &mut silent)
        }
    };
    let tree_string = doc_to_string(doc.as_ref());
    let got_crc = crc32(tree_string.as_bytes());
    assert!(
        err == case.err,
        "{}: expected {:?}, got {:?}",
        case.filename,
        case.err,
        err
    );
    assert!(
        got_crc == case.crc32,
        "{}: expected CRC 0x{:08x}, got 0x{:08x}, tree {:?}",
        case.filename,
        case.crc32,
        got_crc,
        tree_string
    );
    destroy(doc);
    return;
}

#[test]
fn xml_test_utf8_normal() {
    run_test(&Run_Test {
        filename: "XML/utf8.xml",
        src: Some(UTF8_XML),
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
            ],
            "恥ずべきフクロウ",
        ),
        err: Error::None,
        crc32: 0x28211c7a,
    });
    return;
}

#[test]
fn xml_test_utf8_trim_whitespace() {
    run_test(&Run_Test {
        filename: "XML/utf8.xml",
        src: Some(UTF8_XML),
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Trim_Whitespace,
            ],
            "恥ずべきフクロウ",
        ),
        err: Error::None,
        crc32: 0x873198d6,
    });
    return;
}

#[test]
fn xml_test_nl_qt_ts() {
    run_test(&Run_Test {
        filename: "I18N/nl_NL-qt-ts.ts",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
            ],
            "TS",
        ),
        err: Error::None,
        crc32: 0x6f328435,
    });
    return;
}

#[test]
fn xml_test_xliff_1_2() {
    run_test(&Run_Test {
        filename: "I18N/nl_NL-xliff-1.2.xliff",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
            ],
            "xliff",
        ),
        err: Error::None,
        crc32: 0x995eb569,
    });
    return;
}

#[test]
fn xml_test_xliff_2_0() {
    run_test(&Run_Test {
        filename: "I18N/nl_NL-xliff-2.0.xliff",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
            ],
            "xliff",
        ),
        err: Error::None,
        crc32: 0x2a78e8ca,
    });
    return;
}

#[test]
fn xml_test_entities() {
    run_test(&Run_Test {
        filename: "XML/entities.html",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
            ],
            "html",
        ),
        err: Error::Unknown_Entity,
        crc32: 0x31876be0,
    });
    return;
}

#[test]
fn xml_test_entities_bare_ampersand() {
    run_test(&Run_Test {
        filename: "XML/entities.html",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
            ],
            "html",
        ),
        err: Error::Invalid_Token,
        crc32: 0x21791738,
    });
    return;
}

#[test]
fn xml_test_entities_decode() {
    run_test(&Run_Test {
        filename: "XML/entities.html",
        src: Some(ENTITIES_HTML),
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
            ],
            "html",
        ),
        err: Error::None,
        crc32: 0xa6fe0a49,
    });
    return;
}

#[test]
fn xml_test_entities_trim_whitespace() {
    run_test(&Run_Test {
        filename: "XML/entities.html",
        src: Some(ENTITIES_HTML),
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
                Option_Flag::Decode_SGML_Entities,
                Option_Flag::Trim_Whitespace,
            ],
            "html",
        ),
        err: Error::None,
        crc32: 0x7aa5f81e,
    });
    return;
}

#[test]
fn xml_test_attribute_whitespace() {
    run_test(&Run_Test {
        filename: "XML/attribute-whitespace.xml",
        src: Some(ATTRIBUTE_WHITESPACE_XML),
        options: make_options(&[], "foozle"),
        err: Error::None,
        crc32: 0xa202c48e,
    });
    return;
}

#[test]
fn xml_test_attribute_whitespace_trim() {
    run_test(&Run_Test {
        filename: "XML/attribute-whitespace.xml",
        src: Some(ATTRIBUTE_WHITESPACE_XML),
        options: make_options(&[Option_Flag::Trim_Whitespace], "foozle"),
        err: Error::None,
        crc32: 0x8f5fd6c1,
    });
    return;
}

#[test]
fn xml_test_invalid_doctype() {
    run_test(&Run_Test {
        filename: "XML/utf8.xml",
        src: None,
        options: make_options(
            &[
                Option_Flag::Ignore_Unsupported,
                Option_Flag::Intern_Comments,
            ],
            "\x4fdin",
        ),
        err: Error::Invalid_DocType,
        crc32: 0x49b83d0a,
    });
    return;
}

#[test]
fn xml_test_unicode() {
    return;
}

struct Cdata_Case {
    src: &'static str,
    err: Error,
    value: &'static str,
    kept: &'static str,
}

#[test]
fn xml_test_cdata_edge_cases() {
    let cases = [
        Cdata_Case {
            src: "<a>x <![CDATA[l]]></a>",
            err: Error::None,
            value: "x l",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[]]></a>",
            err: Error::None,
            value: "x ",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[ab]]></a>",
            err: Error::None,
            value: "x ab",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[]]><!-- c --> y</a>",
            err: Error::None,
            value: "x  y",
            kept: "x <!-- c --> y",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[]]><![CDATA[z]]> y</a>",
            err: Error::None,
            value: "x z y",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[a<]]> y</a>",
            err: Error::None,
            value: "x a< y",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[]]]>y</a>",
            err: Error::None,
            value: "x ]y",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[a]b]]>y</a>",
            err: Error::None,
            value: "x a]by",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[l\nm]]>y</a>",
            err: Error::None,
            value: "x l\nmy",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[&amp;]]>y</a>",
            err: Error::None,
            value: "x &amp;y",
            kept: "",
        },
        Cdata_Case {
            src: "<a>x <![CDATA[unterminated</a>",
            err: Error::Premature_EOF,
            value: "",
            kept: "",
        },
    ];
    let flag_sets = [
        Option_Flags::new(&[Option_Flag::Ignore_Unsupported]),
        Option_Flags::new(&[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Decode_SGML_Entities,
        ]),
        Option_Flags::new(&[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Keep_Tag_Body_Comments,
        ]),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut fi = 0usize;
        while fi < flag_sets.len() {
            let flags = flag_sets[fi];
            let mut silent = Silent;
            let opts = Options {
                flags: flags,
                expected_doctype: String::new(),
            };
            let (doc, err) = parse_string(c.src, opts, "", &mut silent);
            assert!(err == c.err, "{} {:?}: got {:?}", c.src, flags, err);
            if c.err == Error::None && err == Error::None {
                let mut expected = c.value;
                if flags.contains(Option_Flag::Keep_Tag_Body_Comments) && !c.kept.is_empty() {
                    expected = c.kept;
                }
                match &doc {
                    Some(d) => {
                        let values = &d.elements[0].value;
                        assert!(values.len() == 1, "{}: values len", c.src);
                        match &values[0] {
                            Value::String(got) => {
                                assert!(
                                    got == expected,
                                    "{}: got {:?}, want {:?}",
                                    c.src,
                                    got,
                                    expected
                                );
                            }
                            Value::Element_ID(_) => panic!("expected string value"),
                        }
                    }
                    None => panic!("missing doc"),
                }
            }
            destroy(doc);
            fi += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn xml_test_many_attributes() {
    let attributes = 32usize;
    let paddings = [0usize, 1000, 2000, 4000, 30000];
    let mut pi = 0usize;
    while pi < paddings.len() {
        let padding = paddings[pi];
        let mut src = String::from("<r><e");
        let mut i = 0usize;
        while i < attributes {
            src.push_str(&format!(" a{}=\"{}\"", i, i));
            i += 1;
        }
        src.push_str("/><!--");
        let mut k = 0usize;
        while k < padding {
            src.push(' ');
            k += 1;
        }
        src.push_str("--></r>");
        let mut silent = Silent;
        let (doc, err) = parse_string(&src, default_options(), "", &mut silent);
        assert!(err == Error::None, "{} bytes: err {:?}", src.len(), err);
        match &doc {
            Some(d) => {
                let attribs = &d.elements[1].attribs;
                assert!(attribs.len() == attributes, "len");
                let mut ai = 0usize;
                while ai < attribs.len() {
                    let key = format!("a{}", ai);
                    let val = format!("{}", ai);
                    assert!(
                        attribs[ai].key == key && attribs[ai].val == val,
                        "attr {}",
                        ai
                    );
                    ai += 1;
                }
            }
            None => panic!("missing doc"),
        }
        destroy(doc);
        pi += 1;
    }
    return;
}

#[test]
fn test_normalize_whitespace() {
    let res = entity::decode_xml(b"A &amp; B", XML_Decode_Options::NORMALIZE_ATTRIBUTE);
    assert!(res.1 == entity::Error::None, "decode err");
    assert!(res.0 == "A & B", "decoded {:?}", res.0);

    let text = "<hellope attr=\"A &amp; B\">A &amp; B</hellope>";
    let mut bytes = text.as_bytes().to_vec();
    let opts = make_options(
        &[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Decode_SGML_Entities,
        ],
        "",
    );
    let mut silent = Silent;
    let (doc, err) = parse_bytes(&mut bytes, opts, "", &mut silent);
    assert!(err == Error::None, "parse err {:?}", err);
    match &doc {
        Some(d) => {
            match &d.elements[0].value[0] {
                Value::String(v) => assert!(v == "A & B", "value {:?}", v),
                Value::Element_ID(_) => panic!("value type"),
            }
            assert!(d.elements[0].attribs[0].val == "A & B", "attr");
        }
        None => panic!("missing doc"),
    }
    destroy(doc);
    return;
}

#[test]
fn test_core_xml_cdata_illegal_characters() {
    struct Case {
        cdata: &'static [u8],
        src: &'static [u8],
        err: entity::Error,
    }
    let cases = [
        Case {
            cdata: b"<![CDATA[a\xffb]]>",
            src: b"<a>x<![CDATA[a\xffb]]>y</a>",
            err: entity::Error::Illegal_UTF_Encoding,
        },
        Case {
            cdata: b"<![CDATA[a\x00b]]>",
            src: b"<a>x<![CDATA[a\x00b]]>y</a>",
            err: entity::Error::Illegal_NUL_Character,
        },
    ];
    let decode_options = [
        XML_Decode_Options(0),
        XML_Decode_Options::KEEP_COMMENTS,
        XML_Decode_Options::NORMALIZE_ATTRIBUTE,
        XML_Decode_Options::COLLAPSE_WHITESPACE,
    ];
    let flags_list: Vec<Option_Flags> = vec![
        Option_Flags::new(&[Option_Flag::Ignore_Unsupported]),
        Option_Flags::new(&[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Decode_SGML_Entities,
        ]),
        Option_Flags::new(&[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Keep_Tag_Body_Comments,
        ]),
        Option_Flags::new(&[
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Trim_Whitespace,
            Option_Flag::Decode_SGML_Entities,
        ]),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut oi = 0usize;
        while oi < decode_options.len() {
            let o = decode_options[oi];
            let (decoded, err) = entity::decode_xml(c.cdata, o);
            let _ = decoded;
            assert!(err == c.err, "cdata {:?} {:?}: got {:?}", c.cdata, o, err);
            oi += 1;
        }
        let mut fi = 0usize;
        while fi < flags_list.len() {
            let flags = flags_list[fi];
            let mut bytes = c.src.to_vec();
            let opts = Options {
                flags: flags,
                expected_doctype: String::new(),
            };
            let mut silent = Silent;
            let (doc, err) = parse_bytes(&mut bytes, opts, "", &mut silent);
            assert!(
                err == Error::Invalid_Token,
                "src {:?} {:?}: got {:?}",
                c.src,
                flags,
                err
            );
            destroy(doc);
            fi += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn xml_test_attribute_entities() {
    struct Case {
        text: &'static str,
        decoded: &'static str,
    }
    let cases = [
        Case {
            text: "&quot; &quot;",
            decoded: "\" \"",
        },
        Case {
            text: "&lt; &amp; &gt;",
            decoded: "< & >",
        },
        Case {
            text: "&#34;&#32;&#x22;",
            decoded: "\" \"",
        },
        Case {
            text: "a &apos;b&apos; c",
            decoded: "a 'b' c",
        },
        Case {
            text: "&#x1F600; &#128512;",
            decoded: "\u{1F600} \u{1F600}",
        },
    ];
    let flags_list = [
        Option_Flags::new(&[]),
        Option_Flags::new(&[Option_Flag::Decode_SGML_Entities]),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let src = format!("<e a=\"{}\">{}</e>", c.text, c.text);
        let mut fi = 0usize;
        while fi < flags_list.len() {
            let flags = flags_list[fi];
            let opts = Options {
                flags: flags,
                expected_doctype: String::new(),
            };
            let mut silent = Silent;
            let (doc, err) = parse_string(&src, opts, "", &mut silent);
            assert!(err == Error::None, "{} {:?}: got {:?}", src, flags, err);
            match &doc {
                Some(d) => {
                    let found = find_attribute_val_by_key(d, 0, "a");
                    assert!(
                        found.1 && found.0 == c.decoded,
                        "{} {:?}: attr {:?} found {}",
                        src,
                        flags,
                        found.0,
                        found.1
                    );
                    let values = &d.elements[0].value;
                    assert!(values.len() == 1, "values len");
                    match &values[0] {
                        Value::String(got) => {
                            assert!(got == c.decoded, "{} {:?}: body {:?}", src, flags, got);
                        }
                        Value::Element_ID(_) => panic!("value type"),
                    }
                }
                None => panic!("missing doc"),
            }
            destroy(doc);
            fi += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn xml_test_error_on_unsupported() {
    assert!(
        Option_Flag::Error_on_Unsupported == Option_Flag::Error_On_Unsupported,
        "alias"
    );
    assert!(
        Option_Flag::Error_On_Unsupported as u16 == 4,
        "discriminant 4"
    );
    assert!(
        Option_Flag::Ignore_Unsupported as u16 == 5,
        "discriminant 5"
    );
    assert!(
        Option_Flag::Keep_Tag_Body_Comments as u16 == 7,
        "discriminant 7"
    );
    struct Case {
        flags: Option_Flags,
        err: Error,
    }
    let cases = [
        Case {
            flags: Option_Flags::new(&[Option_Flag::Error_On_Unsupported]),
            err: Error::Unhandled_Bang,
        },
        Case {
            flags: Option_Flags::new(&[Option_Flag::Error_on_Unsupported]),
            err: Error::Unhandled_Bang,
        },
        Case {
            flags: Option_Flags::new(&[Option_Flag::Ignore_Unsupported]),
            err: Error::None,
        },
        Case {
            flags: Option_Flags::new(&[
                Option_Flag::Error_On_Unsupported,
                Option_Flag::Ignore_Unsupported,
            ]),
            err: Error::Conflicting_Options,
        },
        Case {
            flags: Option_Flags::new(&[
                Option_Flag::Error_on_Unsupported,
                Option_Flag::Ignore_Unsupported,
            ]),
            err: Error::Conflicting_Options,
        },
    ];
    let src = "<!FOO bar><e/>";
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let opts = Options {
            flags: c.flags,
            expected_doctype: String::new(),
        };
        let mut silent = Silent;
        let (doc, err) = parse_string(src, opts, "", &mut silent);
        destroy(doc);
        assert!(
            err == c.err,
            "{:?}: expected {:?}, got {:?}",
            c.flags,
            c.err,
            err
        );
        ci += 1;
    }
    return;
}

fn flags1(a: Option_Flag) -> Option_Flags {
    return Option_Flags::new(&[a]);
}

fn flags2(a: Option_Flag, b: Option_Flag) -> Option_Flags {
    return Option_Flags::new(&[a, b]);
}

fn flags3(a: Option_Flag, b: Option_Flag, c: Option_Flag) -> Option_Flags {
    return Option_Flags::new(&[a, b, c]);
}

fn hex_char(v: u32) -> char {
    if v < 10 {
        return (b'0' + v as u8) as char;
    }
    return (b'a' + (v - 10) as u8) as char;
}

fn xml_printable(cp: u32) -> bool {
    if cp < 0x20 || cp == 0x7f {
        return false;
    }
    if cp <= 0x7e {
        return true;
    }
    if cp <= 0x9f {
        return false;
    }
    if cp <= 0xff {
        if cp == 0xa0 || cp == 0xad {
            return false;
        }
        return true;
    }
    if cp == 0x1680
        || (cp >= 0x2000 && cp <= 0x200a)
        || cp == 0x2028
        || cp == 0x2029
        || cp == 0x202f
        || cp == 0x205f
        || cp == 0x3000
    {
        return false;
    }
    if (cp >= 0x0300 && cp <= 0x036f)
        || (cp >= 0x1ab0 && cp <= 0x1aff)
        || (cp >= 0x1dc0 && cp <= 0x1dff)
        || (cp >= 0x20d0 && cp <= 0x20ff)
        || (cp >= 0xfe20 && cp <= 0xfe2f)
    {
        return false;
    }
    if (cp >= 0x200b && cp <= 0x200f)
        || (cp >= 0x202a && cp <= 0x202e)
        || (cp >= 0x2060 && cp <= 0x206f)
        || cp == 0xfeff
        || (cp >= 0xfff9 && cp <= 0xfffb)
    {
        return false;
    }
    return true;
}

fn xml_quote(s: &str) -> String {
    let mut out = String::new();
    out.push('"');
    for ch in s.chars() {
        let cp = ch as u32;
        if ch == '\\' {
            out.push_str("\\\\");
        } else if ch == '"' {
            out.push_str("\\\"");
        } else if ch == '\u{7}' {
            out.push_str("\\a");
        } else if ch == '\u{8}' {
            out.push_str("\\b");
        } else if ch == '\u{1b}' {
            out.push_str("\\e");
        } else if ch == '\u{c}' {
            out.push_str("\\f");
        } else if ch == '\n' {
            out.push_str("\\n");
        } else if ch == '\r' {
            out.push_str("\\r");
        } else if ch == '\t' {
            out.push_str("\\t");
        } else if ch == '\u{b}' {
            out.push_str("\\v");
        } else if xml_printable(cp) {
            out.push(ch);
        } else if cp <= 0x7f {
            out.push_str("\\x");
            out.push(hex_char((cp >> 4) & 0xf));
            out.push(hex_char(cp & 0xf));
        } else if cp <= 0xffff {
            out.push_str("\\u");
            out.push(hex_char((cp >> 12) & 0xf));
            out.push(hex_char((cp >> 8) & 0xf));
            out.push(hex_char((cp >> 4) & 0xf));
            out.push(hex_char(cp & 0xf));
        } else {
            out.push_str("\\U");
            out.push(hex_char((cp >> 28) & 0xf));
            out.push(hex_char((cp >> 24) & 0xf));
            out.push(hex_char((cp >> 20) & 0xf));
            out.push(hex_char((cp >> 16) & 0xf));
            out.push(hex_char((cp >> 12) & 0xf));
            out.push(hex_char((cp >> 8) & 0xf));
            out.push(hex_char((cp >> 4) & 0xf));
            out.push(hex_char(cp & 0xf));
        }
    }
    out.push('"');
    return out;
}

fn write_tree(out: &mut String, doc: &Document, id: Element_ID) {
    let el = &doc.elements[id as usize];
    if el.kind == Element_Kind::Comment {
        out.push('!');
        let mut i = 0usize;
        while i < el.value.len() {
            match &el.value[i] {
                Value::String(s) => out.push_str(&xml_quote(s)),
                Value::Element_ID(_) => {}
            }
            i += 1;
        }
        return;
    }
    out.push_str(&el.ident);
    if !el.attribs.is_empty() {
        out.push('[');
        let mut i = 0usize;
        while i < el.attribs.len() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(&format!(
                "{}={}",
                el.attribs[i].key,
                xml_quote(&el.attribs[i].val)
            ));
            i += 1;
        }
        out.push(']');
    }
    out.push('{');
    let mut vi = 0usize;
    while vi < el.value.len() {
        if vi > 0 {
            out.push(',');
        }
        match &el.value[vi] {
            Value::String(x) => out.push_str(&xml_quote(x)),
            Value::Element_ID(child) => write_tree(out, doc, *child),
        }
        vi += 1;
    }
    out.push('}');
    return;
}

fn tree_of(doc: Option<&Document>) -> String {
    let mut out = String::new();
    match doc {
        Some(d) => {
            if d.element_count > 0 {
                write_tree(&mut out, d, 0);
            }
        }
        None => {}
    }
    return out;
}

struct Review_Case {
    src: &'static str,
    flags: Option_Flags,
    err: Error,
    tree: &'static str,
}

fn case(src: &'static str, flags: Option_Flags, err: Error, tree: &'static str) -> Review_Case {
    return Review_Case {
        src: src,
        flags: flags,
        err: err,
        tree: tree,
    };
}

fn run_review_cases(cases: &[Review_Case]) {
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let opts = Options {
            flags: c.flags,
            expected_doctype: String::new(),
        };
        let mut silent = Silent;
        let (doc, err) = parse_string(c.src, opts, "", &mut silent);
        assert!(
            err == c.err,
            "{:?} {:?}: expected {:?}, got {:?}",
            c.src,
            c.flags,
            c.err,
            err
        );
        if err == Error::None && c.err == Error::None {
            let got = tree_of(doc.as_ref());
            assert!(
                got == c.tree,
                "{:?} {:?}: expected {:?}, got {:?}",
                c.src,
                c.flags,
                c.tree,
                got
            );
        }
        destroy(doc);
        i += 1;
    }
    return;
}

#[test]
fn xml_test_review_bang_bracket() {
    let ignore = flags1(Option_Flag::Ignore_Unsupported);
    let error = flags1(Option_Flag::Error_On_Unsupported);
    let cases = [
        case("<a><![CDTA[x]]></a>", ignore, Error::None, "a{}"),
        case("<a><![INCLUDE[ x ]]></a>", ignore, Error::None, "a{}"),
        case("<a><![CDTA[x]]></a>", error, Error::Unhandled_Bang, ""),
        case("<a><![x", ignore, Error::Premature_EOF, ""),
        case(
            "<a>x<![CDATA[<y>]]>z</a>",
            ignore,
            Error::None,
            r#"a{"x<y>z"}"#,
        ),
        case(
            "<a><![CDATA[<y>]]>z</a>",
            ignore,
            Error::None,
            r#"a{"<y>z"}"#,
        ),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_mid_document_bom() {
    let flags = flags1(Option_Flag::Decode_SGML_Entities);
    let cases = [
        case(
            "<a b=\"x\u{feff}y\">x\u{feff}y&amp;</a>",
            flags,
            Error::None,
            r#"a[b="x\ufeffy"]{"x\ufeffy&"}"#,
        ),
        case(
            "\u{feff}<a>\u{feff}</a>",
            flags,
            Error::None,
            r#"a{"\ufeff"}"#,
        ),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_destroy_uses_parse_allocator() {
    let mut silent = Silent;
    let (doc, err) = parse_string("<a b=\"c\">d<e/></a>", default_options(), "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_caller_keeps_input() {
    let mut data = vec![0u8; 16];
    let src = b"<a b=\"c\">d</a>";
    let mut i = 0usize;
    while i < src.len() {
        data[i] = src[i];
        i += 1;
    }
    let opts = Options {
        flags: flags1(Option_Flag::Input_May_Be_Modified),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_bytes(&mut data[..14], opts, "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_line_ends() {
    let none = Option_Flags::EMPTY;
    let sgml = flags1(Option_Flag::Decode_SGML_Entities);
    let keep = flags1(Option_Flag::Keep_Tag_Body_Comments);
    let cases = [
        case(
            "<a>p\r\nq\rr\n\rs</a>",
            none,
            Error::None,
            r#"a{"p\nq\nr\n\ns"}"#,
        ),
        case("<a>p\r\nq\rr</a>", sgml, Error::None, r#"a{"p\nq\nr"}"#),
        case(
            "<a>p<!--x\r\ny-->q</a>",
            keep,
            Error::None,
            r#"a{"p<!--x\ny-->q"}"#,
        ),
        case(
            "<a>p<![CDATA[x\r\ny]]>q</a>",
            none,
            Error::None,
            r#"a{"px\nyq"}"#,
        ),
        case(
            "<a>p<![CDATA[x\ry]]>q</a>",
            none,
            Error::None,
            r#"a{"px\nyq"}"#,
        ),
        case("\r\n<a>x</a>\r\n", none, Error::None, r#"a{"x"}"#),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_illegal_characters() {
    struct Case {
        src: &'static [u8],
        line: i32,
        column: i32,
    }
    let cases = [
        Case {
            src: b"<a>\x00</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\x01</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\x1f</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\xff</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\xc0\x80</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\xed\xa0\x80</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\xef\xbf\xbe</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a>\xef\xbf\xbf</a>",
            line: 1,
            column: 4,
        },
        Case {
            src: b"<a b=\"\x02\"/>",
            line: 1,
            column: 7,
        },
        Case {
            src: b"<a>\r\nx\r\nyz\x0b</a>",
            line: 3,
            column: 3,
        },
        Case {
            src: b"<a>\r\nx\rabc\x0c</a>",
            line: 3,
            column: 4,
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let mut bytes = c.src.to_vec();
        let mut handler = Remember_Pos {
            last: Pos::default(),
        };
        let (doc, err) = parse_bytes(&mut bytes, default_options(), "", &mut handler);
        destroy(doc);
        assert!(
            err == Error::Invalid_Token,
            "src {:?}: got {:?}",
            c.src,
            err
        );
        assert!(
            handler.last.line == c.line && handler.last.column == c.column,
            "src {:?}: expected {}:{}, got {}:{}",
            c.src,
            c.line,
            c.column,
            handler.last.line,
            handler.last.column
        );
        i += 1;
    }
    let legal: &[u8] = b"<a>\t\x7f\xc2\x80\xc2\x85\xe2\x80\xa8\xef\xbf\xbd\xf4\x8f\xbf\xbd</a>";
    let legal_str = match std::str::from_utf8(legal) {
        Ok(s) => s,
        Err(_) => panic!("legal utf8"),
    };
    let mut silent = Silent;
    let (doc, err) = parse_string(legal_str, default_options(), "", &mut silent);
    destroy(doc);
    assert!(err == Error::None, "legal: got {:?}", err);
    return;
}

#[test]
fn xml_test_review_input_may_be_modified() {
    let flag = Options {
        flags: flags1(Option_Flag::Input_May_Be_Modified),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_string("<a>x\r\ny</a>", flag.clone(), "", &mut silent);
    assert!(err == Error::None, "string err {:?}", err);
    destroy(doc);

    let mut data = vec![0u8; 11];
    let src = b"<a>x\r\ny</a>";
    let mut i = 0usize;
    while i < src.len() {
        data[i] = src[i];
        i += 1;
    }
    let (doc2, err2) = parse_bytes(&mut data, flag, "", &mut silent);
    assert!(err2 == Error::None, "bytes err {:?}", err2);
    let text = match std::str::from_utf8(&data[..10]) {
        Ok(s) => s,
        Err(_) => panic!("normalized utf8"),
    };
    assert!(text == "<a>x\ny</a>", "normalized {:?}", text);
    match &doc2 {
        Some(d) => {
            assert!(d.elements[0].value.len() == 1, "value len");
            match &d.elements[0].value[0] {
                Value::String(v) => assert!(v == "x\ny", "value {:?}", v),
                Value::Element_ID(_) => panic!("value type"),
            }
        }
        None => panic!("missing doc"),
    }
    destroy(doc2);
    return;
}

#[test]
fn xml_test_review_document_structure() {
    let none = Option_Flags::EMPTY;
    let intern = flags1(Option_Flag::Intern_Comments);
    let must_prolog = flags1(Option_Flag::Must_Have_Prolog);
    let cases = [
        case("<a><b>", none, Error::Premature_EOF, ""),
        case("<a><b></b>", none, Error::Premature_EOF, ""),
        case("<a/></a>", none, Error::Mismatched_Closing_Tag, ""),
        case("</a>", none, Error::Mismatched_Closing_Tag, ""),
        case("<a/><b/>", none, Error::Unexpected_Token, ""),
        case("<a></a><b/>", none, Error::Unexpected_Token, ""),
        case("x<a/>", none, Error::Unexpected_Token, ""),
        case("<a/>x", none, Error::Unexpected_Token, ""),
        case("<![CDATA[x]]><a/>", none, Error::Unexpected_Token, ""),
        case("<a/><![CDATA[x]]>", none, Error::Unexpected_Token, ""),
        case("", none, Error::Premature_EOF, ""),
        case(" \n\t", none, Error::Premature_EOF, ""),
        case("<!--c-->", intern, Error::Premature_EOF, ""),
        case("<?xml version=\"1.0\"?>", none, Error::Premature_EOF, ""),
        case(
            "<a/><?xml version=\"1.0\"?>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<a/><?xml version=\"1.0\"?>",
            must_prolog,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            " <?xml version=\"1.0\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\"?><?xml version=\"1.0\"?><a/>",
            none,
            Error::Too_Many_Prologs,
            "",
        ),
        case(
            "<?xml version=\"1.0\"?><?xml encoding=\"utf-8\"?><a/>",
            none,
            Error::Too_Many_Prologs,
            "",
        ),
        case(
            "<?xml version=\"1.0\"?><?xml-stylesheet href=\"a.css\"?><r/>",
            none,
            Error::None,
            "r{}",
        ),
        case(
            "<?xml version=\"1.0\"?><a>x<?pi y?>z</a>",
            none,
            Error::None,
            r#"a{"x","z"}"#,
        ),
        case("\n<a/>\n", none, Error::None, "a{}"),
        case("<!--b--><a/><!--c-->", intern, Error::None, "a{}"),
        case("<a><b/><c></c></a>", none, Error::None, "a{b{},c{}}"),
    ];
    run_review_cases(&cases);
    let opts = Options {
        flags: flags1(Option_Flag::Intern_Comments),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_string("<!--b--><a><!--x--></a><!--c-->", opts, "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => {
            assert!(d.comments.len() == 2, "comments len");
            assert!(d.comments[0] == "b", "comment 0");
            assert!(d.comments[1] == "c", "comment 1");
        }
        None => panic!("missing doc"),
    }
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_names() {
    let none = Option_Flags::EMPTY;
    let cases = [
        case(
            "<maven.compiler.source>17</maven.compiler.source>",
            none,
            Error::None,
            r#"maven.compiler.source{"17"}"#,
        ),
        case("<a.b c.d=\"1\"/>", none, Error::None, r#"a.b[c.d="1"]{}"#),
        case("<a·b/>", none, Error::None, "a·b{}"),
        case("<a\u{301}b/>", none, Error::None, "a\u{301}b{}"),
        case("<a‿b/>", none, Error::None, "a‿b{}"),
        case("<:a/>", none, Error::None, ":a{}"),
        case("<_a-b.c:d/>", none, Error::None, "_a-b.c:d{}"),
        case(
            "<a:b:c x:y:z=\"1\" w:=\"2\"></a:b:c>",
            none,
            Error::None,
            r#"a:b:c[x:y:z="1" w:="2"]{}"#,
        ),
        case("<a:/>", none, Error::None, "a:{}"),
        case("<a::b/>", none, Error::None, "a::b{}"),
        case(
            "<\u{c0}\u{37f}\u{3001}\u{10000}/>",
            none,
            Error::None,
            "\u{c0}\u{37f}\u{3001}\u{10000}{}",
        ),
        case("<.a/>", none, Error::Unexpected_Token, ""),
        case("<1a/>", none, Error::Unexpected_Token, ""),
        case("<-a/>", none, Error::Unexpected_Token, ""),
        case("<·a/>", none, Error::Unexpected_Token, ""),
        case("<\u{301}a/>", none, Error::Unexpected_Token, ""),
        case("<a\u{37e}b/>", none, Error::Unexpected_Token, ""),
        case("<a\u{d7}b/>", none, Error::Unexpected_Token, ""),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_skipping() {
    let none = Option_Flags::EMPTY;
    let ignore = flags1(Option_Flag::Ignore_Unsupported);
    let cases = [
        case(
            "<!DOCTYPE a [ <!-- don't --> <!ELEMENT a ANY> ]><a>x</a>",
            none,
            Error::None,
            r#"a{"x"}"#,
        ),
        case(
            "<!DOCTYPE a [ <!ENTITY e \"x\ny\"> ]><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case(
            "<!DOCTYPE a [ <!ENTITY e '<b>'> ]><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case("<!DOCTYPE a [ <?pi > ?> ]><a/>", none, Error::None, "a{}"),
        case(
            "<!DOCTYPE a [ <!ENTITY e \"x",
            none,
            Error::Premature_EOF,
            "",
        ),
        case("<!DOCTYPE a><a/>", none, Error::None, "a{}"),
        case("<!DOCTYPE a[]><a/>", none, Error::None, "a{}"),
        case("<!DOCTYPE a\n[ ]\n><a/>", none, Error::None, "a{}"),
        case(
            "<!DOCTYPE a SYSTEM \"a[.dtd\"><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case(
            "<!DOCTYPE a PUBLIC 'p' 'a.dtd' [<!ELEMENT a ANY>]><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case("<!DOCTYPE a#><a/>", none, Error::Unexpected_Token, ""),
        case("<!DOCTYPE a/><a/>", none, Error::Unexpected_Token, ""),
        case("<!DOCTYPE a [><a/>", none, Error::Unexpected_Token, ""),
        case(
            "<!DOCTYPE a [<!ELEMENT a ANY>><a/>",
            none,
            Error::Unexpected_Token,
            "",
        ),
        case("<a>x<?pi a > b?>y</a>", none, Error::None, r#"a{"x","y"}"#),
        case("<?pi a > b?><a/>", none, Error::None, "a{}"),
        case("<a><?pi a > b", none, Error::Premature_EOF, ""),
        case("<a><!FOO \"x>y\"></a>", ignore, Error::None, "a{}"),
    ];
    run_review_cases(&cases);
    let mut silent = Silent;
    let (doc, err) = parse_string(
        "<!DOCTYPE a [ <!-- don't --> ]><a/>",
        default_options(),
        "",
        &mut silent,
    );
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => assert!(
            d.doctype.rest == "[ <!-- don't --> ]",
            "rest {:?}",
            d.doctype.rest
        ),
        None => panic!("missing doc"),
    }
    destroy(doc);

    let mut handler = Remember_Pos {
        last: Pos::default(),
    };
    let (doc2, err2) = parse_string(
        "<!DOCTYPE a [\n<!ELEMENT a ANY>\n]>\n<?pi\n?>\n<a></b>",
        default_options(),
        "",
        &mut handler,
    );
    assert!(err2 == Error::Mismatched_Closing_Tag, "err2 {:?}", err2);
    assert!(handler.last.line == 6, "line {}", handler.last.line);
    destroy(doc2);
    return;
}

#[test]
fn xml_test_review_markup_in_body() {
    let none = Option_Flags::EMPTY;
    let intern = flags1(Option_Flag::Intern_Comments);
    let keep = flags1(Option_Flag::Keep_Tag_Body_Comments);
    let cases = [
        case("<a>x<!--c--><!--d-->y</a>", none, Error::None, r#"a{"xy"}"#),
        case(
            "<a>x<!--c--><!--d-->y</a>",
            intern,
            Error::None,
            r#"a{"x",!"c",!"d","y"}"#,
        ),
        case(
            "<a>x<!--c--><!--d-->y</a>",
            keep,
            Error::None,
            r#"a{"x<!--c--><!--d-->y"}"#,
        ),
        case("<a>x<!--c--><b/></a>", none, Error::None, r#"a{"x",b{}}"#),
        case(
            "<a>x<![CDATA[1]]><![CDATA[2]]><b/></a>",
            none,
            Error::None,
            r#"a{"x12",b{}}"#,
        ),
        case("<a>x<!---->y</a>", none, Error::None, r#"a{"xy"}"#),
        case("<a>x<!---y-->z</a>", none, Error::None, r#"a{"xz"}"#),
        case(
            "<a>x<!-- y --->z</a>",
            none,
            Error::Invalid_Sequence_In_Comment,
            "",
        ),
        case("<a>x<!--c", none, Error::Unclosed_Comment, ""),
        case("<a>x<![CDATA[y", none, Error::Premature_EOF, ""),
        case("<a><!--c-->x</a>", intern, Error::None, r#"a{!"c","x"}"#),
        case("<a><!----></a>", intern, Error::None, r#"a{!""}"#),
        case("<a><!-x --></a>", none, Error::Unexpected_Token, ""),
        case("<a><! --x--></a>", none, Error::Unexpected_Token, ""),
        case("<a><!- -x--></a>", none, Error::Unexpected_Token, ""),
        case("<a><!></a>", none, Error::Unexpected_Token, ""),
        case("<a><!\"x\"></a>", none, Error::Unexpected_Token, ""),
    ];
    run_review_cases(&cases);
    let mut handler = Remember_Pos {
        last: Pos::default(),
    };
    let (doc, err) = parse_string(
        "<a>x<![CDATA[\n\n]]><!--\n-->\n</b>",
        default_options(),
        "",
        &mut handler,
    );
    assert!(err == Error::Mismatched_Closing_Tag, "err {:?}", err);
    assert!(handler.last.line == 5, "line {}", handler.last.line);
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_tag_syntax() {
    let none = Option_Flags::EMPTY;
    let cases = [
        case("< a/>", none, Error::Unexpected_Token, ""),
        case("<a></ a>", none, Error::Unexpected_Token, ""),
        case("<a/ >", none, Error::Unexpected_Token, ""),
        case("<a / >", none, Error::Unexpected_Token, ""),
        case("<! DOCTYPE a><a/>", none, Error::Unexpected_Token, ""),
        case("<? pi?><a/>", none, Error::Unexpected_Token, ""),
        case("<a />", none, Error::None, "a{}"),
        case("<a\n></a\t>", none, Error::None, "a{}"),
        case("<a b=\"1\"c=\"2\"/>", none, Error::Unexpected_Token, ""),
        case("<a b='1'c='2'/>", none, Error::Unexpected_Token, ""),
        case(
            "<a b=\"1\" c=\"2\"/>",
            none,
            Error::None,
            r#"a[b="1" c="2"]{}"#,
        ),
        case(
            "<a b = '1'\n\tc\n=\"2\"/>",
            none,
            Error::None,
            r#"a[b="1" c="2"]{}"#,
        ),
        case("<a b=\"x<y\"/>", none, Error::Invalid_Tag_Value, ""),
        case("<a b='x<y'/>", none, Error::Invalid_Tag_Value, ""),
        case(
            "<a b='x\"y' c=\"x'y\"/>",
            none,
            Error::None,
            r#"a[b="x\"y" c="x'y"]{}"#,
        ),
        case("<a b=\"]]>\"/>", none, Error::None, r#"a[b="]]>"]{}"#),
        case("<a b=1/>", none, Error::Unexpected_Token, ""),
        case("<a \"x\"></a>", none, Error::Unexpected_Token, ""),
        case("<a b=\"c\" =></a>", none, Error::Unexpected_Token, ""),
        case("<a b=\"1", none, Error::Premature_EOF, ""),
        case("<a>x]]>y</a>", none, Error::Unexpected_Token, ""),
        case("<a><![CDATA[x]]>]]></a>", none, Error::Unexpected_Token, ""),
        case("<a>x]]y]>z</a>", none, Error::None, r#"a{"x]]y]>z"}"#),
        case("<a><!-- ]]> --></a>", none, Error::None, "a{}"),
        case("<a>x<!-- ]]> -->y</a>", none, Error::None, r#"a{"xy"}"#),
        case("<a><?Xml x?></a>", none, Error::Invalid_Prolog, ""),
        case("<a><?pi&x?></a>", none, Error::Unexpected_Token, ""),
        case("<a><?pi?></a>", none, Error::None, "a{}"),
        case("<a><?xml-pi x?></a>", none, Error::None, "a{}"),
    ];
    run_review_cases(&cases);
    let mut handler = Remember_Pos {
        last: Pos::default(),
    };
    let (doc, err) = parse_string("<a\n b=\"x\n<\"/>", default_options(), "", &mut handler);
    assert!(err == Error::Invalid_Tag_Value, "err {:?}", err);
    assert!(
        handler.last.line == 3 && handler.last.column == 1,
        "pos {}:{}",
        handler.last.line,
        handler.last.column
    );
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_xml_declaration() {
    let none = Option_Flags::EMPTY;
    let cases = [
        case("<?xml version=\"1.0\"?><a/>", none, Error::None, "a{}"),
        case(
            "<?xml version='1.1' encoding='UTF-8' standalone='yes' ?><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case(
            "<?xml version=\"1.0\" standalone=\"no\"?><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case("<?xml version=\"1.5\"?><a/>", none, Error::None, "a{}"),
        case(
            "<?xml\tversion = \"1.0\"\nencoding=\"x-a.b_c-1\"\n?><a/>",
            none,
            Error::None,
            "a{}",
        ),
        case(
            "<?XML version=\"1.0\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"2.0\"?><a/>",
            none,
            Error::Unsupported_Version,
            "",
        ),
        case(
            "<?xml version=\"1.\"?><a/>",
            none,
            Error::Unsupported_Version,
            "",
        ),
        case(
            "<?xml version=\"1.0 \"?><a/>",
            none,
            Error::Unsupported_Version,
            "",
        ),
        case(
            "<?xml version=\"1.0a\"?><a/>",
            none,
            Error::Unsupported_Version,
            "",
        ),
        case("<?xml?><a/>", none, Error::Invalid_Prolog, ""),
        case("<?xml ?><a/>", none, Error::Invalid_Prolog, ""),
        case(
            "<?xml encoding=\"utf-8\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml encoding=\"utf-8\" version=\"1.0\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" standalone=\"yes\" encoding=\"utf-8\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" version=\"1.0\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" foo=\"bar\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" encoding=\"8bit\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" encoding=\"\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" encoding=\"utf 8\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\" standalone=\"maybe\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\"encoding=\"utf-8\"?><a/>",
            none,
            Error::Invalid_Prolog,
            "",
        ),
        case(
            "<?xml version=\"1.0\"? ><a/>",
            none,
            Error::Unexpected_Token,
            "",
        ),
        case(
            "<?xmlversion=\"1.0\"?><a/>",
            none,
            Error::Unexpected_Token,
            "",
        ),
        case(
            "<?xml version=\"1.<0\"?><a/>",
            none,
            Error::Invalid_Tag_Value,
            "",
        ),
    ];
    run_review_cases(&cases);
    let mut silent = Silent;
    let (doc, err) = parse_string(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?><a/>",
        default_options(),
        "",
        &mut silent,
    );
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => {
            assert!(d.prologue.len() == 3, "prologue len");
            assert!(d.encoding == Encoding::UTF_8, "encoding");
            assert!(d.prologue[0].val == "1.0", "version");
            assert!(d.prologue[1].val == "UTF-8", "encoding val");
            assert!(d.prologue[2].key == "standalone", "standalone");
        }
        None => panic!("missing doc"),
    }
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_error_positions() {
    struct Case {
        src: &'static str,
        err: Error,
        line: i32,
        column: i32,
    }
    let cases = [
        Case {
            src: "<a>\n<!--\n\n\n",
            err: Error::Unclosed_Comment,
            line: 2,
            column: 5,
        },
        Case {
            src: "<a>\n<![CDATA[\n\n",
            err: Error::Premature_EOF,
            line: 2,
            column: 1,
        },
        Case {
            src: "<a\n b=\"1\"\n b=\"2\n\n\"/>",
            err: Error::Duplicate_Attribute,
            line: 3,
            column: 2,
        },
        Case {
            src: "<a b=\"1\" b=\"2\"/>",
            err: Error::Duplicate_Attribute,
            line: 1,
            column: 10,
        },
        Case {
            src: "<?xml\nversion=\"1.0\"\nencoding=\"\n\"?><a/>",
            err: Error::Invalid_Prolog,
            line: 3,
            column: 1,
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let mut handler = Remember_Pos {
            last: Pos::default(),
        };
        let (doc, err) = parse_string(c.src, default_options(), "", &mut handler);
        assert!(
            err == c.err,
            "{:?}: expected {:?}, got {:?}",
            c.src,
            c.err,
            err
        );
        assert!(
            handler.last.line == c.line && handler.last.column == c.column,
            "{:?}: expected {}:{}, got {}:{}",
            c.src,
            c.line,
            c.column,
            handler.last.line,
            handler.last.column
        );
        destroy(doc);
        i += 1;
    }
    return;
}

#[test]
fn xml_test_review_error_messages() {
    let mut handler = Remember_Message {
        last: Pos::default(),
        messages: Vec::new(),
    };
    let (doc, err) = parse_string("<a><!\"100%v\n\"></a>", default_options(), "", &mut handler);
    assert!(err == Error::Unexpected_Token, "err {:?}", err);
    let mut found = false;
    let mut i = 0usize;
    while i < handler.messages.len() {
        let m = &handler.messages[i];
        assert!(!m.contains("%!"), "unformatted message: {:?}", m);
        if m.contains("\"100%v\"") {
            found = true;
        }
        i += 1;
    }
    assert!(
        found,
        "no message quotes the literal: {:?}",
        handler.messages
    );
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_many_attributes() {
    struct Case {
        count: usize,
        dup_of: usize,
        dup_at: i32,
        err: Error,
    }
    let cases = [
        Case {
            count: 40,
            dup_of: 0,
            dup_at: -1,
            err: Error::None,
        },
        Case {
            count: 40,
            dup_of: 3,
            dup_at: 35,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 40,
            dup_of: 33,
            dup_at: 34,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 40,
            dup_of: 0,
            dup_at: 32,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 40,
            dup_of: 31,
            dup_at: 32,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 32,
            dup_of: 0,
            dup_at: 31,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 5000,
            dup_of: 4000,
            dup_at: 4999,
            err: Error::Duplicate_Attribute,
        },
        Case {
            count: 5000,
            dup_of: 0,
            dup_at: -1,
            err: Error::None,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut src = String::from("<a");
        let mut i = 0usize;
        while i < c.count {
            let idx = if i as i32 == c.dup_at { c.dup_of } else { i };
            src.push_str(&format!(" k{}=\"{}\"", idx, i));
            i += 1;
        }
        src.push_str("/>");
        let mut silent = Silent;
        let (doc, err) = parse_string(&src, default_options(), "", &mut silent);
        assert!(
            err == c.err,
            "{} attributes, k{} at {}: expected {:?}, got {:?}",
            c.count,
            c.dup_of,
            c.dup_at,
            c.err,
            err
        );
        if err == Error::None && c.err == Error::None {
            match &doc {
                Some(d) => {
                    let attribs = &d.elements[0].attribs;
                    assert!(attribs.len() == c.count, "attribs len");
                    let last = format!("k{}", c.count - 1);
                    assert!(attribs[c.count - 1].key == last, "last key");
                }
                None => panic!("missing doc"),
            }
        }
        destroy(doc);
        ci += 1;
    }
    return;
}

#[test]
fn xml_test_review_text_whitespace() {
    let none = Option_Flags::EMPTY;
    let trim = flags1(Option_Flag::Trim_Whitespace);
    let intern = flags1(Option_Flag::Intern_Comments);
    let intern_trim = flags2(Option_Flag::Intern_Comments, Option_Flag::Trim_Whitespace);
    let intern_keep = flags2(
        Option_Flag::Intern_Comments,
        Option_Flag::Keep_Tag_Body_Comments,
    );
    let cases = [
        case(
            "<a> x <b/> y </a>",
            none,
            Error::None,
            r#"a{" x ",b{}," y "}"#,
        ),
        case("<a> x <b/> y </a>", trim, Error::None, r#"a{"x",b{},"y"}"#),
        case(
            "<a>\n  <b/>\n</a>",
            none,
            Error::None,
            r#"a{"\n  ",b{},"\n"}"#,
        ),
        case("<a>\n  <b/>\n</a>", trim, Error::None, r#"a{b{}}"#),
        case("<a>\n <!--c-->\n</a>", none, Error::None, r#"a{"\n \n"}"#),
        case(
            "<a>\n <!--c-->\n</a>",
            intern,
            Error::None,
            r#"a{"\n ",!"c","\n"}"#,
        ),
        case(
            "<a>\n <!--c-->\n</a>",
            intern_trim,
            Error::None,
            r#"a{!"c"}"#,
        ),
        case(
            "<a>x <!--c--> y</a>",
            intern_keep,
            Error::None,
            r#"a{"x <!--c--> y"}"#,
        ),
        case(
            "<a b=\" x\ty\nz \"/>",
            none,
            Error::None,
            r#"a[b=" x y z "]{}"#,
        ),
        case(
            "<a b=\" x\ty\nz \"/>",
            trim,
            Error::None,
            r#"a[b="x y z"]{}"#,
        ),
        case(
            "<a b=\"&#10;&#9;\"/>",
            none,
            Error::None,
            r#"a[b="\n\t"]{}"#,
        ),
        case("<a b=\"a&#32; b\"/>", none, Error::None, r#"a[b="a  b"]{}"#),
        case("<a b=\"a&#32; b\"/>", trim, Error::None, r#"a[b="a b"]{}"#),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_references() {
    let none = Option_Flags::EMPTY;
    let sgml = flags1(Option_Flag::Decode_SGML_Entities);
    let ignore = flags1(Option_Flag::Ignore_Unsupported);
    let error = flags1(Option_Flag::Error_On_Unsupported);
    let cases = [
        case(
            "<a>&lt;&#65;<![CDATA[&amp;]]></a>",
            none,
            Error::None,
            r#"a{"<A&amp;"}"#,
        ),
        case("<a>&</a>", none, Error::Invalid_Token, ""),
        case("<a>&;</a>", none, Error::Invalid_Token, ""),
        case("<a>&amp</a>", none, Error::Invalid_Token, ""),
        case("<a>&#0;</a>", none, Error::Invalid_Token, ""),
        case("<a b=\"&\"/>", none, Error::Invalid_Token, ""),
        case("<a>&copy;</a>", none, Error::Unknown_Entity, ""),
        case("<a>&copy;</a>", sgml, Error::None, "a{\"\u{a9}\"}"),
        case("<a b=\"&copy;\"/>", none, Error::Unknown_Entity, ""),
        case("<a b=\"&copy;\"/>", sgml, Error::None, "a[b=\"\u{a9}\"]{}"),
        case("<a>&nosuch;</a>", sgml, Error::Unknown_Entity, ""),
        case(
            "<a b=\"&nGt;\">&nGt;</a>",
            sgml,
            Error::None,
            "a[b=\"\u{226b}\\u20d2\"]{\"\u{226b}\\u20d2\"}",
        ),
        case(
            "<!DOCTYPE a [<!ENTITY e \"x\">]><a b=\"&e;\">&e;</a>",
            ignore,
            Error::None,
            r#"a[b="&e;"]{"&e;"}"#,
        ),
        case(
            "<!DOCTYPE a SYSTEM \"a.dtd\"><a>&e;</a>",
            ignore,
            Error::None,
            r#"a{"&e;"}"#,
        ),
        case(
            "<!DOCTYPE a [<!ENTITY e \"x\">]><a>&e;</a>",
            error,
            Error::Unknown_Entity,
            "",
        ),
        case(
            "<!DOCTYPE a [<!ENTITY e \"x\">]><a>&e;</a>",
            none,
            Error::Unknown_Entity,
            "",
        ),
        case("<!DOCTYPE a><a>&e;</a>", ignore, Error::Unknown_Entity, ""),
    ];
    run_review_cases(&cases);
    return;
}

#[test]
fn xml_test_review_decode_in_place() {
    let src_owned = String::from("<a b=\"x&amp;y\">p&lt;q<![CDATA[r]]></a>");
    let src = src_owned.as_str();

    let mut buf = src.as_bytes().to_vec();
    let opts = Options {
        flags: flags1(Option_Flag::Input_May_Be_Modified),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_bytes(&mut buf, opts.clone(), "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => {
            let val = &d.elements[0].attribs[0].val;
            assert!(val == "x&y", "val {:?}", val);
            match &d.elements[0].value[0] {
                Value::String(body) => assert!(body == "p<qr", "body {:?}", body),
                Value::Element_ID(_) => panic!("value type"),
            }
        }
        None => panic!("missing doc"),
    }
    destroy(doc);

    let mut src2 = src.as_bytes().to_vec();
    let (doc2, err2) = parse_bytes(&mut src2, default_options(), "", &mut silent);
    assert!(err2 == Error::None, "err2 {:?}", err2);
    assert!(src2 == src.as_bytes(), "source modified");
    destroy(doc2);

    let (doc3, err3) = parse_string(src, opts, "", &mut silent);
    assert!(err3 == Error::None, "err3 {:?}", err3);
    assert!(src_owned == src, "source modified");
    destroy(doc3);
    return;
}

#[test]
fn xml_test_review_decode_error_positions() {
    struct Case {
        src: &'static str,
        err: Error,
        line: i32,
        column: i32,
    }
    let cases = [
        Case {
            src: "<a>\n  &nosuch;</a>",
            err: Error::Unknown_Entity,
            line: 2,
            column: 3,
        },
        Case {
            src: "<a b=\"x\n &\"/>",
            err: Error::Invalid_Token,
            line: 2,
            column: 2,
        },
        Case {
            src: "<a>&amp;\nxxxxxxxx<b c=\"&bad;\n\"/></a>",
            err: Error::Unknown_Entity,
            line: 2,
            column: 15,
        },
        Case {
            src: "<a b=\"&amp;\nxxxxxxxxx\">&bad;\n</a>",
            err: Error::Unknown_Entity,
            line: 2,
            column: 12,
        },
        Case {
            src: "<a b=\"&amp;\nxxxxxxxx\">yy<!--\n",
            err: Error::Unclosed_Comment,
            line: 2,
            column: 17,
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let mut handler = Remember_Pos {
            last: Pos::default(),
        };
        let (doc, err) = parse_string(c.src, default_options(), "", &mut handler);
        assert!(
            err == c.err,
            "{:?}: expected {:?}, got {:?}",
            c.src,
            c.err,
            err
        );
        assert!(
            handler.last.line == c.line && handler.last.column == c.column,
            "{:?}: expected {}:{}, got {}:{}",
            c.src,
            c.line,
            c.column,
            handler.last.line,
            handler.last.column
        );
        destroy(doc);
        i += 1;
    }
    return;
}

struct String_Writer {
    out: Vec<u8>,
}

impl Writer for String_Writer {
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error) {
        self.out.extend_from_slice(p);
        return (p.len(), IO_Error::None);
    }
}

struct Fixed_Writer {
    buf: Vec<u8>,
    len: usize,
}

impl Writer for Fixed_Writer {
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error) {
        let mut count = p.len();
        if count > self.buf.len() - self.len {
            count = self.buf.len() - self.len;
        }
        let mut i = 0usize;
        while i < count {
            self.buf[self.len + i] = p[i];
            i += 1;
        }
        self.len += count;
        if count < p.len() {
            return (count, IO_Error::Short_Write);
        }
        return (count, IO_Error::None);
    }
}

#[test]
fn xml_test_review_debug_print() {
    let src = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE a [<!ELEMENT a ANY>]>\n<!--top-->\n<a x=\"1\">t<!--c--><b/></a>";
    let expected = "[XML Prolog]\n\tversion: 1.0\n\tencoding: UTF-8\n[Encoding] UTF_8\n[DOCTYPE]  a\n\t[<!ELEMENT a ANY>]\n[Pre-root comment]  top\n --- \n\t<a>\n\t\t[Value] t\n\t\t[COMMENT] c\n\t\t<b>\n\t\t[Attr] x: 1\n --- \n";
    let opts = Options {
        flags: flags1(Option_Flag::Intern_Comments),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_string(src, opts, "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => {
            let mut w = String_Writer { out: Vec::new() };
            let res = print(&mut w, Some(d));
            assert!(res.1 == IO_Error::None, "print err");
            let text = match std::str::from_utf8(&w.out) {
                Ok(s) => s,
                Err(_) => panic!("print utf8"),
            };
            assert!(text == expected, "print {:?}", text);
            assert!(
                res.0 == expected.len(),
                "written {} want {}",
                res.0,
                expected.len()
            );
            let mut size = 0usize;
            while size < expected.len() {
                let mut fixed = Fixed_Writer {
                    buf: vec![0u8; size],
                    len: 0,
                };
                let r = print(&mut fixed, Some(d));
                assert!(r.1 != IO_Error::None, "size {}: expected write error", size);
                assert!(r.0 == fixed.len, "size {}: written {}", size, r.0);
                let got = match std::str::from_utf8(&fixed.buf[..fixed.len]) {
                    Ok(s) => s,
                    Err(_) => panic!("fixed utf8"),
                };
                assert!(got == &expected[..r.0], "size {}: output {:?}", size, got);
                size += 1;
            }
        }
        None => panic!("missing doc"),
    }
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_find_child_by_ident() {
    let src = r#"<a>t<b i="0"/><!--c--><c/><b i="1"><b i="x"/></b><b i="2"/></a>"#;
    let opts = Options {
        flags: flags1(Option_Flag::Intern_Comments),
        expected_doctype: String::new(),
    };
    let mut silent = Silent;
    let (doc, err) = parse_string(src, opts, "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    let d = match &doc {
        Some(v) => v,
        None => panic!("missing doc"),
    };
    let b1_res = find_child_by_ident(d, 0, "b", 1);
    let c_res = find_child_by_ident(d, 0, "c", 0);
    assert!(b1_res.1 && c_res.1, "initial finds");
    let b1 = b1_res.0;
    let c = c_res.0;
    struct Find_Case {
        parent: Element_ID,
        ident: &'static str,
        nth: i32,
        want: &'static str,
    }
    let cases = [
        Find_Case {
            parent: 0,
            ident: "b",
            nth: 0,
            want: "b0",
        },
        Find_Case {
            parent: 0,
            ident: "b",
            nth: 1,
            want: "b1",
        },
        Find_Case {
            parent: 0,
            ident: "b",
            nth: 2,
            want: "b2",
        },
        Find_Case {
            parent: 0,
            ident: "b",
            nth: 3,
            want: "",
        },
        Find_Case {
            parent: 0,
            ident: "c",
            nth: 0,
            want: "c",
        },
        Find_Case {
            parent: 0,
            ident: "c",
            nth: 1,
            want: "",
        },
        Find_Case {
            parent: 0,
            ident: "",
            nth: 0,
            want: "",
        },
        Find_Case {
            parent: 0,
            ident: "t",
            nth: 0,
            want: "",
        },
        Find_Case {
            parent: 0,
            ident: "a",
            nth: 0,
            want: "",
        },
        Find_Case {
            parent: 0,
            ident: "B",
            nth: 0,
            want: "",
        },
        Find_Case {
            parent: b1,
            ident: "b",
            nth: 0,
            want: "bx",
        },
        Find_Case {
            parent: b1,
            ident: "b",
            nth: 1,
            want: "",
        },
        Find_Case {
            parent: c,
            ident: "b",
            nth: 0,
            want: "",
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let f = &cases[i];
        let res = find_child_by_ident(d, f.parent, f.ident, f.nth);
        let found = res.1;
        let id = res.0;
        let mut got = String::new();
        if found {
            let av = find_attribute_val_by_key(d, id, "i");
            got.push_str(&d.elements[id as usize].ident);
            got.push_str(av.0);
        }
        assert!(
            found == !f.want.is_empty() && got == f.want,
            "{} {:?} {}: expected {:?}, got {:?} (found = {})",
            f.parent,
            f.ident,
            f.nth,
            f.want,
            got,
            found
        );
        i += 1;
    }
    destroy(doc);
    return;
}

#[test]
fn xml_test_review_find_attribute_val_by_key() {
    let src = r#"<a k="v" e="" amp="x&amp;y" K="upper"><b/></a>"#;
    let mut silent = Silent;
    let (doc, err) = parse_string(src, default_options(), "", &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    let d = match &doc {
        Some(v) => v,
        None => panic!("missing doc"),
    };
    struct Key_Case {
        parent: Element_ID,
        key: &'static str,
        val: &'static str,
        found: bool,
    }
    let cases = [
        Key_Case {
            parent: 0,
            key: "k",
            val: "v",
            found: true,
        },
        Key_Case {
            parent: 0,
            key: "e",
            val: "",
            found: true,
        },
        Key_Case {
            parent: 0,
            key: "amp",
            val: "x&y",
            found: true,
        },
        Key_Case {
            parent: 0,
            key: "K",
            val: "upper",
            found: true,
        },
        Key_Case {
            parent: 0,
            key: "x",
            val: "",
            found: false,
        },
        Key_Case {
            parent: 0,
            key: "",
            val: "",
            found: false,
        },
        Key_Case {
            parent: 1,
            key: "k",
            val: "",
            found: false,
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let got = find_attribute_val_by_key(d, c.parent, c.key);
        assert!(
            got.0 == c.val && got.1 == c.found,
            "{} {:?}: expected {:?} {}, got {:?} {}",
            c.parent,
            c.key,
            c.val,
            c.found,
            got.0,
            got.1
        );
        i += 1;
    }
    destroy(doc);
    return;
}

fn oom_document() -> String {
    let mut b = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><!-- before --><r");
    let mut i = 0usize;
    while i < 12 {
        b.push_str(&format!(" a{}=\"&amp;{}\"", i, i));
        i += 1;
    }
    b.push_str(" long=\"");
    let mut k = 0usize;
    while k < 2000 {
        b.push('x');
        k += 1;
    }
    b.push_str("\">&lt;body&gt;");
    let mut e = 0usize;
    while e < 1100 {
        b.push_str("<e/>");
        e += 1;
    }
    b.push_str("<!-- inside --></r>");
    return b;
}

fn oom_small_document() -> String {
    let mut b = String::from("<r");
    let mut i = 0usize;
    while i < 12 {
        b.push_str(&format!(" a{}=\"{}\"", i, i));
        i += 1;
    }
    b.push_str(">&lt;");
    let mut k = 0usize;
    while k < 300 {
        b.push('x');
        k += 1;
    }
    b.push_str("&gt;</r>");
    return b;
}

#[test]
fn test_oom_load_from_file() {
    let path = asset_path("I18N/nl_NL-qt-ts.ts");
    let mut silent = Silent;
    let opts = Options {
        flags: flags2(
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Intern_Comments,
        ),
        expected_doctype: String::new(),
    };
    let (doc, err) = load_from_file(&path, opts, &mut silent);
    assert!(err == Error::None, "err {:?}", err);
    match &doc {
        Some(d) => assert!(d.element_count == 24, "elements {}", d.element_count),
        None => panic!("missing doc"),
    }
    destroy(doc);
    return;
}

#[test]
fn test_oom_parse() {
    let data = oom_document();
    let configs = [
        flags3(
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Intern_Comments,
            Option_Flag::Decode_SGML_Entities,
        ),
        flags2(
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Intern_Comments,
        ),
        flags1(Option_Flag::Ignore_Unsupported),
    ];
    let want_counts = [1102u32, 1102, 1101];
    let mut i = 0usize;
    while i < configs.len() {
        let opts = Options {
            flags: configs[i],
            expected_doctype: String::new(),
        };
        let mut silent = Silent;
        let (doc, err) = parse_string(&data, opts, "", &mut silent);
        assert!(err == Error::None, "config {}: err {:?}", i, err);
        match &doc {
            Some(d) => assert!(
                d.element_count == want_counts[i],
                "elements {}",
                d.element_count
            ),
            None => panic!("missing doc"),
        }
        destroy(doc);
        i += 1;
    }
    let small = oom_small_document();
    let small_configs = [
        flags2(
            Option_Flag::Ignore_Unsupported,
            Option_Flag::Decode_SGML_Entities,
        ),
        flags1(Option_Flag::Ignore_Unsupported),
    ];
    let mut si = 0usize;
    while si < small_configs.len() {
        let opts = Options {
            flags: small_configs[si],
            expected_doctype: String::new(),
        };
        let mut silent = Silent;
        let (doc, err) = parse_string(&small, opts, "", &mut silent);
        assert!(err == Error::None, "small config {}: err {:?}", si, err);
        match &doc {
            Some(d) => assert!(d.element_count == 1, "elements {}", d.element_count),
            None => panic!("missing doc"),
        }
        destroy(doc);
        si += 1;
    }
    return;
}
