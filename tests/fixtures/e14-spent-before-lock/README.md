# A late claim can move a deficit by one ten-thousandth

**Given** both credits were spent and the first reversal left total −0.0001.

**When** a dispute references transaction 42.

**Then** the second credit goes on hold and available reaches −0.0002.

## Derivation

Reserving 0.0001 on a total of −0.0001 gives −0.0002 available. Total stays unchanged.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 91) | 0.0001 | 0 | 0.0001 | false |
| 2 | 7 | Deposit 0.0001 (tx 42) | 0.0002 | 0 | 0.0002 | false |
| 3 | 7 | Withdrawal 0.0002 (tx 70) | 0 | 0 | 0 | false |
| 4 | 7 | Dispute tx 91 | -0.0001 | 0.0001 | 0 | false |
| 5 | 7 | Chargeback tx 91 | -0.0001 | 0 | -0.0001 | true |
| 6 | 7 | Dispute tx 42 | -0.0002 | 0.0001 | -0.0001 | true |

## Counterexample

Ignoring the late claim would leave −0.0001 available and zero held. This is the smallest positive deposit amount the input can express.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
