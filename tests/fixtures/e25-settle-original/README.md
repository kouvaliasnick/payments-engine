# The original dispute can still settle

**Given** references to zero withdrawal 2 left deposit 1 under dispute.

**When** the resolution names deposit 1.

**Then** the hold clears and 4 becomes available.

## Derivation

The release restores −6 + 10 = 4. The earlier completed withdrawal remains the only debit.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 3) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal 0.0 (tx 2) (no debit) | -6 | 10 | 4 | false |
| 5 | 7 | Dispute tx 2 (ignored) | -6 | 10 | 4 | false |
| 6 | 7 | Chargeback tx 2 (ignored) | -6 | 10 | 4 | false |
| 7 | 7 | Resolve tx 1 | 4 | 0 | 4 | false |

## Counterexample

Deleting the original dispute while ignoring the unrelated reference could strand the 10 hold.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Account rules](../../../README.md#account-rules) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed)

[E25](../README.md#e25-zero-withdrawals-after-a-lock) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
