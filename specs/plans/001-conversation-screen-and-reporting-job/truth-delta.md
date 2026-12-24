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
| {{DSL_REFINE_ACTION}} | `{{DSL_REFINE_TRUTH_SPEC}}` | {{DSL_REFINE_SUMMARY}} | {{DSL_REFINE_REASON}} |
