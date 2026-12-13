# Redundant fractional zeros preserve the payment amount

**Given** client 7 deposits 1.2345.

**When** a withdrawal requests 1.23450.

**Then** the withdrawal succeeds and client 7 remains unlocked with all balances at zero.

## Derivation

Both amounts equal 12,345 ten-thousandths. The fifth digit adds zero and the withdrawal spends the full balance. The result is identical to the [four-place case](../e45-four-places/README.md).

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.2345 (tx 41) | 1.2345 | 0 | 1.2345 | false |
| 2 | 7 | Withdrawal 1.23450 (tx 42) | 0 | 0 | 0 | false |

## Counterexample

Rejecting every fifth digit would fail a valid padded payment. Checking only the fifth digit would admit a [later nonzero digit](../e45-later-nonzero/README.md).

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E45](../README.md#e45-fractional-precision) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
