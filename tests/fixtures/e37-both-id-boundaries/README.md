# Zero and maximum identifiers coexist

**Given** client 0 deposits 4 under tx 0 and client 65535 deposits 2 under tx 4294967295.

**When** client 0 disputes tx 0.

**Then** client 0 has 4 held and client 65535 retains 2 available, both unlocked.

## Derivation

The client and transaction fields identify different things. A zero in each field is unambiguous. The dispute moves only the 4 credited to client 0. Each row shows the balance of its named client.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 0 | Deposit 4 (tx 0) | 4 | 0 | 4 | false |
| 2 | 65535 | Deposit 2 (tx 4294967295) | 2 | 0 | 2 | false |
| 3 | 0 | Dispute tx 0 | 0 | 4 | 4 | false |

## Counterexample

Confusing tx 0 with the last seen transaction would target the credit of 2 or miss the hold on 4.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E37](../README.md#e37-identifier-boundaries) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
