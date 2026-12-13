mod amount;
mod ledger;

use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;

use csv::{ReaderBuilder, StringRecord, Trim};
use serde::Deserialize;

use ledger::Ledger;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        eprintln!("Usage: payments-engine <transactions.csv>");
        return ExitCode::FAILURE;
    };

    let result = File::open(path)
        .map_err(|e| format!("input error: {e}"))
        .and_then(|file| run(file, io::stdout().lock()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Deserialize)]
struct Row<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    client: u16,
    #[serde(rename = "tx")]
    _tx: u32,
    amount: &'a str,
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
        if row.kind != "deposit" {
            return Err(format!(
                "row {number}: unsupported transaction type {:?}",
                row.kind
            ));
        }
        let amount = row
            .amount
            .parse()
            .map_err(|e| format!("row {number}: {e}"))?;
        ledger
            .deposit(row.client, amount)
            .map_err(|e| format!("row {number}: {e}"))?;
    }
    write_report(&ledger, output).map_err(|e| format!("output error: {e}"))
}

fn write_report(ledger: &Ledger, output: impl Write) -> io::Result<()> {
    let mut writer = BufWriter::new(output);
    writeln!(writer, "client,available,held,total,locked")?;
    for (client, available) in ledger.accounts() {
        writeln!(writer, "{client},{available},0.0000,{available},false")?;
    }
    writer.flush()
}
