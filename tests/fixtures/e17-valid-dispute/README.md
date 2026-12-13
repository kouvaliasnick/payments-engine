# An ignored chargeback leaves the deposit eligible

**Given** two invalid chargebacks were ignored and client 7 withdrew 1.

**When** a dispute references transaction 41.

**Then** deposit 41 is held in full and the account stays unlocked.

## Derivation

The balance is 10 − 1 = 9. Reserving the full credit gives 9 − 10 = −1 available.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Chargeback tx 500 (ignored) | 10 | 0 | 10 | false |
| 3 | 7 | Chargeback tx 41 (ignored) | 10 | 0 | 10 | false |
| 4 | 7 | Withdrawal 1 (tx 3) | 9 | 0 | 9 | false |
| 5 | 7 | Dispute tx 41 | -1 | 10 | 9 | false |

## Counterexample

Marking deposit 41 as reversed during the earlier invalid chargeback could prevent the claim and leave all 9 available.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
