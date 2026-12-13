# The first report reserves one of two spent credits

**Given** both credits funded a completed withdrawal of 200.

**When** a dispute references transaction 91.

**Then** the first hold is 100 and available becomes −100.

## Derivation

Total stays 200 − 200 = 0. Holding only the 100 on transaction 91 leaves −100 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |

## Counterexample

Limiting the hold to the remaining balance would leave zero held and conceal the claim.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
