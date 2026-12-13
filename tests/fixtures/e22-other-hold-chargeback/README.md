# A chargeback on zero preserves another hold

**Given** deposit 1 is held for 10 and the attempted dispute on zero created no hold.

**When** a chargeback names transaction 2.

**Then** 10 stays held and the account remains unlocked.

## Derivation

Deposit 1 still contributes 10 to total and 10 to held. Available remains 10 − 10 = 0.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 1 | 0 | 10 | 10 | false |
| 3 | 7 | Deposit 0.0 (tx 2) (no credit) | 0 | 10 | 10 | false |
| 4 | 7 | Dispute tx 2 (ignored) | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 2 (ignored) | 0 | 10 | 10 | false |

## Counterexample

Consuming the other hold would reduce total to zero. Reversing zero alone would still set the wrong lock flag.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E22](../README.md#e22-zero-deposits-during-a-dispute) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
