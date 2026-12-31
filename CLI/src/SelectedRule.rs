use Entities::{BoundaryRule, DiagnosticRule};

/// The checks available through explicit rule selection.
#[derive(Clone, Copy, Eq, PartialEq)]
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

    pub(super) fn lintRules() -> impl Iterator<Item = (Self, &'static str, &'static str)> {
        DiagnosticRule::All
            .into_iter()
            .map(Self::diagnostic)
            .chain(BoundaryRule::All.into_iter().map(Self::boundary))
            .filter_map(|rule| {
                let (name, identifier) = match rule {
                    Self::diagnostic(value) => (value.qualifiedName(), value.identifier()),
                    Self::boundary(value) => (value.qualifiedName(), value.identifier()),
                };
                name.strip_prefix("lint/")
                    .map(|key| (rule, key, identifier))
            })
    }

    pub(super) fn isError(self) -> bool {
        matches!(self, Self::diagnostic(rule) if rule.isError())
    }
}
