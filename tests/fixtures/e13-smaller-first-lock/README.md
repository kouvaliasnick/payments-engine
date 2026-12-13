# Reversing the smaller credit leaves the larger hold intact

**Given** deposits 90 and 40 contribute 10 and 5 to held funds.

**When** a chargeback references transaction 40.

**Then** the lock takes effect with 10 still held.

## Derivation

Transaction 40 identifies the 5 credit. Held and total both fall from 15 to 10.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Deposit 5 (tx 40) | 15 | 0 | 15 | false |
| 3 | 7 | Dispute tx 90 | 5 | 10 | 15 | false |
| 4 | 7 | Dispute tx 40 | 0 | 15 | 15 | false |
| 5 | 7 | Chargeback tx 40 | 0 | 10 | 10 | true |

## Counterexample

Selecting the oldest claim would remove 10 and leave just 5 held. The [second reversal](../e13-smaller-first/README.md) could hide the mix-up.

**Rules** [What the lock prevents](../../../README.md#what-the-lock-prevents)

[E13](../README.md#e13-independent-chargebacks) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
