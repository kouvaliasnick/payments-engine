# A trailing point and a leading point both preserve the amount

**Given** client 7 deposits 1. under tx 41.

**When** a withdrawal requests .5 under tx 42.

**Then** report 0.5000 available, 0.0000 held and 0.5000 total, unlocked.

## Derivation

The deposit has one whole unit and no fractional part. The withdrawal has five tenths and no whole part. Subtracting 5,000 scaled units from 10,000 leaves 5,000.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1. (tx 41) | 1 | 0 | 1 | false |
| 2 | 7 | Withdrawal .5 (tx 42) | 0.5 | 0 | 0.5 | false |

## Counterexample

Requiring both sides would fail at the deposit. Dropping the point from .5 would request 5 and leave the full credit available.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E46](../README.md#e46-decimal-point-syntax) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
