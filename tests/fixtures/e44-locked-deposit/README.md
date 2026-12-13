# A lock cannot hide an absent deposit amount

**Given** a valid chargeback has locked client 7.

**When** a new deposit under tx 2 has an empty amount field.

**Then** stop with a nonzero exit, a missing-amount diagnostic on stderr and zero bytes on stdout.

**Record error** Row 4 (missing amount on deposit)

## Derivation

The dispute holds the full 10. The chargeback removes it and locks the client at zero. The fourth row fails input validation before payment eligibility is checked.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 1 | 0 | 10 | 10 | false |
| 3 | 7 | Chargeback tx 1 | 0 | 0 | 0 | true |

## Counterexample

Checking the lock first would decline the deposit and report a locked zero balance, hiding the absent amount.

**Rules** [CSV records](../../../README.md#csv-records) · [Exact amounts](../../../README.md#exact-amounts)

[E44](../README.md#e44-missing-payment-amounts) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
