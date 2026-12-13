# A matching amount still violates the reference contract

**Given** the full 10 deposited under tx 41 is held.

**When** a resolve repeats the original amount as 10.0000.

**Then** stop with a nonzero exit, identify the unexpected amount and row on stderr and write zero bytes to stdout.

**Record error** Row 3 (unexpected amount on resolve)

## Derivation

The two values are numerically equal. The field must be empty regardless of its value. The prefix ends with 10 held.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 41 | 0 | 10 | 10 | false |

## Counterexample

Accepting matching amounts would release 10 and produce an unlocked report.

**Rules** [CSV records](../../../README.md#csv-records)

[E43](../README.md#e43-amounts-on-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
