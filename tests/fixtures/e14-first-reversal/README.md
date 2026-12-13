# The first reversal records only its own shortfall

**Given** the client spent both credits and only transaction 91 is held.

**When** a chargeback references transaction 91.

**Then** the account locks with total −100 and no hold.

## Derivation

Removing 100 from the zero total leaves −100. The other credit still offsets half of the 200 withdrawal.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Chargeback tx 91 | -100 | 0 | -100 | true |

## Counterexample

Reversing both equal deposits on one claim would make total −200 too soon.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
