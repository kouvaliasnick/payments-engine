# A nonzero digit between padding zeros still matters

**Given** client 7 deposits 1.2345.

**When** a withdrawal requests 1.2345010.

**Then** stop with a nonzero exit, identify the record and excess precision on stderr and emit zero bytes on stdout.

**Record error** Row 2 (nonzero digit beyond four places on withdrawal)

## Derivation

The fifth and seventh digits are zero. The sixth digit adds 0.000001, so the request is 12,345.01 ten-thousandths. Only the deposit reaches the ledger.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.2345 (tx 41) | 1.2345 | 0 | 1.2345 | false |

## Counterexample

Checking only the first or last excess digit and dropping the rest would allow a withdrawal of 1.2345. The [padded withdrawal](../e45-fifth-zero/README.md) is exact because every excess digit is zero.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E45](../README.md#e45-fractional-precision) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
