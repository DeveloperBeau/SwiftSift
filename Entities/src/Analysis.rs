use crate::{Edit, Finding};

/// The ordered diagnostics and proposed changes for one source revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Analysis {
    /// The issues reported by the enabled rules.
    pub findings: Vec<Finding>,
    /// The candidate edits before conflict and stability checks.
    pub edits: Vec<Edit>,
}
