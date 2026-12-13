# An explicit empty amount preserves the hold

**Given** client 7 deposits 10 under tx 41.

**When** a four-field dispute references tx 41 and a withdrawal of 10 follows.

**Then** the withdrawal fails, leaving 10 held, zero available and 10 total, unlocked.

## Derivation

The trailing delimiter supplies an empty amount field. The original deposit determines the hold. Available falls to 10 − 10 = 0. The withdrawal exceeds that balance.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 41 | 0 | 10 | 10 | false |
| 3 | 7 | Withdrawal 10 (tx 42) (declined) | 0 | 10 | 10 | false |

## Counterexample

Removing a trailing empty field would make this input indistinguishable from the [short dispute](../e42-short-dispute/README.md) and wrongly abort the run.

**Rules** [CSV records](../../../README.md#csv-records) · [Errors and output](../../../README.md#errors-and-output)

[E42](../README.md#e42-record-width) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
