# Payments engine

Process a CSV transaction log in file order and report each client's final balance.
Each run starts with an empty ledger and tracks one asset per client.

## Build and run

```sh
cargo build
cargo run -- transactions.csv > accounts.csv
```

Pass **one input path**. The report goes to stdout in any client order, with the
columns `client,available,held,total,locked`. Diagnostics go to stderr.

## Account rules

The [ledger](src/ledger.rs) derives **`total = available + held`** so a separately
stored total cannot drift out of sync. Held funds equal the sum of open disputes.
Any holds still open at the end of the file remain in the report.

Only the deposit and withdrawal variants of [`Operation`](src/lib.rs) carry an amount.
The ledger gets the disputed amount from the original credit. Each deposit has one
`DepositState`, either `Credited` or `Disputed`. A chargeback removes the deposit
from the index, preventing a second reversal.

### Payment eligibility

Each client's first valid row creates an unlocked account with zero balances. Even a
[declined withdrawal](tests/fixtures/e18-first-withdrawal/README.md) or an
[unmatched dispute](tests/fixtures/e18-first-dispute/README.md) identifies a client,
so a mistyped ID can add an empty account to the report.

Payments must be **positive**. Withdrawals must fit entirely within available funds.
Even a [shortfall of 0.0001](tests/fixtures/e02-one-unit-over/README.md) blocks the
withdrawal. The ledger declines ineligible payments and continues.

- Subtracting a [negative withdrawal](tests/fixtures/e27-negative-withdrawal-between-credits/README.md)
  would create spending power.
- A [zero deposit](tests/fixtures/e20-zero-chargeback/README.md) creates no credit to reverse.
  Making it disputable would let a chargeback lock an account without reversing any money.

### Spending before a dispute

Client 7 spends 6 of a 10-unit deposit before disputing it.

```sh
cargo run -- tests/fixtures/e06-charged-back/transactions.csv
```

| After                      | Available | Held | Total | Locked |
| -------------------------- | --------: | ---: | ----: | :----: |
| Deposit 10                 |        10 |    0 |    10 | false  |
| Withdraw 6                 |         4 |    0 |     4 | false  |
| Dispute the deposit        |        −6 |   10 |     4 | false  |
| Attempt to withdraw 0.0001 |        −6 |   10 |     4 | false  |
| Charge back the deposit    |        −6 |    0 |    −6 | true   |

**Spending leaves the original credit exposed to reversal.** The engine can refuse
a withdrawal before funds leave. Once the client has spent 6, that debit stands
even if the deposit is reversed. We assume the full 10 remains reversible.
With one account, the final total must be `10 − 6 − 10 = −6`. Capping the hold
at 4 would leave zero and hide the shortfall.

Negative available funds show the potential shortfall while the dispute is open.
A resolution restores 4 available. A chargeback makes the shortfall part of total.
Until the account locks, a deposit can cover the deficit and only the
[surplus](tests/fixtures/e29-spend-surplus/README.md) is spendable.

## Disputes and chargebacks

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Credited : Deposit accepted
    Credited --> Disputed : Dispute
    Disputed --> Credited : Resolve
    Disputed --> [*] : Chargeback
