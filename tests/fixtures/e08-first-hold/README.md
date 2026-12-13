# The first dispute reserves one credit

**Given** deposit 90 is the only credit and has no hold.

**When** a dispute references transaction 90.

**Then** the entire 10 is held.

## Derivation

There is one eligible deposit of 10. Moving it to held leaves 10 − 10 = 0 available and total 10.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |

## Counterexample

Mistaking the deposit ID for an already active claim would leave all 10 available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E08](../README.md#e08-repeated-disputes) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
