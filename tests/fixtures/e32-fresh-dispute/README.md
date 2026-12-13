# A fresh dispute follows an ignored one

**Given** a dispute on tx 5 before the deposit of 100 under that ID.

**When** a new dispute names tx 5 after the deposit.

**Then** the new dispute holds all 100 and the account remains unlocked.

## Derivation

The first dispute has no eligible deposit. Row 2 credits 100. Row 3 is the first eligible dispute and moves 100 from available to held.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Dispute tx 5 (ignored) | 0 | 0 | 0 | false |
| 2 | 7 | Deposit 100 (tx 5) | 100 | 0 | 100 | false |
| 3 | 7 | Dispute tx 5 | 0 | 100 | 100 | false |

## Counterexample

Remembering the first dispute as a duplicate marker would block row 3 and leave 100 available. The [companion case](../e32-dispute-before-deposit/README.md) also checks for premature holds.

**Rules** [Account rules](../../../README.md#account-rules) · [Matching and settlement](../../../README.md#matching-and-settlement) · [Payment eligibility](../../../README.md#payment-eligibility)

[E32](../README.md#e32-premature-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
