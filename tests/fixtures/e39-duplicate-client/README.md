# Trimming reveals a duplicate client column

**Given** the header contains every required name and a second client column with leading whitespace.

**When** the two client fields name clients 7 and 8.

**Then** exit unsuccessfully with a header diagnostic on stderr and zero bytes on stdout.

**Header error** type,client,tx,amount, client

## Derivation

After trimming, client appears twice. Neither column has precedence. Reject the header before processing the credit.

## Counterexample

Checking only the set of column names would lose the repetition. Choosing the first or last occurrence would credit different accounts.

**Rules** [CSV records](../../../README.md#csv-records)

[E39](../README.md#e39-header-validation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
