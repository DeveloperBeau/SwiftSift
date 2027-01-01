use crate::Coordinates::Position;
use Domain::Checking;
use EditSafety::Inspecting;
use Entities::{Analysis, BoundaryRule, Inspection, SyntaxFailure};
use Lexer::Lexer;
use Parser::Parser;
use Rules::Rules;
use std::cell::Cell;

pub(super) struct SwiftInspector {
    lexer: Lexer,
    parser: Parser,
    rules: Rules,
    boundary: Option<BoundaryRule>,
    isOriginal: Cell<bool>,
    failure: Cell<Option<Position>>,
}

impl SwiftInspector {
    pub(super) fn new(
        lexer: Lexer,
        parser: Parser,
        rules: Rules,
        boundary: Option<BoundaryRule>,
    ) -> Self {
        Self {
            lexer,
            parser,
            rules,
            boundary,
            isOriginal: Cell::new(true),
            failure: Cell::new(None),
        }
    }

    pub(super) fn failurePosition(&self) -> Option<Position> {
        self.failure.get()
    }
}

impl Inspecting for SwiftInspector {
    fn inspect(&self, source: &str) -> Result<Inspection, String> {
        // A candidate can have different line breaks and is never the file on disk.
        let isOriginal = self.isOriginal.replace(false);
        let describe = |error: SyntaxFailure| {
            if isOriginal {
                self.failure.set(Position::at(source, error.offset));
            }
            error.reason
        };
        let tokens = if self.boundary.is_some() {
            self.lexer.scanForRules(source)
        } else {
            self.lexer.scan(source)
        }
        .map_err(describe)?;
        let (statements, analysis) = if let Some(rule) = self.boundary {
            (vec![], self.rules.boundaryAnalysis(source, &tokens, rule)?)
        } else {
            let statements = self.parser.parse(source, &tokens).map_err(describe)?;
            let analysis = self.rules.analysis(source, &statements)?;
            (statements, analysis)
        };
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

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn onlyTheOriginalRevisionCanSupplyAnErrorPosition() {
        let inspector = SwiftInspector::new(Lexer, Parser, Rules, None);
        assert!(inspector.inspect("let x=1").is_ok());
        assert!(inspector.inspect("let x = 1\n/*").is_err());
        assert_eq!(inspector.failurePosition(), None);

        let original = SwiftInspector::new(Lexer, Parser, Rules, None);
        assert!(original.inspect("let x=1\r\n\t/*").is_err());
        let position = original.failurePosition().unwrap();
        assert_eq!((position.line, position.column), (2, 2));
    }
}
