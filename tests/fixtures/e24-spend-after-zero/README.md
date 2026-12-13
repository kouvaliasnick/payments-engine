# Processing continues after a zero withdrawal

**Given** the zero request left 0.0001 available.

**When** a second withdrawal requests 0.0001.

**Then** the second request spends the last unit.

## Derivation

The zero request preserves the credit and the next debit reduces the total to zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 1) | 0.0001 | 0 | 0.0001 | false |
| 2 | 7 | Withdrawal 0.0000 (tx 2) (no debit) | 0.0001 | 0 | 0.0001 | false |
| 3 | 7 | Withdrawal 0.0001 (tx 3) | 0 | 0 | 0 | false |

## Counterexample

Stopping at zero would leave 0.0001. The [earlier snapshot](../e24-zero-withdrawal/README.md) separately checks which row debited the account.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E24](../README.md#e24-zero-and-minimum-withdrawals) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
