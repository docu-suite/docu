use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use docu_core::DocumentFormat;
use docu_core::crypto::decrypt_office_document;

use crate::args::DecryptArgs;

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn run(args: &DecryptArgs) -> CliResult<()> {
    if !args.file.exists() {
        return Err("input file does not exist".into());
    }
    let raw = fs::read(&args.file)?;
    let (bytes, scheme) = decrypt_office_document(&raw, &args.password)?;
    let summary = docu_core::analyze_document_bytes(
        args.file
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document"),
        &bytes,
    )?;
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| default_output_path(&args.file, summary.format));
    if output.exists() && !args.force {
        return Err(format!(
            "output file already exists: {}; pass --force to overwrite",
            output.display()
        )
        .into());
    }
    if let Some(parent) = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, &bytes)?;

    println!("== Decryption ==");
    println!("file: {}", args.file.display());
    println!("scheme: {scheme}");
    println!("applied password: {}", args.password);
    println!("decrypted format: {}", summary.format);
    println!("output: {}", output.display());
    println!("bytes written: {}", bytes.len());
    Ok(())
}

fn default_output_path(input: &Path, format: DocumentFormat) -> PathBuf {
    let extension = format.extension().unwrap_or("decrypted");
    let parent = input.parent().unwrap_or_else(|| Path::new(""));
    let stem = input
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    parent.join(format!("{stem}.decrypted.{extension}"))
}
