//! Tokenizes regular expression patterns.
//! The tokenizer walks the pattern rune by rune, records the literal text of each token, and inserts implicit `Concatenate` tokens between adjacent atoms.

use crate::common::{self, Flags};
use crate::utf8;

/// The kind of a token produced by the regex tokenizer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token_Kind {
    /// An invalid token, produced after a lexical error.
    Invalid,
    /// The end of the pattern.
    EOF,
    /// A literal rune.
    Rune,
    /// The wildcard `.`.
    Wildcard,
    /// Alternation `|`.
    Alternate,
    /// Implicit concatenation inserted between adjacent atoms.
    Concatenate,
    /// Greedy `*`.
    Repeat_Zero,
    /// Non-greedy `*?`.
    Repeat_Zero_Non_Greedy,
    /// Greedy `+`.
    Repeat_One,
    /// Non-greedy `+?`.
    Repeat_One_Non_Greedy,
    /// Bounded repetition `{...}`.
    Repeat_N,
    /// Greedy `?`.
    Optional,
    /// Non-greedy `??`.
    Optional_Non_Greedy,
    /// A bracket class `[...]`.
    Rune_Class,
    /// Opening capture group `(`.
    Open_Paren,
    /// Opening non-capture group `(?:`.
    Open_Paren_Non_Capture,
    /// Closing group `)`.
    Close_Paren,
    /// Start anchor `^`.
    Anchor_Start,
    /// End anchor `$`.
    Anchor_End,
    /// Word boundary `\b`.
    Word_Boundary,
    /// Non-word boundary `\B`.
    Non_Word_Boundary,
}

/// A single token from the pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// The token kind.
    pub kind: Token_Kind,
    /// The literal text attached to the token, if any.
    pub text: Vec<u8>,
    /// The byte offset in the pattern where the token started.
    pub pos: usize,
}

/// Tokenizer state.
pub struct Tokenizer<'a> {
    /// The flags controlling tokenization.
    pub flags: Flags,
    /// The pattern bytes being tokenized.
    pub src: &'a [u8],
    /// The current rune, or -1 at the end of input.
    pub ch: i32,
    /// Byte offset of the current rune.
    pub offset: usize,
    /// Byte offset just past the current rune.
    pub read_offset: usize,
    /// The kind of the previous token emitted.
    pub last_token_kind: Token_Kind,
    /// A token held back so an implicit concatenation can be emitted first.
    pub held_token: Option<Token>,
    /// A lexical error encountered while advancing.
    pub error_state: Error,
    /// Current nesting depth of parentheses.
    pub paren_depth: i32,
}

/// A tokenizer lexical error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// A NUL byte appeared in the pattern.
    Illegal_Null_Character,
    /// A malformed UTF-8 codepoint appeared in the pattern.
    Illegal_Codepoint,
    /// A byte order mark appeared somewhere other than the start.
    Illegal_Byte_Order_Mark,
}

/// Initializes a tokenizer over `str` with the given flags.
pub fn init<'a>(t: &mut Tokenizer<'a>, str: &'a [u8], flags: Flags) {
    t.flags = flags;
    t.src = str;
    t.ch = 0;
    t.offset = 0;
    t.read_offset = 0;
    t.last_token_kind = Token_Kind::Invalid;
    t.held_token = None;
    t.error_state = Error::None;
    t.paren_depth = 0;
    t.error_state = advance_rune(t);
    return;
}

/// Peeks a byte at `read_offset + offset`, returning 0 past the end.
pub fn peek_byte(t: &Tokenizer, offset: usize) -> u8 {
    let at = t.read_offset + offset;
    if at < t.src.len() {
        return t.src[at];
    }
    return 0;
}

/// Advances the tokenizer to the next rune and returns any lexical error.
pub fn advance_rune(t: &mut Tokenizer) -> Error {
    if t.error_state != Error::None {
        return t.error_state;
    }

    let mut err = Error::None;

    if t.read_offset < t.src.len() {
        t.offset = t.read_offset;
        let first = t.src[t.read_offset];
        let mut r = first as i32;
        let mut w: usize = 1;

        if r == 0 {
            err = Error::Illegal_Null_Character;
        } else if r >= utf8::RUNE_SELF {
            let decoded = utf8::decode_rune(&t.src[t.read_offset..]);
            r = decoded.0;
            w = decoded.1;
            if r == utf8::RUNE_ERROR && w == 1 {
                err = Error::Illegal_Codepoint;
            } else if r == utf8::RUNE_BOM && t.offset > 0 {
                err = Error::Illegal_Byte_Order_Mark;
            }
        }
        t.read_offset += w;
        t.ch = r;
    } else {
        t.offset = t.src.len();
        t.ch = -1;
    }

    t.error_state = err;
    return err;
}

