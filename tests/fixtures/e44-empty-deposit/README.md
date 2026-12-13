# An empty first deposit supplies no amount

**Given** client 7 has no prior rows.

**When** a deposit under tx 2 has all four fields but the amount is empty.

**Then** stop before registration with a nonzero exit, a missing-amount diagnostic on stderr and zero bytes on stdout.

**Record error** Row 1 (missing amount on deposit)

## Derivation

The last comma creates the fourth field. It supplies no decimal value, so the first row fails before a client or credit can be created. There are no ledger steps.

## Counterexample

Defaulting to zero would register client 7 and produce the report for the [explicit zero deposit](../e20-first-zero/README.md).

**Rules** [CSV records](../../../README.md#csv-records) · [Payment eligibility](../../../README.md#payment-eligibility)

[E44](../README.md#e44-missing-payment-amounts) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
