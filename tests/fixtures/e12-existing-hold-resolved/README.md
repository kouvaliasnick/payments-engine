# An existing hold can be released after the lock

**Given** the first chargeback left the account locked with 5 held.

**When** a resolution references transaction 40.

**Then** 5 becomes available and the lock persists.

## Derivation

The release moves the remaining 5 from held to available. Total stays 5.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 5 | 5 | true |
| 6 | 7 | Resolve tx 40 | 5 | 0 | 5 | true |

## Counterexample

Ignoring all events after lock would leave the 5 held indefinitely.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E12](../README.md#e12-releasing-funds-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
