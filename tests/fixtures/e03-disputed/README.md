# Only the disputed deposit moves into held funds

**Given** two deposits of 60 and 40 funded a withdrawal of 40.

**When** a dispute references transaction 42.

**Then** 20 remains available and 40 goes on hold.

## Derivation

Total is 60 + 40 − 40 = 60. Transaction 42 contributed 40, so available falls to 60 − 40 = 20.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 60 (tx 91) | 60 | 0 | 60 | false |
| 2 | 7 | Deposit 40 (tx 42) | 100 | 0 | 100 | false |
| 3 | 7 | Withdrawal 40 (tx 70) | 60 | 0 | 60 | false |
| 4 | 7 | Dispute tx 42 | 20 | 40 | 60 | false |

## Counterexample

Releasing the hold at the end of the file would report 60 available and zero held. Reversing it would reduce total to 20 and lock the account. Neither settlement appears in the input. All three outcomes satisfy the balance equation, so compare every field.

**Rules** [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed) · [Matching and settlement](../../../README.md#matching-and-settlement)

[E03](../README.md#e03-disputing-a-deposit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
