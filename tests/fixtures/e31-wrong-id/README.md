# A chargeback names the other equal deposit

**Given** two deposits of 100 and a dispute only on transaction 1.

**When** the chargeback names transaction 2.

**Then** the original 100 stays held and the account remains unlocked.

## Derivation

Transaction 2 has no active dispute. Both credits remain, so total is 200 and available is 200 − 100 = 100.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 2) | 200 | 0 | 200 | false |
| 3 | 7 | Dispute tx 1 | 100 | 100 | 200 | false |
| 4 | 7 | Chargeback tx 2 (ignored) | 100 | 100 | 200 | false |

## Counterexample

Using the size of the hold alone would consume transaction 1’s hold and lock the account.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E31](../README.md#e31-settling-the-correct-hold) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
