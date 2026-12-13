# An unmatched first chargeback cannot block a later deposit

**Given** a chargeback for missing transaction 91 was the first row for client 7.

**When** client 7 deposits 10 under ID 42.

**Then** the account has 10 available and remains unlocked.

## Derivation

No reversal occurred, so the new credit increases available and total from zero to 10.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Chargeback tx 91 (ignored) | 0 | 0 | 0 | false |
| 2 | 7 | Deposit 10 (tx 42) | 10 | 0 | 10 | false |

## Counterexample

An erroneous first-row lock would block the deposit and leave a zero balance.

**Rules** [Account rules](../../../README.md#account-rules) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E19](../README.md#e19-first-appearance-through-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
