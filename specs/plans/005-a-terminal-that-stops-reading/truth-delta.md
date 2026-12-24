# Truth Delta: 005-a-terminal-that-stops-reading

**Plan Package**: `specs/plans/005-a-terminal-that-stops-reading`
**Truth Root**: `specs/truth`

<!--
  Every section needs at least one row; no row may be left as its placeholder at delivery.
  A `NOOP` row's `Reason` must say which situation applies: "inspected, nothing needed" (the owner
  read its scope and found it sufficient) or "not applicable, by analysis decision" (no planner or
  owner applied this round, e.g. a plain CLI has no API surface, so axb-system-analysis skipped
  axb-api-plan and records that here on the owner's behalf).
-->

## /axb-technical-research

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/techstack.md` -> `Terminal program (cli)` | One row added: a thread of its own writes to the terminal, fed in order by the loop; a line of a turn counts as shown when the terminal has taken it. | Decisions 3 and 4 of `research.md`; FR-004 to FR-007. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/data/data-model.dbml` -> (whole scope) | Not applicable this round: nothing is kept differently. | The state is still kept before anything is shown; `/axb-data-plan` skipped by analysis decision. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/features/cli/conversation/showing-a-turn.feature` -> `Feature: Showing a turn` | One rule added, with two examples: a reply is shown whole, also when the terminal does not read for a while, and when it reads slowly all the time. | FR-001, FR-002, FR-009; SC-001, SC-005. |
| MODIFY | `specs/truth/features/cli/jobs/starting-a-job.feature` -> `Feature: Starting a job` | One rule added: the background command is answered also when the terminal does not read. | FR-004; SC-002; EC-004. |
| MODIFY | `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Feature: Ending trellis` | One rule added: trellis ends when it is told to, also when the terminal does not read. | FR-005; SC-003; EC-001, EC-002. |
| ADD | `specs/truth/features/cli/dsl.md` -> `Given: a turn is running whose progress the terminal does not read` | A shared row: the modules `jobs` and `lifecycle` both use it. | FR-004, FR-005. |
| ADD | `specs/truth/features/cli/conversation/dsl.md` -> `Given: the reply to "{prompt}" will have {lines} lines`; `When: the operator sends the prompt "{prompt}" to a terminal that does not read for {seconds} seconds`; `When: the operator sends the prompt "{prompt}" to a terminal that reads {pace} bytes a second`; `Then: the screen shows all {lines} lines of the reply, in their order` | The four rows of the two new examples. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/lifecycle/dsl.md` -> `When: trellis is told to end`; `Then: trellis ends within {seconds} seconds` | The two rows of the new example. | Every step of the features has exactly one row. |
| NOOP | `specs/truth/features/cli/queue/` and every other row and feature -> (whole scope) | Inspected, nothing needed: with a terminal that reads, nothing is shown differently. | FR-008. |
