# Resolving the late dispute releases 60 once

**Given** two reports refer to a single 60 hold on a locked account.

**When** a resolution references transaction 42 for client 7.

**Then** 60 becomes available again and the lock persists.

## Derivation

One resolution clears the only hold. The remaining credit is still worth 60.

Each row shows the balance of the client named in that row.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 41) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 60 (tx 42) | 160 | 0 | 160 | false |
| 3 | 7 | Dispute tx 41 | 60 | 100 | 160 | false |
| 4 | 7 | Chargeback tx 41 | 60 | 0 | 60 | true |
| 5 | 7 | Deposit 3 (tx 43) (declined) | 60 | 0 | 60 | true |
| 6 | 7 | Withdrawal 1 (tx 44) (declined) | 60 | 0 | 60 | true |
| 7 | 8 | Deposit 3 (tx 45) | 3 | 0 | 3 | false |
| 8 | 7 | Dispute tx 42 | 0 | 60 | 60 | true |
| 9 | 7 | Dispute tx 42 (ignored) | 0 | 60 | 60 | true |
| 10 | 7 | Resolve tx 42 | 60 | 0 | 60 | true |

## Counterexample

Requiring one resolution per report would leave the 60 held. The [withdrawal attempt](../e16-withdraw-released/README.md) checks that the lock still applies.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
