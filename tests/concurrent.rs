mod common;

use std::collections::HashSet;
use std::io::{self, Read};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use payments_engine::run_concurrent;

use common::{NoOutput, PAYMENTS, ReadFailure};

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
fn two_readers_share_a_deposit_and_its_dispute() {
    let (deposit_sent, wait_for_deposit) = mpsc::channel();
    let (dispute_sent, wait_for_dispute) = mpsc::channel();
    let timeout = Duration::from_secs(5);

    // Each reader signals on the read after sending its complete CSV row.
    let mut first = b"type,client,tx,amount\ndeposit,7,9,100\n"
        .as_slice()
        .chain(OnRead(move || {
            deposit_sent.send(()).unwrap();
            wait_for_dispute.recv_timeout(timeout).unwrap();
        }))
        .chain(b"withdrawal,7,2,80\n".as_slice());
    let mut second = OnRead(move || wait_for_deposit.recv_timeout(timeout).unwrap())
        .chain(b"type,client,tx,amount\ndispute,7,9,\n".as_slice())
        .chain(OnRead(move || dispute_sent.send(()).unwrap()));

    let inputs: Vec<&mut (dyn Read + Send)> = vec![&mut first, &mut second];
    let mut output = Vec::new();
    run_concurrent(inputs, &mut output, 2).unwrap();
    assert_eq!(
        output,
        b"client,available,held,total,locked\n7,0.0000,100.0000,100.0000,false\n"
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
    let input = include_bytes!("fixtures/e34-additional-credit/transactions.csv")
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
    let overflow = include_bytes!("fixtures/e34-additional-credit/transactions.csv")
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
fn shutdown_releases_blocked_senders_before_dropping_pending_inputs() {
    struct Pending<'a> {
        active: mpsc::Receiver<()>,
        released: &'a mut bool,
    }

    impl Read for Pending<'_> {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            panic!("unexpected read of pending input")
        }
    }

    impl Drop for Pending<'_> {
        fn drop(&mut self) {
            *self.released = self.active.recv_timeout(Duration::from_secs(5))
                == Err(mpsc::RecvTimeoutError::Disconnected);
        }
    }

    // The sender lives until the first input drops. The two extra rows fill
    // the one-slot channel and force a send that cannot finish until shutdown.
    let (sender, active) = mpsc::channel();
    let first = include_bytes!("fixtures/e34-additional-credit/transactions.csv")
        .as_slice()
        .chain(b"dispute,7,1,\nresolve,7,1,\n".as_slice())
        .chain(OnRead(move || sender.send(()).unwrap()));
    let mut released = false;
    let pending = Pending {
        active,
        released: &mut released,
    };
    let inputs: Vec<Box<dyn Read + Send + '_>> = vec![Box::new(first), Box::new(pending)];

    let error = run_concurrent(inputs, NoOutput, 1).unwrap_err();
    assert_eq!(error, "stream 1: row 3: available overflow");
    assert!(released);
}
