# A zero total can still carry a full hold

**Given** client 7 withdrew the entire deposit of 10.

**When** a dispute references transaction 90.

**Then** held reaches 10 and available falls to −10.

## Derivation

The withdrawal leaves total at zero. Reserving 10 gives 0 − 10 = −10 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 10 (tx 50) | 0 | 0 | 0 | false |
| 3 | 7 | Dispute tx 90 | -10 | 10 | 0 | false |

## Counterexample

Rejecting disputes whenever total is zero would leave both available and held at zero.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E07](../README.md#e07-fully-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
