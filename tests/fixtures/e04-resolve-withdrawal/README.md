# A resolution cannot refund a withdrawal

**Given** client 7 has withdrawn 40 and 30 and has no disputed deposits.

**When** a resolution references transaction 70.

**Then** the balance stays at 30.

## Derivation

The two withdrawals leave 100 − 40 − 30 = 30. Transaction 70 has no hold to release.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 70 (ignored) | 60 | 0 | 60 | false |
| 5 | 7 | Withdrawal 30 (tx 71) | 30 | 0 | 30 | false |
| 6 | 7 | Resolve tx 70 (ignored) | 30 | 0 | 30 | false |

## Counterexample

An erroneous hold could block the second withdrawal. Releasing it now would expose the missed payment by leaving 60 available.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E04](../README.md#e04-disputing-a-withdrawal) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
