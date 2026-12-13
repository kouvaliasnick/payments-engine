# Zero leaves the smallest credit intact

**Given** client 7 has 0.0001 available.

**When** the client requests 0.0000.

**Then** the full credit remains available.

## Derivation

No funds leave the account. The [smallest positive request](../e24-minimum-withdrawal/README.md) differs by one unit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0001 (tx 1) | 0.0001 | 0 | 0.0001 | false |
| 2 | 7 | Withdrawal 0.0000 (tx 2) (no debit) | 0.0001 | 0 | 0.0001 | false |

## Counterexample

Converting zero into a minimum debit would leave zero instead of 0.0001.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E24](../README.md#e24-zero-and-minimum-withdrawals) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
