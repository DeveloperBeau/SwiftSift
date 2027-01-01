use crate::Scanner::Scanner;
use Entities::{SyntaxFailure, Token};

/// A lossless scanner for Swift source.
pub struct Lexer;

impl Lexer {
    /// Returns contiguous source ranges or a diagnostic at the start of an ambiguous token.
    pub fn tokens(&self, source: &str) -> Result<Vec<Token>, String> {
        self.scan(source).map_err(|failure| failure.reason)
    }

    /// Scans the entire source and keeps the byte position of a failure.
    pub fn scan(&self, source: &str) -> Result<Vec<Token>, SyntaxFailure> {
        Scanner::new(source, false).tokens()
    }

    /// Splits quoted text into its delimiters, segments and nested Swift tokens for lexical rules.
    pub fn scanForRules(&self, source: &str) -> Result<Vec<Token>, SyntaxFailure> {
        Scanner::new(source, true).tokens()
    }
}
