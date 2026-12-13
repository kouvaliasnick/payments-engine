# Only the valid reversal locks the account

**Given** the earlier chargebacks failed and a valid dispute now holds 10.

**When** a chargeback references transaction 41.

**Then** the account locks with total −1 and nothing held.

## Derivation

The completed withdrawal left 9 in total. The first valid reversal removes 10, leaving 9 − 10 = −1.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Chargeback tx 500 (ignored) | 10 | 0 | 10 | false |
| 3 | 7 | Chargeback tx 41 (ignored) | 10 | 0 | 10 | false |
| 4 | 7 | Withdrawal 1 (tx 3) | 9 | 0 | 9 | false |
| 5 | 7 | Dispute tx 41 | -1 | 10 | 9 | false |
| 6 | 7 | Chargeback tx 41 | -1 | 0 | -1 | true |

## Counterexample

Treating the earlier invalid request as a completed reversal would suppress this valid one and leave 10 held.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
