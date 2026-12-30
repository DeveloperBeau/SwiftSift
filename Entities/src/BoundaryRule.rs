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
    /// Resolves an exact, family-qualified native name.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "lint/leadingWhitespace" => Some(Self::leadingWhitespace),
            "lint/trailingNewline" => Some(Self::trailingNewline),
            "format/linebreakAtEndOfFile" => Some(Self::linebreakAtEndOfFile),
            "format/linebreaks" => Some(Self::linebreaks),
            _ => None,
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
