# An extra nonzero digit could change withdrawal eligibility

**Given** client 7 deposits 1.2345.

**When** a withdrawal requests 1.23456.

**Then** exit unsuccessfully at the withdrawal, identify the record and excess precision on stderr and emit zero bytes on stdout.

**Record error** Row 2 (nonzero digit beyond four places on withdrawal)

## Derivation

The request is 12,345.6 ten-thousandths. A fractional part of a scaled unit cannot be stored exactly. The report is withheld even though the deposit was valid.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.2345 (tx 41) | 1.2345 | 0 | 1.2345 | false |

## Counterexample

Truncating to 1.2345 would spend the full credit. Rounding to the nearest unit gives 1.2346 and would decline the withdrawal. Both would produce a report for an altered request.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E45](../README.md#e45-fractional-precision) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
