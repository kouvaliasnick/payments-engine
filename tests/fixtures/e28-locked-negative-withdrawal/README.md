# A negative withdrawal after a chargeback

**Given** a locked account with a deficit of 6.

**When** a withdrawal of −0.0001 arrives.

**Then** the account stays locked with available and total both −6.

## Derivation

Reversing the original credit leaves the 6 already spent outstanding. The new request cannot change that debt. Both the lock and the amount rule independently prohibit posting.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 2) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 1 | -6 | 0 | -6 | true |
| 5 | 7 | Withdrawal -0.0001 (tx 3) (no debit) | -6 | 0 | -6 | true |

## Counterexample

Clamping a negative balance to zero when declining a payment would erase the debt.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E28](../README.md#e28-negative-payments-during-a-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
