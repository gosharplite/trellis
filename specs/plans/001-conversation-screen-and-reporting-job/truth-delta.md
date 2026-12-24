# Truth Delta: 001-conversation-screen-and-reporting-job

**Plan Package**: `specs/plans/001-conversation-screen-and-reporting-job`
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
| ADD | `specs/truth/techstack.md` -> `Terminal program (cli)` | Rust, `crossterm`, `unicode-width`, `rustix`, `signal-hook`, Unix socket, `tellme` unchanged. | First round: the stack of the product. |
| ADD | `specs/truth/techstack.md` -> `Data` | JSON file, file lock, temporary folder. | The StateFolder and the way to reach a running trellis. |
| ADD | `specs/truth/techstack.md` -> `Testing & Verification` | `cucumber` through a pseudo-terminal, a stand-in `tellme`, `make check`. | End-to-end checks without network or model. |
| ADD | `specs/truth/techstack.md` -> `Excluded Technologies` | No full-screen framework, async product runtime, database or own network connection. | Decisions 1, 4, 5 and 9 of `research.md`. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| ADD | `specs/truth/data/data-model.dbml` -> `Table jobs` | Jobs with command, state and how they ended. | A cut-off job must be known after trellis has ended (FR-021, FR-022). |
| ADD | `specs/truth/data/data-model.dbml` -> `Table prompts` | Waiting prompts and reports, and the running one. | What was waiting must be reported or shown at the next start (FR-023, FR-024). |
| ADD | `specs/truth/data/data-model.dbml` -> `Enum job_state`, `Enum prompt_source`, `Enum prompt_place` | The states of the domain model. | One vocabulary for state, screen and reports. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| ADD | `specs/truth/features/cli/conversation/opening-the-conversation.feature` -> `Feature: Opening the conversation` | Opening on the chosen workspace; three refused starts. | FR-001, FR-007. |
| ADD | `specs/truth/features/cli/conversation/sending-a-prompt.feature` -> `Feature: Sending a prompt` | One turn per prompt, exact text, empty line, paste, typed text kept. | FR-002, FR-003, FR-006; EC-001, EC-002. |
| ADD | `specs/truth/features/cli/conversation/showing-a-turn.feature` -> `Feature: Showing a turn` | Progress, failure, control sequences, a process left behind. | FR-004, FR-005; EC-003, EC-004. |
| ADD | `specs/truth/features/cli/jobs/starting-a-job.feature` -> `Feature: Starting a job` | Number at once, folder and environment, two refusals. | FR-008, FR-009, FR-013, FR-014; NFR-001; EC-005. |
| ADD | `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Feature: Reporting a job` | A turn without typing; the wake prompt and its content; a job that asks for a password ends; a report whose turn failed comes again. | FR-010 to FR-013; EC-006, EC-011, EC-012. |
| ADD | `specs/truth/features/cli/queue/ordering-the-turns.feature` -> `Feature: Ordering the turns` | Prompts first, one turn per report, no interruption, what is waiting. | FR-015 to FR-019. |
| ADD | `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Feature: Ending trellis` | Everything ends with the terminal, also what an ended job or turn left behind and a turn that never stops writing; leaving is asked for twice. | FR-020, FR-021; EC-008. |
| ADD | `specs/truth/features/cli/lifecycle/starting-again.feature` -> `Feature: Starting again` | What a new start shows, runs and refuses, also after trellis was killed. | FR-022 to FR-025; EC-007, EC-009. |
| ADD | `specs/truth/features/cli/dsl.md` -> all 15 rows of `Given`, `When`, `Then` | The rows shared by several modules. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/conversation/dsl.md` -> all 18 rows of `Given`, `When`, `Then` | The rows of this module. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> all 18 rows of `Given`, `When`, `Then` | The rows of this module. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/queue/dsl.md` -> all 2 rows of `Given`, `When`, `Then` | The rows of this module. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/lifecycle/dsl.md` -> all 26 rows of `Given`, `When`, `Then` | The rows of this module. | Every step of the features has exactly one row. |
