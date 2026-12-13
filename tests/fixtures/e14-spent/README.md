# Both credits can be spent before either is disputed

**Given** deposits 91 and 42 have made 200 available.

**When** client 7 requests a withdrawal of 200 under transaction 70.

**Then** all balances reach zero and the account stays unlocked.

## Derivation

The withdrawal equals 100 + 100. No hold or lock prevents spending the entire amount.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 100 (tx 91) | 100 | 0 | 100 | false |
| 2 | 7 | Deposit 100 (tx 42) | 200 | 0 | 200 | false |
| 3 | 7 | Withdrawal 200 (tx 70) | 0 | 0 | 0 | false |

## Counterexample

Skipping the first deposit, merging equal credits or rejecting tx 42 because it follows 91 would leave just 100 available. The withdrawal would fail. A strict inequality at the spending limit would reject the withdrawal and leave 200 available.

**Rules** [Account rules](../../../README.md#account-rules)

[E14](../README.md#e14-timing-of-a-second-claim) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