/// Scans the body of a `[...]` rune class and returns its text.
/// The tokenizer has consumed the opening bracket; this walks until an unescaped closing bracket or input end. The bool result reports success.
pub fn scan_class(t: &mut Tokenizer) -> (Vec<u8>, bool) {
    let start = t.read_offset;

    loop {
        advance_rune(t);
        if t.ch == -1 || t.error_state != Error::None {
            return (Vec::new(), false);
        }

        if t.ch == b'\\' as i32 {
            advance_rune(t);
            continue;
        }

        if t.ch == b']' as i32 {
            return (t.src[start..t.offset].to_vec(), true);
        }
    }
}

/// Scans the body of a `{...}` repetition and returns its text.
pub fn scan_repeat(t: &mut Tokenizer) -> (Vec<u8>, bool) {
    let start = t.read_offset;

    loop {
        advance_rune(t);
        if t.ch == -1 || t.error_state != Error::None {
            return (Vec::new(), false);
        }
        if t.ch == b'}' as i32 {
            return (t.src[start..t.offset].to_vec(), true);
        }
    }
}

/// Consumes a non-greedy suffix `?` if present.
pub fn scan_non_greedy(t: &mut Tokenizer) -> bool {
    if peek_byte(t, 0) == b'?' {
        advance_rune(t);
        return true;
    }
    return false;
}

/// Consumes a comment from `#` through the end of its line.
pub fn scan_comment(t: &mut Tokenizer) {
    loop {
        advance_rune(t);
        if t.error_state != Error::None {
            return;
        }
        let ch = t.ch;
        if ch == -1 {
            return;
        }
        if ch == b'\n' as i32 {
            advance_rune(t);
            return;
        }
        if ch == b'\r' as i32 {
            advance_rune(t);
            if t.ch == b'\n' as i32 {
                advance_rune(t);
            }
            return;
        }
    }
}

/// Consumes the `?:` of a non-capture group if present.
pub fn scan_non_capture_group(t: &mut Tokenizer) -> bool {
    if peek_byte(t, 0) == b'?' && peek_byte(t, 1) == b':' {
        advance_rune(t);
        advance_rune(t);
        return true;
    }
    return false;
}

