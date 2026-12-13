# One resolution clears a repeated dispute

**Given** two reports refer to one deposit of 10.

**When** a resolution references transaction 90.

**Then** the entire 10 becomes available again.

## Derivation

There is one hold to release. Subtracting 10 from held clears it and adds 10 to available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Dispute tx 90 (ignored) | 0 | 10 | 10 | false |
| 4 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |

## Counterexample

Requiring one resolution per report would leave the credit held after the first resolution.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E08](../README.md#e08-repeated-disputes) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
