use Entities::{BoundaryRule, DiagnosticRule};

/// The checks available through explicit rule selection.
#[derive(Clone, Copy)]
pub(super) enum SelectedRule {
    boundary(BoundaryRule),
    diagnostic(DiagnosticRule),
}

impl SelectedRule {
    pub(super) fn named(name: &str) -> Option<Self> {
        BoundaryRule::named(name)
            .map(Self::boundary)
            .or_else(|| DiagnosticRule::named(name).map(Self::diagnostic))
    }

    pub(super) fn title(self) -> Option<&'static str> {
        match self {
            Self::boundary(rule) => rule.title(),
            Self::diagnostic(rule) => Some(rule.title()),
        }
    }

    pub(super) fn isError(self) -> bool {
        matches!(self, Self::diagnostic(rule) if rule.isError())
    }
}