/// Scans and returns the next token.
pub fn scan(t: &mut Tokenizer) -> Token {
    let mut pos = t.offset;
    let kind: Token_Kind;
    let mut lit: Vec<u8> = Vec::new();

    if t.error_state != Error::None {
        t.error_state = Error::None;
        let token = Token {
            kind: Token_Kind::Invalid,
            text: Vec::new(),
            pos,
        };
        t.last_token_kind = token.kind;
        return token;
    }

    if let Some(mut popped) = t.held_token.take() {
        let result = Token {
            kind: popped.kind,
            text: std::mem::take(&mut popped.text),
            pos: popped.pos,
        };
        t.last_token_kind = result.kind;
        return result;
    }

    'ch_loop: loop {
        let ch = t.ch;
        if ch == -1 {
            let token = Token {
                kind: Token_Kind::EOF,
                text: Vec::new(),
                pos,
            };
            t.last_token_kind = token.kind;
            return token;
        }

        if ch == b'\\' as i32 {
            advance_rune(t);

            if t.ch == -1 {
                let token = Token {
                    kind: Token_Kind::EOF,
                    text: Vec::new(),
                    pos,
                };
                t.last_token_kind = token.kind;
                return token;
            }

            pos = t.offset;

            // NOTE: These must be kept in sync with the parser/compiler.
            let digit_class = b"0-9";
            let space_class = b"\t\n\x0c\r ";
            let word_class = b"0-9A-Z_a-z";

            let escaped = t.ch;
            if escaped == b'b' as i32 {
                kind = Token_Kind::Word_Boundary;
            } else if escaped == b'B' as i32 {
                kind = Token_Kind::Non_Word_Boundary;
            } else if escaped == b'f' as i32 {
                kind = Token_Kind::Rune;
                lit = b"\x0c".to_vec();
            } else if escaped == b'n' as i32 {
                kind = Token_Kind::Rune;
                lit = b"\n".to_vec();
            } else if escaped == b'r' as i32 {
                kind = Token_Kind::Rune;
                lit = b"\r".to_vec();
            } else if escaped == b't' as i32 {
                kind = Token_Kind::Rune;
                lit = b"\t".to_vec();
            } else if escaped == b'd' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = digit_class.to_vec();
            } else if escaped == b's' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = space_class.to_vec();
            } else if escaped == b'w' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = word_class.to_vec();
            } else if escaped == b'D' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = b"^0-9".to_vec();
            } else if escaped == b'S' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = b"^\t\n\x0c\r ".to_vec();
            } else if escaped == b'W' as i32 {
                kind = Token_Kind::Rune_Class;
                lit = b"^0-9A-Z_a-z".to_vec();
            } else {
                kind = Token_Kind::Rune;
                lit = t.src[t.offset..t.read_offset].to_vec();
            }
        } else if ch == b'.' as i32 {
            kind = Token_Kind::Wildcard;
        } else if ch == b'|' as i32 {
            kind = Token_Kind::Alternate;
        } else if ch == b'*' as i32 {
            if scan_non_greedy(t) {
                kind = Token_Kind::Repeat_Zero_Non_Greedy;
            } else {
                kind = Token_Kind::Repeat_Zero;
            }
        } else if ch == b'+' as i32 {
            if scan_non_greedy(t) {
                kind = Token_Kind::Repeat_One_Non_Greedy;
            } else {
                kind = Token_Kind::Repeat_One;
            }
        } else if ch == b'?' as i32 {
            if scan_non_greedy(t) {
                kind = Token_Kind::Optional_Non_Greedy;
            } else {
                kind = Token_Kind::Optional;
            }
        } else if ch == b'[' as i32 {
            let scanned = scan_class(t);
            if scanned.1 {
                kind = Token_Kind::Rune_Class;
                lit = scanned.0;
            } else {
                kind = Token_Kind::EOF;
            }
        } else if ch == b'{' as i32 {
            let scanned = scan_repeat(t);
            if scanned.1 {
                kind = Token_Kind::Repeat_N;
                lit = scanned.0;
            } else {
                kind = Token_Kind::EOF;
            }
        } else if ch == b'(' as i32 {
            if scan_non_capture_group(t) {
                kind = Token_Kind::Open_Paren_Non_Capture;
            } else {
                kind = Token_Kind::Open_Paren;
            }
            t.paren_depth += 1;
        } else if ch == b')' as i32 {
            kind = Token_Kind::Close_Paren;
            t.paren_depth -= 1;
        } else if ch == b'^' as i32 {
            kind = Token_Kind::Anchor_Start;
        } else if ch == b'$' as i32 {
            kind = Token_Kind::Anchor_End;
        } else {
            let mut skip = false;
            if t.flags.has(common::Flag::Ignore_Whitespace)
                && (ch == b' ' as i32
                    || ch == b'\r' as i32
                    || ch == b'\n' as i32
                    || ch == b'\t' as i32
                    || ch == b'\x0c' as i32)
            {
                advance_rune(t);
                skip = true;
            }
            if skip {
                continue 'ch_loop;
            }
            if t.ch == b'#' as i32 && t.paren_depth == 0 {
                scan_comment(t);
                continue 'ch_loop;
            }

            kind = Token_Kind::Rune;
            lit = t.src[t.offset..t.read_offset].to_vec();
        }
        break 'ch_loop;
    }

    if t.error_state != Error::None {
        t.error_state = Error::None;
        let token = Token {
            kind: Token_Kind::Invalid,
            text: Vec::new(),
            pos,
        };
        t.last_token_kind = token.kind;
        return token;
    }

    advance_rune(t);

    // The following rules decide where Concatenate tokens are automatically inserted.
    let mut prepend_concatenate = true;
    match kind {
        Token_Kind::Close_Paren
        | Token_Kind::Alternate
        | Token_Kind::Optional
        | Token_Kind::Optional_Non_Greedy
        | Token_Kind::Repeat_Zero
        | Token_Kind::Repeat_Zero_Non_Greedy
        | Token_Kind::Repeat_One
        | Token_Kind::Repeat_One_Non_Greedy
        | Token_Kind::Repeat_N => {
            prepend_concatenate = false;
        }
        Token_Kind::Invalid
        | Token_Kind::EOF
        | Token_Kind::Rune
        | Token_Kind::Wildcard
        | Token_Kind::Concatenate
        | Token_Kind::Rune_Class
        | Token_Kind::Open_Paren
        | Token_Kind::Open_Paren_Non_Capture
        | Token_Kind::Anchor_Start
        | Token_Kind::Anchor_End
        | Token_Kind::Word_Boundary
        | Token_Kind::Non_Word_Boundary => {}
    }

    if prepend_concatenate {
        match t.last_token_kind {
            Token_Kind::Invalid
            | Token_Kind::Open_Paren
            | Token_Kind::Open_Paren_Non_Capture
            | Token_Kind::Alternate => {}
            Token_Kind::EOF
            | Token_Kind::Rune
            | Token_Kind::Wildcard
            | Token_Kind::Concatenate
            | Token_Kind::Repeat_Zero
            | Token_Kind::Repeat_Zero_Non_Greedy
            | Token_Kind::Repeat_One
            | Token_Kind::Repeat_One_Non_Greedy
            | Token_Kind::Repeat_N
            | Token_Kind::Optional
            | Token_Kind::Optional_Non_Greedy
            | Token_Kind::Rune_Class
            | Token_Kind::Close_Paren
            | Token_Kind::Anchor_Start
            | Token_Kind::Anchor_End
            | Token_Kind::Word_Boundary
            | Token_Kind::Non_Word_Boundary => {
                t.held_token = Some(Token {
                    kind,
                    text: lit,
                    pos,
                });
                let token = Token {
                    kind: Token_Kind::Concatenate,
                    text: Vec::new(),
                    pos,
                };
                t.last_token_kind = token.kind;
                return token;
            }
        }
    }

    let token = Token {
        kind,
        text: lit,
        pos,
    };
    t.last_token_kind = token.kind;
    return token;
}
