# A zero withdrawal still identifies the client

**Given** client 7 has no prior history.

**When** the only request is a withdrawal of zero.

**Then** client 7 appears once, unlocked with zero balances.

## Derivation

The client ID establishes membership. The request creates no debit. The output cannot reveal an internal success flag.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Withdrawal 0 (tx 2) (no debit) | 0 | 0 | 0 | false |

## Counterexample

Skipping the entire row before client registration would leave only the header.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E23](../README.md#e23-first-withdrawal-of-zero) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
