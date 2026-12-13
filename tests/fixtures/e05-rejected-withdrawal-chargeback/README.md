# A chargeback on a rejected withdrawal cannot consume a deposit hold

**Given** deposit 42 is held for 40 and withdrawal 72 for the same amount was rejected. Its dispute was ignored.

**When** a chargeback references transaction 72.

**Then** 20 stays available and 40 stays held without a lock.

## Derivation

The request exceeded the 20 available. It created no debit or credit. The only active hold belongs to a different ID.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |
| 5 | 7 | Withdrawal 40 (tx 72) (declined) | 20 | 40 | 60 | false |
| 6 | 7 | Dispute tx 72 (ignored) | 20 | 40 | 60 | false |
| 7 | 7 | Chargeback tx 72 (ignored) | 20 | 40 | 60 | false |

## Counterexample

Using the 40 hold on deposit 42 would reduce total to 20 and incorrectly lock the account.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E05](../README.md#e05-withdrawals-and-unrelated-holds) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
