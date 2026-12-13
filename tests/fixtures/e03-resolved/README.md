# Resolving a dispute releases the credit once

**Given** deposit 42 accounts for the entire hold of 40.

**When** a resolution references transaction 42.

**Then** all 60 becomes available and the account stays unlocked.

## Derivation

Releasing 40 raises available from 20 to 60. The same 40 leaves held funds, keeping total at 60.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |
| 5 | 7 | Resolve tx 42 | 60 | 0 | 60 | false |

## Counterexample

Posting a new credit on resolution would raise total to 100.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E03](../README.md#e03-disputing-a-deposit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
