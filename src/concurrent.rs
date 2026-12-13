use std::io::{Read, Write};
use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread;

use crate::{Transaction, input, ledger::Ledger, output};

type Message = Result<(usize, u64, Transaction), String>;

/// Processes CSV streams on one ledger in channel receive order.
///
/// Up to `reader_count` threads take streams in input order. Each reads one
/// stream to EOF before taking another. Rows stay in order within a stream,
/// but different streams may interleave differently on each run.
///
/// The shared channel has as many slots as there are reader threads.
/// Readers may read ahead. Use finite or externally interruptible streams,
/// since shutdown waits for any blocking reads to return.
///
/// # Errors
///
/// A zero reader count, thread startup failure, input error, reader panic or
/// arithmetic overflow aborts the batch before output. A write or flush error
/// may leave a partial report.
///
/// # Examples
///
/// ```
/// use payments_engine::run_concurrent;
///
/// let a = "type,client,tx,amount\ndeposit,7,9,2\n";
/// let b = "type,client,tx,amount\ndeposit,7,2,1.25\n";
/// let mut report = Vec::new();
/// run_concurrent(vec![a.as_bytes(), b.as_bytes()], &mut report, 2)?;
/// assert!(report.ends_with(b"7,3.2500,0.0000,3.2500,false\n"));
/// # Ok::<(), String>(())
/// ```
pub fn run_concurrent(
    inputs: Vec<impl Read + Send>,
    output: impl Write,
    reader_count: usize,
) -> Result<(), String> {
    if reader_count == 0 {
        return Err("at least one reader is required".into());
    }
    let readers = reader_count.min(inputs.len());
    let pending = &Mutex::new(inputs.into_iter().enumerate());
    let mut ledger = Ledger::default();

    thread::scope(|scope| {
        let (sender, receiver) = sync_channel(readers);
        let process = || -> Result<(), String> {
            for _ in 0..readers {
                let sender = sender.clone();
                let worker = move || {
                    if let Err(error) = read_streams(pending, &sender) {
                        let _ = sender.send(Err(error));
                    }
                };
                thread::Builder::new()
                    .spawn_scoped(scope, worker)
                    .map_err(|e| format!("cannot start reader: {e}"))?;
            }
            drop(sender);

            for message in &receiver {
                let (stream, row, transaction) = message?;
                ledger
                    .apply(transaction)
                    .map_err(|e| format!("stream {stream}: row {row}: {e}"))?;
            }
            Ok(())
        };
        let result = process();
        if result.is_err() {
            // Stop new claims, then wake blocked senders before unused inputs drop.
            let _unread = mem::take(&mut *pending.lock().map_err(|_| "reader queue poisoned")?);
            drop(receiver);
        }
        result
    })?;
    output::write_report(&ledger, output)
}

fn read_streams<R: Read>(
    pending: &Mutex<impl Iterator<Item = (usize, R)>>,
    sender: &SyncSender<Message>,
) -> Result<(), String> {
    loop {
        let next = pending.lock().map_err(|_| "reader queue poisoned")?.next();
        let Some((index, input)) = next else {
            break;
        };
        let stream = index + 1;
        let read = || {
            input::process_transactions(input, |row, transaction| {
                sender
                    .send(Ok((stream, row, transaction)))
                    .map_err(|_| "processing stopped")
            })
        };
        // A panicking reader is discarded and has no access to the ledger.
        catch_unwind(AssertUnwindSafe(read))
            .unwrap_or_else(|_| Err("reader panicked".into()))
            .map_err(|e| format!("stream {stream}: {e}"))?;
    }
    Ok(())
}
