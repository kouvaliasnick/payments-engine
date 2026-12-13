# Reverse only the original deposit

**Given** a second deposit of 120 and withdrawals of 80 and 40 while only transaction 1 is disputed.

**When** the chargeback names transaction 1.

**Then** the account locks with all balances zero.

## Derivation

Row 3 opened the dispute on transaction 1. Removing that 100 leaves 120 − 80 − 40 = 0. Transaction 3 remains an independent credit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40 (tx 4) | 0 | 100 | 100 | false |
| 6 | 7 | Chargeback tx 1 | 0 | 0 | 0 | true |

## Counterexample

Treating the second deposit as a settlement would discard the original dispute and prevent the required lock.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E29](../README.md#e29-covering-an-unlocked-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
