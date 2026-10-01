use std::path::PathBuf;

use clap::Parser;
use docu::{FILE_INFO_PROTO, FileInfoOptions, render_file_info};

#[derive(Debug, Parser)]
#[command(name = "docu-file")]
#[command(version)]
#[command(about = "Print recursive static file information for Office documents")]
struct Args {
    #[arg(value_name = "FILE_PATH", required_unless_present = "file_info_schema")]
    file: Option<PathBuf>,

    #[arg(long = "file-info-schema")]
    file_info_schema: bool,

    #[arg(short = 'p', long = "password")]
    password: Option<String>,

    #[arg(long = "strict")]
    strict: bool,

    #[arg(long = "offsets")]
    offsets: bool,

    #[arg(long = "full")]
    full: bool,
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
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
