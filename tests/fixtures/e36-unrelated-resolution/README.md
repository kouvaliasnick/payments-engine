# A resolution names the wrong deposit

**Given** two credits of 100 and only tx 1 disputed.

**When** a resolution names tx 2.

**Then** 100 remains held against tx 1 and 100 remains available.

## Derivation

Transaction 2 has no active dispute. Both credits survive, so total stays 200 and available is 200 − 100 = 100. The [chargeback comparison](../e31-wrong-id/README.md) uses the same prefix.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 2) | 200 | 0 | 200 | false |
| 3 | 7 | Dispute tx 1 | 100 | 100 | 200 | false |
| 4 | 7 | Resolve tx 2 (ignored) | 100 | 100 | 200 | false |

## Counterexample

Releasing the only hold without matching its ID would leave 200 available and zero held.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [Exact amounts](../../../README.md#exact-amounts)

[E36](../README.md#e36-effects-on-the-following-record) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
