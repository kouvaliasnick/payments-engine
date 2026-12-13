# A release does not let the client withdraw the full 60

**Given** client 7 recovered 60 available through resolution but remains locked.

**When** client 7 requests a withdrawal of 60 under transaction 46.

**Then** all 60 stays available on the locked account.

## Derivation

The release also raised available funds, but the account stayed locked. The first chargeback still blocks new debits even for the exact balance.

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
| 8 | 7 | Dispute tx 42 | 0 | 60 | 60 | true |
| 9 | 7 | Dispute tx 42 (ignored) | 0 | 60 | 60 | true |
| 10 | 7 | Resolve tx 42 | 60 | 0 | 60 | true |
| 11 | 7 | Withdrawal 60 (tx 46) (declined) | 60 | 0 | 60 | true |

## Counterexample

Clearing the lock on resolution would allow the withdrawal and bring total to zero.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
