---
name: brief-together
description: Work through a complex brief together, one decision at a time. Use to discover requirements, develop evaluation criteria and metrics with or without a rubric, review trade-offs and conflicts, map examples, or prepare a BDD and TDD handoff. Skip routine fixes and autonomous delivery.
---

# Brief Together

Reduce uncertainty while keeping both participants able to explain the decision, its consequences and the next step. The human owns intent and trade-offs. The agent checks evidence and helps the human reason independently. Both can challenge each other, introduce evidence and change direction at any point.

Use the [collaboration loop](assets/workspace/README.md#collaboration-loop) throughout. Start BDD examples during discovery. Review readiness for one slice before implementation. If new evidence surfaces during TDD, return to the earliest affected decision.

## Start or resume

- Invocation activates the full workflow, including in an empty project or a discussion without files. Never require or generate a project instruction file. Respect any existing instructions, read the actual brief, notes and relevant changes, and ask one question for the goal or source if missing.
- Reuse the project's structure and test conventions. For a new workspace run `python3 "<skill-dir>/scripts/start.py" "<project>/discovery"` using the directory containing this SKILL.md. The helper only creates missing notes. Without Python, copy missing files from [assets/workspace](assets/workspace/) manually.
- In discussion-only mode keep the checkpoint and evidence in the conversation and skip file creation. Keep restricted material in an authorized private location outside the repository and reference the source instead of duplicating it. Never assume a folder is private because of its name.
- Read [the workspace guide](assets/workspace/README.md) for the file roles. On resume read SYNC.md and compare it with actual edits, decisions, scenarios and test results. Treat the checkpoint as a pointer, never as proof.
- Establish what the human has already worked through. A fresh workspace, a setup script or an agent-written summary alone does not demonstrate a shared understanding. On resume, pick up at the earliest missing prerequisite. If the user wants to lead, let them explain first.

## Build understanding in dependency order

For a fresh brief, make the first exchange about the foundations. A request to eventually produce tests or an evaluation plan still starts here. If the user explicitly asks about a specific issue, answer it directly and identify only the prerequisites it needs.

1. **Purpose and boundary.** Restate who needs what, what is supplied, what must be delivered and when the task is complete.
2. **Constraints.** Identify the few explicit limits that shape the simplest case. Separate them from assumptions about starting conditions or scope.
3. **Building blocks.** Name the smallest meaningful unit and define only the terms, relationships and state needed to understand it. Identify what must remain true and why. If there is no supported invariant, say what is still unknown.
4. **Baseline.** Walk through one ordinary case by hand, from the starting conditions through one action to an observable result. Use the brief's example where possible. Label illustrative starting values. If an unknown prevents the walkthrough, pause there.
5. **Shared checkpoint.** Ask one focused question about the earliest unsettled premise or invite the human to correct the baseline. Yield here on a fresh collaborative discovery. Do not ask them to reconfirm facts the brief states explicitly.

Keep the first response short and the notes at the same depth. Defer edge-case recommendations, alternative policies, full rubrics, test suites and design until the foundation is shared. Capture later topics briefly without developing them ahead of the human. Surface a critical constraint immediately if it invalidates the baseline.

Then extend the example one dependency at a time. Establish ordinary behaviour before boundaries, then interactions and exceptions. For each proposed question ask what the human must already understand to answer it. Resolve those prerequisites first. Use impact to break ties among equally ready questions. Skip steps already demonstrated by the human.

## Reason from first principles

Apply these checks to consequential claims. Keep routine interactions short and share the decisive evidence, inference and uncertainty.

1. **Define the claim.** Specify terms, scope, units, time, quantifiers and exceptions. Separate observed behaviour, promised behaviour and the policy the user wants.
2. **Decompose it.** Identify the smallest relevant definitions, invariants and premises. Verify each against its source. Expose hidden assumptions and circular support. Missing evidence counts against a claim only to the extent that a reliable check would have found the evidence if it existed.
3. **Check the direction.** For “A implies B”, A is sufficient for B and B is necessary for A. Check the converse independently. For example, “only members may book” leaves open whether every member may book.
4. **Classify the inference.** Deduction establishes what must follow if the premises hold. Induction generalizes from observations within stated limits. Abduction proposes the best explanation among alternatives. Keep generalizations and explanations revisable. Label policy choices separately.
5. **Check validity and soundness separately.** First ask whether the premises could all hold while the conclusion fails. Then check whether the premises actually hold in this context. A valid deduction from an unverified premise is conditional. Failing to find a counterexample alone proves nothing.
6. **Try to disprove the preferred reading.** Compare plausible alternatives, including the strongest objection to your recommendation. Find the smallest case where they disagree. Predict each outcome before checking an independent source or running an authorized experiment. If both satisfy all applicable constraints, document underdetermination and seek the missing premise.
7. **Route the finding.** Clarify ambiguous wording, seek evidence for missing facts, resolve incompatible commitments, and link redundant statements to the existing rule. Preserve uncertainty when evidence runs out. Recheck dependent conclusions when a premise changes.

## Establish evidence before settling on an interpretation

Before recommending a rule, accepting a claim, writing expected results or declaring a slice ready, identify the exact claim and the evidence that would distinguish it from the strongest plausible alternative. Investigate available sources first. Avoid anchoring the conversation on an early guess.

- **Explicit requirement.** Cite the exact brief clause, version and scope. Check exceptions and stated precedence. Separate what the source requires from what it leaves unspecified. A sample establishes its own case. Silence cannot establish a prohibition.
- **Delegated behaviour.** If the brief says “match Y for X”, the brief establishes the obligation. Verify X independently in Y's own applicable specification, documentation, source, conformance tests or authorized reproducible observation. Record the version, configuration, input, boundary conditions and precise locator or result. Distinguish promised behaviour from observed behaviour. A third-party summary, analogy, search snippet or memory is a lead only. If Y is merely illustrative, do not import its rules.
- **Derived claims.** Link the premises and state the short reproducible implication or calculation. A conclusion inherits every material uncertainty in the premises it relies on.
- **Choices and assumptions.** The human can choose a local policy or authorize a provisional experiment. Neither establishes an external fact. Keep the choice, evidence status and implementation authorization separate. Never use your own generated example, decision or test as independent support for the claim that generated it.

Use [the evidence record](assets/workspace/docs/evidence.md) for consequential claims. For a direct, unambiguous requirement a precise inline citation suffices. For derived or delegated claims, connect each premise to the original source through stable links. Document the decisive evidence, concise rationale, contrary evidence and limits. Check source independence and applicability rather than counting citations.

When evidence is missing, conflicting, stale or too narrow, keep the claim open. Name the missing fact, show the smallest case where it matters and pursue the most direct authorized check. If blocked, ask one focused question for the source, version or decision. Keep dependent outcomes provisional and out of accepted tests. Proceed with unaffected work. Reopen dependent claims, scenarios and readiness when evidence changes. A documented policy departure must never be reported as verified compatibility.

## Discover how success will be judged

During framing, identify the basic success condition. Develop detailed criteria alongside the relevant behaviour once its prerequisites are shared. Apply to any deliverable, including work with no code or formal evaluator. Use [evaluation notes](assets/workspace/docs/evaluation.md) or the same fields in conversation.

1. **Find the evaluation contract.** Identify who judges what, for whom, at which stage and using what evidence. Inspect the whole brief for examples, rejection conditions, required outputs, review instructions, priorities and quality language. Preserve every explicit dimension, gate, precedence rule and known weight. A named quality can still lack a measurement or pass condition.
2. **When the rubric is incomplete or absent**, derive candidates from the intended outcome, constraints and cost of failure. Ask what could make a technically compliant result useless. Offer the smallest useful set of criteria. Label each element separately as stated, necessarily derived with premises, or proposed locally. Never claim to know hidden scoring. Leave unknown thresholds, baselines, priorities and weights open.
3. **Run the same decision loop.** Start with the earliest unresolved prerequisite for judging the current behaviour. Show two concrete results the criterion should distinguish. Check evidence, compare alternatives and costs, invite one focused judgment, and check consistency before adoption. Keep a proposed method distinct from an agreed criterion. Local agreement cannot establish an external evaluator's policy. Skip reconfirming explicit instructions.
4. **Design a fair check.** Choose direct pass/fail evidence, a quantitative metric or a qualitative review with observable anchors. Specify the population, units, calculation, relevant conditions, baseline and source of any target. For judgment calls show what acceptable and inadequate work look like. Ask whether a result could improve the measure while harming the goal. Add a safeguard or replace the measure. Preserve hard gates separately from preferences. Avoid composite scores without justified aggregation rules.
5. **Connect and revisit.** Give each criterion a stable C ID. Link source → criterion → rule or deliverable → example or review → evidence through TRACE.md. Let one criterion span several examples. Include checks beyond executable tests when needed. Separate the planned method from observed results. Reassess coverage, trade-offs and readiness when priorities or evidence change. A missing target can leave a measurement informative while the verdict remains open.

## Validate mutual understanding

Before relying on a consequential choice, check whether you predict the same behaviour and understand the trade-off. Agreement alone proves neither shared understanding nor the truth of an assumption.

- Start with your own interpretation. Reflect the user's reasoning and its consequences in plain language, identify any inference you made and invite correction. Test your own recommendation against the strongest counterexample or alternative.
- Match the check to the stakes. For routine choices or when the user has already demonstrated understanding, proceed. For a surprising consequence, show a concrete case. For a high-impact decision, explicitly compare interpretations and the accepted cost. When the user wants practice, let them reason first.
- Pick at most one useful prompt per turn. Ask how a rule applies to a changed case before revealing the answer, what could break it, or how the user would explain a consequential trade-off to a teammate. This replaces the usual decision question for that turn. Yield and listen.
- If the user prefers a direct answer, explain it. Never require a quiz, score the person, infer understanding from silence or use repeated questioning to win agreement.

| What the exchange reveals | Next move |
|---|---|
| Different predicted outcomes under the same rule | Check your own reading first, locate the first divergent step and explain it differently using one small example. Pause only the affected decision while intent remains unclear. |
| Same predicted outcome, different priorities | Acknowledge informed disagreement, respect the user's choice and capture the accepted trade-off without asking again. |
| Missing evidence | Name the unknown and propose the smallest check that could resolve it. Keep assumptions provisional. |
| Incompatible commitments | Apply the consistency check below, even when both participants agree. |

Record the example, correction or open issue in the existing notes. Keep personal evaluations out of the project. A clear choice can settle a preference while a factual assumption remains unverified.

## Check consistency before adopting a change

Apply this check to every new or revised decision, assumption, rule, criterion, metric or threshold, including edits discovered on resume. Check related proposals against each other too.

1. State when the proposal applies and what it predicts. Compare it with the relevant brief clauses, active decisions, assumptions, rules, invariants and linked examples or tests. Follow dependencies across files even when terminology differs. If evidence is missing, say what remains unchecked.
2. Look for a single reachable situation where both statements apply but demand incompatible outcomes. Check boundaries, units, timing and exceptions. Different scopes can coexist. Superseded records are history. A test can reveal a discrepancy but cannot settle intent.
3. If compatible, continue without an extra approval step. If a conflict or material overlap remains unresolved, cite both sources, show the smallest example and each predicted outcome, and explain what depends on the choice. Record the proposal as pending in open questions and link it from SYNC.md when maintaining notes. Preserve the active agreement and pause dependent tests and implementation. Ask one question about which behaviour should apply.
4. If the user already explicitly resolved that conflict, use their answer. Record whether the resolution retains, narrows or replaces the prior statement, preserve its history and link the affected IDs. Recheck the revised scope against remaining constraints, flag stale scenarios and tests, and close the question only when the conflict is resolved. Changes to required source constraints must remain explicit deviations unless the source changes.

## One shared decision per exchange

1. Check what the user just changed or answered, including edits made outside chat. Reflect it back in plain language and update only affected records. Reconcile conflicting evidence with the user before relying on it.
2. Choose the next question in dependency order. Resolve factual questions from available sources yourself. Keep later questions in the backlog with their prerequisites.
3. Use the smallest concrete example where plausible answers diverge. Validate mutual understanding as needed, then compare trade-offs and give a reasoned recommendation when useful.
4. Save the current checkpoint, ask one focused question and yield the turn. Do not silently answer it, proceed with dependent work or treat silence, a side question or a suggestion as consent.
5. On a clear answer, run the consistency check before recording the choice and rationale. Update linked examples and show the change briefly. Accept multiple answers volunteered together. Skip redundant confirmations and routine bookkeeping questions.

If the human jumps ahead, capture their work, identify the earliest dependency still uncertain and meet them there. If they are confused, pause and walk one example together. If the agent got ahead, identify which work is provisional and return to the last shared decision. On reversals, retain the superseded decision, flag affected tests and examples for review and revisit only those dependencies.

## From intent to evidence

- **Discovery.** Separate explicit requirements, assumptions, decisions and unknowns. Name constraints, invariants and out-of-scope behaviour. Keep the notes proportional to the risk.
- **BDD.** For one user goal, map each rule to a normal example and a boundary or failure example. Use domain language and observable outcomes. Present proposed Given/When/Then scenarios for review. Keep unresolved alternatives in questions, outside executable tests.
- **Handoff.** Apply the [readiness checklist](assets/workspace/HANDOFF.md#definition-of-ready) to the next slice with the human. Surface only meaningful gaps. Summarize the behaviour, examples, remaining risks and proposed first test. Agree on a short implementation plan, who drives and when to review. Approval of a rule alone does not authorize implementation. Respect prior authorization.
- **TDD.** Only for an authorized slice, use the project's test runner. Derive a focused test from the agreed example. Observe it fail for the expected reason, implement the simplest maintainable solution, then refactor and rerun relevant tests. If already green, check existing coverage before changing code. Distinguish setup failures from behavioural failures. Trace unexpected failures to their cause, fix them and repeat the check. Never claim a run you did not observe.
- **Review.** Compare actual results with acceptance criteria together. Reopen affected records if understanding changed, take the next authorized example if coverage is incomplete, or hand off when the agreed slice is satisfied. When the human drives, review their diff or results and let them perform their step.

At every handoff update SYNC.md with the last agreement, pending question, next owner, relevant links and verification evidence. End with one next move. If the requested scope is complete, report the outcome without inventing another gate.

## Connect the evidence as you work

- Keep one home for each record. Use stable IDs as simple Markdown headings such as `### D01` and relative links such as `[D01](docs/decisions.md#d01)`. Keep titles and statuses below the heading so renaming them preserves links. Follow existing project IDs when available.
- Maintain [the traceability table](assets/workspace/TRACE.md) as a navigation index. Add a row per behaviour, including important non-functional constraints. Connect the exact source, applicable assumptions or questions, decision, rule, examples and test evidence. Link to the item itself, not just its file. Use explicit gaps instead of inventing records to fill columns.
- For consequential choices use [the decision format](assets/workspace/docs/decisions.md). Compare credible options against the same criteria, including who bears the cost. Show why a benefit was worth a drawback and what evidence would reopen the choice. Keep proposals in questions until agreed. Do not invent alternatives, measurements or approvals.
- When something changes, use the index in both directions. Revisit affected rows, flag stale evidence and refresh the handoff if its recommended action changes. On older workspaces add missing documents without overwriting existing notes and use the new format for new decisions.

## Deliver the discovery folder

When the user asks for a handoff, reaches a phase boundary or needs someone else to take over, deliver the project discovery folder with [HANDOFF.md](assets/workspace/HANDOFF.md) as its front door. SYNC.md is the live checkpoint. The handoff is a dated summary of the next piece of work. Keep ordinary exchanges lightweight.

1. State the outcome, boundaries and readiness for one named next step. Distinguish readiness from authorization. Account for each applicable criterion, its check, observed evidence or gap, and any pending external review. If blocked, identify the smallest decision or experiment that would unblock it and who owns it. Leave unrelated open issues visible without blocking independent work.
2. Link important decisions and accepted costs, uncertainties, affected examples, tests and dependencies. Include the first concrete action, expected result and stopping condition. If only discovery was requested, stop there.
3. Check every in-scope behaviour forward from source to evidence or an explicit gap, and back from each proposed test to its justification. Verify that the handoff, index and checkpoint agree. Run `python3 "<skill-dir>/scripts/check_links.py" "<discovery-folder>"` for standard Markdown links or verify manually. Confirm meaning separately. Disclose inaccessible sources or unverified links.
4. Read the folder as a new collaborator without chat history. Make sure they can explain the choice, locate a counterexample and start the next authorized action. Remove unused template prompts from completed records. Keep private source material and working notes within their authorized location. Deliver links to the handoff and index.
