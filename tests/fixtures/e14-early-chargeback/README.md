# Both spent credits can be reversed when both claims predate the lock

**Given** both claims opened before the first reversal and 100 is still held.

**When** a chargeback references transaction 42.

**Then** the locked account has a deficit of 200 and no hold.

## Derivation

Removing both original credits leaves only the completed withdrawal. Total equals 200 − 200 − 100 − 100 = −200.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Dispute tx 42 | -200 | 200 | 0 | false |
| 6 | 7 | Chargeback tx 91 | -200 | 100 | -100 | true |
| 7 | 7 | Chargeback tx 42 | -200 | 0 | -200 | true |

## Counterexample

Ignoring the second settlement would report a deficit of 100 and leave 100 held.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
