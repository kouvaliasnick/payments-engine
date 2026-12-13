# A dispute names another client’s credit

**Given** client 1 deposited 100 under tx 10 and client 2 deposited 50 under tx 20.

**When** a dispute names client 2 and tx 10.

**Then** clients 1 and 2 retain 100 and 50 available respectively, both unlocked.

## Derivation

Transaction 10 exists and belongs to client 1. Client 2 has no credit under that ID. Neither client acquires a hold. Each row shows the account named in that row. The expected report checks both clients.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 1 | Deposit 100 (tx 10) | 100 | 0 | 100 | false |
| 2 | 2 | Deposit 50 (tx 20) | 50 | 0 | 50 | false |
| 3 | 2 | Dispute tx 10 (ignored) | 50 | 0 | 50 | false |

## Counterexample

Following tx 10 alone would put 100 on hold for client 1. Applying that amount to client 2 would leave −50 available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E38](../README.md#e38-ownership-checks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
