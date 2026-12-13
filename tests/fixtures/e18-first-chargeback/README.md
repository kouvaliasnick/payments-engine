# A first chargeback leaves a visible unlocked account

**Given** client 7 has no prior rows.

**When** the only request is a chargeback on unknown transaction 91.

**Then** client 7 appears once with zero balances and no lock.

## Derivation

A reversal needs an active hold. With no prior deposit or dispute there is no debit and no trigger for a lock. The row still identifies client 7.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Chargeback tx 91 (ignored) | 0 | 0 | 0 | false |

## Counterexample

Freezing on the operation name alone would produce the right balances but the wrong lock flag.

**Rules** [Account rules](../../../README.md#account-rules) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E18](../README.md#e18-first-appearance-without-a-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
