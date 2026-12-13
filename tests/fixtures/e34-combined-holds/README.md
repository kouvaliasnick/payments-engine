# The second dispute exceeds the held limit

**Given** the maximum credit was spent and disputed, then one unit was credited.

**When** the new credit is disputed.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 5 (held)

## Derivation

Write M for 2¹²⁷ − 1 units. The proposed hold would make available −M and leave total at one. Held alone would exceed its limit at M + 1.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5727 (tx 2) | 0.0000 | 0.0000 | 0.0000 | false |
| 3 | 7 | Dispute tx 1 | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |
| 4 | 7 | Deposit 0.0001 (tx 3) | -17014118346046923173168730371588410.5726 | 17014118346046923173168730371588410.5727 | 0.0001 | false |
| 5 | 7 | Dispute tx 3 (overflow) | -17014118346046923173168730371588410.5726 | 17014118346046923173168730371588410.5727 | 0.0001 | false |

## Counterexample

Debiting available before checking held could leave the account out of balance.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
