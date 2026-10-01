use std::collections::HashSet;

use clap::Parser;

mod args;
mod commands;
mod report;

use args::{Args, Command};

fn main() {
    let raw_args = std::env::args().collect::<Vec<_>>();
    let present_flags = collect_present_flags(&raw_args);
    let args = Args::parse();

    let result = match args.command {
        Command::Trace(mut trace_args) => commands::trace::run(&mut trace_args, &present_flags),
    };

    if let Err(error) = result {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn collect_present_flags(args: &[String]) -> HashSet<String> {
    args.iter()
        .filter(|arg| arg.starts_with('-'))
        .flat_map(|arg| {
            if let Some((name, _)) = arg.split_once('=') {
                vec![name.to_string()]
            } else {
                vec![arg.to_string()]
            }
        })
        .collect()
}
