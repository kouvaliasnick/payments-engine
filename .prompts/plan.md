# Payments engine implementation plan

Do not create or amend Git commits. Leave all changes uncommitted for review.

Build a single Rust CLI that processes transactions in input order and reports each client’s final balance. Use transaction IDs for lookup only.

## Design principles

Choose the simplest correct implementation. A reader should be able to follow a transaction from input to its effect on the account and see which rule determined the outcome.

- Give each business rule one home. Keep the eligibility check close to the state change it protects.
- Prefer explicit Rust control flow. Use enums to express valid operations and states, and `Result` for failures the caller must handle.
- Extract a helper when it names a meaningful operation or removes duplicated logic. Add an abstraction only when it simplifies a current use case.
- Explain non-obvious decisions in comments. Use names and structure to make routine steps clear. Require measurements before trading clarity for speed.

## Architecture

```text
CSV input ──▶ decoder ──▶ typed transaction ──▶ ledger
                                                 │
                                       after successful EOF
                                                 ▼
                                      account report ──▶ stdout
```

Group related responsibilities where that makes the code easier to follow. Keep the ledger independent of CSV, I/O and diagnostics.

| Component | Responsibility |
|---|---|
| CLI | Accept one input path, open the stream, run the engine and map errors to stderr and exit status. |
| Decoder | Validate the header and each record. Convert borrowed fields into a typed transaction and attach row numbers to errors. |
| Money | Parse, compare, add, subtract and format exact amounts. |
| Ledger | Own account balances and deposit history. Decide whether each operation applies and update both together. |
| Report | Write one row per client and propagate write and flush errors. |

Use `csv` 1.4 and `serde` 1 with the `derive` feature as the only direct runtime dependencies. Keep the entry point small. A private `run(reader: impl Read, writer: impl Write)` function lets tests exercise the same path as the CLI.

## Streaming and storage

Require a header containing `type`, `client`, `tx` and `amount` exactly once each, in any order. Trim whitespace, require four fields and let the CSV reader handle quoting. Reuse a single `StringRecord`. Derive `Deserialize` for a borrowed row and convert it to an owned transaction before reusing the buffer.

Apply each transaction before reading the next. Keep two sparse indexes.

- `HashMap<u16, Account>` stores available funds, held funds and the lock flag.
- `HashMap<u32, Deposit>` stores the owner, original amount and dispute state of each unreversed deposit.

Retain spent and resolved deposits because either can be disputed later. Discard reversed deposits because original payment IDs are globally unique. Withdrawals and declines need no history.

Lookups take constant time on average. Memory grows with the number of clients, retained deposits and the largest record. A stream of deposits can still require linear memory. Concurrent streams each need their own ledger.

## Transaction state machine

Represent the five operations with an enum. Only `deposit` and `withdrawal` carry an amount. For the other operations, require an empty amount field and look up the original deposit by ID and owner.

A deposit has two live states, `Credited` and `Disputed`. D is the payment amount or the full value of the referenced deposit.

| Operation | Precondition | Available | Held | Result |
|---|---|---:|---:|---|
| `deposit` | Unlocked, D > 0 | +D | — | Insert as credited |
| `withdrawal` | Unlocked, 0 < D ≤ available | −D | — | No change to deposit history |
| `dispute` | Credited | −D | +D | Mark disputed |
| `resolve` | Disputed | +D | −D | Return to credited |
| `chargeback` | Disputed | — | −D | Remove this deposit and lock the account |

Register a client on the first valid row, even if the request is declined. Ignore missing, foreign or ineligible references. Holding a spent credit can make available funds negative. Reversing it can make the total negative.

**The lock belongs to the account.** It permanently blocks new deposits and withdrawals. Other deposits remain eligible for disputes and settlement. For example, if deposits of 1 and 2 are both disputed, reversing the first leaves 2 held. Resolving the second releases 2 without unlocking the account.

## Arithmetic and failure handling

Parse decimal text directly into `Amount(i128)` in units of 0.0001. Accept signed decimals, abbreviated forms and redundant trailing zeros. Reject malformed, inexact or out-of-range values. Use checked arithmetic and support both signed limits.

Validate the complete row before checking eligibility. Calculate the proposed balances and check `total = available + held` before mutating either index. An overflow leaves the previous state intact. In tests, independently verify that held equals the sum of open disputes for that client.

Stop at the first fatal error and exit nonzero. Report the cause and, where applicable, the one-based data row. Input and arithmetic errors must leave stdout untouched.

