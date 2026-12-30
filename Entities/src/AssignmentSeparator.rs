use crate::Span;

/// A single assignment sign with balanced horizontal gaps in a source revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssignmentSeparator {
    span: Span,
}

impl AssignmentSeparator {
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
