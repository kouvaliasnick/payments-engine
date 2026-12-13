# A fully spent deposit leaves a deficit when reversed

**Given** the full deposit of 10 has been withdrawn and then disputed.

**When** a chargeback references transaction 90.

**Then** the locked account owes 10.

## Derivation

The credit and its reversal cancel. The withdrawal remains, giving 10 − 10 − 10 = −10.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 10 (tx 50) | 0 | 0 | 0 | false |
| 3 | 7 | Dispute tx 90 | -10 | 10 | 0 | false |
| 4 | 7 | Chargeback tx 90 | -10 | 0 | -10 | true |

## Counterexample

Clamping the final total to zero would hide the entire withdrawal.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E07](../README.md#e07-fully-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
