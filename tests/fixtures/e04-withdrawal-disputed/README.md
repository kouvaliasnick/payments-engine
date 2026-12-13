# A withdrawal reference creates no hold

**Given** withdrawal 70 has already debited 40.

**When** a dispute references transaction 70.

**Then** all 60 remains available.

## Derivation

Credits total 100 and the completed withdrawal accounts for 40. Only the original deposits are eligible for a hold.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 70 (ignored) | 60 | 0 | 60 | false |

## Counterexample

Reserving the withdrawal amount would leave 20 available and 40 held. Compare the [deposit of the same amount](../e03-disputed/README.md).

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E04](../README.md#e04-disputing-a-withdrawal) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
