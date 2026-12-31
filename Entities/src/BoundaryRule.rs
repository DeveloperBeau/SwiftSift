/// An independently selectable file boundary or line ending rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundaryRule {
    /// Leading whitespace at the start of a file.
    leadingWhitespace,
    /// A single terminal line break in a nonempty file.
    trailingNewline,
    /// A missing final line break in the prevailing style.
    linebreakAtEndOfFile,
    /// Carriage returns and CRLF pairs that require line feeds.
    linebreaks,
}

impl BoundaryRule {
    /// Every rule in this family that can run on its own.
    pub const All: [Self; 4] = [
        Self::leadingWhitespace,
        Self::trailingNewline,
        Self::linebreakAtEndOfFile,
        Self::linebreaks,
    ];

    /// Resolves a family-qualified selection with exact native spelling.
    pub fn named(name: &str) -> Option<Self> {
        Self::All
            .into_iter()
            .find(|rule| rule.qualifiedName() == name)
    }

    /// The family and native key used for an explicit selection.
    pub fn qualifiedName(self) -> &'static str {
        match self {
            Self::leadingWhitespace => "lint/leadingWhitespace",
            Self::trailingNewline => "lint/trailingNewline",
            Self::linebreakAtEndOfFile => "format/linebreakAtEndOfFile",
            Self::linebreaks => "format/linebreaks",
        }
    }

    /// The identifier used in diagnostics and edits.
    pub fn identifier(self) -> &'static str {
        match self {
            Self::leadingWhitespace => "leading_whitespace",
            Self::trailingNewline => "trailing_newline",
            Self::linebreakAtEndOfFile => "linebreakAtEndOfFile",
            Self::linebreaks => "linebreaks",
        }
    }

    /// The lint violation title, absent for formatting changes.
    pub fn title(self) -> Option<&'static str> {
        match self {
            Self::leadingWhitespace => Some("Leading Whitespace"),
            Self::trailingNewline => Some("Trailing Newline"),
            Self::linebreakAtEndOfFile | Self::linebreaks => None,
        }
    }
}
