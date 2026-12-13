# Spend released funds immediately

**Given** all 100 is held on tx 1.

**When** a valid resolution releases tx 1 and a withdrawal requests 100.

**Then** the unlocked client can withdraw all 100.

## Derivation

Resolving the hold restores 100 available. The next request meets the inclusive funds check. Both available and total drop to zero.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Dispute tx 1 | 0 | 100 | 100 | false |
| 3 | 7 | Resolve tx 1 | 100 | 0 | 100 | false |
| 4 | 7 | Withdrawal 100 (tx 2) | 0 | 0 | 0 | false |

## Counterexample

A stale spending restriction would leave 100 available after the withdrawal.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [Exact amounts](../../../README.md#exact-amounts)

[E36](../README.md#e36-effects-on-the-following-record) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
