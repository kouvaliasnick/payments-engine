# The unheld portion remains spendable

**Given** client 7 has 60 in total with 40 held.

**When** client 7 requests a withdrawal of 20 under transaction 71.

**Then** the withdrawal succeeds and leaves only the hold.

## Derivation

Spendable funds are 60 − 40 = 20. Withdrawing all 20 reduces total to 40 and leaves the hold intact.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |
| 5 | 7 | Withdrawal 20 (tx 71) | 0 | 40 | 40 | false |

## Counterexample

Freezing the account at dispute time would block the withdrawal and leave 20 available.

**Rules** [Account rules](../../../README.md#account-rules)

[E03](../README.md#e03-disputing-a-deposit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
