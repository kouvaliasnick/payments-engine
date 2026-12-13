# A short dispute stops the run before the withdrawal

**Given** client 7 deposits 10 under tx 41.

**When** a dispute has only three fields and a withdrawal of 10 follows it.

**Then** stop at the dispute with a nonzero exit, a record diagnostic on stderr and zero bytes on stdout.

**Record error** Row 2 (expected 4 fields, got 3)

## Derivation

The deposit is the only processed transaction. Data row 2 lacks the fourth field. The reader cannot establish a valid dispute. The withdrawal never reaches the ledger. The balance below describes the processed prefix only.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Skipping the dispute would allow the withdrawal, leaving zero total. [Restoring the trailing delimiter](../e42-complete-dispute/README.md) instead leaves 10 held and blocks the withdrawal.

**Rules** [CSV records](../../../README.md#csv-records) · [Errors and output](../../../README.md#errors-and-output)

[E42](../README.md#e42-record-width) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
