# First appearance through a negative withdrawal

**Given** no prior clients.

**When** the only row requests a withdrawal of −50 for client 7.

**Then** client 7 appears once with zero balances and an unlocked account.

## Derivation

The row identifies the client. A debit requires a positive amount, so the opening balances stand.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Withdrawal -50 (tx 2) (no debit) | 0 | 0 | 0 | false |

## Counterexample

Filtering out the entire row before registering the client produces a header with no account.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E26](../README.md#e26-first-appearance-through-a-negative-payment) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
