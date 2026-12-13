# Negative availability blocks even the smallest withdrawal

**Given** client 7 has 4 in total but −6 available.

**When** client 7 requests a withdrawal of 0.0001 under transaction 22.

**Then** the balance and hold stay unchanged.

## Derivation

A hold of 10 exceeds the total of 4. No positive amount can be withdrawn from −6.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal 0.0001 (tx 22) (declined) | -6 | 10 | 4 | false |

## Counterexample

Using total for the spending check would allow the request and reduce total to 3.9999.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E06](../README.md#e06-partially-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
