# A partially spent credit is held in full

**Given** client 7 spent 6 of a deposit of 10.

**When** a dispute references transaction 90.

**Then** the account stays unlocked with −6 available.

## Derivation

Total is 10 − 6 = 4. The full 10 goes on hold, leaving 4 − 10 = −6 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |

## Counterexample

Capping the hold at 4 would leave zero available and reserve only part of the original credit.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E06](../README.md#e06-partially-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
