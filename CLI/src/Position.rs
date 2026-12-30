/// A one-based location in a single source revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Position {
    pub(super) line: usize,
    pub(super) column: usize,
    offset: usize,
    followsCarriageReturn: bool,
}

impl Position {
    pub(super) fn start() -> Self {
        Self {
            line: 1,
            column: 1,
            offset: 0,
            followsCarriageReturn: false,
        }
    }

    pub(super) fn at(source: &str, offset: usize) -> Option<Self> {
        if !source.is_char_boundary(offset) {
            return None;
        }
        let mut position = Self::start();
        position.advance(source, offset);
        Some(position)
    }

    // Each inspection supplies ordered offsets in the same UTF-8 revision.
    pub(super) fn advance(&mut self, source: &str, start: usize) {
        for &byte in &source.as_bytes()[self.offset..start] {
            if byte == b'\r' || byte == b'\n' && !self.followsCarriageReturn {
                self.line += 1;
                self.column = 1;
            } else if byte != b'\n' {
                self.column += 1;
            }
            self.followsCarriageReturn = byte == b'\r';
        }
        self.offset = start;
    }
}

#[cfg(test)]
mod Tests {
    use super::Position;

    #[test]
    fn onlyBoundariesInTheGivenSourceCanBecomeErrorPositions() {
        let source = "π\t\r\n💡\rA\nz";
        let expected = [
            (0, 1, 1),
            (2, 1, 3),
            (3, 1, 4),
            (4, 2, 1),
            (5, 2, 1),
            (9, 2, 5),
            (10, 3, 1),
            (11, 3, 2),
            (12, 4, 1),
            (13, 4, 2),
        ];
        let mut cursor = Position::start();
        for (offset, line, column) in expected {
            cursor.advance(source, offset);
            assert_eq!((cursor.line, cursor.column), (line, column));
            assert_eq!(Position::at(source, offset), Some(cursor));
            cursor.advance(source, offset);
            assert_eq!((cursor.line, cursor.column), (line, column));
        }
        for offset in [1, 6, 7, 8, 14, usize::MAX] {
            assert_eq!(Position::at(source, offset), None);
        }
        assert_eq!(Position::at("", 0), Some(Position::start()));
    }
}
