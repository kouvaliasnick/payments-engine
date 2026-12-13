# A withdrawal exceeds available funds by 0.0001

**Given** client 7 has 3.5000 available after two deposits and a withdrawal.

**When** client 7 requests a withdrawal of 3.5001 under transaction 6.

**Then** 3.5000 stays available and nothing is held.

## Derivation

The request exceeds 2 + 3 − 1.5 by the smallest supported increment. The [exact-balance request](../e02-exact-available/README.md) succeeds.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 2.0 (tx 4294967295) | 2 | 0 | 2 | false |
| 2 | 7 | Deposit 3.0000 (tx 8) | 5 | 0 | 5 | false |
| 3 | 7 | Withdrawal 1.50 (tx 2) | 3.5000 | 0 | 3.5000 | false |
| 4 | 7 | Withdrawal 3.5001 (tx 6) (declined) | 3.5000 | 0 | 3.5000 | false |

## Counterexample

Rounding the request to cents before processing would allow a withdrawal of 3.50 and leave zero.

**Rules** [Account rules](../../../README.md#account-rules)

[E02](../README.md#e02-withdrawal-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
