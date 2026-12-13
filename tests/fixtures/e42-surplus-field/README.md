# A surplus field withholds the report for both clients

**Given** client 8 deposits 5 and client 7 deposits 10.

**When** a dispute for client 7 has a fifth field that is empty.

**Then** stop with a nonzero exit, a record diagnostic on stderr and zero bytes on stdout.

**Record error** Row 3 (expected 4 fields, got 5)

## Derivation

The two valid rows establish separate balances. Data row 3 contains two empty fields after the transaction ID. Its width exceeds the header by one. Neither client receives a report.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 8 | Deposit 5 (tx 40) | 5 | 0 | 5 | false |
| 2 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Truncating the row would put 10 on hold. Printing the unaffected client alone would expose a partial report.

**Rules** [CSV records](../../../README.md#csv-records) · [Errors and output](../../../README.md#errors-and-output)

[E42](../README.md#e42-record-width) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
