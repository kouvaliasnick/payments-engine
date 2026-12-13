# A chargeback precedes the dispute

**Given** a deposit of 100 under tx 5.

**When** a chargeback on tx 5 precedes a dispute on tx 5.

**Then** the full 100 stays held and the account stays unlocked.

## Derivation

At the chargeback there is no active dispute. The new dispute then holds 100. Total remains 100 and available becomes zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 5) | 100 | 0 | 100 | false |
| 2 | 7 | Chargeback tx 5 (ignored) | 100 | 0 | 100 | false |
| 3 | 7 | Dispute tx 5 | 0 | 100 | 100 | false |

## Counterexample

Applying the earlier chargeback to the new hold would reduce total to zero and lock the client.

**Rules** [Account rules](../../../README.md#account-rules) · [Matching and settlement](../../../README.md#matching-and-settlement) · [Payment eligibility](../../../README.md#payment-eligibility)

[E32](../README.md#e32-premature-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
