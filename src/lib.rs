//! Each call to [`run`] or [`run_concurrent`] starts with an empty ledger.
//! Streams within one concurrent run share their deposit history.
//!
//! ```
//! use payments_engine::run;
//!
//! let deposit = "type,client,tx,amount\ndeposit,7,9,2\n";
//! let dispute = "type,client,tx,amount\ndispute,7,9,\n";
//! let mut first = Vec::new();
//! let mut second = Vec::new();
//!
//! run(deposit.as_bytes(), &mut first)?;
//! run(dispute.as_bytes(), &mut second)?;
//!
//! assert!(first.ends_with(b"7,2.0000,0.0000,2.0000,false\n"));
//! assert!(second.ends_with(b"7,0.0000,0.0000,0.0000,false\n"));
//! # Ok::<(), String>(())
//! ```

mod amount;
mod concurrent;
mod input;
mod ledger;
mod output;

use std::io::{Read, Write};

use amount::Amount;
pub use concurrent::run_concurrent;
use ledger::Ledger;

struct Transaction {
    client: u16,
    tx: u32,
    operation: Operation,
}

enum Operation {
    Deposit(Amount),
    Withdrawal(Amount),
    Dispute,
    Resolve,
    Chargeback,
}

/// Processes CSV transactions in order and writes the final account balances.
///
/// # Errors
///
/// Input, validation and arithmetic errors leave the writer untouched.
/// A write or flush error can leave a partial report.
pub fn run(input: impl Read, output: impl Write) -> Result<(), String> {
    let mut ledger = Ledger::default();
    input::process_transactions(input, |_, transaction| ledger.apply(transaction))?;
    output::write_report(&ledger, output)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::io::{self, Read, Write};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::{run, run_concurrent};

    const PAYMENTS: &[u8] = b"type,client,tx,amount\ndeposit,7,9,2\nwithdrawal,7,2,1.25\n";
    const REPORT: &[u8] = b"client,available,held,total,locked\n7,0.7500,0.0000,0.7500,false\n";

    struct OnRead<F>(F);

    impl<F: FnMut()> Read for OnRead<F> {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            (self.0)();
            Ok(0)
        }
    }

    #[test]
    fn concurrent_withdrawals_share_one_available_balance() {
        let (ready, waiting) = mpsc::channel();
        let (deposited, funded) = mpsc::channel();
        let timeout = Duration::from_secs(5);

        // Release both withdrawals only once the deposit is in the channel.
        let mut first = b"type,client,tx,amount\ndeposit,7,9,100\n"
            .as_slice()
            .chain(OnRead(move || {
                waiting.recv_timeout(timeout).unwrap();
                deposited.send(()).unwrap();
            }))
            .chain(b"withdrawal,7,2,80\n".as_slice());
        let mut second = OnRead(move || {
            ready.send(()).unwrap();
            funded.recv_timeout(timeout).unwrap();
        })
        .chain(b"type,client,tx,amount\nwithdrawal,7,3,80\n".as_slice());

        let inputs: Vec<&mut (dyn Read + Send)> = vec![&mut first, &mut second];
        let mut output = Vec::new();
        run_concurrent(inputs, &mut output, 2).unwrap();
        assert_eq!(
            output,
            b"client,available,held,total,locked\n7,20.0000,0.0000,20.0000,false\n"
        );
    }

    #[test]
    fn one_reader_preserves_order_and_deposit_history_across_streams() {
        let dispute = b"type,client,tx,amount\ndispute,7,9,\n";
        let mut output = Vec::new();
        run_concurrent(vec![PAYMENTS, dispute], &mut output, 1).unwrap();
        assert_eq!(
            output,
            b"client,available,held,total,locked\n7,-1.2500,2.0000,0.7500,false\n"
        );
    }

    #[test]
    fn reader_pool_reuses_threads_for_pending_streams() {
        let (sender, threads) = mpsc::channel();
        let inputs = (1..=16)
            .map(|tx| {
                let csv = format!("type,client,tx,amount\ndeposit,7,{tx},1\n");
                io::Cursor::new(csv).chain(OnRead(|| sender.send(thread::current().id()).unwrap()))
            })
            .collect();
        let mut output = Vec::new();
        run_concurrent(inputs, &mut output, 2).unwrap();
        let readers: HashSet<_> = threads.try_iter().collect();
        assert!((1..=2).contains(&readers.len()));
        assert_eq!(
            output,
            b"client,available,held,total,locked\n7,16.0000,0.0000,16.0000,false\n"
        );
    }

    #[test]
    fn zero_readers_cannot_silently_discard_inputs() {
        let error = run_concurrent(vec![PAYMENTS], NoOutput, 0).unwrap_err();
        assert!(error.contains("reader"), "{error}");
    }

    #[test]
    fn reader_panic_fails_the_batch_without_a_report() {
        let input = OnRead(|| panic!("unexpected failure"));
        let error = run_concurrent(vec![input], NoOutput, 1).unwrap_err();
        assert!(error.contains("stream 1"), "{error}");
        assert!(error.contains("panic"), "{error}");
    }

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
    fn concurrent_input_error_identifies_the_stream_and_stops_before_output() {
        let mut tail = ReadFailure { attempts: 0 };
        let mut valid = PAYMENTS;
        let mut failing = b"type,client,tx,amount\ndeposit,8,1,1\n"
            .as_slice()
            .chain(&mut tail);
        let inputs: Vec<&mut (dyn Read + Send)> = vec![&mut valid, &mut failing];
        let error = run_concurrent(inputs, NoOutput, 2).unwrap_err();
        assert!(error.contains("stream 2: input error on row 2"), "{error}");
        assert!(error.contains("read failed"), "{error}");
        assert_eq!(tail.attempts, 1);
    }

    #[test]
    fn overflow_stops_a_reader_with_bounded_read_ahead() {
        let mut tail = ReadFailure { attempts: 0 };
        // One slot in the channel and one row waiting to be sent.
        let input = include_bytes!("../tests/fixtures/e34-additional-credit/transactions.csv")
            .as_slice()
            .chain(b"deposit,8,3,1\n".as_slice())
            .chain(b"deposit,8,4,1\n".as_slice())
            .chain(&mut tail);
        let error = run_concurrent(vec![input], NoOutput, 1).unwrap_err();
        assert_eq!(error, "stream 1: row 3: available overflow");
        assert_eq!(tail.attempts, 0);
    }

    #[test]
    fn shutdown_leaves_pending_streams_unread() {
        let (sender, closed) = mpsc::channel();
        // The extra rows force a send on the closed channel before this input drops.
        let overflow = include_bytes!("../tests/fixtures/e34-additional-credit/transactions.csv")
            .as_slice()
            .chain(b"dispute,7,1,\nresolve,7,1,\ndispute,7,1,\n".as_slice())
            .chain(OnRead(move || sender.send(()).unwrap()));
        let mut wait_result = None;
        let result = &mut wait_result;
        let header_only = b"type,client,tx,amount\n".as_slice().chain(OnRead(move || {
            *result = Some(closed.recv_timeout(Duration::from_secs(5)));
        }));
        let mut pending = ReadFailure { attempts: 0 };
        let inputs: Vec<Box<dyn Read + Send + '_>> = vec![
            Box::new(overflow),
            Box::new(header_only),
            Box::new(&mut pending),
        ];
        let error = run_concurrent(inputs, NoOutput, 2).unwrap_err();
        assert!(error.contains("overflow"), "{error}");
        if let Some(result) = wait_result {
            assert_eq!(result, Err(mpsc::RecvTimeoutError::Disconnected));
        }
        assert_eq!(pending.attempts, 0);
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
