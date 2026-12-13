# Dispute the entire second deposit

**Given** a second deposit of 120 and withdrawals of 80 and 40 while only transaction 1 is disputed.

**When** a dispute names transaction 3.

**Then** the account stays unlocked with 220 held and −120 available.

## Derivation

The second deposit credited 120 even though only 40 became spendable. Its full amount joins the first hold. Available is 100 − (100 + 120) = −120.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40 (tx 4) | 0 | 100 | 100 | false |
| 6 | 7 | Dispute tx 3 | -120 | 220 | 100 | false |

## Counterexample

Holding only the original spendable surplus would leave 140 held and −40 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents) · [Matching and settlement](../../../README.md#matching-and-settlement)

[E30](../README.md#e30-disputing-the-covering-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
