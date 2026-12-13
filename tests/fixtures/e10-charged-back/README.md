# A reopened dispute supports a chargeback

**Given** a fresh dispute has reserved the previously released credit.

**When** a chargeback references transaction 90.

**Then** the account locks with zero total.

## Derivation

The first release kept the 10 credit intact. Only the second claim reverses it, leaving 10 − 10 = 0.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |

## Counterexample

Treating the first resolution as permanent would leave 10 credited and the account unlocked.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E10](../README.md#e10-disputes-after-resolution) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
