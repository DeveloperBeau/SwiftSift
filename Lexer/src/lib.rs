//! Lossless tokenization of the supported Swift source subset.
mod Characters;
mod NumberContext;
#[path = "Lexer.rs"]
mod Scanning;
mod Spellings;
mod Strings;

pub use crate::Scanning::Lexer;
