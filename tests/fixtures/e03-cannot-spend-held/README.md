# Held funds cannot cover a shortfall of 0.0001

**Given** client 7 has 60 in total with 40 held.

**When** client 7 requests a withdrawal of 20.0001 under transaction 71.

**Then** the request fails and 20 remains available.

## Derivation

The spending limit is 60 − 40 = 20. The request exceeds it by 0.0001, so the 40 hold stays untouched.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |
| 5 | 7 | Withdrawal 20.0001 (tx 71) (declined) | 20 | 40 | 60 | false |

## Counterexample

Checking against total would allow the withdrawal, leaving −0.0001 available and 39.9999 in total.

**Rules** [Account rules](../../../README.md#account-rules)

[E03](../README.md#e03-disputing-a-deposit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
