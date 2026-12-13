# A first chargeback cannot settle another client’s dispute

**Given** client 8 has a disputed credit of 10.

**When** a chargeback for that credit first names client 7.

**Then** client 8 retains the 10 hold and client 7 appears at zero, both unlocked.

## Derivation

The hold is valid only for client 8. Client 7 has no credit to reverse. Each row shows the balance of its named client.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 8 | Deposit 10 (tx 91) | 10 | 0 | 10 | false |
| 2 | 8 | Dispute tx 91 | 0 | 10 | 10 | false |
| 3 | 7 | Chargeback tx 91 (ignored) | 0 | 0 | 0 | false |

## Counterexample

Looking up the hold by ID alone could remove 10 from client 8 and lock the wrong account.

**Rules** [Account rules](../../../README.md#account-rules) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E19](../README.md#e19-first-appearance-through-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
