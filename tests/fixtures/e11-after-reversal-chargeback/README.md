# Repeating a chargeback cannot debit the account twice

**Given** deposit 90 has already been reversed.

**When** a chargeback references transaction 90.

**Then** the locked balance stays at zero.

## Derivation

The original credit and its only reversal sum to zero. No active hold remains.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 0 | 0 | true |
| 6 | 7 | Chargeback tx 90 (ignored) | 0 | 0 | 0 | true |

## Counterexample

Subtracting the original amount again would produce a total of −10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
