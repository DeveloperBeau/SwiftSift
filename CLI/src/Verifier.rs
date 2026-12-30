use Domain::Revising;
use EditSafety::EditPlanner;
use Entities::Revision;

pub(super) struct Verifier<'a>(pub(super) EditPlanner<'a>);

impl Revising for Verifier<'_> {
    fn revision(&self, source: &str) -> Result<Revision, String> {
        self.0.revision(source)
    }
}
