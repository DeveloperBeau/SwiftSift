use crate::{Inspecting, Verification};
use Entities::Revision;

/// A verifier for whole-separator edits against one source revision.
pub struct EditPlanner<'a> {
    inspector: &'a dyn Inspecting,
}

impl<'a> EditPlanner<'a> {
    /// Creates a planner that checks each distinct revision with the same inspector.
    pub fn new(inspector: &'a dyn Inspecting) -> Self {
        Self { inspector }
    }

    /// Returns stable source and final diagnostics after verifying every proposed change.
    pub fn revision(&self, source: &str) -> Result<Revision, String> {
        let original = self.inspector.inspect(source)?;
        Verification::validate(source, &original)?;
        if original.analysis.edits.is_empty() {
            return Ok(Revision {
                source: source.into(),
                findings: original.analysis.findings,
            });
        }
        let output = Verification::applying(source, &original)?;
        let updated = self.inspector.inspect(&output)?;
        if !updated.analysis.edits.is_empty() {
            return Err("Unstable second pass".into());
        }
        Verification::validate(&output, &updated)?;
        if !Verification::preservesSyntax(source, &original, &output, &updated) {
            return Err("Changed source tokens or declarations".into());
        }
        if !Verification::preservesFindings(&original, &updated) {
            return Err("Changed import findings".into());
        }
        Ok(Revision {
            source: output,
            findings: updated.analysis.findings,
        })
    }
}
