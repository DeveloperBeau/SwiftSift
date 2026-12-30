use Entities::{Span, Statement, Token, TokenKind};
use Parser::Parser;

pub fn parse(parts: &[(TokenKind, &str)]) -> Result<Vec<Statement>, String> {
    let mut source = String::new();
    let tokens: Vec<_> = parts
        .iter()
        .map(|&(kind, text)| {
            let start = source.len();
            source.push_str(text);
            Token {
                kind,
                span: Span::new(&source, start, source.len()).unwrap(),
            }
        })
        .collect();
    Parser.statements(&source, &tokens)
}
