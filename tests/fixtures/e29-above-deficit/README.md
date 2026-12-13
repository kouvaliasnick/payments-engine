# Deposit 120 while 80 short

**Given** a deposit of 100, a withdrawal of 80 and an open dispute on that deposit.

**When** the unlocked account receives 120.

**Then** available becomes 40, held stays 100 and total becomes 140.

## Derivation

The dispute left 20 − 100 = −80 available. The next credit makes available −80 + 120 = 40 and total 20 + 120 = 140. Only a valid chargeback would lock the account.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |

## Counterexample

Treating the shortfall as a freeze would reject the deposit and leave total at 20.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E29](../README.md#e29-covering-an-unlocked-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
