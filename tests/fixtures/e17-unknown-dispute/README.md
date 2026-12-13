# An unknown dispute leaves existing funds available

**Given** the only deposit is transaction 41 for 10.

**When** a dispute references transaction 500.

**Then** no hold is created.

## Derivation

Transaction 500 has no corresponding credit. All 10 from transaction 41 remain available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 500 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Falling back to the most recent deposit would hold 10 and leave zero available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
