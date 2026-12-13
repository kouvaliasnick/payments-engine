# A resolution precedes the dispute

**Given** a deposit of 100 under tx 5.

**When** a resolution on tx 5 precedes a dispute on tx 5.

**Then** the full 100 stays held and the account stays unlocked.

## Derivation

The resolution has no hold to release. The later dispute transfers 100 from available to held, preserving total.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 5) | 100 | 0 | 100 | false |
| 2 | 7 | Resolve tx 5 (ignored) | 100 | 0 | 100 | false |
| 3 | 7 | Dispute tx 5 | 0 | 100 | 100 | false |

## Counterexample

Saving the resolution for a future dispute would leave 100 available and zero held.

**Rules** [Account rules](../../../README.md#account-rules) · [Matching and settlement](../../../README.md#matching-and-settlement) · [Payment eligibility](../../../README.md#payment-eligibility)

[E32](../README.md#e32-premature-references) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
