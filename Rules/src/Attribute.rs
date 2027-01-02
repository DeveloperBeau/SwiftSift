use super::CastType;
use Entities::{Token, TokenKind};

// A qualified attribute name stays active through its generic arguments.
// Its argument list contains values even in a member or parameter declaration.
#[derive(Clone, Copy, Default)]
pub(super) enum Attribute {
    #[default]
    absent,
    name,
    component,
    arguments(usize),
}

impl Attribute {
    pub(super) fn advance(&mut self, token: &Token, text: &str) {
        use self::Attribute::*;
        *self = match (*self, token.kind, text) {
            (arguments(level), TokenKind::symbol, text) if CastType::opensArguments(text) => {
                arguments(level + 1)
            }
            (arguments(level), TokenKind::symbol, closes) if closes.starts_with('>') => {
                match CastType::closingAngles(closes.strip_suffix('&').unwrap_or(closes)) {
                    Some(count) if count == level => component,
                    Some(count) if count < level => arguments(level - count),
                    _ => absent,
                }
            }
            (arguments(_), TokenKind::symbol, ";" | "{" | "}" | "=") => absent,
            (arguments(_), _, _) => *self,
            (_, TokenKind::symbol, "@") => name,
            (name, TokenKind::word, _) => component,
            (component, TokenKind::symbol, ".") => name,
            (component, TokenKind::symbol, text) if CastType::opensArguments(text) => arguments(1),
            _ => absent,
        }
    }
}
