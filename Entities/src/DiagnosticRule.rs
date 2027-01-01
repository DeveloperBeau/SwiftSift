/// An independently selectable lint check that cannot propose a source change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticRule {
    /// A forced cast from one value to another type.
    forceCast,
    /// A forced attempt to run a throwing expression.
    forceTry,
    /// A transfer to the next switch case.
    fallthrough,
}

impl DiagnosticRule {
    /// Resolves a family-qualified selection with exact native spelling.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "lint/forceCast" => Some(Self::forceCast),
            "lint/forceTry" => Some(Self::forceTry),
            "lint/fallthrough" => Some(Self::fallthrough),
            _ => None,
        }
    }

    /// The stable identifier used in reports.
    pub fn identifier(self) -> &'static str {
        match self {
            Self::forceCast => "force_cast",
            Self::forceTry => "force_try",
            Self::fallthrough => "fallthrough",
        }
    }

    /// The title shown with a lint violation.
    pub fn title(self) -> &'static str {
        match self {
            Self::forceCast => "Force Cast",
            Self::forceTry => "Force Try",
            Self::fallthrough => "Fallthrough",
        }
    }

    /// Whether the default severity is an error.
    pub fn isError(self) -> bool {
        matches!(self, Self::forceCast | Self::forceTry)
    }
}

#[cfg(test)]
mod Tests {
    use super::DiagnosticRule::{self, *};

    #[test]
    fn reportsRetainTheirOwnNamesAndDefaultSeverities() {
        for (name, value, id, label, error) in [
            (
                "lint/forceCast",
                forceCast,
                "force_cast",
                "Force Cast",
                true,
            ),
            ("lint/forceTry", forceTry, "force_try", "Force Try", true),
            (
                "lint/fallthrough",
                fallthrough,
                "fallthrough",
                "Fallthrough",
                false,
            ),
        ] {
            for index in 0..=name.len() {
                let mut damaged = name.to_owned();
                damaged.insert(index, 'π');
                assert_eq!(DiagnosticRule::named(name), Some(value));
                assert_eq!(DiagnosticRule::named(&damaged), None);
                assert_eq!(DiagnosticRule::named(name), Some(value));
            }
            assert_eq!(
                DiagnosticRule::named(&name.replace("lint/", "format/")),
                None
            );
            assert_eq!(DiagnosticRule::named(id), None);
            assert_eq!(DiagnosticRule::named(label), None);
            assert_eq!(
                (value.identifier(), value.title(), value.isError()),
                (id, label, error)
            );
        }
        for invalid in [
            "",
            "lint/force_cast",
            "lint/force_try",
            "Lint/forceCast",
            "lint/forceTry ",
            "analyze/fallthrough",
        ] {
            assert_eq!(DiagnosticRule::named(invalid), None);
        }
    }
}
