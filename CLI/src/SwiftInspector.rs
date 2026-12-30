use Domain::Checking;
use EditSafety::Inspecting;
use Entities::{Analysis, Inspection};
use Lexer::Lexer;
use Parser::Parser;
use Rules::Rules;

pub(super) struct SwiftInspector {
    pub(super) lexer: Lexer,
    pub(super) parser: Parser,
    pub(super) rules: Rules,
}

impl Inspecting for SwiftInspector {
    fn inspect(&self, source: &str) -> Result<Inspection, String> {
        let tokens = self.lexer.tokens(source)?;
        let statements = self.parser.statements(source, &tokens)?;
        let analysis = self.rules.analysis(source, &statements)?;
        Ok(Inspection {
            tokens,
            statements,
            analysis,
        })
    }
}

impl Checking for SwiftInspector {
    fn check(&self, source: &str) -> Result<Analysis, String> {
        Ok(self.inspect(source)?.analysis)
    }
}
