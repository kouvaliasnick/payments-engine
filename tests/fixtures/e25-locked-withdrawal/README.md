# A zero request preserves an existing lock

**Given** client 7 has a locked shortfall of 6.

**When** a zero withdrawal arrives.

**Then** the lock and deficit remain intact.

## Derivation

The reversal cancels the credit, leaving 10 − 6 − 10 = −6. The zero request changes no funds or permissions.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 3) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Chargeback tx 1 | -6 | 0 | -6 | true |
| 5 | 7 | Withdrawal 0 (tx 2) (no debit) | -6 | 0 | -6 | true |

## Counterexample

Reinitializing the account on zero would erase the deficit and clear the lock.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E25](../README.md#e25-zero-withdrawals-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
