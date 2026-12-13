# Spend the exact remainder

**Given** a deposit of 0.3 and a withdrawal of 0.1.

**When** the client withdraws 0.2.

**Then** the withdrawal succeeds and leaves zero available.

## Derivation

In ten-thousandths the remainder is 3,000 − 1,000 = 2,000. The final request is exactly 2,000.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.3 (tx 1) | 0.3000 | 0.0000 | 0.3000 | false |
| 2 | 7 | Withdrawal 0.1 (tx 2) | 0.2000 | 0.0000 | 0.2000 | false |
| 3 | 7 | Withdrawal 0.2 (tx 3) | 0.0000 | 0.0000 | 0.0000 | false |

## Counterexample

Binary floating-point subtraction can produce 0.19999999999999998 and cause the final withdrawal to fail.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E33](../README.md#e33-exact-arithmetic-and-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
