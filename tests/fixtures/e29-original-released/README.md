# Release the original hold

**Given** a second deposit of 120 and withdrawals of 80 and 40 while only transaction 1 is disputed.

**When** the resolution names transaction 1.

**Then** the client has 100 available and stays unlocked.

## Derivation

Both credits remain. Total is 100 + 120 − 80 − 40 = 100. Releasing the only hold makes all 100 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40 (tx 4) | 0 | 100 | 100 | false |
| 6 | 7 | Resolve tx 1 | 100 | 0 | 100 | false |

## Counterexample

Counting the original shortfall a second time would leave only 20 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E29](../README.md#e29-covering-an-unlocked-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
