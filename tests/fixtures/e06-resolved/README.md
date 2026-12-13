# Releasing a full hold restores only the unspent funds

**Given** a hold of 10 leaves −6 available and the small withdrawal failed.

**When** a resolution references transaction 90.

**Then** 4 becomes available and nothing remains held.

## Derivation

Releasing 10 restores −6 + 10 = 4. The completed withdrawal of 6 still counts.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 50) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 90 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal 0.0001 (tx 22) (declined) | -6 | 10 | 4 | false |
| 5 | 7 | Resolve tx 90 | 4 | 0 | 4 | false |

## Counterexample

Restoring the original deposit balance of 10 would erase the earlier withdrawal.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E06](../README.md#e06-partially-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
