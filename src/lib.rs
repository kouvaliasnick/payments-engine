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
