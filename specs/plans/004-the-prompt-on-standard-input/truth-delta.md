# Truth Delta: 004-the-prompt-on-standard-input

**Plan Package**: `specs/plans/004-the-prompt-on-standard-input`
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
| MODIFY | `specs/truth/techstack.md` -> `Terminal program (cli)`, the row *Agent program* | `tellme` is started as `tellme -r` with the prompt on its standard input, at most 1,048,576 bytes. | Decisions 1 and 2 of `research.md`; FR-001, FR-002, FR-004. |
| MODIFY | `specs/truth/techstack.md` -> `Testing & Verification`, the row *Agent program in tests* | The stand-in takes exactly `tellme -r` and the prompt on standard input; any other call is recorded as refused. | Decision 6; SC-003. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/data/data-model.dbml` -> (whole scope) | Not applicable this round: nothing is kept differently. | A prompt that is refused stays on the input line and is never queued; `/axb-data-plan` skipped by analysis decision. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/features/cli/conversation/sending-a-prompt.feature` -> `Feature: Sending a prompt` | Three rules added: a long prompt is sent whole; a prompt longer than `tellme` reads is not sent and stays on the input line (two examples, at the edge of the limit); a prompt cannot be read in the list of processes. | FR-001, FR-002, FR-004 to FR-007; EC-001, EC-005. |
| MODIFY | `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Feature: Reporting a job` | One rule added: a wake prompt cannot be read in the list of processes. | FR-003, FR-007. |
| ADD | `specs/truth/features/cli/conversation/dsl.md` -> `Given: a pasted text of {length} characters was not sent because it is too long`; `When: the operator pastes a text of {length} characters and sends it`; `When: the operator deletes the last character and sends the line`; `Then: one turn runs with exactly the pasted text`; `Then: one turn runs with exactly the first {length} characters of the pasted text`; `Then: the input line still holds the end of the pasted text` | The six rows of the new examples. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/dsl.md` -> `Then: the command line of the running turn does not hold "{text}"` | A shared row: the modules `conversation` and `jobs` both use it. | FR-007. |
| MODIFY | `specs/truth/features/cli/dsl.md` <- `specs/truth/features/cli/queue/dsl.md` -> `Given: a turn is running for the report of job {number}` | The row moves from the module `queue` to the shared rows, because the module `jobs` now uses it too. Old location: `queue/dsl.md`; new location: `dsl.md`; semantics unchanged. | Unique ownership of a sentence that two modules use. |
| NOOP | `specs/truth/features/cli/queue/`, `lifecycle/` -> features and the other rows | Inspected, nothing needed: their steps see a prompt only as what the stand-in recorded, which is the same text as before. | FR-008: the stand-in changes, not what a scenario claims. |
