# A first dispute leaves a visible unlocked account

**Given** client 7 has no prior rows.

**When** the only request is a dispute on unknown transaction 91.

**Then** client 7 appears once with zero balances and no lock.

## Derivation

No accepted credit exists for transaction 91. The amount eligible to hold is zero. The row still identifies client 7.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Dispute tx 91 (ignored) | 0 | 0 | 0 | false |

## Counterexample

Dropping the entire reference before registering its client would leave only the header.

**Rules** [Account rules](../../../README.md#account-rules) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E18](../README.md#e18-first-appearance-without-a-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
