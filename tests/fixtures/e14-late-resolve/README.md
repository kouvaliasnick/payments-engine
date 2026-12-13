# Releasing a late hold leaves the original deficit

**Given** a claim opened after lock has reserved the second 100.

**When** a resolution references transaction 42.

**Then** available rises to −100 with no remaining hold.

## Derivation

The release gives −200 + 100 = −100 available. The first reversal remains final.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Chargeback tx 91 | -100 | 0 | -100 | true |
| 6 | 7 | Dispute tx 42 | -200 | 100 | -100 | true |
| 7 | 7 | Resolve tx 42 | -100 | 0 | -100 | true |

## Counterexample

Rejecting only the resolution would leave −200 available. Ignoring both the [late report](../e14-late-hold/README.md) and its release could yield the correct final balance.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
