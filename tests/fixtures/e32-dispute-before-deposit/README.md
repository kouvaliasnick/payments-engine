# A deposit arrives after a dispute on its ID

**Given** a dispute on tx 5 before any deposit.

**When** a deposit of 100 under tx 5 and a chargeback on tx 5 follow.

**Then** all 100 remains available and the account stays unlocked.

## Derivation

The first row registers client 7. There is no credit to hold yet. The deposit adds 100. No active dispute exists when the chargeback arrives.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Dispute tx 5 (ignored) | 0 | 0 | 0 | false |
| 2 | 7 | Deposit 100 (tx 5) | 100 | 0 | 100 | false |
| 3 | 7 | Chargeback tx 5 (ignored) | 100 | 0 | 100 | false |

## Counterexample

Replaying the dispute on arrival of the deposit would let the chargeback remove 100 and lock the account.

**Rules** [Account rules](../../../README.md#account-rules) · [Matching and settlement](../../../README.md#matching-and-settlement) · [Payment eligibility](../../../README.md#payment-eligibility)

[E32](../README.md#e32-premature-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
