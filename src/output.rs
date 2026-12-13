use std::io::{self, BufWriter, Write};

use crate::ledger::Ledger;

pub(crate) fn write_report(ledger: &Ledger, output: impl Write) -> Result<(), String> {
    let mut writer = BufWriter::new(output);
    let result = write_rows(ledger, &mut writer);
    // Dropping a BufWriter after an error can retry the unwritten bytes.
    let _ = writer.into_parts();
    result.map_err(|e| format!("output error: {e}"))
}

fn write_rows(ledger: &Ledger, writer: &mut impl Write) -> io::Result<()> {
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
