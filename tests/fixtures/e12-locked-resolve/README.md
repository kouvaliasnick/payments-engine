# The second hold can be released after the first reversal

**Given** deposit 42 was already on hold when deposit 91 was reversed.

**When** a resolution references transaction 42.

**Then** the remaining 2 becomes available without unlocking the account.

## Derivation

The release transfers the surviving 2 from held to available. The first reversal remains final.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.0000 (tx 91) | 1 | 0 | 1 | false |
| 2 | 7 | Deposit 2.0000 (tx 42) | 3 | 0 | 3 | false |
| 3 | 7 | Dispute tx 91 | 2 | 1 | 3 | false |
| 4 | 7 | Dispute tx 42 | 0 | 3 | 3 | false |
| 5 | 7 | Chargeback tx 91 | 0 | 2 | 2 | true |
| 6 | 7 | Resolve tx 42 | 2 | 0 | 2 | true |

## Counterexample

Stopping all activity after the first reversal would leave 2 held and zero available.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E12](../README.md#e12-releasing-funds-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
