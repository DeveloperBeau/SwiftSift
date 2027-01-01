//! The sift command for explicit Swift source paths.
use Domain::SourceWriting;
use LocalFiles::{FileAccessing, FileReader, FileWriter, SystemFiles};
use std::ffi::OsString;
use std::io::{self, Write};
use std::{env, process::ExitCode};

#[cfg(test)]
#[path = "CommandTests.rs"]
mod Tests;
#[cfg(test)]
#[path = "WorkspaceTests.rs"]
mod WorkspaceTests;

fn main() -> ExitCode {
    ExitCode::from(run(
        env::args_os(),
        &SystemFiles,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    ))
}

fn run<F: FileAccessing + Sync>(
    arguments: impl IntoIterator<Item = OsString>,
    files: &F,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> u8
where
    F::Handle: Send,
{
    runWithWriter(
        arguments,
        files,
        &FileWriter::forWorkspace(files),
        output,
        diagnostics,
    )
}

fn runWithWriter(
    arguments: impl IntoIterator<Item = OsString>,
    files: &impl FileAccessing,
    writer: &dyn SourceWriting,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> u8 {
    let reader = FileReader::new(files);
    CLI::run(
        arguments.into_iter().skip(1),
        &reader,
        writer,
        output,
        diagnostics,
    )
}
