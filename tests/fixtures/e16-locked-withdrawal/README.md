# A locked account cannot spend even 0.0001

**Given** the account is locked with 2 available.

**When** client 7 requests a withdrawal of 0.0001 under transaction 4294967295.

**Then** the balance stays at 2.

## Derivation

The requested amount fits the balance but the lock blocks the entire debit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 1.0000 (tx 91) | 1 | 0 | 1 | false |
| 2 | 7 | Deposit 2.0000 (tx 42) | 3 | 0 | 3 | false |
| 3 | 7 | Dispute tx 91 | 2 | 1 | 3 | false |
| 4 | 7 | Chargeback tx 91 | 2 | 0 | 2 | true |
| 5 | 7 | Withdrawal 0.0001 (tx 4294967295) (declined) | 2 | 0 | 2 | true |

## Counterexample

Checking funds alone would reduce total to 1.9999.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
