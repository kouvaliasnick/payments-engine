# Deposit exceeds the signed range

**Given** a new client.

**When** the deposit is one unit above the largest representable amount.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 1 (amount)

## Derivation

The input scales to 2¹²⁷ units. The positive limit is 2¹²⁷ − 1. Conversion fails before crediting the client.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5728 (tx 1) (overflow) | 0.0000 | 0.0000 | 0.0000 | false |

## Counterexample

Saturation would silently credit one unit less than requested.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
