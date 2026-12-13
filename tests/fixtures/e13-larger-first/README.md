# The smaller credit can be reversed after the larger one

**Given** the first reversal removed 10 from two active holds worth 15.

**When** a chargeback references transaction 40.

**Then** the remaining hold clears and the lock persists.

## Derivation

The two distinct reversals give 15 − 10 − 5 = 0. Compare the [reverse order](../e13-smaller-first/README.md).

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 5 | 5 | true |
| 6 | 7 | Chargeback tx 40 | 0 | 0 | 0 | true |

## Counterexample

Stopping settlement after the first chargeback would leave 5 held and 5 in total.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E13](../README.md#e13-independent-chargebacks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
