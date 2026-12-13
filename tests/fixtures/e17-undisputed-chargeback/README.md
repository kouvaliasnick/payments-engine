# An undisputed credit cannot trigger a chargeback

**Given** an unknown chargeback was ignored and deposit 41 has never been held.

**When** a chargeback references transaction 41.

**Then** the account stays unlocked with its full 10.

## Derivation

An existing transaction ID alone is insufficient. The amount held against 41 is zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Chargeback tx 500 (ignored) | 10 | 0 | 10 | false |
| 3 | 7 | Chargeback tx 41 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Reversing every known credit on demand would remove 10 and lock the account.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
