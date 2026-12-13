# A supplied amount could change the size of the claim

**Given** client 7 deposits 10 under tx 41.

**When** the dispute supplies 3 and a withdrawal of 7 follows.

**Then** stop with a nonzero exit, identify the unexpected amount and row on stderr and write zero bytes to stdout.

**Record error** Row 2 (unexpected amount on dispute)

## Derivation

The dispute has four fields, but its amount is nonempty. Only the deposit reaches the ledger. The later withdrawal is never processed.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Ignoring 3 would hold 10 and decline the withdrawal. A partial hold of 3 would let the withdrawal succeed. The file cannot establish which result was intended.

**Rules** [CSV records](../../../README.md#csv-records)

[E43](../README.md#e43-amounts-on-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
