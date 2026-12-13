# Release the original hold after an unrelated chargeback

**Given** two deposits of 100 and a dispute only on transaction 1.

**When** a chargeback names transaction 2 and then a resolution names transaction 1.

**Then** both credits become available and the account stays unlocked.

## Derivation

The ignored row leaves the original dispute open. Releasing 100 restores 100 + 100 = 200 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 2) | 200 | 0 | 200 | false |
| 3 | 7 | Dispute tx 1 | 100 | 100 | 200 | false |
| 4 | 7 | Chargeback tx 2 (ignored) | 100 | 100 | 200 | false |
| 5 | 7 | Resolve tx 1 | 200 | 0 | 200 | false |

## Counterexample

Silently discarding the active dispute on the ignored row would prevent settlement and leave 100 held.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E31](../README.md#e31-settling-the-correct-hold) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
