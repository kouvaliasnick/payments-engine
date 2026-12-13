# A third decimal digit makes the withdrawal affordable

**Given** client 7 deposits 1.239 under tx 41. A tab precedes the transaction type and a space follows it.

**When** the client requests 1.2301 under tx 42.

**Then** the withdrawal succeeds. The client has 0.0089 available, no holds and an unlocked account.

## Derivation

Trimming the type identifies a deposit. The credit is 12,390 ten-thousandths and the withdrawal costs 12,301. The remaining 89 units equal 0.0089.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.239 (tx 41) | 1.2390 | 0.0000 | 1.2390 | false |
| 2 | 7 | Withdrawal 1.2301 (tx 42) | 0.0089 | 0.0000 | 0.0089 | false |

## Counterexample

An untrimmed operation name can prevent the credit from being recognized. Truncating 1.239 to 1.23 leaves the withdrawal short by one unit. That mistake changes the decision and leaves 1.2300 in the account.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E47](../README.md#e47-whitespace-and-thousandths) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
