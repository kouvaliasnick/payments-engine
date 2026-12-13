# A zero-byte file has no input header

**Given** the input file contains zero bytes.

**When** the engine attempts to read the required header.

**Then** exit unsuccessfully, identify the missing header on stderr and write zero bytes to stdout.

**Header error** Missing header

## Derivation

No field names are present. Validation fails before any transaction can be read. Both CSV files in this case are intentionally zero bytes.

## Counterexample

Treating every file with zero transactions as a successful batch would produce the same result as a [valid header alone](../e40-header-only/README.md).

**Rules** [CSV records](../../../README.md#csv-records)

[E40](../README.md#e40-empty-files-and-header-only-files) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
