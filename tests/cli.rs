use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode, Output};

use libtest_mimic::{Arguments, Failed, Trial};

const BINARY: &str = env!("CARGO_BIN_EXE_payments-engine");
const VALID_INPUT: &str = "tests/fixtures/e40-header-only/transactions.csv";

fn main() -> io::Result<ExitCode> {
    let args = Arguments::from_args();
    let mut tests = Vec::new();

    for entry in fs::read_dir("tests/fixtures")? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            tests.push(Trial::test(name, move || run_fixture(&path)));
        }
    }
    assert!(!tests.is_empty(), "no fixture directories found");

    tests.extend([
        invalid_invocation("e51-missing-argument", &[], "usage"),
        invalid_invocation("e51-extra-argument", &[VALID_INPUT, VALID_INPUT], "usage"),
        invalid_invocation(
            "e51-missing-file",
            &["tests/fixtures/missing.csv"],
            "input error",
        ),
        invalid_invocation("e51-directory-as-input", &["tests/fixtures"], "input error"),
        Trial::test("e51-broken-output-pipe", || {
            // Close the reader before spawning the child so the first write fails reliably.
            let (reader, writer) = io::pipe()?;
            drop(reader);
            let output = Command::new(BINARY)
                .arg(VALID_INPUT)
                .stdout(writer)
                .output()?;
            check_error(output, "output")
        }),
    ]);
    tests.sort_by(|a, b| a.name().cmp(b.name()));
    Ok(libtest_mimic::run(&args, tests).exit_code())
}

fn invalid_invocation(name: &str, args: &[&str], diagnostic: &'static str) -> Trial {
    let mut command = Command::new(BINARY);
    command.args(args);
    Trial::test(name, move || check_error(command.output()?, diagnostic))
}

fn run_fixture(dir: &Path) -> Result<(), Failed> {
    let expected = fs::read_to_string(dir.join("accounts.csv"))?;
    let input = dir.join("transactions.csv");
    // A missing fixture must never count as a successful error case.
    if !input.is_file() {
        return Err(format!("missing input: {}", input.display()).into());
    }
    let output = Command::new(BINARY).arg(input).output()?;
    if expected.is_empty() {
        let diagnostic = fs::read_to_string(dir.join("error.txt"))?;
        return check_error(output, &diagnostic);
    }

    let actual = String::from_utf8_lossy(&output.stdout);
    if output.status.success() && output.stderr.is_empty() && report(&actual) == report(&expected) {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(format!(
        "--- expected stdout (exit 0, empty stderr)\n{expected}\n\
         +++ actual stdout ({}, stderr {stderr:?})\n{actual}",
        output.status,
    )
    .into())
}

fn report(text: &str) -> Vec<Vec<&str>> {
    // Only the account rows can move. Keep duplicates and exact decimal digits.
    let mut rows: Vec<_> = text
        .lines()
        .map(|line| line.split(',').map(str::trim).collect::<Vec<_>>())
        .collect();
    if let Some((_, accounts)) = rows.split_first_mut() {
        accounts.sort_unstable();
    }
    rows
}

fn check_error(output: Output, diagnostic: &str) -> Result<(), Failed> {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let phrases: Vec<_> = diagnostic.lines().collect();
    let message = stderr.to_ascii_lowercase();
    let words: Vec<_> = message
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();

    // Match whole words so an error on row 20 cannot satisfy a row 2 expectation.
    let matches_diagnostic = phrases.iter().all(|phrase| {
        let expected: Vec<_> = phrase.split_whitespace().collect();
        !expected.is_empty() && words.windows(expected.len()).any(|part| part == expected)
    });

    if matches!(output.status.code(), Some(code) if code != 0)
        && output.stdout.is_empty()
        && !phrases.is_empty()
        && matches_diagnostic
        && !stderr.contains("panicked at")
    {
        return Ok(());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Err(format!(
        "expected a nonzero exit without panic, empty stdout and stderr containing {phrases:?}\n\
         actual: {}\nstdout: {stdout:?}\nstderr: {stderr:?}",
        output.status,
    )
    .into())
}
