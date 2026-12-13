# A valid header with no transactions produces an empty report

**Given** the file contains the four required column names.

**When** input ends immediately after the header.

**Then** exit successfully, write only the account header to stdout and leave stderr empty.

## Derivation

The header passes validation. With no transaction rows there are no client IDs to register. The report still has its five named columns and has zero account rows.

## Counterexample

Writing the header only when serializing the first account would leave stdout empty. Compare the [zero-byte file](../e40-empty-file/README.md), which has no input header.

**Rules** [CSV records](../../../README.md#csv-records) · [Account rules](../../../README.md#account-rules)

[E40](../README.md#e40-empty-files-and-header-only-files) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
