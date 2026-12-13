use std::io::Read;

use csv::{ReaderBuilder, StringRecord, Trim};
use serde::Deserialize;

use crate::{Operation, Transaction};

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
        let operation = match (self.kind, self.amount) {
            ("deposit", amount) => Operation::Deposit(amount.parse()?),
            ("withdrawal", amount) => Operation::Withdrawal(amount.parse()?),
            ("dispute", "") => Operation::Dispute,
            ("resolve", "") => Operation::Resolve,
            ("chargeback", "") => Operation::Chargeback,
            ("dispute" | "resolve" | "chargeback", _) => {
                return Err("unexpected amount on reference");
            }
            _ => return Err("unknown transaction type"),
        };
        Ok(Transaction {
            client: self.client,
            tx: self.tx,
            operation,
        })
    }
}

pub(crate) fn process_transactions(
    input: impl Read,
    mut apply: impl FnMut(u64, Transaction) -> Result<(), &'static str>,
) -> Result<(), String> {
    let mut reader = ReaderBuilder::new().trim(Trim::All).from_reader(input);
    let headers = reader
        .headers()
        .map_err(|e| format!("input error reading header: {e}"))?
        .clone();
    let required = ["type", "client", "tx", "amount"];
    let has_column = |name: &str| headers.iter().any(|header| header == name);
    if headers.len() != required.len() || !required.into_iter().all(has_column) {
        return Err("invalid header: expected type, client, tx and amount exactly once".into());
    }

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
            .and_then(|transaction| apply(number, transaction))
            .map_err(|e| format!("row {number}: {e}"))?;
    }
    Ok(())
}
