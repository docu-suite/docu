use std::path::PathBuf;

use clap::{Args as ClapArgs, Parser, Subcommand};

pub(crate) const DEFAULT_BRUTE_CHARSET: &str = "0123456789abcdefghijklmnopqrstuvwxyz";
pub(crate) const DEFAULT_BRUTE_MAX_LEN: usize = 10;

#[derive(Debug, Parser)]
#[command(name = "docu-xlm")]
#[command(version)]
#[command(about = "XLM macro parser and deobfuscator")]
pub(crate) struct Args {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    #[command(name = "trace")]
    #[command(about = "Trace XLM macro execution and deobfuscation")]
    Trace(TraceArgs),
}

#[derive(Clone, Debug, ClapArgs)]
pub(crate) struct TraceArgs {
    /// Read trace settings from a JSON file; explicit CLI options take precedence.
    #[arg(short = 'c', long = "config-file", value_name = "FILE_PATH")]
    pub(crate) config_file: Option<PathBuf>,

    /// Workbook to analyze.
    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    /// Accepted for compatibility; tracing is always noninteractive.
    #[arg(short = 'n', long = "noninteractive")]
    pub(crate) noninteractive: bool,

    /// List formulas and values without emulating the workbook.
    #[arg(short = 'x', long = "extract-only")]
    pub(crate) extract_only: bool,

    /// Sort the formula listing in extract-only mode.
    #[arg(long = "sort-formulas")]
    pub(crate) sort_formulas: bool,

    /// Include workbook defined names in the text report.
    #[arg(long = "defined-names")]
    pub(crate) defined_names: bool,

    #[arg(
        short = '2',
        long = "no-ms-excel",
        help = "Accepted for compatibility; Excel automation is not used"
    )]
    pub(crate) no_ms_excel: bool,

    #[arg(
        long = "with-ms-excel",
        help = "Accepted for compatibility; Excel automation is not implemented"
    )]
    pub(crate) with_ms_excel: bool,

    /// Accepted for compatibility; no interactive shell is started.
    #[arg(short = 's', long = "start-with-shell")]
    pub(crate) start_with_shell: bool,

    /// Set the simulated day of the month.
    #[arg(short = 'd', long = "day")]
    pub(crate) day: Option<u32>,

    /// Include reads from the simulated environment in the trace.
    #[arg(long = "trace-environment")]
    pub(crate) trace_environment: bool,

    /// Fail on XLM semantic violations.
    #[arg(long = "strict-semantics")]
    pub(crate) strict_semantics: bool,

    /// Override a simulated value, for example day=25; repeat for more values.
    #[arg(long = "env", value_name = "KEY=VALUE")]
    pub(crate) environment: Vec<String>,

    /// Template for each emulated formula in the text trace.
    #[arg(
        long = "output-formula-format",
        default_value = "CELL:[[CELL-ADDR]], [[STATUS]], [[INT-FORMULA]]"
    )]
    pub(crate) output_formula_format: String,

    /// Template for each formula in the extract-only listing.
    #[arg(
        long = "extract-formula-format",
        default_value = "CELL:[[CELL-ADDR]], [[CELL-FORMULA]], [[CELL-VALUE]]"
    )]
    pub(crate) extract_formula_format: String,

    /// Do not indent nested trace records.
    #[arg(long = "no-indent")]
    pub(crate) no_indent: bool,

    /// Suppress the text report; JSON export still runs.
    #[arg(long = "silent")]
    pub(crate) silent: bool,

    /// Write the extraction or emulation report as JSON.
    #[arg(long = "export-json", value_name = "FILE_PATH")]
    pub(crate) export_json: Option<PathBuf>,

    /// Start at this cell instead of the inferred entrypoint.
    #[arg(long = "start-point", default_value = "")]
    pub(crate) start_point: String,

    /// Password to try when opening the workbook.
    #[arg(short = 'p', long = "password")]
    pub(crate) password: Option<String>,

    /// Minimum output level for trace records; higher values show fewer records.
    #[arg(short = 'o', long = "output-level", default_value_t = 0)]
    pub(crate) output_level: u8,

    /// Emulation time limit in seconds (0 disables the time limit).
    #[arg(long = "timeout", default_value_t = 0)]
    pub(crate) timeout: u64,

    /// Maximum number of XLM emulation steps.
    #[arg(long = "max-emulation-steps")]
    pub(crate) max_emulation_steps: Option<usize>,
}

#[derive(Clone, Debug, ClapArgs)]
pub(crate) struct BrutePassArgs {
    /// Encrypted Office document to inspect.
    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    /// Try this password before the charset search; repeat for more candidates.
    #[arg(long = "word", value_name = "TEXT")]
    pub(crate) words: Vec<String>,

    /// Characters to use in the password search.
    #[arg(long = "charset", value_name = "TEXT", default_value = DEFAULT_BRUTE_CHARSET)]
    pub(crate) charset: String,

    /// Shortest candidate to generate.
    #[arg(long = "min-len", default_value_t = 1)]
    pub(crate) min_len: usize,

    /// Longest candidate to generate.
    #[arg(long = "max-len", value_name = "N", default_value_t = DEFAULT_BRUTE_MAX_LEN)]
    pub(crate) max_len: usize,

    /// Number of search workers (default: available parallelism).
    #[arg(long = "threads", value_name = "N")]
    pub(crate) threads: Option<usize>,

    /// Hide the search progress bar.
    #[arg(long = "no-progress")]
    pub(crate) no_progress: bool,
}

#[derive(Clone, Debug, ClapArgs)]
pub(crate) struct DecryptArgs {
    /// Encrypted document (OOXML, supported Word 95 XOR, or PowerPoint RC4 CryptoAPI).
    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    /// Password for the encrypted document.
    #[arg(long = "password", short = 'p', value_name = "TEXT")]
    pub(crate) password: String,

    /// Destination for the decrypted file (default: beside the input).
    #[arg(long = "output", short = 'o', value_name = "FILE_PATH")]
    pub(crate) output: Option<PathBuf>,

    /// Allow overwriting an existing output file.
    #[arg(long = "force")]
    pub(crate) force: bool,
}
