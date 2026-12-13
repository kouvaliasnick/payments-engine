# A first withdrawal leaves a visible unlocked account

**Given** client 7 has no prior rows.

**When** the only request is a withdrawal of 60.

**Then** client 7 appears once with zero balances and no lock.

## Derivation

A new client has zero available. The request for 60 fails, so the debit is zero. The row still identifies client 7.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Withdrawal 60 (tx 91) (declined) | 0 | 0 | 0 | false |

## Counterexample

Creating records only after a successful payment would omit client 7 entirely.

**Rules** [Account rules](../../../README.md#account-rules) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E18](../README.md#e18-first-appearance-without-a-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
