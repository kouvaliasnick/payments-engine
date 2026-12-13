# A reversed deposit cannot enter dispute again

**Given** the chargeback has removed deposit 90.

**When** a dispute references transaction 90.

**Then** no new hold appears and the lock persists.

## Derivation

The only credit has been reversed, so no amount remains eligible to hold. A [different surviving credit](../e16-new-claim/README.md) would still qualify.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |
| 6 | 7 | Dispute tx 90 (ignored) | 0 | 0 | 0 | true |

## Counterexample

Reopening the removed credit would show 10 held and −10 available on a zero total.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
