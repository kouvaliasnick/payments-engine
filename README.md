# Payments engine

A command-line ledger for a single asset. Each run processes one CSV file in order and reports the final balances of all clients.

**Status** — The [fixtures](tests/fixtures/README.md) describe the expected results. The executable is still a starter program. The commands below document the intended interface.

## Build and run

```sh
cargo build
cargo run -- transactions.csv > accounts.csv
```

The program takes one input path. On success, it writes only the account CSV to standard output and exits with status zero. Account order is immaterial.

### Example

A client deposits 10 and spends 6. The deposit is then disputed and charged back.

```csv
type,client,tx,amount
deposit,7,90,10
withdrawal,7,50,6
dispute,7,90,
chargeback,7,90,
```

| After | Available | Held | Total | Locked |
|---|---:|---:|---:|---|
| Deposit | 10 | 0 | 10 | false |
| Withdrawal | 4 | 0 | 4 | false |
| Dispute | −6 | 10 | 4 | false |
| Chargeback | −6 | 0 | −6 | true |

Only the final state appears in the report.

```csv
client,available,held,total,locked
7,-6.0000,0.0000,-6.0000,true
```

## Account rules

File order determines chronology, even when transaction IDs decrease. After **every row**, `total = available + held`. Held equals the sum of open disputes for that client. Ending the file leaves those holds in place.

The table shows the effect of an accepted operation. D is the payment amount or the original amount of the referenced deposit.

| Operation | Condition | Δ available | Δ held | Δ total |
|---|---|---:|---:|---:|
| `deposit` | Unlocked, positive amount | +D | 0 | +D |
| `withdrawal` | Unlocked, 0 < D ≤ available | −D | 0 | −D |
| `dispute` | Eligible deposit without an open dispute | −D | +D | 0 |
| `resolve` | Matching open dispute | +D | −D | 0 |
| `chargeback` | Matching open dispute | 0 | −D | −D |

A valid chargeback also locks the account immediately. Declines and ignored references leave balances and locks unchanged.

## Assumptions and trade-offs

### Payment eligibility

**A valid row identifies a client even if the request fails.** Each client starts unlocked with zero balances. A [first withdrawal](tests/fixtures/e18-first-withdrawal/README.md) can establish which account to report while failing for lack of funds. This costs one account entry even for a client whose only activity is a declined payment or an unmatched reference.

Withdrawals succeed in full or leave the balance unchanged. Deposits and withdrawals require positive amounts. A negative amount would reverse the direction of the operation. Accepting a [zero deposit](tests/fixtures/e20-zero-chargeback/README.md) would allow a chargeback to freeze an account without reversing any money. The ledger has no separate authorization or verification event.

### Why only deposits can be disputed

We assume every hold must support both release and reversal. A reversal must cancel the original change to total. A chargeback subtracts D, which cancels a deposit of +D. A withdrawal already subtracted D. The same chargeback would debit the client twice.

This rules out even a temporary hold on a withdrawal. With 60 available, an erroneous hold of 40 would block [a withdrawal of 30](tests/fixtures/e04-resolve-withdrawal/README.md). Releasing the hold later leaves 60 instead of 30. A genuine withdrawal complaint needs a separate way to credit the account.

### Spending before a dispute

