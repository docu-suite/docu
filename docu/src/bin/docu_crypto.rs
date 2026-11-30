#[path = "../cli_support.rs"]
mod cli_support;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[path = "../args.rs"]
mod args;
#[path = "../commands/brute_pass.rs"]
mod brute_pass;
#[path = "../commands/decrypt.rs"]
mod decrypt;

use args::{BrutePassArgs, DecryptArgs};

#[derive(Debug, Parser)]
#[command(name = "docu-crypto")]
#[command(version)]
#[command(about = "Office document crypto and password recovery tools")]
struct CryptoArgs {
    #[command(subcommand)]
    command: CryptoCommand,
}

#[derive(Debug, Subcommand)]
enum CryptoCommand {
    #[command(name = "brute-pass")]
    #[command(about = "Check password candidates and print hashcat input for supported schemes")]
    BrutePass(BrutePassArgs),

    #[command(name = "decrypt")]
    #[command(about = "Decrypt a supported Office document with a known password")]
    Decrypt(DecryptArgs),
}

fn main() -> ExitCode {
    let args = CryptoArgs::parse();
    let result = match args.command {
        CryptoCommand::BrutePass(brute_args) => brute_pass::run(&brute_args),
        CryptoCommand::Decrypt(decrypt_args) => decrypt::run(&decrypt_args),
    };

    cli_support::finish(result)
}
