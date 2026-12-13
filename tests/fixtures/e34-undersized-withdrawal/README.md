# Withdrawal amount is below the signed minimum

**Given** a new client.

**When** the withdrawal amount is one unit below the smallest signed amount.

**Then** stop with a nonzero exit status, an overflow diagnostic on stderr and zero bytes on stdout.

**Overflow** Row 1 (amount)

## Derivation

The input scales to −2¹²⁷ − 1. Conversion fails before [the payment rule](../../../README.md#payment-eligibility) can classify a representable nonpositive payment.

The last row shows the affected client's state before the failed operation. No account report is emitted.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Withdrawal -17014118346046923173168730371588410.5729 (tx 1) (overflow) | 0.0000 | 0.0000 | 0.0000 | false |

## Counterexample

Dropping the sign or treating conversion failure as zero would hide the range failure.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E34](../README.md#e34-overflow-and-underflow) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
