# One chargeback settles both reports on a single credit

**Given** two disputes identify the same deposit of 10.

**When** a chargeback references transaction 90.

**Then** the account locks with all balances at zero.

## Derivation

Only one credit exists. Reversing its one hold gives 10 − 10 = 0 total.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Dispute tx 90 (ignored) | 0 | 10 | 10 | false |
| 4 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |

## Counterexample

Reversing once per report would give 10 − 20 = −10 total.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E08](../README.md#e08-repeated-disputes) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
