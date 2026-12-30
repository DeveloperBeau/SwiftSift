use crate::Span;

/// A single assignment sign with balanced horizontal gaps in a source revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssignmentSeparator {
    span: Span,
}

impl AssignmentSeparator {
    /// The rule identifier shared by findings, proposals and verification.
    pub const RuleID: &'static str = "assignmentSpacing";

    /// The one allowed replacement for the entire separator.
    pub const Canonical: &'static str = " = ";

    /// Reports whether the source contains the canonical spelling at this range.
    pub fn isCanonical(self, source: &str) -> bool {
        self.span().text(source) == Some(Self::Canonical)
    }

    /// Returns a separator when a sign has gaps on both sides or no gap on either side.
    pub fn new(source: &str, span: Span) -> Option<Self> {
        let (left, right) = span.text(source)?.split_once('=')?;
        if left.is_empty() != right.is_empty()
            || !left
                .bytes()
                .chain(right.bytes())
                .all(|byte| matches!(byte, b' ' | b'\t'))
        {
            return None;
        }
        Some(Self { span })
    }

    /// The original range including both gaps.
    pub fn span(self) -> Span {
        self.span
    }
}
