# Hold the maximum deposit after spending it

**Given** a deposit at the positive limit followed by a full withdrawal.

**When** the original deposit is disputed.

**Then** held reaches the positive limit, available is its negative and total stays zero.

## Derivation

Let M be 2¹²⁷ − 1 units. The withdrawal leaves zero. Moving M into held gives −M available. Both values fit independently.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5727 (tx 2) | 0.0000 | 0.0000 | 0.0000 | false |
| 3 | 7 | Dispute tx 1 | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |

## Counterexample

A narrower stored deposit amount could lose the exact credit needed to create this hold.

**Rules** [Exact amounts](../../../README.md#exact-amounts) · [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E33](../README.md#e33-exact-arithmetic-and-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
