# Traceability

Follow a row from the source to the evidence, or start with a test and find its justification.

| Behaviour or deliverable | Source and evidence | Criterion | Assumptions or questions | Decision | Rule or constraint | Examples | Test or review evidence | Status |
|---|---|---|---|---|---|---|---|---|

Link every [criterion](docs/evaluation.md) to a check or explicit gap. Include manual review and cross-cutting qualities even when no single example covers them.

Link [claim evidence](docs/evidence.md) separately from test results. A passing test shows how the implementation behaves. The source establishes what it should do.

Use stable headings such as `### R01` in the owning document and link to them with relative Markdown links. Use the same ID wherever an item is referenced. For a table row without a heading, link to a named section and include the row ID in the label.

Use “direct requirement” where no decision was needed, “not applicable” for irrelevant cells and a specific reason for missing evidence. Distinguish proposed, agreed, blocked, stale and verified behaviour.
