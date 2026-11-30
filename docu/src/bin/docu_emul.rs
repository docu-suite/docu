#[path = "../cli_support.rs"]
mod cli_support;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use cli_support::CliResult;
use docu::{
    DocumentEmulationOptions, FILE_INFO_PROTO, TRACE_PROTO, VbaExecutionSource,
    render_document_emulation,
};

#[derive(Debug, Parser)]
#[command(name = "docu-emul")]
#[command(version)]
#[command(about = "Print a unified trace of Office macro behavior")]
struct Args {
    /// Document to emulate (omit when printing a schema).
    #[arg(
        value_name = "FILE_PATH",
        required_unless_present_any = ["file_info_schema", "trace_schema"]
    )]
    file: Option<PathBuf>,

    /// Print file_info.proto and exit.
    #[arg(long = "file-info-schema")]
    file_info_schema: bool,

    /// Print trace.proto and exit.
    #[arg(long = "trace-schema")]
    trace_schema: bool,

    /// Password to try when reading encrypted content.
    #[arg(short = 'p', long = "password")]
    password: Option<String>,

    /// Start VBA at this procedure; repeat for multiple entrypoints.
    #[arg(long = "vba-entry", value_name = "PROCEDURE")]
    vba_entrypoints: Vec<String>,

    /// Start XLM at this cell instead of the inferred entrypoint.
    #[arg(long = "xlm-start-point", default_value = "")]
    xlm_start_point: String,

    /// Include reads from the simulated environment in the trace.
    #[arg(long = "trace-environment")]
    trace_environment: bool,

    /// Override a simulated value, for example day=25; repeat for more values.
    #[arg(long = "env", value_name = "KEY=VALUE")]
    environment: Vec<String>,

    /// XLM emulation time limit in seconds (0 disables the time limit).
    #[arg(long = "timeout", default_value_t = 0)]
    timeout: u64,

    /// Maximum number of XLM emulation steps.
    #[arg(long = "max-emulation-steps")]
    max_emulation_steps: Option<usize>,

    /// Maximum number of VBA emulation steps.
    #[arg(long = "max-vba-steps")]
    max_vba_steps: Option<usize>,

    /// Maximum number of iterations per VBA loop.
    #[arg(long = "max-vba-loop-iterations")]
    max_vba_loop_iterations: Option<usize>,

    /// Select the VBA frontend: auto, source, or pcode.
    #[arg(long = "vba-execution-source", default_value = "auto")]
    vba_execution_source: String,

    /// Fail on strict parsing or emulation input errors instead of continuing with warnings.
    #[arg(long = "strict")]
    strict: bool,

    /// Fail on XLM semantic violations.
    #[arg(long = "strict-semantics")]
    strict_semantics: bool,

    /// Collect byte offsets for the internal static report; does not add offsets to the trace.
    #[arg(long = "offsets")]
    offsets: bool,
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
