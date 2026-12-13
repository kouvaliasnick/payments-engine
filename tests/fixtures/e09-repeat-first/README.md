# Repeating the first of two claims preserves both holds

**Given** two distinct deposits of 10 are already held.

**When** a dispute references transaction 90.

**Then** held stays at 20.

## Derivation

The active IDs are still 90 and 40. A third report adds no credit and no hold.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 10 (tx 40) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 90 | 10 | 10 | 20 | false |
| 4 | 7 | Dispute tx 40 | 0 | 20 | 20 | false |
| 5 | 7 | Dispute tx 90 (ignored) | 0 | 20 | 20 | false |

## Counterexample

Counting reports would give 30 held against total funds of 20.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E09](../README.md#e09-equal-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
