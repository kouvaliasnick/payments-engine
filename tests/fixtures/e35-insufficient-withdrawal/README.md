# Insufficient funds prevent an impossible debit

**Given** a fully spent deposit of M is disputed.

**When** the client requests a withdrawal of two units.

**Then** decline the withdrawal and leave the account unlocked with M held.

## Derivation

One unit equals 0.0001. M is 2¹²⁷ − 1 units. Available is −M. Comparing the positive request with available establishes insufficient funds without subtracting it.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5727 (tx 1) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 2 | 7 | Withdrawal 17014118346046923173168730371588410.5727 (tx 2) | 0.0000 | 0.0000 | 0.0000 | false |
| 3 | 7 | Dispute tx 1 | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |
| 4 | 7 | Withdrawal 0.0002 (tx 3) (declined) | -17014118346046923173168730371588410.5727 | 17014118346046923173168730371588410.5727 | 0.0000 | false |

## Counterexample

Subtracting first would attempt −M − 2, one below the signed minimum, and incorrectly stop the run.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E35](../README.md#e35-eligibility-at-the-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
