# Reverse deposit 0 and lock its owner

**Given** the [hold on tx 0](../e37-zero-transaction-dispute/README.md) is active.

**When** a chargeback names tx 0.

**Then** client 65535 is locked with all balances zero.

## Derivation

The reversal removes 2 from both held and total. Available stays zero. The valid reversal locks client 65535.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 65535 | Deposit 2 (tx 0) | 2 | 0 | 2 | false |
| 2 | 65535 | Dispute tx 0 | 0 | 2 | 2 | false |
| 3 | 65535 | Chargeback tx 0 | 0 | 0 | 0 | true |

## Counterexample

Skipping every event with tx 0 could leave all three amounts zero but the account unlocked.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E37](../README.md#e37-identifier-boundaries) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
