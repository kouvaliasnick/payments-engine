# A quoted comma reaches amount validation

**Given** client 7 deposits 1200.

**When** the withdrawal uses a quoted amount containing a comma.

**Then** stop at row 2 with an invalid amount diagnostic on stderr, a nonzero exit and empty stdout.

**Record error** Row 2 (invalid decimal on withdrawal)

## Derivation

Quoting keeps 1,000.50 in one CSV field, so the record has four fields. The comma fails decimal validation. Only the deposit reaches the ledger.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1200 (tx 41) | 1200 | 0 | 1200 | false |

## Counterexample

Removing the comma would allow a withdrawal of 1000.50 and leave 199.50. Omitting the CSV quotes would cause a width error and miss the amount check entirely.

**Rules** [Exact amounts](../../../README.md#exact-amounts) · [CSV records](../../../README.md#csv-records)

[E53](../README.md#e53-signed-decimal-notation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
