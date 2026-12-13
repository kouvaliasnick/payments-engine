# A repeated reversal cannot deepen the loss

**Given** both of client 7’s accepted credits have already been reversed.

**When** a chargeback references transaction 42 for client 7.

**Then** client 7 remains locked at zero and client 8 stays unlocked at 3.

## Derivation

The second deposit has already contributed its one reversal of 60. No credit remains to debit.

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
| 11 | 7 | Withdrawal 60 (tx 46) (declined) | 60 | 0 | 60 | true |
| 12 | 7 | Dispute tx 42 | 0 | 60 | 60 | true |
| 13 | 7 | Chargeback tx 42 | 0 | 0 | 0 | true |
| 14 | 7 | Chargeback tx 42 (ignored) | 0 | 0 | 0 | true |

## Counterexample

Charging back transaction 42 again would lower client 7’s total to −60.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E16](../README.md#e16-positive-balances-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
