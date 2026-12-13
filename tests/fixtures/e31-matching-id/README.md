# The same chargeback names a disputed deposit

**Given** two deposits of 100 and a dispute only on transaction 2.

**When** the chargeback names transaction 2.

**Then** 100 remains available, the hold clears and the account locks.

## Derivation

Only the dispute ID differs from the [wrong ID case](../e31-wrong-id/README.md). The matching chargeback removes 100 from held and total, leaving the other credit available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 2) | 200 | 0 | 200 | false |
| 3 | 7 | Dispute tx 2 | 100 | 100 | 200 | false |
| 4 | 7 | Chargeback tx 2 | 100 | 0 | 100 | true |

## Counterexample

Ignoring every chargeback when two deposits have equal values would leave 100 held and the account unlocked.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E31](../README.md#e31-settling-the-correct-hold) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
