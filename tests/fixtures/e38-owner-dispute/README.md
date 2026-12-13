# The owner can still dispute the deposit

**Given** the [mismatched dispute](../e38-foreign-dispute/README.md) was ignored.

**When** the next dispute names client 1 and tx 10.

**Then** client 1 has 100 held and client 2 keeps 50 available.

## Derivation

Only the client field changes between the two dispute rows. The matching row moves the full 100 into held, leaving 100 − 100 = 0 available for client 1. Each row shows the account named in that row. The expected report checks both clients.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 1 | Deposit 100 (tx 10) | 100 | 0 | 100 | false |
| 2 | 2 | Deposit 50 (tx 20) | 50 | 0 | 50 | false |
| 3 | 2 | Dispute tx 10 (ignored) | 50 | 0 | 50 | false |
| 4 | 1 | Dispute tx 10 | 0 | 100 | 100 | false |

## Counterexample

Permanently marking tx 10 as invalid on the mismatch would leave the owner with 100 available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E38](../README.md#e38-ownership-checks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
