# A leading plus preserves the value of both payments

**Given** client 7 deposits +1.50.

**When** the client withdraws +.50000.

**Then** the account has 1.0000 available and total, no hold and no lock.

## Derivation

The sign leaves both magnitudes unchanged. The withdrawal has an omitted whole part and one redundant fractional zero. Subtracting 5,000 scaled units from 15,000 leaves 10,000.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit +1.50 (tx 41) | 1.5000 | 0.0000 | 1.5000 | false |
| 2 | 7 | Withdrawal +.50000 (tx 42) | 1.0000 | 0.0000 | 1.0000 | false |

## Counterexample

Rejecting an explicit plus would fail the first row. Using the plus to identify a credit would turn the withdrawal into a deposit and report 2.0000.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E53](../README.md#e53-signed-decimal-notation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
