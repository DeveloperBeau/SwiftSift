use crate::Finding;

/// The verified text and remaining diagnostics for one file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Revision {
    /// The complete output including unmodified source bytes.
    pub source: String,
    /// The remaining issues in output coordinates.
    pub findings: Vec<Finding>,
}