```

### Why only deposits can be disputed

We assume a hold reserves funds that may leave the account if the claim succeeds.
Consider two accounts with 60 available and no holds. Each receives a dispute
for 40. How much could each account lose on reversal?

| Earlier payment | Balance if it stands | Balance if reversed | Amount to reserve |
| --- | ---: | ---: | ---: |
| Deposit of 40 | 60 | 20 | 40 |
| Withdrawal of 40 | 60 | 100 | 0 |

Only the deposit puts 40 at risk. Holding 40 for the withdrawal would block a
[payment of 30](tests/fixtures/e04-resolve-withdrawal/README.md) that either
outcome could cover. Releasing the hold later cannot restore that missed payment.

We therefore accept disputes only on **earlier successful deposits**. Reversing
a withdrawal would require a credit. The chargeback rule subtracts from total
and would [debit the client twice](tests/fixtures/e05-chargeback-withdrawal/README.md).
A negative hold would grant spending power before the claim was decided.

### Matching and settlement

**One credit can face several claims but can be reversed only once.** A dispute
moves the full credit from available to held. Both settlement operations require
an open hold on the named deposit. The CSV identifies accounts and transactions.
We assume the sender authenticates claimants and determines settlement outcomes.

| Case | Decision | Why |
| --- | --- | --- |
| [Unknown or premature reference](tests/fixtures/e32-dispute-before-deposit/README.md) | Ignore the reference without queuing it. Retain the named client. | File order establishes time. A later credit cannot retroactively create a hold or change an intervening withdrawal. |
| [Client and deposit owner disagree](tests/fixtures/e38-foreign-dispute/README.md) | Ignore the reference and leave both balances unchanged. | If client 1 owns transaction 10, `dispute,2,10,` could be wrong in either field. The engine cannot tell which account the sender intended. |
| [Repeated dispute](tests/fixtures/e08-repeated-dispute/README.md) | Keep one active hold per deposit. | A credit of 10 can lose at most 10. Holding it twice would strand 10 after one resolution. [Two distinct credits](tests/fixtures/e09-equal-credits/README.md) can each lose 10. |
| [Dispute after resolution](tests/fixtures/e10-reopened/README.md) | Resolution returns the held amount to available. A subsequent dispute can place it on hold again. | Resolution leaves the credit intact, so another claim may be genuine. Without claim IDs, a retry can reopen a hold and a delayed settlement can close it. |
| [Chargeback](tests/fixtures/e11-cannot-reverse-again/README.md) | Reduce held and total, leave available unchanged and lock the account permanently. | The hold already reduced available. Removing the reversed deposit from the index prevents a second reversal. |

### What the lock prevents

Deposits and withdrawals introduce new payment IDs and amounts. Disputes and
settlements refer to existing credits and derive their amounts from those credits.
We assume **the lock stops new payments while preserving earlier obligations**.
The lock belongs to the account. Each deposit keeps its own dispute state.

| Case | Decision | Why |
| --- | --- | --- |
| [Withdrawal after a release](tests/fixtures/e12-released-funds-frozen/README.md) | Block withdrawals immediately. Continue settling open holds. | Freezing balances would strand open holds. A resolution can release 5 into available funds without restoring permission to spend the 5. |
| [New deposit](tests/fixtures/e15-exact-deposit/README.md) | Decline even an exact repayment. | We treat deposits as requests. Matching a deficit of 6 with a deposit of 6 proves nothing about its source. Debt recovery happens separately. Ignoring settled receipts would understate the balance. |
| [New claim on an earlier credit](tests/fixtures/e14-late-hold/README.md) | Allow the dispute, then either [resolve](tests/fixtures/e14-late-resolve/README.md) or [charge back](tests/fixtures/e14-late-chargeback/README.md) the credit. | A chargeback requires an open hold. Banning new claims would make any undisputed credit impossible to reverse after an unrelated chargeback. |

Two deposits of 100 fund a withdrawal of 200. If both credits reverse, the total
should be **−200** whether the second dispute arrives
[before](tests/fixtures/e14-early-chargeback/README.md) or
[after](tests/fixtures/e14-late-chargeback/README.md) the first chargeback.
Refusing the later claim would leave −100 solely because of its timing.

A false claim could still reserve funds. Opening a hold preserves total and leaves
the lock in place. Only a separate, valid chargeback can reduce the locked total.

## Input and validation

The parser checks whether a request is well formed. The ledger decides whether it can take effect.

### CSV records

Include exactly `type`, `client` (`u16`), `tx` (`u32`) and `amount`, once each, in any order.
The [parser](src/input.rs) trims whitespace and matches columns [by name](tests/fixtures/e39-reordered-columns/README.md).
Reading swapped `client` and `tx` columns by position could pass both numeric checks
and credit the wrong account.

A [header alone](tests/fixtures/e40-header-only/README.md) describes an empty batch.
A file without a header fails.

Every row needs four fields. With `amount` last, write `dispute,7,41,`.
An explicit empty field preserves the positions even when
[`amount` comes second](tests/fixtures/e41-interior-amount/README.md).

- `deposit` and `withdrawal` require an amount, even on a
  [locked account](tests/fixtures/e44-locked-deposit/README.md). Treating a
  [blank](tests/fixtures/e44-empty-deposit/README.md) as zero could conceal a debit.
- `dispute`, `resolve` and `chargeback` require an empty amount and use the original credit.
  Ignoring a [supplied amount of 3](tests/fixtures/e43-conflicting-dispute/README.md) on a deposit of 10
  could turn a partial claim into a full hold.
- [Unknown operations](tests/fixtures/e49-unknown-operation/README.md) and
  [case changes](tests/fixtures/e50-mixed-case-deposit/README.md) fail the run.
  Skipping an unknown operation assumes it has no financial effect. After a deposit
  of 10, ignoring a `refund` of 3 would allow a withdrawal of 9. If the sender
  meant a debit, only 7 would be available.

The engine validates fields as decoded by the CSV reader. An
[unfinished quote](tests/fixtures/e48-reader-accepted-chargeback/README.md)
can therefore decode as an empty amount and allow a chargeback.

### Exact amounts

[`Amount`](src/amount.rs) stores signed `i128` units of 0.0001. This keeps comparisons
exact and supports deficits. Compared with `i64`, each amount costs eight more bytes
and gives accumulated balances more range. Output always uses four decimal places.

- Decimals need at least one digit. A leading sign and decimal point are optional.
  [`+.5`](tests/fixtures/e53-explicit-plus/README.md) and `1.` are valid.
  [Exponents](tests/fixtures/e53-exponent/README.md),
  [grouping separators](tests/fixtures/e53-quoted-grouping/README.md) and non-finite values are invalid.
- Beyond four decimal places, only [trailing zeros](tests/fixtures/e45-fifth-zero/README.md)
  are valid. Fixed-scale exports can pad `1.2345` to `1.23450` without changing its value.
  With 1.2345 available, truncating a withdrawal of [1.23456](tests/fixtures/e45-fifth-nonzero/README.md)
  would approve it. Rounding to 1.2346 would decline it. The parser rejects the input.

The parser checks [input range](tests/fixtures/e35-locked-input-overflow/README.md)
before the ledger checks eligibility. A [blocked deposit](tests/fixtures/e35-locked-credit/README.md)
never enters the balance calculation.

The ledger checks every affected balance before applying a change. Available and held
can each fit while [their sum overflows](tests/fixtures/e34-derived-total/README.md).
Overflow fails the run because a storage limit cannot justify declining a valid credit.

### Errors and output

**Use the report only after a successful exit.**

| CLI outcome                         | Exit    | stdout           | stderr     |
| ----------------------------------- | ------- | ---------------- | ---------- |
| Success, including declines         | Zero    | Report           | Empty      |
| Argument, input or arithmetic error | Nonzero | Empty            | Diagnostic |
| Write or flush error                | Nonzero | Possibly partial | Diagnostic |

**A report can balance perfectly and still describe the wrong history.** After a
deposit of 10, skipping a [malformed dispute](tests/fixtures/e42-short-dispute/README.md)
allows a withdrawal of 10. The [corrected row](tests/fixtures/e42-complete-dispute/README.md)
holds the 10 and blocks that withdrawal. Both outcomes satisfy the balance equation.

Each run owns a private in-memory ledger, so the CLI can validate and apply rows
in one pass. On the first input or arithmetic error, it discards the ledger.
The caller can correct and replay the file. A persistent ledger would need a
transaction or recovery strategy to provide the same guarantee.

The [writer](src/output.rs) waits for all input to succeed because the report cannot
flag an incomplete history. This withholds results for unaffected clients too.
Once writing starts, even a failed flush may leave a complete-looking CSV.

Diagnostics go to stderr to keep redirected CSV clean. Data rows count from 1 after
the header. Declines and ignored references stay silent to avoid per-row warnings.
The report cannot tell callers which requests failed.

## Resource use

The reader processes one CSV record at a time. Input memory depends on the largest
record each reader encounters.

Transaction IDs can span the [entire `u32` range](tests/fixtures/e37-both-id-boundaries/README.md).
Hash maps avoid allocating space up to the largest ID. The two maps store at most
65,536 accounts plus the unreversed deposits. Updates take expected amortized O(1)
time, so processing N records of bounded size takes expected O(N) time.

Spent and [resolved deposits](tests/fixtures/e10-reopened/README.md) remain disputable,
even after a lock, so an all-deposit file can take linear space. A chargeback
[removes the deposit](src/ledger.rs). The map can retain capacity, and the ledger
can no longer distinguish a [reversed ID](tests/fixtures/e11-after-reversal-dispute/README.md)
from an unknown one for auditing.

The caller guarantees globally unique payment IDs. [Disputes and settlements](tests/fixtures/e37-zero-transaction-chargeback/README.md)
reuse those IDs. Checking for duplicates would require retaining IDs for withdrawals
and reversed deposits too. A duplicate deposit could overwrite an existing credit
and strand its hold.

### Multiple input streams

The [CLI](src/main.rs) uses [`run`](src/lib.rs) for one file. The optional
[`run_concurrent`](src/concurrent.rs) processes several finite streams on one ledger.
Both paths use the same parser, ledger and report writer. The ledger takes
transactions directly, so tests can exercise the accounting rules without CSV
input, threads or channels.

Scoped threads let readers borrow inputs for the duration of the call. A mutex
protects only the pending inputs. Readers release it before I/O.

**One thread owns the ledger.** The owner checks funds and applies each accepted
withdrawal before processing the next transaction. Readers parse in parallel,
but updates are sequential.

With W reader threads, the channel holds at most W messages. When it fills,
each reader can hold one more message while waiting to send. Pending inputs,
reader buffers and deposit history also consume memory.

Readers have no access to the ledger. If a reader panics and unwinds while
processing a stream, the engine discards that reader and fails the batch
without producing a report.

**Ordering is local to each stream.** Across streams, channel receive order decides
whether a withdrawal arrives before or after its funding deposit. Use one reader for
ordered files or merge overlapping histories upstream using an external sequence.

Idle TCP connections can occupy every reader and delay shutdown. For thousands of
long-lived connections, a server could use asynchronous reads, connection limits
and cancellation.

## Checking the results

```sh
cargo test --locked --no-fail-fast
```

The [CLI tests](tests/cli.rs) check the report, exit status and diagnostics against
[211 fixtures](tests/fixtures/README.md). Each fixture derives its expected result and gives
a counterexample so reviewers can check the reasoning independently of the code.

Paired cases isolate a rule by changing one input. With 3.5000 available, withdrawing
[3.5000](tests/fixtures/e02-exact-available/README.md) leaves zero. Changing only the
last digit to [3.5001](tests/fixtures/e02-one-unit-over/README.md) leaves all 3.5000.

- **Unit tests** check decisions hidden by the report. Declining a zero withdrawal
  and subtracting zero look identical in the CSV. Tests also verify that overflow
  preserves balances, locks and deposit records.
- **[I/O tests](tests/sequential.rs)** pass custom `Read` and `Write` implementations
  to the library to simulate late read errors, short writes and failed flushes.
- **[Concurrency tests](tests/concurrent.rs)** verify that two withdrawals of 80
  against 100 leave 20 because only one can succeed.
