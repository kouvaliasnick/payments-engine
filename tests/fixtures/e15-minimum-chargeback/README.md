# A chargeback cannot debit the rejected payment of 0.0001

**Given** the [dispute on transaction 12](../e15-minimum-dispute/README.md) created no hold.

**When** a chargeback references transaction 12.

**Then** no further debit occurs and the locked total remains −6.

## Derivation

The original reversal left a deficit of 6. The rejected payment contributed nothing and has no hold to remove.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 90 | -6 | 0 | -6 | true |
| 5 | 7 | Deposit 0.0001 (tx 12) (declined) | -6 | 0 | -6 | true |
| 6 | 7 | Dispute tx 12 (ignored) | -6 | 0 | -6 | true |
| 7 | 7 | Chargeback tx 12 (ignored) | -6 | 0 | -6 | true |

## Counterexample

Debiting 0.0001 again would leave −6.0001. The final −6 alone cannot prove the [deposit was declined](../e15-minimum-deposit/README.md). Crediting it and then reversing it would also give −6.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E15](../README.md#e15-repayment-attempts-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
