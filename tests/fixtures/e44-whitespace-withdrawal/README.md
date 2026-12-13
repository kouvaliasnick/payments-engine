# A withdrawal containing only spaces invalidates the report

**Given** client 7 deposits 0.0001.

**When** the amount field on the withdrawal contains three spaces.

**Then** stop with a nonzero exit, a missing-amount diagnostic on stderr and zero bytes on stdout.

**Record error** Row 2 (missing amount on withdrawal)

## Derivation

The first deposit credits one scaled unit. Trimming the withdrawal amount leaves no digits. The table shows the valid prefix only.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 1) | 0.0001 | 0 | 0.0001 | false |

## Counterexample

Skipping the withdrawal or filling in zero would report 0.0001 available, as in the [explicit zero withdrawal](../e24-zero-withdrawal/README.md).

**Rules** [CSV records](../../../README.md#csv-records) · [Payment eligibility](../../../README.md#payment-eligibility)

[E44](../README.md#e44-missing-payment-amounts) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
