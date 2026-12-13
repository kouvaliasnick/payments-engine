# A fresh dispute cannot enable a second reversal

**Given** deposit 90 has already been reversed and a later dispute was ignored.

**When** a chargeback references transaction 90.

**Then** the repeated chargeback has no effect.

## Derivation

The one accepted credit supports exactly one debit of 10. The intervening claim could not create another hold.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |
| 6 | 7 | Dispute tx 90 (ignored) | 0 | 0 | 0 | true |
| 7 | 7 | Chargeback tx 90 (ignored) | 0 | 0 | 0 | true |

## Counterexample

If the engine allowed the new claim and settled it, total would fall from zero to −10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
