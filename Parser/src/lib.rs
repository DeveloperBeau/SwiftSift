//! Top-level declarations in a restricted Swift grammar.
#[path = "Fragment.rs"]
mod Fragments;
#[path = "Scope.rs"]
mod Grammar;
#[path = "Parser.rs"]
mod Parsing;

pub use crate::Parsing::Parser;
