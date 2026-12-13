# Four fractional digits are valid

**Given** client 7 deposits 1.2345.

**When** a withdrawal requests 1.2345.

**Then** the withdrawal succeeds and client 7 remains unlocked with all balances at zero.

## Derivation

The credit and debit each equal 12,345 ten-thousandths. Spending the full available balance leaves zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.2345 (tx 41) | 1.2345 | 0 | 1.2345 | false |
| 2 | 7 | Withdrawal 1.2345 (tx 42) | 0 | 0 | 0 | false |

## Counterexample

Requiring fewer than four places would reject a valid file. Compare the [extra trailing zero](../e45-fifth-zero/README.md).

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E45](../README.md#e45-fractional-precision) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
