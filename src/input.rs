use std::io::Read;

use csv::{ReaderBuilder, StringRecord, Trim};
use serde::Deserialize;

use crate::ledger::{Ledger, Operation, Transaction};

#[derive(Deserialize)]
struct Row<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    client: u16,
    tx: u32,
    amount: &'a str,
}

impl Row<'_> {
    fn into_transaction(self) -> Result<Transaction, &'static str> {
        let operation = match self.kind {
            "deposit" => Operation::Deposit(self.amount.parse()?),
            "withdrawal" => Operation::Withdrawal(self.amount.parse()?),
            "dispute" | "resolve" | "chargeback" if !self.amount.is_empty() => {
                return Err("unexpected amount on reference");
            }
            "dispute" => Operation::Dispute,
            "resolve" => Operation::Resolve,
            "chargeback" => Operation::Chargeback,
            _ => return Err("unknown transaction type"),
        };
        Ok(Transaction {
            client: self.client,
            tx: self.tx,
            operation,
        })
    }
}

pub fn read_ledger(input: impl Read) -> Result<Ledger, String> {
    let mut reader = ReaderBuilder::new().trim(Trim::All).from_reader(input);
    let headers = reader
        .headers()
        .map_err(|e| format!("input error reading header: {e}"))?
        .clone();
    let required = ["type", "client", "tx", "amount"];
    if headers.len() != required.len()
        || !required
            .iter()
            .all(|name| headers.iter().any(|h| h == *name))
    {
        return Err("invalid header: expected type, client, tx and amount exactly once".into());
    }

    let mut ledger = Ledger::default();
    let mut record = StringRecord::new();
    for number in 1_u64.. {
        if !reader
            .read_record(&mut record)
            .map_err(|e| format!("input error on row {number}: {e}"))?
        {
            break;
        }
        let row: Row = record
            .deserialize(Some(&headers))
            .map_err(|e| format!("row {number}: {e}"))?;
        row.into_transaction()
            .and_then(|transaction| ledger.apply(transaction))
            .map_err(|e| format!("row {number}: {e}"))?;
    }
    Ok(ledger)
}
