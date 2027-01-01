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
    /// Every rule in this family that can run on its own.
    pub const All: [Self; 3] = [Self::forceCast, Self::forceTry, Self::fallthrough];

    /// Resolves a family-qualified selection with exact native spelling.
    pub fn named(name: &str) -> Option<Self> {
        Self::All
            .into_iter()
            .find(|rule| rule.qualifiedName() == name)
    }

    /// The family and native key used for an explicit selection.
    pub fn qualifiedName(self) -> &'static str {
        match self {
            Self::forceCast => "lint/forceCast",
            Self::forceTry => "lint/forceTry",
            Self::fallthrough => "lint/fallthrough",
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
        assert_eq!(DiagnosticRule::All, [forceCast, forceTry, fallthrough]);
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
            assert_eq!(value.qualifiedName(), name);
            for cut in 0..name.len() {
                let mut shortened = name.to_owned();
                shortened.remove(cut);
                for fragment in [&name[..cut], &name[cut + 1..], &shortened] {
                    assert_eq!(DiagnosticRule::named(fragment), None, "{fragment:?}");
                    assert_eq!(DiagnosticRule::named(name), Some(value));
                }
            }
            for index in 0..=name.len() {
                for inserted in ['π', ' ', '\t', '\0', '/', '\u{2003}', 'Z'] {
                    let mut damaged = name.to_owned();
                    damaged.insert(index, inserted);
                    assert_eq!(DiagnosticRule::named(name), Some(value));
                    assert_eq!(DiagnosticRule::named(&damaged), None);
                    assert_eq!(DiagnosticRule::named(name), Some(value));
                }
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
