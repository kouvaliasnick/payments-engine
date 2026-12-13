# References to a negative withdrawal

**Given** a hold of 10 after spending 6.

**When** a withdrawal of −0.0001 is followed by a dispute, resolution and chargeback on its ID.

**Then** the original 10 stays held and the account remains unlocked.

## Derivation

The original hold leaves 4 − 10 = −6 available. Transaction 3 creates no credit. None of its references can settle the hold on transaction 1.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 1) | 10 | 0 | 10 | false |
| 2 | 7 | Withdrawal 6 (tx 2) | 4 | 0 | 4 | false |
| 3 | 7 | Dispute tx 1 | -6 | 10 | 4 | false |
| 4 | 7 | Withdrawal -0.0001 (tx 3) (no debit) | -6 | 10 | 4 | false |
| 5 | 7 | Dispute tx 3 (ignored) | -6 | 10 | 4 | false |
| 6 | 7 | Resolve tx 3 (ignored) | -6 | 10 | 4 | false |
| 7 | 7 | Chargeback tx 3 (ignored) | -6 | 10 | 4 | false |

## Counterexample

Releasing the only open hold without matching its ID would leave 4 available and zero held.

**Rules** [Payment eligibility](../../../README.md#payment-eligibility) · [Why only deposits can be disputed](../../../README.md#why-only-deposits-can-be-disputed) · [Spending before a dispute](../../../README.md#spending-before-a-dispute)

[E28](../README.md#e28-negative-payments-during-a-deficit) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
