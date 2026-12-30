use Entities::{Analysis, Finding, Span};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct DuplicateImports<'a> {
    names: BTreeSet<&'a str>,
}

impl<'a> DuplicateImports<'a> {
    pub(super) fn clear(&mut self) {
        self.names.clear();
    }

    pub(super) fn inspect(
        &mut self,
        source: &'a str,
        span: Span,
        result: &mut Analysis,
    ) -> Result<(), String> {
        let name = span
            .text(source)
            .filter(|text| !text.is_empty())
            .ok_or("Invalid import range")?;
        if !self.names.insert(name) {
            result.findings.push(Finding {
                ruleID: "duplicateImports".into(),
                span,
                message: format!("Module '{name}' was already imported in this block."),
            });
        }
        Ok(())
    }
}
