use Entities::Inspection;

/// A capability that evaluates one full Swift source revision.
pub trait Inspecting {
    /// Scans, parses and checks the supplied text or reports why verification must stop.
    fn inspect(&self, source: &str) -> Result<Inspection, String>;
}