A dispute carries no partial amount. We reserve the full original deposit, even after spending. In the [example](#example), capping the hold at 4 would leave 6 of the credit unreversed. Recording the shortfall on the same account allows available funds to become negative during a dispute and total to become negative after a chargeback.

While unlocked, the client can deposit funds to cover a shortfall. Only the surplus is spendable. Each new deposit remains independently disputable.

### Matching and settlement

**The named client must own the referenced deposit.** Suppose client 1 owns transaction 10 and client 2 owns transaction 20. In [`dispute,2,10,`](tests/fixtures/e38-foreign-dispute/README.md), either ID could be wrong. Guessing could tie up the wrong client's funds. Ignoring the row protects both accounts, at the cost of delaying a genuine claim until a corrected row arrives.

- Evaluate each reference when it arrives. Ignore missing or premature references permanently. Later rows can still act on the same ID.
- Each accepted deposit can have one open dispute. Repeating it creates no second hold. Equal deposits with different IDs remain independent.
- A resolution releases the hold. The deposit still exists, so a [new dispute](tests/fixtures/e10-reopened/README.md) can reopen it. Without a separate claim ID, a retry can look like a new dispute and a delayed settlement can affect the current hold.
- A chargeback reverses only the specified deposit and ends its eligibility permanently. No other hold can satisfy that reference.

### What the lock prevents

We interpret the freeze as a **permanent block on new deposits and withdrawals**. Disputes, resolutions and chargebacks remain possible because they concern payments accepted before the lock. A resolution can increase available funds without restoring permission to spend. There is no unlock event.

Consider two deposits of 100 followed by a withdrawal of 200. If both credits are reversed, total must be −200 whether the second dispute arrives [before](tests/fixtures/e14-early-chargeback/README.md) or [after](tests/fixtures/e14-late-chargeback/README.md) the first chargeback. Freezing every balance could strand an existing hold. Allowing only existing holds to settle would leave the late case at −100.

We treat deposits as requests the ledger can decline. An [exact repayment](tests/fixtures/e15-exact-deposit/README.md) could itself be another reversible credit. Blocking new deposits prevents that exposure but leaves recovery of a locked deficit outside this ledger. If deposits represented funds already settled externally, ignoring them would understate the balance.

The file identifies the account, but gives no evidence of who submitted a claim. Even a false claim can place a hold if the IDs and deposit state match. Authentication and claim verification must happen upstream.

## Input and validation

### CSV records

- Require `type`, `client`, `tx` and `amount` exactly once each, in any order. Trim surrounding whitespace. Every record must have four fields.
- Match the five operation names exactly in lowercase. Payments require an amount. References require an empty amount field, even for an unknown transaction.
- Client IDs are unsigned 16-bit integers and transaction IDs are unsigned 32-bit integers. Zero is valid for both. Original payment IDs are assumed globally unique.
- A valid header alone produces just the output header. An empty file fails validation.

Rejecting extra columns detects schema changes before they can alter the meaning of the report. For example, an [input lock flag](tests/fixtures/e39-extra-locked/README.md) would introduce a second source of account state. The cost is that callers must also strip harmless metadata.

One CSV reader handles quoting and record boundaries. Validating decoded fields avoids a second parser, but an [unfinished quoted field](tests/fixtures/e48-reader-accepted-chargeback/README.md) can decode as an empty amount and allow a chargeback. Recheck that case when changing readers.

### Exact amounts

The smallest unit is 0.0001. All five operations use comparisons, addition and subtraction, so integer units preserve exact values within range. A floating-point approximation could change whether a withdrawal at the spending limit succeeds.

Signed `i128` supports deficits and gives accumulated balances more headroom than `i64`. Each amount takes 16 bytes instead of 8, a cost paid for every retained deposit. The range is still finite. Use checked conversion and arithmetic for all balances, including total. If any result overflows, leave the entire row unapplied.

Use digits with an optional leading sign and at most one decimal point. At least one digit is required. Accept `+.5`, `1.` and `1.234500`. Extra fractional digits must all be zero. Reject `1.23451`, exponents, grouping separators and internal spaces. Never round. Print all balances with four decimal places.

Validate the amount before checking eligibility, even on a locked account. Calculate only eligible changes. A [declined credit](tests/fixtures/e35-locked-credit/README.md) cannot overflow a balance it never changes.

### Errors and output

A declined withdrawal, a nonpositive payment or an ignored reference has a known outcome. Balances stay unchanged, so processing can safely continue without a warning.

A malformed record can change the meaning of later rows. Skipping a [dispute missing its final comma](tests/fixtures/e42-short-dispute/README.md) would allow a withdrawal that the [complete record](tests/fixtures/e42-complete-dispute/README.md) blocks. Stop at the first error and withhold the entire report, even for unaffected clients. This sacrifices a partial result to avoid publishing plausible but incorrect balances.

| Outcome | Exit | Standard output | Standard error |
|---|---|---|---|
| Success, including ordinary declines | Zero | Account CSV | Empty |
| Missing or extra arguments | Nonzero | Empty | Usage |
| Input failure, invalid data or overflow | Nonzero | Empty | Reason and record where applicable |
| Write or flush failure | Nonzero | Possibly partial | Output error |

## Resource use

Read one record at a time. Keep balances and a lock per client. Index each unreversed deposit by transaction ID with its owner, amount and hold status. A spent or resolved credit can still be disputed. A charged-back credit can be discarded because its ID cannot be reused and every later reference has the same effect as a missing ID.

With C clients and U unreversed deposits, the ledger retains O(C + U) entries plus CSV buffers. Sparse IDs require no allocation proportional to their numeric value. An all-deposit file can still require memory proportional to its length. Independent streams each need their own state. A server could limit concurrency or store deposit history externally to bound memory use.

## Checking the results

Run all 216 CLI tests from the crate root, or rerun one case by its folder name.

```sh
cargo test --locked --no-fail-fast
cargo test --locked --test cli -- --exact e01-ordinary-payments
```

All 216 tests are expected to fail against the starter program. The [runner](tests/cli.rs) starts a separate process per case and shows the case name, expected and actual output, exit status and diagnostics on failure.

- **181 successful inputs** require exit zero, empty standard error and the [expected report](tests/fixtures/README.md). The comparison ignores row order and surrounding spaces while preserving duplicate rows and all four decimal places.
- **30 invalid inputs** require a nonzero exit, empty output and a diagnostic matching the case’s `error.txt`. Each line specifies a required phrase, including the data row where applicable. A panic or unrelated error fails the check.
- **Five process tests** cover missing and extra arguments, a missing file, a directory as input and a closed output pipe.

With 3.5000 available, [withdrawing 3.5000](tests/fixtures/e02-exact-available/README.md) leaves zero. [Requesting 3.5001](tests/fixtures/e02-one-unit-over/README.md) leaves the full balance. Together these cases catch a strict comparison at the limit and truncation of the fourth digit.

Some errors are invisible in a final report. Internal tests must distinguish declining a zero withdrawal from accepting it and verify that overflow leaves balances, deposit records and locks unchanged.
