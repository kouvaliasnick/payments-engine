# An early report can be resolved despite the deficit

**Given** the second hold predates the lock and 100 is still reserved.

**When** a resolution references transaction 42.

**Then** available rises to −100 and the account stays locked.

## Derivation

Releasing 100 changes available from −200 to −100. Only the first credit was reversed, so total remains −100.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Dispute tx 42 | -200 | 200 | 0 | false |
| 6 | 7 | Chargeback tx 91 | -200 | 100 | -100 | true |
| 7 | 7 | Resolve tx 42 | -100 | 0 | -100 | true |

## Counterexample

Blocking resolution while the account is in deficit would leave 100 held and −200 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
