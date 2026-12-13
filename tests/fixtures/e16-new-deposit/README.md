# A positive locked account rejects new funding

**Given** the chargeback left 60 available on a locked account.

**When** client 7 attempts to deposit 3 under transaction 43.

**Then** the existing 60 remains available.

## Derivation

The original 100 was reversed. Only deposit 42 contributes to total, so the new request adds zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 7 | Deposit 3 (tx 43) (declined) | 60 | 0 | 60 | true |

## Counterexample

Allowing deposits while blocking only withdrawals would raise total to 63.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
