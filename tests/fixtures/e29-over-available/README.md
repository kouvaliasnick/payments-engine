# One unit above the available surplus

**Given** 40 available after a second deposit of 120 and an open hold of 100 on transaction 1.

**When** the client requests 40.0001.

**Then** the withdrawal fails and 40 stays available.

## Derivation

Only 140 − 100 = 40 can be spent. The request exceeds that by the smallest input increment.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40.0001 (tx 4) (declined) | 40 | 100 | 140 | false |

## Counterexample

Checking against total would allow the withdrawal and leave −0.0001 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E29](../README.md#e29-covering-an-unlocked-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
