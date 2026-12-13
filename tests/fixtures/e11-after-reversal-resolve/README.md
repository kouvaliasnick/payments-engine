# A resolution cannot restore a reversed credit

**Given** the reopened claim on deposit 90 has ended in a chargeback.

**When** a resolution references transaction 90.

**Then** the account stays locked with no funds.

## Derivation

The reversal consumed the hold and removed the credit. Releasing zero leaves zero available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |
| 6 | 7 | Resolve tx 90 (ignored) | 0 | 0 | 0 | true |

## Counterexample

Restoring the old credit as a refund would introduce 10 into the locked account.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
