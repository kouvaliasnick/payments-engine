# A second decimal point invalidates a withdrawal

**Given** client 7 deposits 2.

**When** a withdrawal supplies the amount 1..5.

**Then** exit unsuccessfully, identify the invalid amount and record on stderr and emit zero bytes on stdout.

**Record error** Row 2 (invalid decimal on withdrawal)

## Derivation

The withdrawal has two points. The empty string between them cannot be treated as an omitted whole or fractional part. Only the deposit reaches the ledger.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 2 (tx 41) | 2 | 0 | 2 | false |

## Counterexample

Collapsing the two points to one would withdraw 1.5 and produce an unintended report with 0.5 available.

**Rules** [Exact amounts](../../../README.md#exact-amounts) · [Errors and output](../../../README.md#errors-and-output)

[E46](../README.md#e46-decimal-point-syntax) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
