# The lock cannot hide an oversized input

**Given** the same locked account as the two-unit case.

**When** a deposit of M + 1 units arrives.

**Then** stop the run before evaluating the lock.

**Overflow** Row 5 (amount)

The final row shows the last valid state. Exit unsuccessfully with an overflow diagnostic on stderr and zero bytes on stdout.

## Derivation

One unit equals 0.0001. M is 2¹²⁷ − 1 units. The incoming amount alone exceeds M. No representable payment exists to decline under the lock.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5726 (tx 1) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | false |
| 2 | 7 | Deposit 0.0001 (tx 2) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 3 | 7 | Dispute tx 2 | 17014118346046923173168730371588410.5726 | 0.0001 | 17014118346046923173168730371588410.5727 | false |
| 4 | 7 | Chargeback tx 2 | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | true |
| 5 | 7 | Deposit 17014118346046923173168730371588410.5728 (tx 3) (overflow) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | true |

## Counterexample

Checking the lock before validating the amount would silently discard the conversion failure.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E35](../README.md#e35-eligibility-at-the-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
