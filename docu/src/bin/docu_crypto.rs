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
    #[command(about = "Brute-force simple Office document passwords")]
    BrutePass(BrutePassArgs),

    #[command(name = "decrypt")]
    #[command(about = "Decrypt an encrypted Office document into a separate file")]
    Decrypt(DecryptArgs),
}

fn main() {
    let args = CryptoArgs::parse();
    let result = match args.command {
        CryptoCommand::BrutePass(brute_args) => brute_pass::run(&brute_args),
        CryptoCommand::Decrypt(decrypt_args) => decrypt::run(&decrypt_args),
    };

    if let Err(error) = result {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
