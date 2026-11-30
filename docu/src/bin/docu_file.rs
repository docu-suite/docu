#[path = "../cli_support.rs"]
mod cli_support;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use cli_support::CliResult;
use docu::{FILE_INFO_PROTO, FileInfoOptions, render_file_info};

#[derive(Debug, Parser)]
#[command(name = "docu-file")]
#[command(version)]
#[command(about = "Print recursive static file information for Office documents")]
struct Args {
    /// Document to inspect (omit when printing the schema).
    #[arg(value_name = "FILE_PATH", required_unless_present = "file_info_schema")]
    file: Option<PathBuf>,

    /// Print file_info.proto instead of analyzing a file.
    #[arg(long = "file-info-schema")]
    file_info_schema: bool,

    /// Password to try when reading encrypted content.
    #[arg(short = 'p', long = "password")]
    password: Option<String>,

    /// Reject recoverable errors that normally produce warnings.
    #[arg(long = "strict")]
    strict: bool,

    /// Include byte offsets where available.
    #[arg(long = "offsets")]
    offsets: bool,

    /// Include false, null, and empty fields in the YAML report.
    #[arg(long = "full")]
    full: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    cli_support::finish(run(&args))
}

fn run(args: &Args) -> CliResult<()> {
    if args.file_info_schema {
        print!("{FILE_INFO_PROTO}");
        return Ok(());
    }

    let file = args
        .file
        .as_ref()
        .expect("FILE_PATH is required unless --file-info-schema is set");
    print!(
        "{}",
        render_file_info(
            file,
            &FileInfoOptions {
                password: args.password.clone(),
                passwords: Default::default(),
                strict: args.strict,
                offsets: args.offsets,
                full: args.full,
            },
        )?
    );
    Ok(())
}
