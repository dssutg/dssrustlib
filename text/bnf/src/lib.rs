// Package bnf parses and serializes BNF grammars.
// The accepted grammar is BNF without extensions: a grammar is a list of productions of the form `<name> ::= <alternatives>;`, an alternative list is `<expr> | <expr> | ...`, and an expression is a sequence of terminals (`"text"`) and nonterminals (`<name>`). Whitespace between the pieces is free: it carries no meaning, and the serializer writes it canonically.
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
