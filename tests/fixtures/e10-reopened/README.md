# A resolved credit can be disputed again

**Given** the first dispute on deposit 90 has been resolved.

**When** a dispute references transaction 90.

**Then** a new hold reserves 10.

## Derivation

The original 10 still exists and the previous hold is gone. Reserving 10 again leaves zero available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |

## Counterexample

A lifetime limit of one claim per deposit would leave 10 available and zero held.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E10](../README.md#e10-disputes-after-resolution) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
