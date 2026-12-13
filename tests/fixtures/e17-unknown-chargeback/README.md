# An unknown chargeback cannot lock an account

**Given** deposit 41 is the only transaction on record.

**When** a chargeback references transaction 500.

**Then** client 7 stays unlocked with 10 available.

## Derivation

No held credit corresponds to transaction 500, so the engine has no reversal to apply.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Chargeback tx 500 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Setting the lock on every chargeback row would freeze the client even if all amounts remained correct.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
