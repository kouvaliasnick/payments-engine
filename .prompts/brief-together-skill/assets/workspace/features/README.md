# Example map

Start with one user goal. Include a typical case and a boundary or failure case. Mark drafts clearly and keep unresolved alternatives in [questions](../docs/open-questions.md).

| Story | Rule | Example ID and link | Open questions | Review status | Test |
|---|---|---|---|---|---|

Use this pattern in a Markdown draft. Move agreed scenarios into the project's feature files if it uses Gherkin, or link them to native tests.

```gherkin
Feature: <user goal>
  Rule: <observable rule>
    Scenario: <example ID and concrete outcome>
      Given <specific starting state>
      When <one event occurs>
      Then <observable result>
```

Derive the expected outcome together before running the implementation.
