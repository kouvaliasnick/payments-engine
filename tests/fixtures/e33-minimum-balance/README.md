# Reach the signed minimum with two reversals

**Given** two fully spent deposits worth 2¹²⁷ − 1 units and one unit respectively.

**When** each deposit is disputed and charged back in turn.

**Then** the locked account has the signed minimum available and total, with nothing held.

## Derivation

Each deposit is spent before the next arrives. The first reversal leaves −(2¹²⁷ − 1) units. The second dispute subtracts one unit from available, reaching −2¹²⁷. The second reversal brings total to the same value. Neither hold exceeds the positive limit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5727 (tx 2) | 0.0000 | 0.0000 | 0.0000 | false |
| 3 | 7 | Deposit 0.0001 (tx 3) | 0.0001 | 0.0000 | 0.0001 | false |
| 4 | 7 | Withdrawal 0.0001 (tx 4) | 0.0000 | 0.0000 | 0.0000 | false |
| 5 | 7 | Dispute tx 1 | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |
| 6 | 7 | Chargeback tx 1 | -17014118346046923173168730371588410.5727 | 0.0000 | -17014118346046923173168730371588410.5727 | true |
| 7 | 7 | Dispute tx 3 | -17014118346046923173168730371588410.5728 | 0.0001 | -17014118346046923173168730371588410.5727 | true |
| 8 | 7 | Chargeback tx 3 | -17014118346046923173168730371588410.5728 | 0.0000 | -17014118346046923173168730371588410.5728 | true |

## Counterexample

Negating the final signed balance to format its magnitude would require positive 2¹²⁷, which exceeds the signed maximum by one unit.

**Rules** [Exact amounts](../../../README.md#exact-amounts) · [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E33](../README.md#e33-exact-arithmetic-and-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
