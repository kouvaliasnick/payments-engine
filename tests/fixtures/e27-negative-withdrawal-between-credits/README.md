# A negative withdrawal between two deposits

**Given** 100 available.

**When** a withdrawal of −50 precedes a deposit of 200.

**Then** available and total both reach 300.

## Derivation

The negative request contributes zero. The two valid credits give 100 + 200 = 300. There are no holds.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal -50 (tx 2) (no debit) | 100 | 0 | 100 | false |
| 3 | 7 | Deposit 200 (tx 3) | 300 | 0 | 300 | false |

## Counterexample

Applying the signed amount directly gives 350. Taking its absolute value gives 250. Stopping at the rejected row loses the final credit.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E27](../README.md#e27-negative-payments-between-credits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
