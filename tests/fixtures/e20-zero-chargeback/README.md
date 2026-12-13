# A zero deposit cannot lead to a freeze

**Given** a dispute referenced transaction 2, a request to deposit zero.

**When** a chargeback references transaction 2.

**Then** all balances stay zero and the account remains unlocked.

## Derivation

There was no credit to dispute and no hold to reverse. The lock requires an actual reversal.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0000 (tx 2) (no credit) | 0 | 0 | 0 | false |
| 2 | 7 | Dispute tx 2 (ignored) | 0 | 0 | 0 | false |
| 3 | 7 | Chargeback tx 2 (ignored) | 0 | 0 | 0 | false |

## Counterexample

Recording a reversible zero credit would change only the lock flag. Compare [the smallest positive credit](../e20-minimum-chargeback/README.md).

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E20](../README.md#e20-zero-and-minimum-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
