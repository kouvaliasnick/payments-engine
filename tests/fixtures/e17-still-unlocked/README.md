# Invalid chargebacks cannot prevent later spending

**Given** an unknown chargeback and an undisputed chargeback were ignored.

**When** client 7 requests a withdrawal of 1 under transaction 3.

**Then** the withdrawal succeeds and leaves 9 available.

## Derivation

Neither earlier row reversed a credit. The unlocked account can spend 1 of its 10.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 41) | 10 | 0 | 10 | false |
| 2 | 7 | Chargeback tx 500 (ignored) | 10 | 0 | 10 | false |
| 3 | 7 | Chargeback tx 41 (ignored) | 10 | 0 | 10 | false |
| 4 | 7 | Withdrawal 1 (tx 3) | 9 | 0 | 9 | false |

## Counterexample

If either invalid row silently froze withdrawals, all 10 would remain.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E17](../README.md#e17-invalid-settlements) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
