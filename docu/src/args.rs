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
    #[arg(short = 'c', long = "config-file", value_name = "FILE_PATH")]
    pub(crate) config_file: Option<PathBuf>,

    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    #[arg(short = 'n', long = "noninteractive")]
    pub(crate) noninteractive: bool,

    #[arg(short = 'x', long = "extract-only")]
    pub(crate) extract_only: bool,

    #[arg(long = "sort-formulas")]
    pub(crate) sort_formulas: bool,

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

    #[arg(short = 's', long = "start-with-shell")]
    pub(crate) start_with_shell: bool,

    #[arg(short = 'd', long = "day")]
    pub(crate) day: Option<u32>,

    #[arg(long = "trace-environment")]
    pub(crate) trace_environment: bool,

    #[arg(long = "strict-semantics")]
    pub(crate) strict_semantics: bool,

    #[arg(long = "env", value_name = "KEY=VALUE")]
    pub(crate) environment: Vec<String>,

    #[arg(
        long = "output-formula-format",
        default_value = "CELL:[[CELL-ADDR]], [[STATUS]], [[INT-FORMULA]]"
    )]
    pub(crate) output_formula_format: String,

    #[arg(
        long = "extract-formula-format",
        default_value = "CELL:[[CELL-ADDR]], [[CELL-FORMULA]], [[CELL-VALUE]]"
    )]
    pub(crate) extract_formula_format: String,

    #[arg(long = "no-indent")]
    pub(crate) no_indent: bool,

    #[arg(long = "silent")]
    pub(crate) silent: bool,

    #[arg(long = "export-json", value_name = "FILE_PATH")]
    pub(crate) export_json: Option<PathBuf>,

    #[arg(long = "start-point", default_value = "")]
    pub(crate) start_point: String,

    #[arg(short = 'p', long = "password")]
    pub(crate) password: Option<String>,

    #[arg(short = 'o', long = "output-level", default_value_t = 0)]
    pub(crate) output_level: u8,

    #[arg(long = "timeout", default_value_t = 0)]
    pub(crate) timeout: u64,

    #[arg(long = "max-emulation-steps")]
    pub(crate) max_emulation_steps: Option<usize>,
}

#[derive(Clone, Debug, ClapArgs)]
pub(crate) struct BrutePassArgs {
    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    #[arg(long = "word", value_name = "TEXT")]
    pub(crate) words: Vec<String>,

    #[arg(long = "charset", value_name = "TEXT", default_value = DEFAULT_BRUTE_CHARSET)]
    pub(crate) charset: String,

    #[arg(long = "min-len", default_value_t = 1)]
    pub(crate) min_len: usize,

    #[arg(long = "max-len", value_name = "N", default_value_t = DEFAULT_BRUTE_MAX_LEN)]
    pub(crate) max_len: usize,

    #[arg(long = "threads", value_name = "N")]
    pub(crate) threads: Option<usize>,

    #[arg(long = "no-progress")]
    pub(crate) no_progress: bool,
}

#[derive(Clone, Debug, ClapArgs)]
pub(crate) struct DecryptArgs {
    #[arg(value_name = "FILE_PATH")]
    pub(crate) file: PathBuf,

    #[arg(long = "password", short = 'p', value_name = "TEXT")]
    pub(crate) password: String,

    #[arg(long = "output", short = 'o', value_name = "FILE_PATH")]
    pub(crate) output: Option<PathBuf>,

    #[arg(long = "force")]
    pub(crate) force: bool,
}
