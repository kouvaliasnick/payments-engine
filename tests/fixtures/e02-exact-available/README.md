# Withdrawing the entire available balance succeeds

**Given** client 7 has 3.5000 available.

**When** client 7 requests a withdrawal of 3.5000 under transaction 6.

**Then** the account reaches zero and stays unlocked.

## Derivation

The two credits and earlier withdrawal leave 2 + 3 − 1.5 = 3.5. The final request matches that balance exactly.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 2.0 (tx 4294967295) | 2 | 0 | 2 | false |
| 2 | 7 | Deposit 3.0000 (tx 8) | 5 | 0 | 5 | false |
| 3 | 7 | Withdrawal 1.50 (tx 2) | 3.5000 | 0 | 3.5000 | false |
| 4 | 7 | Withdrawal 3.5000 (tx 6) | 0 | 0 | 0 | false |

## Counterexample

Requiring funds to exceed the request would leave all 3.5 available. Compare the [next increment](../e02-one-unit-over/README.md).

**Rules** [Account rules](../../../README.md#account-rules)

[E02](../README.md#e02-withdrawal-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
