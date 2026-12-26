use std::fmt::Display;

use crate::node::{Expression, Grammar, Nonterminal, Production, Term, Terminal};

///
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Syntax_Error {
    pub message: String,
}

impl Display for Syntax_Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for Syntax_Error {}

const END_OF_INPUT: &str = "-1";

fn shown(ch: Option<char>) -> String {
    match ch {
        Some(ch) => ch.to_string(),
        None => END_OF_INPUT.to_string(),
    }
}

// BNFParser is the recursive-descent parser.
struct BNFParser {
    input: Vec<char>,
    pos: usize,
    line: usize,
    line_pos: usize,
}

impl BNFParser {
    fn new(input: &str) -> Self {
        BNFParser {
            input: input.chars().collect(),
            pos: 0,
            line: 1,
            line_pos: 0,
        }
    }

    fn error(&self, msg: impl Display) -> Syntax_Error {
        Syntax_Error {
            message: format!("{} at {}:{}", msg, self.line, self.line_pos),
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    // Consumes and returns one character.
    fn eat(&mut self, expected: char) -> Result<char, Syntax_Error> {
        let ch = self.peek();

        if Some(expected) != ch {
            return Err(self.error(format!("Expected `{expected}`, got `{}`", shown(ch))));
        }

        self.pos += 1;
        self.line_pos += 1;

        Ok(expected)
    }

    // <ws> ::= <space> <ws> | <empty>; <space> ::= " " | "\n" | "\t"; <empty> ::= "";
    fn ws(&mut self) -> Result<String, Syntax_Error> {
        let mut ret = String::new();

        while let Some(ch @ (' ' | '\n' | '\t')) = self.peek() {
            self.eat(ch)?;
            ret.push(ch);

            if ch == '\n' {
                // Counting the newline itself as gone keeps the columns on later lines consistent with the first line's.
                self.line += 1;
                self.line_pos = 0;
            }
        }

        Ok(ret)
    }

    // <escaped> ::= "\" | "\n" | "\t" | "\\";
    fn escaped(&mut self) -> Result<char, Syntax_Error> {
        self.eat('\\')?;

        let ch = self.peek();

        let (src, unescaped) = match ch {
            Some('n') => ('n', '\n'),
            Some('t') => ('t', '\t'),
            Some('"') => ('"', '"'),
            Some('\\') => ('\\', '\\'),
            other => return Err(self.error(format!("Invalid escape sequence: \\{}", shown(other)))),
        };

        self.eat(src)?;

        Ok(unescaped)
    }

    // <char> ::= <letter> | <digit> | <delim> | <escaped>; <letter> ::= "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j" | "k" | "l" | "m" | "n" | "o" | "p" | "q" | "r" | "s" | "t" | "u" | "v" | "w" | "x" | "y" | "z" | "A" | "B" | "C" | "D" | "E" | "F" | "G" | "H" | "I" | "J" | "K" | "L" | "M" | "N" | "O" | "P" | "Q" | "R" | "S" | "T" | "U" | "V" | "W" | "X" | "Y" | "Z"; <digit> ::= "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0"; <delim> ::= "-" | "_" | "|" | ":" | "=" | ";" | " ";
    // Besides the letters, digits and delims above, the class also accepts `/`, `(`, `)` — which its `<delim>` comment does not mention — and the backslash that starts an <escaped>. The set below mirrors the class.
    fn is_char(&self) -> bool {
        match self.peek() {
            Some(ch) => matches!(
                ch,
                'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '|' | ':' | '=' | ';'
                    | ' ' | '/' | '(' | ')' | '\\'
            ),
            // the class rejects END_OF_INPUT, which ends the text
            None => false,
        }
    }

    // <text> ::= <char> <text> | <empty>;
    fn text(&mut self) -> Result<String, Syntax_Error> {
        let mut ret = String::new();

        while self.is_char() {
            match self.peek() {
                Some('\\') => ret.push(self.escaped()?),
                Some(ch) => ret.push(self.eat(ch)?),
                // unreachable: is_char() is false past the end of input
                None => break,
            }
        }

        Ok(ret)
    }

    // <terminal_text> ::= <terminal_char> <terminal_text> | <empty>; <terminal_char> ::= <char> | "<" | ">";
    fn terminal_text(&mut self) -> Result<String, Syntax_Error> {
        let mut ret = String::new();

        loop {
            let ch = match self.peek() {
                // the text ends at the end of input
                None => break,
                Some(ch) => ch,
            };

            if !(self.is_char() || ch == '<' || ch == '>') {
                break;
            }

            if ch == '\\' {
                ret.push(self.escaped()?);
            } else {
                ret.push(self.eat(ch)?);
            }
        }

        Ok(ret)
    }

    // <terminal> ::= "\"" <terminal_text> "\"";
    fn terminal(&mut self) -> Result<Terminal, Syntax_Error> {
        self.eat('"')?;

        let text = self.terminal_text()?;

        self.eat('"')?;

        Ok(Terminal { text })
    }

    // <nonterminal> ::= "<" <text> ">";
    fn nonterminal(&mut self) -> Result<Nonterminal, Syntax_Error> {
        self.eat('<')?;

        let text = self.text()?;

        self.eat('>')?;

        Ok(Nonterminal { text })
    }

    // <term> ::= <terminal> | <nonterminal>;
    fn term(&mut self) -> Result<Term, Syntax_Error> {
        Ok(match self.peek() {
            Some('<') => Term::Nonterminal(self.nonterminal()?),
            _ => Term::Terminal(self.terminal()?),
        })
    }

    // <expression> ::= <term> <ws> <expression> | <term> <ws>;
    fn expression(&mut self) -> Result<Expression, Syntax_Error> {
        let mut terms = vec![self.term()?];

        self.ws()?;

        while matches!(self.peek(), Some('<') | Some('"')) {
            terms.push(self.term()?);
            self.ws()?;
        }

        Ok(Expression { terms })
    }

    // <expressions> ::= <expression> "|" <ws> <expressions> | <expression>;
    fn expressions(&mut self) -> Result<Vec<Expression>, Syntax_Error> {
        let mut expressions = vec![self.expression()?];

        while self.peek() == Some('|') {
            self.eat('|')?;
            self.ws()?;
            expressions.push(self.expression()?);
        }

        Ok(expressions)
    }

    // <production> ::= <nonterminal> <ws> "::=" <ws> <expressions> ";";
    fn production(&mut self) -> Result<Production, Syntax_Error> {
        let lhs = self.nonterminal()?;

        self.ws()?;
        self.eat(':')?;
        self.eat(':')?;
        self.eat('=')?;
        self.ws()?;

        let rhs = self.expressions()?;

        self.eat(';')?;

        Ok(Production { lhs, rhs })
    }

    // <grammar> ::= <production> <ws> <grammar> | <production> <ws>;
    fn grammar(&mut self) -> Result<Grammar, Syntax_Error> {
        let mut productions = vec![self.production()?];

        self.ws()?;
        while self.peek() == Some('<') {
            productions.push(self.production()?);
            self.ws()?;
        }

        Ok(Grammar { productions })
    }

    // The input must literally begin with `<` — the grammar rule starts with <production> and nothing consumes whitespace in front of it.
    fn parse(&mut self) -> Result<Grammar, Syntax_Error> {
        self.grammar()
    }
}

// Parses a BNF `input` into the node tree of the `node` module.
// On failure the [`Syntax_Error`] message names the offending character (or the `-1` end-of-input sentinel) and the `line:column` where parsing gave up — see the methods above for what each rule expects.
pub fn parse_bnf(input: &str) -> Result<Grammar, Syntax_Error> {
    BNFParser::new(input).parse()
}
