# An ignored chargeback cannot block a funded withdrawal

**Given** the 100 credit survived a dispute and chargeback on a zero deposit.

**When** client 7 withdraws all 100.

**Then** the request succeeds and the account remains unlocked.

## Derivation

The lock stayed off. The only credit and the withdrawal cancel, giving 100 − 100 = 0.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 0 (tx 2) (no credit) | 100 | 0 | 100 | false |
| 3 | 7 | Dispute tx 2 (ignored) | 100 | 0 | 100 | false |
| 4 | 7 | Chargeback tx 2 (ignored) | 100 | 0 | 100 | false |
| 5 | 7 | Withdrawal 100 (tx 3) | 0 | 0 | 0 | false |

## Counterexample

Treating transaction 2 as reversible would block this withdrawal and leave 100 locked.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E21](../README.md#e21-zero-deposits-on-a-funded-account) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
