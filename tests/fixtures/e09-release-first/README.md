# Resolving one of two equal deposits releases only its own hold

**Given** both deposits are held and the first was reported twice.

**When** a resolution references transaction 90.

**Then** 10 becomes available and 10 stays held.

## Derivation

Releasing deposit 90 subtracts 10 from the combined 20 held. The [next reversal](../e09-only-second-reversible/README.md) checks which ID remains held.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 10 (tx 40) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 90 | 10 | 10 | 20 | false |
| 4 | 7 | Dispute tx 40 | 0 | 20 | 20 | false |
| 5 | 7 | Dispute tx 90 (ignored) | 0 | 20 | 20 | false |
| 6 | 7 | Resolve tx 90 | 10 | 10 | 20 | false |

## Counterexample

Releasing every hold worth 10 would leave all 20 available. This balance alone cannot identify a swap of equal holds.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E09](../README.md#e09-equal-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
