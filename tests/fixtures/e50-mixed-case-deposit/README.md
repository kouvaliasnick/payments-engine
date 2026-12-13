# A capital letter changes a recognized deposit into an unknown operation

**Given** the same empty account and input as [E47](../e47-padded-type-and-thousandths/README.md) with one change. The deposit starts with a capital D.

**When** the reader trims the tab and space around the first operation, it leaves `Deposit`.

**Then** stop at data row 1. Identify the unsupported type on stderr, exit unsuccessfully and emit zero bytes on stdout.

**Record error** Row 1 (unknown transaction type: Deposit)

## Derivation

The trimmed text differs from `deposit` in one letter. It fails the operation check before client registration or any balance change. The later withdrawal never reaches the ledger.

## Counterexample

Converting the input to lowercase would credit 1.239 and allow a withdrawal of 1.2301. That would produce the successful report of 0.0089 from E47.

**Rules** [CSV records](../../../README.md#csv-records)

[E50](../README.md#e50-operation-name-case) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
