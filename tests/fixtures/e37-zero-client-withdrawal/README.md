# Client 0 withdraws under transaction 0

**Given** client 0 deposits 3 under the largest transaction ID.

**When** a withdrawal of 1 arrives under tx 0.

**Then** client 0 has 2 available and remains unlocked.

## Derivation

Both endpoints of the transaction ID range are valid. The file places the deposit first. The later withdrawal leaves 3 − 1 = 2.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 0 | Deposit 3 (tx 4294967295) | 3 | 0 | 3 | false |
| 2 | 0 | Withdrawal 1 (tx 0) | 2 | 0 | 2 | false |

## Counterexample

Dropping tx 0 would leave 3. Treating client 0 as absent would omit the only account.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E37](../README.md#e37-identifier-boundaries) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
