# A dispute on zero leaves the account unchanged

**Given** the only deposit requested zero.

**When** a dispute names that transaction.

**Then** no funds move and the account remains unlocked.

## Derivation

Transaction 2 introduced no credit. There is nothing eligible to reserve.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0000 (tx 2) (no credit) | 0 | 0 | 0 | false |
| 2 | 7 | Dispute tx 2 (ignored) | 0 | 0 | 0 | false |

## Counterexample

Locking on a dispute would set the flag prematurely. A hidden zero hold would be invisible here, so also check the [next chargeback](../e20-zero-chargeback/README.md).

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E20](../README.md#e20-zero-and-minimum-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
