# A zero deposit registers an empty account

**Given** client 7 has no prior history.

**When** the only row requests a deposit of zero.

**Then** client 7 appears once with zero balances and no lock.

## Derivation

The row identifies the client. Adding zero leaves the opening balance unchanged.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 0.0000 (tx 2) (no credit) | 0 | 0 | 0 | false |

## Counterexample

Dropping the entire row before registering client 7 would omit the account. The [chargeback case](../e20-zero-chargeback/README.md) checks eligibility separately.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules)

[E20](../README.md#e20-zero-and-minimum-deposits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
