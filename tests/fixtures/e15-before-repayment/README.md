# A chargeback establishes the deficit before repayment

**Given** client 7 spent 6 and the original 10 is held.

**When** a chargeback references transaction 90.

**Then** the account locks with a deficit of exactly 6.

## Derivation

The original credit cancels its reversal. Total becomes 10 − 6 − 10 = −6 and the hold clears.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 90 | -6 | 0 | -6 | true |

## Counterexample

Capping the reversal at the 4 left after spending would erase the deficit and invalidate the [exact repayment comparison](../e15-exact-deposit/README.md).

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E15](../README.md#e15-repayment-attempts-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
