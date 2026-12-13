# Two spent credits can both be held before the lock

**Given** the entire 200 was withdrawn and transaction 91 is held.

**When** a dispute references transaction 42.

**Then** held reaches 200 while total stays zero and the account stays unlocked.

## Derivation

Each credit contributes 100 to the hold. Available equals 0 − 200 = −200.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -100 | 100 | 0 | false |
| 5 | 7 | Dispute tx 42 | -200 | 200 | 0 | false |

## Counterexample

Refusing the second claim because available is already negative would leave only 100 held.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [Matching and settlement](../../../README.md#matching-and-settlement)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
