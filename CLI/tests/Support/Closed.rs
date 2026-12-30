use std::io::{self, Write};

pub(super) enum Closed {
    duringWrite,
    duringFlush,
}

impl Write for Closed {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::duringWrite => Err(io::ErrorKind::BrokenPipe.into()),
            Self::duringFlush => Ok(bytes.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::duringWrite => Ok(()),
            Self::duringFlush => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}
