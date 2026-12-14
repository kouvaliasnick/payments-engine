# How I used AI

I built [`$brief-together`](brief-together-skill/SKILL.md) for requirements
planning and use it across projects.

I already had ideas about how this system should behave. I used the skill to work
through my reasoning with the agent and asked it to challenge my assumptions.

We started with a shared vocabulary, a practice from domain-driven design. When we
interpreted a rule differently, we looked for the smallest example where our
answers would differ. We checked the brief, worked through the maths from first
principles and looked for counterexamples. Where the evidence left room for
judgement, I made the decision and accepted the trade-off.

## From discovery to code

I used `gpt-6.3-astra` on xhigh in Codex for implementation. I remember selecting  
`xhigh`,

1. **[Discovery](brief-together-plan.jsonl)** — We turned the examples and

   decisions we agreed on into [acceptance tests](../tests/fixtures/README.md).
2. **[Planning](plan.md)** — I worked with Codex to turn the fixtures into an

   implementation plan, starting with a single deposit through the CLI. I then
    reviewed and modified the plan before implementation.
3. **[Implementation](main-coding-agent.jsonl)** — Codex wrote most of the Rust

   code and tests. I directed the implementation in increments. I asked it to run
    the acceptance suite unchanged and stop after deposits and withdrawals. I
    reviewed that increment before moving on to disputes, then asked it to verify
    resolution and chargeback separately.

## Review and verification

I used a separate Gemini chat and the Rust documentation I was reading to review
the coding agent’s work and decide what to question next.

- **Storage.** The coding agent [recommended switching to
`BTreeMap](main-coding-agent.jsonl#L6)` for deposit history. It used less memory
but was slower with shuffled transaction IDs. I kept `HashMap` so we could
measure the complete engine before changing the index.
- **Test coverage.** In a temporary copy, the Codex review agent introduced a
chargeback bug that erased another client’s deposit history. All 229 tests still
passed. I asked for a [regression test](../src/ledger.rs#L257) that checks the
second client’s hold survives and can still be charged back. The new test failed
on the faulty version and passed on the original.
- **Write failures.** I asked what happens if a writer fails partway through a
report. Codex found that dropping `BufWriter` could retry the write after an
error. The [regression test](../tests/sequential.rs#L72) checks both the error
and exactly which bytes reached the writer.
- **Concurrency.** The plan gave each stream its own ledger. I asked what would
happen if two streams tried to spend the same balance. I [questioned the need
for worker acknowledgements](main-coding-agent.jsonl#L19) and chose concurrent
readers feeding one ledger through a bounded channel. I asked for a [two-reader
test](../tests/concurrent.rs#L63) that forces the order without sleeps. One
stream deposits 100, the other disputes it, and the first can no longer withdraw

Codex performed most of the implementation and much of the test writing. I was
responsible for working through the requirements, choosing between competing
designs, directing the implementation and deciding what needed further
verification.

I treated the agent’s output as something to inspect and challenge, not as proof
that the implementation was correct.

## About the transcripts

I asked AI to redact sensitive information from the `.jsonl` files, including  
personal details, local paths and excerpts from the brief.

## How we worked through each rule in `$brief-together`

```mermaid
flowchart TD
    A[Agree on the ordinary case] --> B[Pick one open question]
    B --> C[Compare predictions and check the evidence]
    C --> D{Do we understand why the outcomes differ?}
    D -->|No| E[Revisit the premise or find a smaller example]
    E --> C
    D -->|Yes| F[I decide which trade-offs to accept]
    F --> G[Record the decision and turn the example into a test]
    G --> H[Implement one behaviour]
    H --> I[Review the changes and test results]
    I --> J{Does the code satisfy the rule?}
    J -->|No| K[Challenge the code or the test]
    K --> H
    J -->|Yes| L[Approve the increment]
    L -->|New question| B
```
