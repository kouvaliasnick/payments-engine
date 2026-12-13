# References to zero leave unrelated funds accessible

**Given** transaction 1 credited 100 and transaction 2 requested zero.

**When** a dispute and chargeback target only transaction 2.

**Then** 100 remains available and the lock stays off.

## Derivation

The only credit is transaction 1. No valid claim touches it, so total and available both equal 100.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 0 (tx 2) (no credit) | 100 | 0 | 100 | false |
| 3 | 7 | Dispute tx 2 (ignored) | 100 | 0 | 100 | false |
| 4 | 7 | Chargeback tx 2 (ignored) | 100 | 0 | 100 | false |

## Counterexample

A mistaken reversal of zero could lock the account while preserving every monetary value. The [next request](../e21-withdraw-after-zero/README.md) checks actual spending.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E21](../README.md#e21-zero-deposits-on-a-funded-account) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
