use std::io::{Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread;

use crate::{Transaction, input, ledger::Ledger, output};

type Message = Result<(usize, u64, Transaction), String>;

/// Processes CSV streams on one ledger in channel receive order.
///
/// Each reader processes one stream at a time in row order. Streams may
/// interleave differently on each run.
pub fn run_concurrent(
    inputs: Vec<impl Read + Send>,
    output: impl Write,
    reader_count: usize,
) -> Result<(), String> {
    if reader_count == 0 {
        return Err("at least one reader is required".into());
    }
    let readers = reader_count.min(inputs.len());
    let pending = Mutex::new((1_usize..).zip(inputs));
    let mut ledger = Ledger::default();

    thread::scope(|scope| -> Result<(), String> {
        let (sender, receiver) = sync_channel(readers);
        for _ in 0..readers {
            let pending = &pending;
            let sender = sender.clone();
            thread::Builder::new()
                .spawn_scoped(scope, move || {
                    if let Err(error) = read_streams(pending, &sender) {
                        let _ = sender.send(Err(error));
                    }
                })
                .map_err(|e| format!("cannot start reader: {e}"))?;
        }
        drop(sender);

        for message in receiver {
            let (stream, row, transaction) = message?;
            ledger
                .apply(transaction)
                .map_err(|e| format!("stream {stream}, row {row}: {e}"))?;
        }
        Ok(())
    })?;
    output::write_report(&ledger, output)
}

fn read_streams<R: Read>(
    pending: &Mutex<impl Iterator<Item = (usize, R)>>,
    sender: &SyncSender<Message>,
) -> Result<(), String> {
    loop {
        let next = pending.lock().map_err(|_| "reader queue poisoned")?.next();
        let Some((stream, input)) = next else {
            return Ok(());
        };
        let read = || {
            input::process_transactions(input, |row, transaction| {
                sender
                    .send(Ok((stream, row, transaction)))
                    .map_err(|_| "processing stopped")
            })
        };
        catch_unwind(AssertUnwindSafe(read))
            .unwrap_or_else(|_| Err("reader panicked".into()))
            .map_err(|e| format!("stream {stream}: {e}"))?;
    }
}
