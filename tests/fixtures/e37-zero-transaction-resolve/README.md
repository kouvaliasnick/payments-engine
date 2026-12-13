# Release the hold on deposit 0

**Given** the [hold on tx 0](../e37-zero-transaction-dispute/README.md) is active.

**When** a resolution names tx 0.

**Then** client 65535 has 2 available and nothing held.

## Derivation

The original amount is 2. Releasing it restores 0 + 2 = 2 available and reduces held to zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 65535 | Deposit 2 (tx 0) | 2 | 0 | 2 | false |
| 2 | 65535 | Dispute tx 0 | 0 | 2 | 2 | false |
| 3 | 65535 | Resolve tx 0 | 2 | 0 | 2 | false |

## Counterexample

Skipping only resolutions for tx 0 would leave the full 2 held. The companion hold case also detects a dispute skipped earlier.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E37](../README.md#e37-identifier-boundaries) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
