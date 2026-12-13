# A later overflow invalidates the entire report

**Given** client 8 has one unit and client 7 has the maximum available balance.

**When** client 7 deposits another 0.0001.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 3 (available)

## Derivation

Both inputs for client 7 fit separately. Their sum is 2¹²⁷ units, one beyond the maximum. Neither client can appear in the report.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 8 | Deposit 0.0001 (tx 9) | 0.0001 | 0.0000 | 0.0001 | false |
| 2 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 3 | 7 | Deposit 0.0001 (tx 2) (overflow) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |

## Counterexample

Emitting client 8 before finishing the file would leak a partial report.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
