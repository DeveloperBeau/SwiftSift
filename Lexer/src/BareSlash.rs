use crate::PatternContext::PatternContext;
use Entities::TokenKind;

/// The outcome of looking ahead from a detached slash in a Swift operator.
pub(super) enum BareSlash {
    operation,
    ambiguous,
    pattern(usize),
}

impl BareSlash {
    /// Classifies the slash without consuming any part of a surrounding expression.
    pub(super) fn classify(
        text: &str,
        width: usize,
        opening: usize,
        context: PatternContext,
    ) -> Self {
        use BareSlash::*;
        if matches!(context, PatternContext::operatorName) {
            return operation;
        }
        let followsOperand = matches!(context, PatternContext::operand | PatternContext::member);
        // The entire run, including any prefix before the slash, is one binary operator.
        if followsOperand
            && text
                .as_bytes()
                .get(width)
                .is_none_or(|byte| TokenKind::isPlainWhitespace(*byte))
        {
            return operation;
        }
        let body = &text[opening + 1..];
        if body.starts_with(' ') {
            return operation;
        }
        let mut escaped = false;
        let mut hasSpace = false;
        let mut parentheses = 0usize;
        let mut classes = 0usize;
        for (offset, value) in body.char_indices() {
            if matches!(value, '\r' | '\n') {
                return ambiguous;
            }
            // The compiler treats a raw tab between operands as source whitespace.
            if value.is_ascii_control() {
                return operation;
            }
            if escaped {
                escaped = false;
                continue;
            }
            if value == '/' {
                let closing = opening + 1 + offset;
                if hasSpace
                    || body[offset + 1..].starts_with(['/', '*'])
                    || followsOperand && closing < width && !text[width..].starts_with('.')
                {
                    return ambiguous;
                }
                return pattern(closing);
            }
            hasSpace = value == ' ';
            match value {
                '\\' => escaped = true,
                '[' => classes += 1,
                ']' => classes = classes.saturating_sub(1),
                '(' if classes == 0 => parentheses += 1,
                ')' if classes == 0 && parentheses == 0 => return ambiguous,
                ')' if classes == 0 => parentheses -= 1,
                _ => (),
            }
        }
        ambiguous
    }
}
