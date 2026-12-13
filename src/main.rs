mod amount;
mod input;
mod ledger;

use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;

use ledger::Ledger;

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

fn run(input: impl Read, output: impl Write) -> Result<(), String> {
    let ledger = input::process_transactions(input)?;
    let mut writer = BufWriter::new(output);
    let result = write_report(&ledger, &mut writer);
    // Dropping a BufWriter after an error can retry the unwritten bytes.
    let _ = writer.into_parts();
    result.map_err(|e| format!("output error: {e}"))
}

fn write_report(ledger: &Ledger, writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "client,available,held,total,locked")?;
    for (client, account) in ledger.accounts() {
        let total = account.total().map_err(io::Error::other)?;
        writeln!(
            writer,
            "{client},{},{},{total},{}",
            account.available, account.held, account.locked
        )?;
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAYMENTS: &[u8] = b"type,client,tx,amount\ndeposit,7,9,2\nwithdrawal,7,2,1.25\n";
    const REPORT: &[u8] = b"client,available,held,total,locked\n7,0.7500,0.0000,0.7500,false\n";

    struct ReadFailure {
        attempts: usize,
    }

    impl Read for ReadFailure {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            self.attempts += 1;
            Err(io::Error::other("read failed"))
        }
    }

    struct NoOutput;

    impl Write for NoOutput {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            panic!("unexpected write before successful EOF")
        }

        fn flush(&mut self) -> io::Result<()> {
            panic!("unexpected flush before successful EOF")
        }
    }

    #[test]
    fn late_read_error_withholds_the_report() {
        let mut tail = ReadFailure { attempts: 0 };
        let error = run(PAYMENTS.chain(&mut tail), NoOutput).unwrap_err();
        assert_eq!(tail.attempts, 1);
        assert!(error.contains("input error on row 3"), "{error}");
        assert!(error.contains("read failed"), "{error}");
    }

    #[test]
    fn fatal_input_stops_before_another_read_or_any_output() {
        for (input, reason) in [
            ("type,client,tx,value\n", "header"),
            ("type,client,tx,amount\ndeposit,7,9\n", "row 1"),
            ("type,client,tx,amount\ndeposit,7,9,1.23456\n", "precision"),
            (
                include_str!("../tests/fixtures/e34-additional-credit/transactions.csv"),
                "overflow",
            ),
        ] {
            let mut tail = ReadFailure { attempts: 0 };
            let error = run(input.as_bytes().chain(&mut tail), NoOutput).unwrap_err();
            assert!(error.contains(reason), "{error}");
            assert_eq!(tail.attempts, 0, "{reason}");
        }
    }

    #[derive(Default)]
    struct ShortWriter {
        bytes: Vec<u8>,
        fail_once_after_prefix: bool,
        fail_flush: bool,
    }

    impl Write for ShortWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.fail_once_after_prefix && !self.bytes.is_empty() {
                self.fail_once_after_prefix = false;
                return Err(io::Error::other("write failed"));
            }
            let n = buf.len().min(3);
            self.bytes.extend_from_slice(&buf[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.fail_flush {
                return Err(io::Error::other("flush failed"));
            }
            Ok(())
        }
    }

    #[test]
    fn short_writes_produce_the_complete_report() {
        let mut writer = ShortWriter::default();
        run(PAYMENTS, &mut writer).unwrap();
        assert_eq!(writer.bytes, REPORT);
    }

    #[test]
    fn a_write_error_stops_output_after_the_accepted_prefix() {
        let mut writer = ShortWriter {
            fail_once_after_prefix: true,
            ..Default::default()
        };
        let error = run(PAYMENTS, &mut writer).unwrap_err();
        assert_eq!(error, "output error: write failed");
        assert_eq!(writer.bytes, b"cli");
    }

    #[test]
    fn final_flush_error_fails_even_after_the_entire_report_was_written() {
        let mut writer = ShortWriter {
            fail_flush: true,
            ..Default::default()
        };
        let error = run(PAYMENTS, &mut writer).unwrap_err();
        assert_eq!(error, "output error: flush failed");
        assert_eq!(writer.bytes, REPORT);
    }

    #[test]
    fn invalid_ids_stop_at_the_first_bad_record_without_a_report() {
        for ids in ["65536,2", "7,4294967296"] {
            let input =
                format!("type,client,tx,amount\ndeposit,7,1,1\ndeposit,{ids},2\ndeposit,7,3,");
            let error = run(input.as_bytes(), NoOutput).unwrap_err();
            assert!(error.starts_with("row 2:"), "{error}");
        }
    }

    #[test]
    fn withdrawal_limits_are_per_client_and_exact_to_one_unit() {
        let input = b"type,client,tx,amount
deposit,0,4294967295,2
deposit,65535,3,2
withdrawal,65535,1,2.0001
withdrawal,0,0,2";
        let mut output = Vec::new();
        run(&input[..], &mut output).unwrap();
        let report = String::from_utf8(output).unwrap();
        let mut rows = report.lines();
        assert_eq!(rows.next(), Some("client,available,held,total,locked"));
        let mut accounts: Vec<_> = rows.collect();
        accounts.sort_unstable();
        assert_eq!(
            accounts,
            [
                "0,0.0000,0.0000,0.0000,false",
                "65535,2.0000,0.0000,2.0000,false",
            ]
        );
    }
}
