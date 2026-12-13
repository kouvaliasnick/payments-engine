# A lock applies only to its own client

**Given** client 7 is locked with 60 and client 8 starts empty.

**When** client 8 attempts to deposit 3 under transaction 45.

**Then** client 8 receives 3 and stays unlocked while client 7 keeps 60.

## Derivation

The new credit belongs solely to client 8. Its balance grows from zero to 3 independently of the earlier lock.

Each row shows the balance of the client named in that row.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 7 | Deposit 3 (tx 43) (declined) | 60 | 0 | 60 | true |
| 6 | 7 | Withdrawal 1 (tx 44) (declined) | 60 | 0 | 60 | true |
| 7 | 8 | Deposit 3 (tx 45) | 3 | 0 | 3 | false |

## Counterexample

A global freeze would prevent client 8 from receiving the 3.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
