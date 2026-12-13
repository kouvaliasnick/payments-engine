# Four columns alone cannot establish a valid header

**Given** the header has four names but value replaces amount.

**When** the file ends immediately after the header.

**Then** exit unsuccessfully with a header diagnostic on stderr and zero bytes on stdout.

**Header error** type,client,tx,value

## Derivation

The required amount name is missing and value is unknown. This error is observable before looking for a data row.

## Counterexample

Counting fields or checking names only while decoding the first transaction would miss the error entirely.

**Rules** [CSV records](../../../README.md#csv-records)

[E39](../README.md#e39-header-validation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
