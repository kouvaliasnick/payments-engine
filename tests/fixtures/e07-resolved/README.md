# Resolving a fully spent deposit restores zero availability

**Given** client 7 has −10 available and 10 held.

**When** a resolution references transaction 90.

**Then** all balances return to zero without a lock.

## Derivation

The release gives −10 + 10 = 0 available. The completed withdrawal still offsets the original deposit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 10 (tx 50) | 0 | 0 | 0 | false |
| 3 | 7 | Dispute tx 90 | -10 | 10 | 0 | false |
| 4 | 7 | Resolve tx 90 | 0 | 0 | 0 | false |

## Counterexample

Confusing a release with a chargeback would leave a locked account with total −10.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E07](../README.md#e07-fully-spent-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
