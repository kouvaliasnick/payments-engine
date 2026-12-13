# The larger credit can be reversed after the smaller one

**Given** the first reversal removed 5 from two active holds worth 15.

**When** a chargeback references transaction 90.

**Then** the full 10 remaining is removed and the account stays locked.

## Derivation

The two reversals give 15 − 5 − 10 = 0, the same result as [larger first](../e13-larger-first/README.md).

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 40 | 0 | 10 | 10 | true |
| 6 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |

## Counterexample

Stopping settlement at the first chargeback would leave 10 held and 10 in total.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E13](../README.md#e13-independent-chargebacks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
