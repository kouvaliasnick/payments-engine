# Distinguish adjacent large payments

**Given** a deposit at the positive limit.

**When** the client withdraws one unit less than the deposit.

**Then** exactly 0.0001 remains.

## Derivation

The two amounts differ only in their final digit. Subtracting 2¹²⁷ − 2 units from 2¹²⁷ − 1 leaves one unit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5726 (tx 2) | 0.0001 | 0.0000 | 0.0001 | false |

## Counterexample

Rounding both inputs to the same value would produce a zero balance.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E33](../README.md#e33-exact-arithmetic-and-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
