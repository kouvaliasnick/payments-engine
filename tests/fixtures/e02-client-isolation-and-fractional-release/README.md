# Clients can spend only their own available funds

**Given** client 12 deposits 7.1234 and client 19 deposits 2.

**When** client 19 tries to withdraw 3, then client 12 disputes the deposit, resolves it and withdraws 7.1233.

**Then** client 19 keeps 2 and client 12 has 0.0001 left. Both accounts remain unlocked with nothing held.

## Derivation

Client 19 has only 2 available, so the withdrawal fails. Resolving transaction 8 releases all 7.1234 to client 12. The final withdrawal leaves 7.1234 − 7.1233 = 0.0001.

Each row shows the balance of the named client.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 12 | Deposit 7.1234 (tx 8) | 7.1234 | 0 | 7.1234 | false |
| 2 | 19 | Deposit 2 (tx 3) | 2 | 0 | 2 | false |
| 3 | 19 | Withdrawal 3 (tx 6) (declined) | 2 | 0 | 2 | false |
| 4 | 12 | Dispute tx 8 | 0 | 7.1234 | 7.1234 | false |
| 5 | 12 | Resolve tx 8 | 7.1234 | 0 | 7.1234 | false |
| 6 | 12 | Withdrawal 7.1233 (tx 2) | 0.0001 | 0 | 0.0001 | false |

## Counterexample

Checking the combined balance would let client 19 overdraw by 1. Releasing only whole units would leave 0.1234 held and prevent client 12 from withdrawing 7.1233.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E02](../README.md#e02-withdrawal-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
