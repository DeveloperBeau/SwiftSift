use crate::Fragments::Fragment;
use Entities::{AssignmentSeparator, Span, Statement, SyntaxFailure, TokenKind};

/// The declarations and branch order for a single input stream.
#[derive(Default)]
pub(super) struct Scope {
    statements: Vec<Statement>,
    conditions: Vec<(usize, bool)>,
}

impl Scope {
    // Leave room for a declaration within Swift's 256 nested structures.
    const MaximumDepth: usize = 255;

    pub(super) fn parse(
        &mut self,
        source: &str,
        line: &[Fragment<'_>],
    ) -> Result<(), SyntaxFailure> {
        let Some(first) = line.first() else {
            return Ok(());
        };
        let invalid =
            || SyntaxFailure::at("Unsupported or malformed statement", first.span.start());
        if let Some(next) = line.get(1)
            && first.span.end() == next.span.start()
        {
            return Err(invalid());
        }
        let statement = match (first.kind, first.text, &line[1..]) {
            (TokenKind::word, "import", [name]) if isName(name) && name.text != "_" => {
                Statement::plainImport { module: name.span }
            }
            (TokenKind::word, "let" | "var", [name, sign, value])
                if isName(name)
                    && isValue(value)
                    && sign.kind == TokenKind::symbol
                    && sign.text == "=" =>
            {
                let span =
                    Span::new(source, name.span.end(), value.span.start()).ok_or_else(invalid)?;
                let separator = AssignmentSeparator::new(source, span).ok_or_else(invalid)?;
                Statement::binding { separator }
            }
            (TokenKind::symbol, "#if", [flag]) if isFlag(flag) => {
                if self.conditions.len() >= Self::MaximumDepth {
                    return Err(SyntaxFailure::at(
                        "Conditional nesting limit",
                        first.span.start(),
                    ));
                }
                if self.conditions.is_empty() {
                    self.statements.push(Statement::boundary);
                }
                self.conditions.push((first.span.start(), false));
                return Ok(());
            }
            (TokenKind::symbol, "#elseif", [flag])
                if isFlag(flag) && matches!(self.conditions.last(), Some((_, false))) =>
            {
                return Ok(());
            }
            (TokenKind::symbol, "#else", []) => {
                let (_, seen) = self
                    .conditions
                    .last_mut()
                    .filter(|entry| !entry.1)
                    .ok_or_else(invalid)?;
                *seen = true;
                return Ok(());
            }
            (TokenKind::symbol, "#endif", []) => {
                self.conditions.pop().ok_or_else(invalid)?;
                return Ok(());
            }
            _ => return Err(invalid()),
        };
        if self.conditions.is_empty() {
            self.statements.push(statement);
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<Vec<Statement>, SyntaxFailure> {
        if let Some(&(offset, _)) = self.conditions.last() {
            return Err(SyntaxFailure {
                reason: "Missing #endif".into(),
                offset,
            });
        }
        Ok(self.statements)
    }
}

fn isBoolean(value: &Fragment<'_>) -> bool {
    value.kind == TokenKind::word && matches!(value.text, "true" | "false")
}

fn isFlag(flag: &Fragment<'_>) -> bool {
    flag.text.is_ascii() && !matches!(flag.text, "_" | "await") && (isName(flag) || isBoolean(flag))
}

fn isValue(value: &Fragment<'_>) -> bool {
    if value.kind == TokenKind::word {
        return isBoolean(value);
    }
    if value.kind != TokenKind::literal || value.text.starts_with("\"\"\"") {
        return false;
    }
    if value.text.as_bytes()[0].is_ascii_digit() {
        return value
            .text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'_');
    }
    let quoted = value.text.trim_start_matches('#');
    let hashes = &value.text[..value.text.len() - quoted.len()];
    quoted
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix(hashes))
        .and_then(|text| text.strip_suffix('"'))
        .is_some_and(|body| !body.chars().any(|value| value.is_ascii_control()))
}

fn isName(name: &Fragment<'_>) -> bool {
    name.kind == TokenKind::word
        && !name.text.starts_with(|value: char| value.is_ascii_digit())
        && name
            .text
            .chars()
            .all(|value| !value.is_ascii() || value.is_ascii_alphanumeric() || value == '_')
        && !matches!(
            name.text,
            "associatedtype"
                | "class"
                | "deinit"
                | "enum"
                | "extension"
                | "fileprivate"
                | "func"
                | "import"
                | "init"
                | "inout"
                | "internal"
                | "let"
                | "operator"
                | "private"
                | "precedencegroup"
                | "protocol"
                | "public"
                | "rethrows"
                | "static"
                | "struct"
                | "subscript"
                | "typealias"
                | "var"
                | "break"
                | "case"
                | "catch"
                | "continue"
                | "default"
                | "defer"
                | "do"
                | "else"
                | "fallthrough"
                | "for"
                | "guard"
                | "if"
                | "in"
                | "repeat"
                | "return"
                | "switch"
                | "where"
                | "while"
                | "as"
                | "Any"
                | "false"
                | "is"
                | "nil"
                | "self"
                | "Self"
                | "super"
                | "throw"
                | "throws"
                | "true"
                | "try"
        )
}
