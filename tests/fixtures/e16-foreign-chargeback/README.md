# A chargeback cannot cross client boundaries

**Given** client 7 holds 60 on deposit 42 and client 65535 holds 3 on deposit 45.

**When** two chargebacks each name a client and a deposit belonging to the other client.

**Then** both holds remain and only client 7 is locked.

## Derivation

Each chargeback refers to a deposit owned by the other client. Neither reference can remove a local credit.

Each row shows the balance of the client named in that row.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 65535 | Deposit 3 (tx 45) | 3 | 0 | 3 | false |
| 6 | 7 | Dispute tx 42 | 0 | 60 | 60 | true |
| 7 | 65535 | Dispute tx 45 | 0 | 3 | 3 | false |
| 8 | 7 | Chargeback tx 45 (ignored) | 0 | 60 | 60 | true |
| 9 | 65535 | Chargeback tx 42 (ignored) | 0 | 3 | 3 | false |

## Counterexample

Applying reversals by ID alone would erase both totals and wrongly lock client 65535.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
