# An output field cannot supply the initial lock

**Given** all four required columns and an extra locked column are present.

**When** a deposit includes true in that extra field.

**Then** exit unsuccessfully with a header diagnostic on stderr and zero bytes on stdout.

**Header error** type,client,tx,amount,locked

## Derivation

The input has a fifth column. The output lock is derived from a valid chargeback. Reject this header before processing any deposit.

## Counterexample

Ignoring the extra field would report 10 available for client 7. Importing it would let input metadata impose an account lock.

**Rules** [CSV records](../../../README.md#csv-records)

[E39](../README.md#e39-header-validation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
