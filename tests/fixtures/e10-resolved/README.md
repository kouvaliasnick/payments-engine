# A resolution leaves the original credit in place

**Given** deposit 90 is under dispute.

**When** a resolution references transaction 90.

**Then** 10 becomes available and the lock stays off.

## Derivation

The 10 hold returns to available without changing total. The [next claim](../e10-reopened/README.md) checks continued eligibility.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |

## Counterexample

Removing the credit on release would leave zero total instead of 10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E10](../README.md#e10-disputes-after-resolution) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
