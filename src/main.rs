use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::process::ExitCode;

use payments_engine::run;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        let _ = writeln!(io::stderr(), "Usage: payments-engine <transactions.csv>");
        return ExitCode::FAILURE;
    };

    let result = File::open(path)
        .map_err(|e| format!("input error: {e}"))
        .and_then(|file| run(file, io::stdout().lock()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}
