# An oversized withdrawal leaves the balance intact

**Given** client 7 has 3.5 available after withdrawing 1.5.

**When** client 7 requests a withdrawal of 4 under transaction 6.

**Then** the entire request fails.

## Derivation

The shortfall is 4 − 3.5 = 0.5. The rejected request contributes zero to completed withdrawals.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 2.0 (tx 4294967295) | 2 | 0 | 2 | false |
| 2 | 7 | Deposit 3.0000 (tx 8) | 5 | 0 | 5 | false |
| 3 | 7 | Withdrawal 1.50 (tx 2) | 3.5000 | 0 | 3.5000 | false |
| 4 | 7 | Withdrawal 4 (tx 6) (declined) | 3.5000 | 0 | 3.5000 | false |

## Counterexample

Paying out as much as possible would leave zero. The full 3.5 must remain available.

**Rules** [Account rules](../../../README.md#account-rules)

[E02](../README.md#e02-withdrawal-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
