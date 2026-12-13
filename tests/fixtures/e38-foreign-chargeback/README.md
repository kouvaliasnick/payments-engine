# A mismatched chargeback preserves both holds

**Given** client 1 has 100 held on tx 10 and client 2 has 50 held on tx 20, both unlocked.

**When** a chargeback names client 2 and tx 10.

**Then** the two holds stay at 100 and 50 respectively and neither account locks.

## Derivation

Client 2 has a hold, but it belongs to tx 20. The row cannot reverse either deposit. Both totals still equal the amounts held. Each row shows the account named in that row. The expected report checks both clients.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 1 | Deposit 100 (tx 10) | 100 | 0 | 100 | false |
| 2 | 2 | Deposit 50 (tx 20) | 50 | 0 | 50 | false |
| 3 | 1 | Dispute tx 10 | 0 | 100 | 100 | false |
| 4 | 2 | Dispute tx 20 | 0 | 50 | 50 | false |
| 5 | 2 | Chargeback tx 10 (ignored) | 0 | 50 | 50 | false |

## Counterexample

Using only the transaction ID would reverse client 1’s 100. Picking the named client’s only hold would reverse client 2’s 50.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E38](../README.md#e38-ownership-checks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
