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

    // Lint JSON counts UTF-16 units and treats each CR and LF as a new line.
    pub(super) fn advanceLint(&mut self, source: &str, start: usize) {
        let segment = &source[self.offset..start];
        let content = if self.offset == 0 {
            segment.strip_prefix('\u{feff}').unwrap_or(segment)
        } else {
            segment
        };
        for value in content.chars() {
            if matches!(value, '\r' | '\n') {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += value.len_utf16();
            }
        }
        self.offset = start;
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

    #[test]
    fn lintPositionsExcludeOnlyTheFirstMarkAndCountBothBytesOfAnEnding() {
        let source = "\u{feff}π\t💡e\u{301}\r\nA\n\u{feff}\rZ";
        let mut cursor = Position::start();
        for (index, line, column) in [
            (0, 1, 1),
            (3, 1, 1),
            (5, 1, 2),
            (6, 1, 3),
            (10, 1, 5),
            (11, 1, 6),
            (13, 1, 7),
            (14, 2, 1),
            (15, 3, 1),
            (16, 3, 2),
            (17, 4, 1),
            (20, 4, 2),
            (21, 5, 1),
            (22, 5, 2),
        ] {
            for _ in 0..2 {
                cursor.advanceLint(source, index);
                assert_eq!((cursor.line, cursor.column), (line, column), "{index}");
            }
        }
    }
}
