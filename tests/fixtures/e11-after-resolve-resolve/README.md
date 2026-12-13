# A repeated resolution cannot release funds twice

**Given** the first resolution has returned 10 to available.

**When** a resolution references transaction 90.

**Then** the second resolution has no effect.

## Derivation

The first resolution reduced held from 10 to zero. There is nothing left to release.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Resolve tx 90 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Reapplying the release would raise available to 20 and push held to −10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
