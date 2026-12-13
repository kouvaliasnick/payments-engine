# A deposit cannot retry an earlier withdrawal

**Given** a new client requests 100 from an empty account.

**When** a later deposit credits 100.

**Then** all 100 remains available to the client.

## Derivation

The first row registers the client and fails for insufficient funds. The deposit changes the balance from zero to 100. No subsequent withdrawal was requested.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Withdrawal 100 (tx 1) (declined) | 0 | 0 | 0 | false |
| 2 | 7 | Deposit 100 (tx 2) | 100 | 0 | 100 | false |

## Counterexample

Automatically retrying the failed debit would leave zero available.

**Rules** [Account rules](../../../README.md#account-rules) · [Exact amounts](../../../README.md#exact-amounts)

[E36](../README.md#e36-effects-on-the-following-record) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
