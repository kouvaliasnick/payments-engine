# The reader returns an empty amount on the last chargeback

**Given** client 7 deposited 10 under tx 41 and the full credit is under dispute.

**When** the file ends immediately after the opening quote of the chargeback amount, the [CSV reader](../../../README.md#csv-records) returns four fields with an empty amount.

**Then** the chargeback matches the hold and locks the account. All three balances are zero.

## Derivation

The deposit increases available and total by 10. The dispute moves 10 into held. The reader supplies the same fields as a chargeback with a quoted empty amount. The chargeback removes 10 from held and total. Available stays zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 41 | 0 | 10 | 10 | false |
| 3 | 7 | Chargeback tx 41 | 0 | 0 | 0 | true |

## Counterexample

An extra quote validator could reject the file and withhold the report. Skipping the row would leave 10 held and the account unlocked. If a future reader reports a decoding error, [the error policy](../../../README.md#errors-and-output) requires failure. Recheck this example when changing readers.

**Rules** [CSV records](../../../README.md#csv-records)

[E48](../README.md#e48-unfinished-quoted-fields) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
