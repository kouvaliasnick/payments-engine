# An unknown resolution has no effect

**Given** the account has one undisputed deposit of 10.

**When** a resolution references transaction 500.

**Then** the account stays unlocked with 10 available.

## Derivation

No active hold exists on transaction 500. The amount eligible for release is zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Resolve tx 500 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Using the latest credit as a release amount would raise available to 20 and reduce held to −10.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
