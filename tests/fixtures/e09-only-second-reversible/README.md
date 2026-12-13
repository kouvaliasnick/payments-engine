# The second deposit remains reversible after the first resolves

**Given** deposit 90 was released and deposit 40 is still held.

**When** a chargeback references transaction 40.

**Then** the surviving 10 remains available and the account locks.

## Derivation

Removing the hold on 40 reduces total from 20 to 10. Deposit 90 remains credited.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 10 (tx 40) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 90 | 10 | 10 | 20 | false |
| 4 | 7 | Dispute tx 40 | 0 | 20 | 20 | false |
| 5 | 7 | Dispute tx 90 (ignored) | 0 | 20 | 20 | false |
| 6 | 7 | Resolve tx 90 | 10 | 10 | 20 | false |
| 7 | 7 | Chargeback tx 40 | 10 | 0 | 10 | true |

## Counterexample

If the previous resolution released the wrong ID, this chargeback would fail, leaving 10 held and total 20.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E09](../README.md#e09-equal-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
