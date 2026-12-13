# Ignore a repeated dispute at the held limit

**Given** the full deposit of M is already held.

**When** a second dispute names the same deposit.

**Then** keep the original hold unchanged and report zero available.

## Derivation

One unit equals 0.0001. M is 2¹²⁷ − 1 units. The [single active hold](../../../README.md#matching-and-settlement) already covers the credit. A second dispute on this ID requires no transfer.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Dispute tx 1 | 0.0000 | 17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | false |
| 3 | 7 | Dispute tx 1 (ignored) | 0.0000 | 17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | false |

## Counterexample

Calculating a second hold before checking the ID would attempt to hold twice the maximum.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E35](../README.md#e35-eligibility-at-the-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
