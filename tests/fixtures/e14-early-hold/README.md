# A claim opened before lock survives the first reversal

**Given** both spent deposits are under dispute.

**When** a chargeback references transaction 91.

**Then** the account locks with 100 held and −200 available.

## Derivation

The first reversal reduces held from 200 to 100 and total from zero to −100. Available stays −200, matching the [late report](../e14-late-hold/README.md).

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Dispute tx 42 | -200 | 200 | 0 | false |
| 6 | 7 | Chargeback tx 91 | -200 | 100 | -100 | true |

## Counterexample

Releasing the unrelated hold on lock would leave zero held and −100 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
