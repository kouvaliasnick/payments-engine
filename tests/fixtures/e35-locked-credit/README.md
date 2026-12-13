# Reject a locked credit before calculating its effect

**Given** a one-unit reversal has locked the account with M − 1 available.

**When** a deposit of two units arrives.

**Then** decline the deposit and report the unchanged locked account.

## Derivation

One unit equals 0.0001. M is 2¹²⁷ − 1 units. The reversal removed exactly one unit. The new amount fits but [the lock](../../../README.md#what-the-lock-prevents) blocks the credit. No addition is required.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5726 (tx 1) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | false |
| 2 | 7 | Deposit 0.0001 (tx 2) | 17014118346046923173168730371588410.5727 | 0.0000 | 17014118346046923173168730371588410.5727 | false |
| 3 | 7 | Dispute tx 2 | 17014118346046923173168730371588410.5726 | 0.0001 | 17014118346046923173168730371588410.5727 | false |
| 4 | 7 | Chargeback tx 2 | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | true |
| 5 | 7 | Deposit 0.0002 (tx 3) (declined) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | true |

## Counterexample

Adding first would abort on M + 1 and suppress a valid report. Compare the [unlocked control](../e35-unlocked-credit/README.md).

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E35](../README.md#e35-eligibility-at-the-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
