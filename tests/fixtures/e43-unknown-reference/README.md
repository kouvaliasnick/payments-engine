# Check the amount before looking up a missing deposit

**Given** client 7 has a deposit of 10 under tx 41 and no tx 99.

**When** a dispute references tx 99 and supplies 3.

**Then** stop with a nonzero exit, identify the unexpected amount and row on stderr and write zero bytes to stdout.

**Record error** Row 2 (unexpected amount on dispute)

## Derivation

Validation fails on the nonempty amount before eligibility is checked. The valid deposit cannot be reported after a fatal error.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Looking up the missing ID first could skip the malformed row and print 10 available.

**Rules** [CSV records](../../../README.md#csv-records)

[E43](../README.md#e43-amounts-on-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
