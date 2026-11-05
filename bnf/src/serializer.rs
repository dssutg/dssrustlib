// Port of the original serializer.ts. The original's `serializeBNF` dispatches
// on the node's `type` string and falls through to an "Unknown node type"
// error; the port routes each node type to the free function written for it,
// so that error is statically unreachable and left out.

use crate::node::{Expression, Grammar, Nonterminal, Production, Term, Terminal};

// escape replaces every character the BNF source form cannot carry literally
// with its escape sequence: backslash, quote, newline, tab.
//
// [port] The original chains four `.replace()` calls, backslash first; a
// single pass over the characters is equivalent — no replacement here can
// introduce a character a later pass would rewrite.
fn escape(text: &str) -> String {
    let mut ret = String::with_capacity(text.len());

    for ch in text.chars() {
        match ch {
            '\\' => ret.push_str("\\\\"),
            '"' => ret.push_str("\\\""),
            '\n' => ret.push_str("\\n"),
            '\t' => ret.push_str("\\t"),
            ch => ret.push(ch),
        }
    }

    ret
}

// Serializes a terminal node: its text, escaped, in quotes.
pub fn serialize_terminal(node: &Terminal) -> String {
    format!("\"{}\"", escape(&node.text))
}

// Serializes a nonterminal node: its text, escaped, in angle brackets.
//
// The parser only produces names the quotes-and-brackets rules allow, so the
// escapes never fire for a parsed name; they matter for nodes built by
// hand, which may carry any text at all.
pub fn serialize_nonterminal(node: &Nonterminal) -> String {
    format!("<{}>", escape(&node.text))
}

// Serializes a term: the terminal or nonterminal it wraps.
pub fn serialize_term(node: &Term) -> String {
    match node {
        Term::Terminal(node) => serialize_terminal(node),
        Term::Nonterminal(node) => serialize_nonterminal(node),
    }
}

// Serializes an expression node: its terms joined with single spaces.
//
// The whitespace the parser saw between the terms is not preserved, as in the
// original; the serializer writes the canonical single space.
pub fn serialize_expression(node: &Expression) -> String {
    let serialized: Vec<String> = node.terms.iter().map(serialize_term).collect();

    serialized.join(" ")
}

// Serializes a production node: `<lhs> ::= <rhs1> | <rhs2>;`
pub fn serialize_production(node: &Production) -> String {
    let serialized: Vec<String> = node.rhs.iter().map(serialize_expression).collect();

    format!(
        "{} ::= {};",
        serialize_nonterminal(&node.lhs),
        serialized.join(" | ")
    )
}

// Serializes a grammar node: its productions, one per line, with no trailing
// newline.
pub fn serialize_bnf(node: &Grammar) -> String {
    let serialized: Vec<String> = node.productions.iter().map(serialize_production).collect();

    serialized.join("\n")
}
