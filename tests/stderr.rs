use std::io;
use std::process::Command;

#[test]
fn closed_stderr_preserves_the_failure_exit_code() -> io::Result<()> {
    for path in [None, Some("tests/fixtures/e40-empty-file/transactions.csv")] {
        let (reader, writer) = io::pipe()?;
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_payments-engine"))
            .args(path)
            .stderr(writer)
            .output()?;

        assert_eq!(output.status.code(), Some(1), "input: {path:?}");
        assert!(output.stdout.is_empty());
    }
    Ok(())
}
