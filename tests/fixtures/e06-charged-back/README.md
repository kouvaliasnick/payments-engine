# Reversing a partially spent credit exposes the shortfall

**Given** the original 10 is held against a total of 4.

**When** a chargeback references transaction 90.

**Then** the account locks with a deficit of 6.

## Derivation

The failed request contributes no debit. Reversing the full credit gives 4 − 10 = −6.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal 0.0001 (tx 22) (declined) | -6 | 10 | 4 | false |
| 5 | 7 | Chargeback tx 90 | -6 | 0 | -6 | true |

## Counterexample

Limiting the reversal to the remaining 4 would report a zero total and conceal the 6 already spent.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E06](../README.md#e06-partially-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
