# The owner can still reverse the original hold

**Given** the [mismatched chargeback](../e38-foreign-chargeback/README.md) was ignored.

**When** the next chargeback names client 1 and tx 10.

**Then** only client 1 locks with zero balances while client 2 stays unlocked with 50 held.

## Derivation

Reversing 100 reduces client 1’s held and total to zero and locks that account. Client 2’s independent hold remains open. Each row shows the account named in that row. The expected report checks both clients.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 1 | Deposit 100 (tx 10) | 100 | 0 | 100 | false |
| 2 | 2 | Deposit 50 (tx 20) | 50 | 0 | 50 | false |
| 3 | 1 | Dispute tx 10 | 0 | 100 | 100 | false |
| 4 | 2 | Dispute tx 20 | 0 | 50 | 50 | false |
| 5 | 2 | Chargeback tx 10 (ignored) | 0 | 50 | 50 | false |
| 6 | 1 | Chargeback tx 10 | 0 | 0 | 0 | true |

## Counterexample

Silently discarding the dispute record on the mismatched row would prevent this valid settlement. Client 1 would still show 100 held.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E38](../README.md#e38-ownership-checks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
