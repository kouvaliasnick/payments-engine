# A positive balance does not postpone the lock

**Given** deposit 41 is held and deposit 42 leaves 60 available.

**When** a chargeback references transaction 41.

**Then** the account locks with 60 available and nothing held.

## Derivation

Removing the disputed 100 leaves 160 − 100 = 60. The freeze creates no new hold.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |

## Counterexample

Locking only accounts in deficit would leave this one unlocked despite a valid chargeback.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
