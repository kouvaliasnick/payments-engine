# A chargeback removes the held credit and locks the account

**Given** deposit 42 accounts for 40 of the total of 60.

**When** a chargeback references transaction 42.

**Then** 20 remains available on the locked account.

## Derivation

Removing the held credit leaves total at 60 − 40 = 20 and held at zero. Available was already 20.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |
| 5 | 7 | Chargeback tx 42 | 20 | 0 | 20 | true |

## Counterexample

Treating the chargeback as a release would make all 60 available and leave the account unlocked.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E03](../README.md#e03-disputing-a-deposit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
