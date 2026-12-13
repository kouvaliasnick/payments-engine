# A repeated reversal cannot consume a different hold

**Given** transaction 90 is reversed and only the 5 on transaction 40 remains held.

**When** a chargeback references transaction 90.

**Then** the 5 hold survives and the account stays locked.

## Derivation

Transaction 90 has no active hold. The remaining 5 belongs entirely to transaction 40.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 5 | 5 | true |
| 6 | 7 | Chargeback tx 90 (ignored) | 0 | 5 | 5 | true |

## Counterexample

Using any available hold for a chargeback would consume the remaining 5 and incorrectly clear the account.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E13](../README.md#e13-independent-chargebacks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
