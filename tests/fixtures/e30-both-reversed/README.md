# Reverse the remaining deposit after lock

**Given** the first chargeback has locked the account with transaction 3 still disputed.

**When** the chargeback names transaction 3.

**Then** the locked account has −120 available, zero held and −120 total.

## Derivation

Rows 3 and 6 opened the two disputes. Both deposits are now reversed. Only the withdrawals remain, giving −80 − 40 = −120.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 1) | 100 | 0 | 100 | false |
| 2 | 7 | Withdrawal 80 (tx 2) | 20 | 0 | 20 | false |
| 3 | 7 | Dispute tx 1 | -80 | 100 | 20 | false |
| 4 | 7 | Deposit 120 (tx 3) | 40 | 100 | 140 | false |
| 5 | 7 | Withdrawal 40 (tx 4) | 0 | 100 | 100 | false |
| 6 | 7 | Dispute tx 3 | -120 | 220 | 100 | false |
| 7 | 7 | Chargeback tx 1 | -120 | 120 | 0 | true |
| 8 | 7 | Chargeback tx 3 | -120 | 0 | -120 | true |

## Counterexample

A freeze that blocked settlement would leave 120 held and zero total.

**Rules** [Spending before a dispute](../../../README.md#spending-before-a-dispute) · [What the lock prevents](../../../README.md#what-the-lock-prevents) · [Matching and settlement](../../../README.md#matching-and-settlement)

[E30](../README.md#e30-disputing-the-covering-credit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
