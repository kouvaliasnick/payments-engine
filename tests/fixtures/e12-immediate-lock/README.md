# The first reversal locks the account while another hold remains

**Given** deposits of 10 and 5 are both held.

**When** a chargeback references transaction 90.

**Then** the account locks immediately with 5 still held.

## Derivation

Removing the 10 credit reduces both held and total from 15 to 5. The other deposit remains fully reserved.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 90 | 0 | 5 | 5 | true |

## Counterexample

Waiting for every claim to settle would leave the lock flag false at this checkpoint.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E12](../README.md#e12-releasing-funds-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
