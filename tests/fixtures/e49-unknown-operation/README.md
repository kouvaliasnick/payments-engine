# An unknown operation stops the file before a withdrawal

**Given** client 7 deposits 10 under tx 41.

**When** a four-field record requests a refund of 3 under tx 42, followed by a withdrawal of 9.

**Then** stop at data row 2. Identify the unknown transaction type on stderr, exit unsuccessfully and write zero bytes to stdout.

**Record error** Row 2 (unknown transaction type: refund)

## Derivation

The deposit is the only processed row. The second row has four fields, but the operation has no defined effect. The withdrawal never reaches the account. The table shows the valid prefix only.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Skipping the row would allow the withdrawal and leave 1. If the sender intended a debit of 3, only 7 would be available and the withdrawal would fail. The file supplies no rule for choosing either interpretation.

**Rules** [CSV records](../../../README.md#csv-records)

[E49](../README.md#e49-unsupported-operations) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
