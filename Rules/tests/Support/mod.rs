use Entities::{AssignmentSeparator, Span, Statement};

pub fn binding(source: &str, start: usize, end: usize) -> Statement {
    let range = Span::new(source, start, end).unwrap();
    Statement::binding {
        separator: AssignmentSeparator::new(source, range).unwrap(),
    }
}

pub fn import(source: &str, start: usize, end: usize) -> Statement {
    Statement::plainImport {
        module: Span::new(source, start, end).unwrap(),
    }
}
