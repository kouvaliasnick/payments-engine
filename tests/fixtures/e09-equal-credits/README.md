# Equal deposits can each have an active hold

**Given** deposits 90 and 40 are each worth 10 and only 90 is held.

**When** a dispute references transaction 40.

**Then** both deposits are held independently.

## Derivation

The two IDs identify distinct credits. Their holds add to 10 + 10 = 20, leaving zero available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 10 (tx 40) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 90 | 10 | 10 | 20 | false |
| 4 | 7 | Dispute tx 40 | 0 | 20 | 20 | false |

## Counterexample

Grouping holds by amount would merge the two credits and leave 10 available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E09](../README.md#e09-equal-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
