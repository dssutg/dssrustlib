// Package bnf parses and serializes BNF grammars.
//
// The accepted grammar is BNF without extensions: a grammar is a list of
// productions of the form `<name> ::= <alternatives>;`, an alternative list is
// `<expr> | <expr> | ...`, and an expression is a sequence of terminals
// (`"text"`) and nonterminals (`<name>`). Whitespace between the pieces is
// free: it carries no meaning, and the serializer writes it canonically.
//
// Ported from the original bnf package: `index.ts` maps to this crate root,
// `parser.ts` to the `parser` module and `serializer.ts` to the `serializer`
// module. The original builds its parse tree from plain JavaScript objects
// tagged with a string `type` field; the tags map to the node types in the
// `node` module instead.
//
// `Syntax_Error` keeps the original's `SyntaxError` name, spelled the way the
// other ported error names in this workspace are; the lint allow is for it.
#![allow(non_camel_case_types)]

mod node;
mod parser;
mod serializer;

pub use node::{Expression, Grammar, Nonterminal, Production, Term, Terminal};
pub use parser::{parse_bnf, Syntax_Error};
pub use serializer::{
    serialize_bnf, serialize_expression, serialize_nonterminal, serialize_production,
    serialize_term, serialize_terminal,
};

#[cfg(test)]
mod parser_test;

#[cfg(test)]
mod serializer_test;
