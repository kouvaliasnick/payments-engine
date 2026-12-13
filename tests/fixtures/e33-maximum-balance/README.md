# Reach the largest balance by addition

**Given** a balance one unit below the positive limit.

**When** the client deposits 0.0001.

**Then** available and total reach the largest representable value.

## Derivation

One unit is 0.0001. Adding it to 2¹²⁷ − 2 units gives 2¹²⁷ − 1, exactly the signed maximum.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5726 (tx 1) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | false |
| 2 | 7 | Deposit 0.0001 (tx 2) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |

## Counterexample

A strict comparison against the remaining capacity would reject the last unit and leave the fractional part at .5726.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E33](../README.md#e33-exact-arithmetic-and-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
