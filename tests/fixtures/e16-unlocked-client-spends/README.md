# Another client can spend while client 7 is locked

**Given** client 65535 has 3 available and client 7 is locked with 60.

**When** client 65535 requests a withdrawal of 3 under transaction 46.

**Then** client 65535 spends all 3 without affecting client 7.

## Derivation

The second client’s own lock is off. Its withdrawal gives 3 − 3 = 0 and client 7 keeps 60.

Each row shows the balance of the client named in that row.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 65535 | Deposit 3 (tx 45) | 3 | 0 | 3 | false |
| 6 | 65535 | Withdrawal 3 (tx 46) | 0 | 0 | 0 | false |

## Counterexample

Sharing the lock across clients would leave the second client’s 3 unspent.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
