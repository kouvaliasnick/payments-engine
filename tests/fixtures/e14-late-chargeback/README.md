# A late report can lead to the second reversal

**Given** the account was locked before the second claim opened.

**When** a chargeback references transaction 42.

**Then** both reversals are reflected in the locked total of −200.

## Derivation

The first reversal left total −100. Removing the remaining 100 reduces it to −200 and clears held funds.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Chargeback tx 91 | -100 | 0 | -100 | true |
| 6 | 7 | Dispute tx 42 | -200 | 100 | -100 | true |
| 7 | 7 | Chargeback tx 42 | -200 | 0 | -200 | true |

## Counterexample

A cutoff for new claims at lock time would leave total at −100. Compare the [early claim](../e14-early-chargeback/README.md).

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
