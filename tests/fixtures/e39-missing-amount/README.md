# An empty amount field still needs a column

**Given** the header contains only type, client and tx.

**When** a dispute is the only data row.

**Then** exit unsuccessfully with a header diagnostic on stderr and zero bytes on stdout.

**Header error** type,client,tx

## Derivation

The amount column is absent. A dispute ordinarily leaves this field empty, but the four-column contract applies to the whole file. Header validation precedes client registration.

## Counterexample

Inferring the schema from the dispute could create a zero-balance report for client 7.

**Rules** [CSV records](../../../README.md#csv-records)

[E39](../README.md#e39-header-validation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
