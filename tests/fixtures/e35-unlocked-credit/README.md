# The same eligible credit exceeds the balance limit

**Given** an unlocked account with M − 1 available.

**When** a deposit of two units arrives.

**Then** stop the run without an account report.

**Overflow** Row 2 (available)

The final row shows the last valid state. Exit unsuccessfully with an overflow diagnostic on stderr and zero bytes on stdout.

## Derivation

One unit equals 0.0001. M is 2¹²⁷ − 1 units. The new credit is eligible. Available and total would both become M + 1. This differs from the [locked account](../e35-locked-credit/README.md) only in eligibility at the point of the request.

| Row | Client | Event | Available | Held | Total | Locked |
|---:|---:|---|---:|---:|---:|---|
| 1 | 7 | Deposit 17014118346046923173168730371588410.5726 (tx 1) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | false |
| 2 | 7 | Deposit 0.0002 (tx 3) (overflow) | 17014118346046923173168730371588410.5726 | 0.0000 | 17014118346046923173168730371588410.5726 | false |

## Counterexample

Declining an eligible credit on overflow would emit a report missing two units.

**Rules** [Exact amounts](../../../README.md#exact-amounts)

[E35](../README.md#e35-eligibility-at-the-limits) · [Transactions](transactions.csv) · [Expected stdout](accounts.csv)
