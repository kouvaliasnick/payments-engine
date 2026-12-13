# Payments follow file order even when IDs decrease

**Given** client 7 has deposited 2 and 3 under descending IDs.

**When** client 7 requests a withdrawal of 1.50 under transaction 2.

**Then** 3.5 remains available.

## Derivation

The two credits fund the withdrawal. The remaining balance is 2 + 3 − 1.5 = 3.5.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 2.0 (tx 4294967295) | 2 | 0 | 2 | false |
| 2 | 7 | Deposit 3.0000 (tx 8) | 5 | 0 | 5 | false |
| 3 | 7 | Withdrawal 1.50 (tx 2) | 3.5000 | 0 | 3.5000 | false |

## Counterexample

Sorting by ID would put the withdrawal first. It would fail, leaving 5 available.

**Rules** [Account rules](../../../README.md#account-rules)

[E01](../README.md#e01-file-order) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
