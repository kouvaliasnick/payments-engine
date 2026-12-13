# A chargeback on a zero withdrawal preserves the actual hold

**Given** deposit 1 is held in full after a withdrawal of 6.

**When** a dispute and chargeback reference zero withdrawal 2.

**Then** 10 stays held and the account remains unlocked.

## Derivation

Total is 10 − 6 = 4. Held is 10, so available is −6. Neither reference targets deposit 1.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 3) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal 0.0 (tx 2) (no debit) | -6 | 10 | 4 | false |
| 5 | 7 | Dispute tx 2 (ignored) | -6 | 10 | 4 | false |
| 6 | 7 | Chargeback tx 2 (ignored) | -6 | 10 | 4 | false |

## Counterexample

Reversing the original credit instead would lock the account and reduce total to −6.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E25](../README.md#e25-zero-withdrawals-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
