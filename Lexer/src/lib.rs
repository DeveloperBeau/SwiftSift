//! Lossless tokenization of the supported Swift source subset.
mod Characters;
#[path = "Lexer.rs"]
mod Scanning;
mod Strings;

pub use crate::Scanning::Lexer;
