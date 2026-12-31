//! Lossless tokenization of the supported Swift source subset.
mod BareSlash;
mod Characters;
mod ExtendedPattern;
mod NumberContext;
mod PatternContext;
mod Scanner;
#[path = "Lexer.rs"]
mod Scanning;
mod Spellings;
mod Strings;

pub use crate::Scanning::Lexer;
