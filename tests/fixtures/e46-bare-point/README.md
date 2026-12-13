# A decimal point alone supplies no digits

**Given** the file has a valid header and no earlier payments.

**When** the first deposit supplies only a decimal point.

**Then** exit unsuccessfully, identify the invalid amount and record on stderr and emit zero bytes on stdout.

**Record error** Row 1 (invalid decimal on deposit)

## Derivation

The field contains a point, but neither side contributes a digit. Validation fails before client registration. No transaction reaches the ledger.

## Counterexample

Defaulting both sides to zero would register client 7 and report a zero balance as in the [zero deposit](../e20-first-zero/README.md).

**Rules** [Exact amounts](../../../README.md#exact-amounts) · [Payment eligibility](../../../README.md#payment-eligibility)

[E46](../README.md#e46-decimal-point-syntax) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
