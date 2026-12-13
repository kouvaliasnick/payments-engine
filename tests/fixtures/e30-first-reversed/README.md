# Reverse the first deposit with both holds open

**Given** open holds on transaction 1 for 100 and transaction 3 for 120.

**When** the chargeback names transaction 1.

**Then** the account locks with 120 held and zero total.

## Derivation

The disputes in rows 3 and 6 are independent. Removing 100 from both 220 held and 100 total preserves −120 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40 (tx 4) | 0 | 100 | 100 | false |
| 6 | 7 | Dispute tx 3 | -120 | 220 | 100 | false |
| 7 | 7 | Chargeback tx 1 | -120 | 120 | 0 | true |

## Counterexample

Reversing the most recent dispute instead would leave 100 held and −20 total.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents) · [Matching and settlement](../../../README.md#matching-and-settlement)

[E30](../README.md#e30-disputing-the-covering-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
