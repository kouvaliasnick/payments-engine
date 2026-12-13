# Releasing a hold does not restore withdrawal rights

**Given** a resolution has made 5 available on a locked account.

**When** client 7 requests a withdrawal of 5 under transaction 12.

**Then** the full 5 stays in the account.

## Derivation

The request fits the available balance, but the lock blocks the payment. The completed withdrawal amount is zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 5 | 5 | true |
| 6 | 7 | Resolve tx 40 | 5 | 0 | 5 | true |
| 7 | 7 | Withdrawal 5 (tx 12) (declined) | 5 | 0 | 5 | true |

## Counterexample

Checking only available funds would allow the request and reduce total to zero.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E12](../README.md#e12-releasing-funds-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
