# A resolved dispute cannot be charged back without a fresh claim

**Given** deposit 90 has been released and no new dispute exists.

**When** a chargeback references transaction 90.

**Then** the account stays unlocked with 10 available.

## Derivation

Held is already zero. The chargeback has no active claim to settle, so the 10 credit remains.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 10 (tx 90) | 10 | 0 | 10 | false |
| 2 | 7 | Dispute tx 90 | 0 | 10 | 10 | false |
| 3 | 7 | Resolve tx 90 | 10 | 0 | 10 | false |
| 4 | 7 | Chargeback tx 90 (ignored) | 10 | 0 | 10 | false |

## Counterexample

Remembering only that the credit was once disputed would allow a reversal and incorrectly lock the account.

**Rules** [Matching and settlement](../../../README.md#matching-and-settlement)

[E11](../README.md#e11-finality-of-a-chargeback) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
