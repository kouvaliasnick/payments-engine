# Whitespace in a reference amount trims to empty

**Given** client 7 deposits 10 under tx 41.

**When** the dispute amount contains three spaces.

**Then** report zero available, 10 held and 10 total for client 7, unlocked.

## Derivation

Trimming leaves an empty field. The referenced deposit supplies the amount, so the dispute moves all 10 from available to held.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 41 | 0 | 10 | 10 | false |

## Counterexample

Checking the field before trimming would abort a valid file.

**Rules** [CSV records](../../../README.md#csv-records)

[E43](../README.md#e43-amounts-on-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
