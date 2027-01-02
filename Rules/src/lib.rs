//! Read-only analysis of file boundaries, keywords, calls and declarations from one checked source revision.
mod AssignmentSpacing;
mod Boundaries;
#[path = "DuplicateImports.rs"]
mod Imports;
#[path = "Rules.rs"]
mod Inspection;
mod Keywords;

pub use crate::Inspection::Rules;

use Entities::{Token, TokenKind};

// Limit the live reports from any single rule, including inputs made entirely of line endings.
const ReportLimit: usize = 65_536;

fn selectedContent<'a>(source: &'a str, tokens: &[Token], isLint: bool) -> Result<&'a str, String> {
    Token::validate(source, tokens)?;
    let marker = if isLint { "swiftlint:" } else { "swiftformat:" };
    if let Some(lastMarker) = source.rfind(marker) {
        for token in tokens
            .iter()
            .take_while(|token| token.span.start() <= lastMarker)
        {
            let text = token.span.text(source).expect("validated token");
            if token.kind == TokenKind::comment && text.contains(marker) {
                return Err("Unsupported rule directive in a comment".into());
            }
            // An opening slash can hide a real comment inside an apparent quoted string.
            if token.mayStartRegex(source) {
                return Err("Ambiguous rule directive after a slash".into());
            }
        }
    }
    let content = source.strip_prefix('\u{feff}').unwrap_or(source);
    if content.starts_with('\u{feff}') || content.contains(['\0', '\u{b}', '\u{c}']) {
        return Err("Unsupported source control character".into());
    }
    Ok(content)
}
