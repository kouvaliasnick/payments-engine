# Zero does not stand for a full chargeback

**Given** client 7 has 10 held under tx 41.

**When** the chargeback supplies zero.

**Then** stop with a nonzero exit, identify the unexpected amount and row on stderr and write zero bytes to stdout.

**Record error** Row 3 (unexpected amount on chargeback)

## Derivation

Zero occupies the amount field with a value. The invalid chargeback never reaches the ledger. The earlier hold leaves 10 held and the account unlocked before the failure.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 41 | 0 | 10 | 10 | false |

## Counterexample

Treating zero as a placeholder would reverse 10 and lock the account.

**Rules** [CSV records](../../../README.md#csv-records)

[E43](../README.md#e43-amounts-on-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
