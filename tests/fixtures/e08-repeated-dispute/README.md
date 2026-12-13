# A repeated dispute cannot reserve the same credit twice

**Given** deposit 90 already has an active hold of 10.

**When** a dispute references transaction 90.

**Then** the single hold remains 10.

## Derivation

Both claims refer to the same credit. Its full amount is already held, so the extra amount to reserve is 10 − 10 = 0.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Dispute tx 90 (ignored) | 0 | 10 | 10 | false |

## Counterexample

Counting both reports would show 20 held and −10 available while total still equals 10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E08](../README.md#e08-repeated-disputes) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
