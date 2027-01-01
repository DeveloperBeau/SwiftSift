/// The context that determines whether a period can begin a fraction.
#[derive(Clone, Copy)]
pub(super) enum NumberContext {
    expression,
    member,
    attribute,
    availability,
    versions,
    specialization,
    arguments(usize),
    availabilityLabel,
    specializedVersions,
}

impl NumberContext {
    /// Whether a decimal fraction can follow the next integer.
    pub(super) fn allowsFraction(self) -> bool {
        !matches!(
            self,
            Self::member | Self::versions | Self::specializedVersions
        )
    }

    /// The context after reading one significant token.
    pub(super) fn after(self, spelling: &str) -> Self {
        match (self, spelling) {
            (Self::attribute, "_specialize") => Self::specialization,
            (Self::specialization, "(") => Self::arguments(0),
            (Self::arguments(0), "availability") => Self::availabilityLabel,
            (Self::availabilityLabel, ":") => Self::specializedVersions,
            // A target can itself be named availability. Reprocess the delimiter once.
            (Self::availabilityLabel, _) => Self::arguments(0).after(spelling),
            (Self::specializedVersions, "(") => Self::expression,
            (Self::specializedVersions, ";") => Self::arguments(0),
            (Self::arguments(0) | Self::specializedVersions, ")") => Self::expression,
            (Self::arguments(_) | Self::specializedVersions, "{" | "}") => Self::expression,
            (Self::specializedVersions, _) => Self::specializedVersions,
            // A specialization target may include its own argument labels.
            (Self::arguments(depth), "(") => Self::arguments(depth + 1),
            (Self::arguments(depth), ")") => Self::arguments(depth - 1),
            (Self::arguments(_), _) => self,
            (Self::versions, ")" | "(" | "{" | "}" | ";") => Self::expression,
            (Self::versions, _) => Self::versions,
            (Self::availability, "(") => Self::versions,
            (
                Self::attribute,
                "available"
                | "backDeployed"
                | "_backDeploy"
                | "_spi_available"
                | "_originallyDefinedIn",
            )
            | (_, "#available" | "#unavailable") => Self::availability,
            (_, "@") => Self::attribute,
            (_, ".") => Self::member,
            _ => Self::expression,
        }
    }
}
