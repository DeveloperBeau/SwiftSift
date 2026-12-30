//! The sift command for explicit Swift source paths.
use LocalFiles::{FileAccessing, FileReader, FileWriter, SystemFiles};
use std::ffi::OsString;
use std::io::{self, Write};
use std::{env, process::ExitCode};

#[cfg(test)]
#[path = "CommandTests.rs"]
mod Tests;

fn main() -> ExitCode {
    ExitCode::from(run(
        env::args_os(),
        &SystemFiles,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    ))
}

fn run(
    arguments: impl IntoIterator<Item = OsString>,
    files: &impl FileAccessing,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> u8 {
    let reader = FileReader::new(files);
    let writer = FileWriter::new(files);
    CLI::run(
        arguments.into_iter().skip(1),
        &reader,
        &writer,
        output,
        diagnostics,
    )
}
