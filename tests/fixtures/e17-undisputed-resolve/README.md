# An existing deposit needs an active hold before release

**Given** deposit 41 is worth 10 and has never been disputed.

**When** a resolution references transaction 41.

**Then** the balance stays at 10 with no hold.

## Derivation

The deposit is already fully available. Its original amount does not represent a pending release.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Resolve tx 41 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Adding the original 10 to available again would show 20 available.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
