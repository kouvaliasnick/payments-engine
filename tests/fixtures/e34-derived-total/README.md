# Only the derived total exceeds the range

**Given** the maximum deposit is held in full.

**When** another deposit of one unit arrives.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 3 (total)

## Derivation

Available would be one unit and held would remain 2¹²⁷ − 1. Both fit separately, but their sum is 2¹²⁷.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Dispute tx 1 | 0.0000 | 17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | false |
| 3 | 7 | Deposit 0.0001 (tx 2) (overflow) | 0.0000 | 17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | false |

## Counterexample

Checking only stored available and held would miss an impossible total.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
