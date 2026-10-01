use std::path::PathBuf;

use clap::Parser;
use docu::{
    DocumentEmulationOptions, FILE_INFO_PROTO, TRACE_PROTO, VbaExecutionSource,
    render_document_emulation,
};

#[derive(Debug, Parser)]
#[command(name = "docu-emul")]
#[command(version)]
#[command(about = "Emulate dynamic Office document behavior across macro surfaces")]
struct Args {
    #[arg(
        value_name = "FILE_PATH",
        required_unless_present_any = ["file_info_schema", "trace_schema"]
    )]
    file: Option<PathBuf>,

    #[arg(long = "file-info-schema")]
    file_info_schema: bool,

    #[arg(long = "trace-schema")]
    trace_schema: bool,

    #[arg(short = 'p', long = "password")]
    password: Option<String>,

    #[arg(long = "vba-entry", value_name = "PROCEDURE")]
    vba_entrypoints: Vec<String>,

    #[arg(long = "xlm-start-point", default_value = "")]
    xlm_start_point: String,

    #[arg(long = "trace-environment")]
    trace_environment: bool,

    #[arg(long = "env", value_name = "KEY=VALUE")]
    environment: Vec<String>,

    #[arg(long = "timeout", default_value_t = 0)]
    timeout: u64,

    #[arg(long = "max-emulation-steps")]
    max_emulation_steps: Option<usize>,

    #[arg(long = "max-vba-steps")]
    max_vba_steps: Option<usize>,

    #[arg(long = "max-vba-loop-iterations")]
    max_vba_loop_iterations: Option<usize>,

    #[arg(long = "vba-execution-source", default_value = "auto")]
    vba_execution_source: String,

    #[arg(long = "strict")]
    strict: bool,

    #[arg(long = "strict-semantics")]
    strict_semantics: bool,

    #[arg(long = "offsets")]
    offsets: bool,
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
    if args.trace_schema {
        print!("{TRACE_PROTO}");
        return Ok(());
    }

    let file = args
        .file
        .as_ref()
        .expect("FILE_PATH is required unless a schema flag is set");

    print!(
        "{}",
        render_document_emulation(
            file,
            &DocumentEmulationOptions {
                password: args.password.clone(),
                passwords: Default::default(),
                vba_entrypoints: args.vba_entrypoints.clone(),
                xlm_start_point: args.xlm_start_point.clone(),
                trace_environment: args.trace_environment,
                environment: args.environment.clone(),
                timeout: args.timeout,
                max_emulation_steps: args.max_emulation_steps,
                max_vba_steps: args.max_vba_steps,
                max_vba_loop_iterations: args.max_vba_loop_iterations,
                vba_execution_source: VbaExecutionSource::parse(&args.vba_execution_source)?,
                strict: args.strict,
                strict_semantics: args.strict_semantics,
                file_info_offsets: args.offsets,
            },
        )?
    );
    Ok(())
}
