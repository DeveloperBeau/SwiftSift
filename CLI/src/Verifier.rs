use Domain::Revising;
use EditSafety::EditPlanner;
use Entities::{BoundaryRule, Revision};

pub(super) struct Verifier<'a>(pub(super) EditPlanner<'a>, pub(super) Option<BoundaryRule>);

impl Revising for Verifier<'_> {
    fn revision(&self, source: &str) -> Result<Revision, String> {
        match self.1 {
            Some(rule) => self.0.boundaryRevision(source, rule),
            None => self.0.revision(source),
        }
    }
}
