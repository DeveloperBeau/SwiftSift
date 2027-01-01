use crate::AssignmentSpacing;
use crate::Imports::DuplicateImports;
use Entities::{Analysis, Statement};

/// The checks for file boundaries, simple bindings and plain imports.
pub struct Rules;

impl Rules {
    /// Reports findings and proposed edits in source order for a complete parse of this source.
    pub fn analysis(&self, source: &str, statements: &[Statement]) -> Result<Analysis, String> {
        let mut result = Analysis {
            findings: Vec::new(),
            edits: Vec::new(),
        };
        let mut imports = DuplicateImports::default();
        let mut end = 0;
        for &statement in statements {
            let span = match statement {
                Statement::binding { separator } => {
                    imports.clear();
                    AssignmentSpacing::inspect(source, separator, &mut result)?;
                    separator.span()
                }
                Statement::plainImport { module } => {
                    imports.inspect(source, module, &mut result)?;
                    module
                }
                Statement::boundary => {
                    imports.clear();
                    continue;
                }
            };
            if span.start() < end {
                return Err("Invalid declaration order".into());
            }
            end = span.end();
        }
        Ok(result)
    }
}
