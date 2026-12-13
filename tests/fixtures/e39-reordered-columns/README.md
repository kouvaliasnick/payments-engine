# Column names determine the client and payment ID

**Given** the header swaps the client and transaction columns and includes surrounding spaces.

**When** the deposit names tx 41 and client 7.

**Then** client 7 has 10 available, zero held, 10 total and remains unlocked.

## Derivation

Trimming produces the four required names exactly once. Client 7 starts at zero and receives 10 under tx 41.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |

## Counterexample

Both numbers fit both ID types. Reading by position would silently credit client 41.

**Rules** [CSV records](../../../README.md#csv-records)

[E39](../README.md#e39-header-validation) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
