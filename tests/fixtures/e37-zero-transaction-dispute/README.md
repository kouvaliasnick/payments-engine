# A dispute finds deposit 0

**Given** client 65535 deposits 2 under tx 0.

**When** a dispute names tx 0.

**Then** all 2 is held and the account remains unlocked.

## Derivation

The amount is positive. Its identifier is zero. Matching the original credit moves 2 from available to held and preserves total.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 65535 | Deposit 2 (tx 0) | 2 | 0 | 2 | false |
| 2 | 65535 | Dispute tx 0 | 0 | 2 | 2 | false |

## Counterexample

Treating zero as a missing reference would leave 2 available and nothing held.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E37](../README.md#e37-identifier-boundaries) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
