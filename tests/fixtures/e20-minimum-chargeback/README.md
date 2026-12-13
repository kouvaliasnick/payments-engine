# The smallest positive credit remains reversible

**Given** transaction 2 credited 0.0001 and was disputed.

**When** that credit is charged back.

**Then** the balances reach zero and the account locks.

## Derivation

The credit funded a hold of 0.0001. The reversal removes it in full, giving 0.0001 − 0.0001 = 0.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 2) | 0.0001 | 0 | 0.0001 | false |
| 2 | 7 | Dispute tx 2 | 0 | 0.0001 | 0.0001 | false |
| 3 | 7 | Chargeback tx 2 | 0 | 0 | 0 | true |

## Counterexample

Rounding the credit to zero would leave the account unlocked, just like the [zero case](../e20-zero-chargeback/README.md).

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E20](../README.md#e20-zero-and-minimum-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
