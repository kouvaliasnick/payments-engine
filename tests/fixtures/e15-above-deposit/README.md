# A locked account rejects a payment just above the deficit

**Given** client 7 withdrew 6 before the chargeback left the account locked at −6.

**When** client 7 attempts to deposit 6.0001 under transaction 12.

**Then** available and total remain −6 with nothing held.

## Derivation

The original deposit and its reversal cancel. The withdrawal leaves 10 − 6 − 10 = −6. Even a payment that would restore a positive balance is a new credit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 90 | -6 | 0 | -6 | true |
| 5 | 7 | Deposit 6.0001 (tx 12) (declined) | -6 | 0 | -6 | true |

## Counterexample

Accepting 6.0001 would bring total to 0.0001. Stop here because a [later chargeback](../e15-above-chargeback/README.md) could hide the error.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E15](../README.md#e15-repayment-attempts-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