After successful input, write `client,available,held,total,locked` in any client order with four decimal places and lowercase booleans. Flush explicitly. Output failures can leave a partial report. Successful runs leave stderr empty.

## Outside-in implementation order

Run the full suite before editing and record the results by test name. **Do not modify, replace, remove or skip any existing fixture or acceptance test.** Keep inputs, expected output, diagnostics, assertions and the test runner unchanged. Report any apparent contradiction with a concrete example.

Start each behavior at the CLI. Select the smallest existing fixture that demonstrates it, run the real executable and confirm why the test fails. Work inward from that failure. Introduce only the parsing, ledger and reporting logic needed for the general rule. Add a focused Rust test when the final report cannot distinguish correct behavior from a plausible mistake.

1. **One deposit end to end.** Start with the existing case where the columns are reordered and client 7 deposits 10. Expect one unlocked account with 10.0000 available, 0.0000 held and 10.0000 total. Then check header-only input and invalid arguments.
2. **Payments.** Add multiple deposits and withdrawals in input order. Check decreasing IDs, client isolation and exact withdrawal limits. With 2 available, withdrawing 2 succeeds and withdrawing 2.0001 fails.
3. **Disputes.** Start with a report that ends with an open hold. Verify the full amount is held even after spending. Check ownership and repeated claims.
4. **Settlement.** Implement resolution and chargeback separately. Verify released funds are spendable, a resolved deposit can be disputed again and a reversed deposit cannot. Check that locking preserves other claims.
5. **Failure handling.** Exercise malformed input, overflow, late read errors, partial writes and flush failures. Compare the full ledger before and after an overflow. Assert that input failures never touch the writer.

### Internal checks

Write focused Rust unit tests alongside the ledger as each rule is introduced. Keep its internals private.

- Exercise the withdrawal decision used in production. With 0.0001 available on an unlocked account, decline zero and accept 0.0001. Checking the balance alone cannot distinguish a declined zero withdrawal from an accepted one.
- Inspect the deposit index after spending, dispute, resolution and chargeback. Check the exact IDs, owners, amounts and dispute states. Only reversal removes a credit. Withdrawals, declines and ignored references add no entries.
- For overflow of available, held or total, compare both indexes before and after the failed row. Verify that processing stops at the first fatal error.

### Refactor after each increment

Once the CLI case and any focused tests pass, reread the change. Remove unnecessary state, conversions and pass-through helpers. Check whether a shorter version would make the rule easier to understand or merely hide a condition. Keep the clearer version.

Run these checks after each increment and after refactoring. Compare failures by test name with the previous run. Fix regressions before moving on.

```sh
cargo fmt --check
cargo build --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --locked --no-fail-fast
```

## Independent verification

Keep all correctness checks in Rust and runnable with `cargo test --locked`. Use small, deterministic histories with expected results derived directly from the inputs. Never use the ledger’s eligibility decisions or arithmetic helpers to calculate expectations.

For example, deposit A and B under distinct IDs, withdraw their sum, dispute A and charge it back. Run the same input through `run` up to each checkpoint. Compare client IDs and all four account fields.

| Checkpoint | Available | Held | Total | Locked |
|---|---:|---:|---:|---|
| After withdrawal | 0 | 0 | 0 | false |
| After dispute | −A | A | 0 | false |
| After chargeback | −A | 0 | −A | true |

Use distinct positive amounts in scaled units, including fractional values. Keep generated sums within `i128`. For signed limits and overflow, use the existing E33–E35 fixtures and explicit expected values. Summing all historical deposits can overflow even when every balance fits.

## Performance checks

Measure elapsed time and peak memory in release builds at 10,000 and 1,000,000 rows. Compare declined withdrawals with retained deposits and verify that the oldest deposit remains disputable even with sparse IDs.

## Final maintainability review

Read the implementation from the entry point without relying on this plan. Trace a successful withdrawal, a settlement after locking and an overflow. For each, locate the decision, identify exactly what changes or stays unchanged, and find the test that demonstrates it. Simplify any path that requires piecing the rule together across unrelated functions.

Challenge the tests as well. If a plausible mistake could pass, reproduce it with the smallest distinguishing example. For instance, checking only the final balance after a dispute and resolution misses an implementation that skips both. Check the hold before releasing it.

Finish with a clean build, a fully passing suite and an end-to-end run with independently verified balances and lock flags for multiple clients. Compare the test inventory with the baseline and verify that all original fixtures and acceptance tests are unchanged.
