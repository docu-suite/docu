use std::error::Error;
use std::process::ExitCode;

pub(crate) type CliResult<T> = Result<T, Box<dyn Error>>;

pub(crate) fn finish(result: CliResult<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
