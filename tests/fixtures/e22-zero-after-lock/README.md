# Zero cannot clear an existing lock

**Given** client 7 has a deficit of 6 after a valid chargeback.

**When** a zero deposit arrives.

**Then** the deficit and lock persist.

## Derivation

The reversal cancels the credit, leaving the completed withdrawal of 6. Adding zero cannot pay down this debt or reset the client.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 3) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 1 | -6 | 0 | -6 | true |
| 5 | 7 | Deposit 0 (tx 2) (no credit) | -6 | 0 | -6 | true |

## Counterexample

Reinitializing the account on zero would erase the deficit and clear the lock.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E22](../README.md#e22-zero-deposits-during-a-dispute) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
