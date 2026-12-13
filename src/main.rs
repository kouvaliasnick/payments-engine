mod amount;
mod ledger;

use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;

use csv::{ReaderBuilder, StringRecord, Trim};
use serde::Deserialize;

use ledger::{Ledger, Operation, Transaction};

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
            "resolve" | "chargeback" => {
                return Err("resolutions and chargebacks are not yet supported");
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

fn run(input: impl Read, output: impl Write) -> Result<(), String> {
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
    write_report(&ledger, output).map_err(|e| format!("output error: {e}"))
}

fn write_report(ledger: &Ledger, output: impl Write) -> io::Result<()> {
    let mut writer = BufWriter::new(output);
    writeln!(writer, "client,available,held,total,locked")?;
    for (client, account) in ledger.accounts() {
        let total = account.total().map_err(io::Error::other)?;
        writeln!(
            writer,
            "{client},{},{},{total},false",
            account.available, account.held
        )?;
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_ids_stop_at_the_first_bad_record_without_a_report() {
        for ids in ["65536,2", "7,4294967296"] {
            let input =
                format!("type,client,tx,amount\ndeposit,7,1,1\ndeposit,{ids},2\ndeposit,7,3,");
            let mut output = Vec::new();
            let error = run(input.as_bytes(), &mut output).unwrap_err();
            assert!(error.starts_with("row 2:"), "{error}");
            assert!(output.is_empty());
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
