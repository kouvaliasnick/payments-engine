# A withdrawal of 0.0001 spends the last unit

**Given** client 7 has 0.0001 available.

**When** the client requests exactly 0.0001.

**Then** available and total reach zero without a lock.

## Derivation

The positive request equals the available balance. Subtracting 0.0001 from 0.0001 gives zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 1) | 0.0001 | 0 | 0.0001 | false |
| 2 | 7 | Withdrawal 0.0001 (tx 2) | 0 | 0 | 0 | false |

## Counterexample

Rounding the request to zero would leave the credit unspent. Compare the [zero request](../e24-zero-withdrawal/README.md).

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E24](../README.md#e24-zero-and-minimum-withdrawals) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
