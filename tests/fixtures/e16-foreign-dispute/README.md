# A client cannot dispute another client’s credit

**Given** client 7 is locked with 60 and deposit 45 belongs to client 65535.

**When** a dispute names client 7 and transaction 45.

**Then** neither client acquires a hold.

## Derivation

Client 7 has no credit with ID 45. The owner keeps all 3 available and client 7 retains 60.

Each row shows the balance of the client named in that row.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 65535 | Deposit 3 (tx 45) | 3 | 0 | 3 | false |
| 6 | 7 | Dispute tx 45 (ignored) | 60 | 0 | 60 | true |

## Counterexample

Looking up the deposit by ID alone and holding it on its owner’s account would leave client 65535 with zero available.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
