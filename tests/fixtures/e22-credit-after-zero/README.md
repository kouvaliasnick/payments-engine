# A real credit still posts after repeated zero requests

**Given** client 7 has two zero deposits with distinct transaction IDs.

**When** a deposit of 0.0001 follows.

**Then** the client appears once with 0.0001 available and no lock.

## Derivation

Only the final request contributes value. The first two rows establish one client and add no funds.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0000 (tx 2) (no credit) | 0 | 0 | 0 | false |
| 2 | 7 | Deposit 0 (tx 3) (no credit) | 0 | 0 | 0 | false |
| 3 | 7 | Deposit 0.0001 (tx 4) | 0.0001 | 0 | 0.0001 | false |

## Counterexample

Stopping at the first zero would miss the later credit. Creating a client for every row would produce duplicate accounts.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E22](../README.md#e22-zero-deposits-during-a-dispute) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
