# An exponent is outside ordinary decimal notation

**Given** a new client 7.

**When** the first deposit specifies 1e3.

**Then** stop at row 1 with an invalid amount diagnostic on stderr, a nonzero exit and empty stdout.

**Record error** Row 1 (invalid decimal on deposit)

## Derivation

The exponent marker fails the payment syntax check before registration. The mathematical value 1000 would fit, so range and precision cannot explain this rejection.

## Counterexample

An exponent-aware parser could credit 1000 and publish a report for this input.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E53](../README.md#e53-signed-decimal-notation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
