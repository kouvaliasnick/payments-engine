# A report arriving after lock still reserves the earlier credit

**Given** transaction 91 was reversed after the full withdrawal and total is −100.

**When** a dispute references transaction 42.

**Then** the new hold is 100 and available falls to −200.

## Derivation

Deposit 42 predates the lock and is still eligible. Available is −100 − 100 = −200, matching the [early report](../e14-early-hold/README.md).

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Chargeback tx 91 | -100 | 0 | -100 | true |
| 6 | 7 | Dispute tx 42 | -200 | 100 | -100 | true |

## Counterexample

Accepting only claims opened before lock would leave zero held and −100 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
