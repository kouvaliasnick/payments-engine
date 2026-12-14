# Working together

New here? Read the [handoff](HANDOFF.md) for the next step and [traceability](TRACE.md) for the evidence behind it.

Start each session at [SYNC](SYNC.md). Either person can lead. Check what changed, work one example together and leave a clear next move for the other person.

| Where | What belongs here |
|---|---|
| [Brief](brief.md) | Source, version, restrictions and exact references |
| [Evidence](docs/evidence.md) | Primary sources, deductions, counterexamples and limits |
| [Analysis](analysis.md) | Our current understanding of the problem |
| [Evaluation](docs/evaluation.md) | Who judges success, proposed measures and evidence for each criterion |
| [Rules](docs/business-rules.md) | Observable requirements and invariants |
| [Assumptions](docs/assumptions.md) | Inferences that could be wrong |
| [Questions](docs/open-questions.md) | Competing outcomes awaiting an answer |
| [Decisions](docs/decisions.md) | Choices, evidence and consequences |
| [Example map](features/README.md) | Stories, rules and reviewable scenarios |
| [Test record](tests/README.md) | Executable checks and evidence |

Give each item a stable ID when first needed. Link to its home instead of copying its text. Existing project conventions take priority.

## Collaboration loop

Either person can pause, add evidence or reopen an affected decision. Use one concrete example at a time. Shared understanding allows different preferences.

```mermaid
flowchart TD
    A[Understand the purpose, inputs and outputs] --> B[Identify constraints, basic terms and invariants]
    B --> B1[Walk through the smallest ordinary example]
    B1 --> B2{Shared understanding of the baseline?}
    B2 -->|No| B3[Clarify the earliest missing premise together]
    B3 --> B
    B2 -->|Yes| C[Sync changes and choose the next dependency]
    C --> D{Important gap for this slice?}
    D -->|Yes| E[Compare concrete outcomes for one rule or criterion]
    E --> T[Check primary sources and challenge deductions]
    T --> U{Evidence sufficient for the claim?}
    U -->|Yes| F[Compare options and trade-offs]
    U -->|No| V[Keep claim open and identify the missing check]
    V -->|Evidence available| T
    V -->|Blocked| P
    F --> G[Challenge each other's reasoning]
    G --> H{Same understanding of consequences?}
    H -->|No| E
    H -->|Yes| I{Conflict with earlier commitments?}
    I -->|Yes| J[Trace affected records and resolve the conflict]
    J --> E
    I -->|No| K[Record the choice and agreed examples]
    K --> L[Update evaluation, traceability and checkpoint]
    L --> C
    D -->|No| M[Review coverage and prepare handoff together]
    M --> N{Ready for the next slice?}
    N -->|Explore a gap together| E
    N -->|Blocked or pausing| P[Hand off with the next owner and action]
    N -->|Yes| O{Implementation authorized?}
    O -->|No| P
    O -->|Yes| Q[Agree on plan and driver]
    Q --> R[TDD cycle and joint review]
    R --> S{Review outcome}
    S -->|New evidence| C
    S -->|More agreed examples| R
    S -->|Criteria met| P
```
