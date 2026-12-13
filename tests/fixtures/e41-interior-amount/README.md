# Empty amount fields preserve the positions of both IDs

**Given** amount is the second column and client 7 deposits 10 and 3.

**When** both credits are disputed, a withdrawal of 1 is attempted, and the two holds settle in opposite ways.

**Then** client 7 has 10 available, zero held, 10 total and a locked account.

## Derivation

Each reference has four fields. The empty second field leaves client 7 and the transaction ID in their declared positions. Holding 10 + 3 leaves nothing to withdraw. Resolving tx 41 releases 10. Reversing tx 42 removes 3 from held and total and locks the account.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 3 (tx 42) | 13 | 0 | 13 | false |
| 3 | 7 | Dispute tx 41 | 3 | 10 | 13 | false |
| 4 | 7 | Dispute tx 42 | 0 | 13 | 13 | false |
| 5 | 7 | Withdrawal 1 (tx 43) (declined) | 0 | 13 | 13 | false |
| 6 | 7 | Resolve tx 41 | 10 | 3 | 13 | false |
| 7 | 7 | Chargeback tx 42 | 10 | 0 | 10 | true |

## Counterexample

Skipping the dispute on tx 41 would let the withdrawal succeed and leave 9 available. Dropping every reference with an empty middle field would leave 12 available and the account unlocked.

**Rules** [CSV records](../../../README.md#csv-records)

[E41](../README.md#e41-reordered-amount-fields) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
