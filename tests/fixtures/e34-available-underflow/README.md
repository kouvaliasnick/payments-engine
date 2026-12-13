# A late dispute would push available below the minimum

**Given** two deposits of 2¹²⁷ − 1 units and two units were spent in full and the first was reversed.

**When** the second deposit is disputed after lock.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 7 (available)

## Derivation

The first reversal leaves −(2¹²⁷ − 1) units available. [The lock policy](../../../README.md#what-the-lock-prevents) permits the second dispute. Holding two units would leave −2¹²⁷ − 1 available while held and total still fit.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5727 (tx 2) | 0.0000 | 0.0000 | 0.0000 | false |
| 3 | 7 | Deposit 0.0002 (tx 3) | 0.0002 | 0.0000 | 0.0002 | false |
| 4 | 7 | Withdrawal 0.0002 (tx 4) | 0.0000 | 0.0000 | 0.0000 | false |
| 5 | 7 | Dispute tx 1 | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |
| 6 | 7 | Chargeback tx 1 | -17014118346046923173168730371588410.5727 | 0.0000 | -17014118346046923173168730371588410.5727 | true |
| 7 | 7 | Dispute tx 3 (overflow) | -17014118346046923173168730371588410.5727 | 0.0000 | -17014118346046923173168730371588410.5727 | true |

## Counterexample

Clamping the result to the signed minimum loses one unit and breaks the balance equation.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
